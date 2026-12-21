//! 自由搭建 2.0 · 云端空岛工坊 (Direction A + B Fusion: Smart Cozy Island Diorama x Magnetic Theme Kits)
//! 100% 2.5D illustrated floating cliff island with 3-tab creative toy dock, theme kits,
//! sky mood & night auto-illumination, tap-everything living toys, and real-time 60fps particle VFX.

use super::builder_redesign::{bn, centered};
use super::builder_v3_kit::*;
use super::*;
use serde::{Deserialize, Serialize};

const DESIGN_W: f32 = 1440.;
const DESIGN_H: f32 = 810.;
const PARTICLE_POOL: usize = 42;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum SkyMood {
    Day,
    Sunset,
    Night,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum ThemeKit {
    WindmillFlower,
    MushroomVillage,
    StarlightHarbor,
    FreeBlank,
}

impl ThemeKit {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::WindmillFlower => "风车花海岛",
            Self::MushroomVillage => "童话蘑菇村",
            Self::StarlightHarbor => "星空灯塔港",
            Self::FreeBlank => "自由空岛",
        }
    }
    pub(super) fn next(self) -> Self {
        match self {
            Self::WindmillFlower => Self::MushroomVillage,
            Self::MushroomVillage => Self::StarlightHarbor,
            Self::StarlightHarbor => Self::FreeBlank,
            Self::FreeBlank => Self::WindmillFlower,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum PaletteTab {
    Building,
    Nature,
    Residents,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum FbItem {
    // Building tab (7)
    RedHouse,
    BlueCastle,
    MushroomHouse,
    Windmill,
    FlowerArch,
    Waterfall,
    LampPost,
    // Nature tab (7)
    FlowerBush,
    Wildflowers,
    MossBoulder,
    StonePath,
    Crystal,
    WoodFence,
    SakuraArch,
    // Residents & Sky toys tab (7)
    Robot,
    Bunny,
    Cat,
    Raccoon,
    Balloon,
    Fireflies,
    ShootingStar,
}

impl FbItem {
    pub(super) fn tab_items(tab: PaletteTab) -> [Self; 7] {
        match tab {
            PaletteTab::Building => [
                Self::RedHouse,
                Self::BlueCastle,
                Self::MushroomHouse,
                Self::Windmill,
                Self::FlowerArch,
                Self::Waterfall,
                Self::LampPost,
            ],
            PaletteTab::Nature => [
                Self::FlowerBush,
                Self::Wildflowers,
                Self::MossBoulder,
                Self::StonePath,
                Self::Crystal,
                Self::WoodFence,
                Self::SakuraArch,
            ],
            PaletteTab::Residents => [
                Self::Robot,
                Self::Bunny,
                Self::Cat,
                Self::Raccoon,
                Self::Balloon,
                Self::Fireflies,
                Self::ShootingStar,
            ],
        }
    }
    pub(super) fn meta(self) -> (&'static str, &'static str, u8) {
        // (name, playful sub-tag, color_kind: 0=warm, 1=orange, 2=green, 3=blue, 4=pink)
        match self {
            Self::RedHouse => ("红瓦小屋", "点冒爱心烟", 0),
            Self::BlueCastle => ("蓝顶城堡", "自动升层", 0),
            Self::MushroomHouse => ("蘑菇木屋", "暖光窗灯", 1),
            Self::Windmill => ("旋转风车", "点加速吹花", 1),
            Self::FlowerArch => ("鲜花拱门", "点落花瓣雨", 2),
            Self::Waterfall => ("溪流瀑布", "点出小彩虹", 3),
            Self::LampPost => ("暖光灯柱", "点亮连环灯", 1),
            Self::FlowerBush => ("花丛绿篱", "点抖花瓣", 2),
            Self::Wildflowers => ("野花草甸", "蝴蝶飞舞", 4),
            Self::MossBoulder => ("青苔溪石", "自然点缀", 2),
            Self::StonePath => ("石板花径", "引导散步", 0),
            Self::Crystal => ("发光水晶", "点奏清音", 3),
            Self::WoodFence => ("花蔓木栏", "自动连围", 0),
            Self::SakuraArch => ("樱花拱门", "点落花雨", 4),
            Self::Robot => ("小机器人", "点跳机械舞", 3),
            Self::Bunny => ("垂耳小兔", "点高高蹦跳", 4),
            Self::Cat => ("橘猫宝宝", "点喵呜撒娇", 1),
            Self::Raccoon => ("围巾浣熊", "溪边戏水", 2),
            Self::Balloon => ("热气球", "点喷火升空", 1),
            Self::Fireflies => ("星光萤火", "全岛飞舞", 3),
            Self::ShootingStar => ("许愿流星", "划破夜空", 1),
        }
    }
    pub(super) fn is_resident(self) -> bool {
        matches!(self, Self::Robot | Self::Bunny | Self::Cat | Self::Raccoon)
    }
    pub(super) fn is_house(self) -> bool {
        matches!(self, Self::RedHouse | Self::BlueCastle | Self::MushroomHouse)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct PlacedProp {
    pub id: u32,
    pub gx: i32,
    pub gz: i32,
    pub item: FbItem,
    pub level: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FbAction {
    SelectTab(PaletteTab),
    SelectItem(FbItem),
    SetMood(SkyMood),
    CycleKit,
    BuildMode,
    EraseMode,
    Undo,
    ToggleRoam,
    ToggleTopView,
    RotateView,
    ResetView,
    ZoomIn,
    ZoomOut,
    Fireworks,
    BreezeOrMeteor,
    PartyBell,
    ToggleLights,
    TapBalloon,
    TapWaterfall,
    TapProp(u32),
    TapCell(i32, i32),
    TapKitGhost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ParticleKind {
    Heart,
    Petal,
    Sparkle,
    Smoke,
    Firefly,
    WaterDrop,
    FireworkBurst,
}

#[derive(Clone, Debug)]
pub(super) struct FbParticle {
    pub active: bool,
    pub kind: ParticleKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub gravity: f32,
    pub size: f32,
    pub rot: f32,
    pub vrot: f32,
    pub life: f32,
    pub max_life: f32,
    pub tint: Color,
}

impl Default for FbParticle {
    fn default() -> Self {
        Self {
            active: false,
            kind: ParticleKind::Sparkle,
            pos: Vec2::ZERO,
            vel: Vec2::ZERO,
            gravity: 0.,
            size: 16.,
            rot: 0.,
            vrot: 0.,
            life: 0.,
            max_life: 1.,
            tint: Color::WHITE,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct FbSaved {
    mood: SkyMood,
    kit: ThemeKit,
    lights_on: bool,
    has_balloon: bool,
    has_waterfall: bool,
    props: Vec<PlacedProp>,
}

pub(super) struct FreeBuildV2 {
    pub mood: SkyMood,
    pub kit: ThemeKit,
    pub tab: PaletteTab,
    pub selected: FbItem,
    pub erase: bool,
    pub roam_mode: bool,
    pub lights_on: bool,
    pub has_balloon: bool,
    pub has_waterfall: bool,
    pub top_view: bool,
    pub view_angle: u8,
    pub zoom: f32,
    pub props: Vec<PlacedProp>,
    pub undo: Vec<Vec<PlacedProp>>,
    pub next_id: u32,
    pub toast: String,
    pub bunny_bubble: String,
    pub robot_bubble: String,
    pub cat_bubble: String,
    // Live 60fps animation timers
    pub windmill_angle: f32,
    pub windmill_turbo: f32,
    pub balloon_boost: f32,
    pub rainbow_timer: f32,
    pub party_timer: f32,
    pub breeze_timer: f32,
    pub prop_bounces: std::collections::BTreeMap<u32, f32>,
    pub particles: Vec<FbParticle>,
    pub rng_state: u32,
    pub ambient_clock: f32,
    pub firework_waves: Vec<(f32, Vec2, [Color; 3])>,
}

impl Default for FreeBuildV2 {
    fn default() -> Self {
        Self::for_kit(ThemeKit::WindmillFlower)
    }
}

impl FreeBuildV2 {
    pub(super) fn for_kit(kit: ThemeKit) -> Self {
        let mut s = Self {
            mood: if kit == ThemeKit::StarlightHarbor {
                SkyMood::Night
            } else {
                SkyMood::Sunset
            },
            kit,
            tab: PaletteTab::Building,
            selected: FbItem::Windmill,
            erase: false,
            roam_mode: false,
            lights_on: kit == ThemeKit::StarlightHarbor,
            has_balloon: kit != ThemeKit::FreeBlank,
            has_waterfall: kit != ThemeKit::FreeBlank,
            top_view: false,
            view_angle: 0,
            zoom: 1.0,
            props: vec![],
            undo: vec![],
            next_id: 1,
            toast: "全岛皆可互动：点风车吹花瓣 · 点小屋冒爱心烟 · 点热气球喷火 · 点居民蹦跳！".into(),
            bunny_bubble: "樱花好美呀!".into(),
            robot_bubble: "哇~瀑布出彩虹啦!".into(),
            cat_bubble: "喵呜~暖呼呼!".into(),
            windmill_angle: -0.4,
            windmill_turbo: 1.8,
            balloon_boost: 0.,
            rainbow_timer: 6.0,
            party_timer: 2.5,
            breeze_timer: 5.0,
            prop_bounces: Default::default(),
            particles: vec![FbParticle::default(); PARTICLE_POOL],
            rng_state: 0x5EED_CAFE,
            ambient_clock: 0.,
            firework_waves: vec![],
        };
        s.populate_kit(kit);
        s
    }

    fn populate_kit(&mut self, kit: ThemeKit) {
        self.props.clear();
        self.next_id = 1;
        let mut put = |gx: i32, gz: i32, item: FbItem, level: u8| {
            let id = self.next_id;
            self.next_id += 1;
            self.props.push(PlacedProp {
                id,
                gx,
                gz,
                item,
                level,
            });
        };
        match kit {
            ThemeKit::WindmillFlower => {
                // Curated path & fairytale sky village matching mockup-freebuild-ab-v2-day-fx.png 1:1!
                for (gx, gz) in [(3, 6), (2, 5), (3, 4), (3, 3), (4, 3), (2, 4), (4, 5)] {
                    put(gx, gz, FbItem::StonePath, 1);
                }
                put(3, 1, FbItem::BlueCastle, 1);
                put(1, 2, FbItem::RedHouse, 2);
                put(6, 1, FbItem::Windmill, 1);
                put(1, 4, FbItem::MushroomHouse, 1);
                put(2, 5, FbItem::RedHouse, 1);
                put(4, 4, FbItem::FlowerArch, 1);
                put(0, 5, FbItem::FlowerBush, 1);
                put(6, 3, FbItem::FlowerBush, 1);
                put(5, 5, FbItem::Wildflowers, 1);
                put(6, 5, FbItem::MossBoulder, 1);
                put(3, 3, FbItem::LampPost, 1);
                put(5, 4, FbItem::LampPost, 1);
                put(4, 6, FbItem::LampPost, 1);
                put(3, 5, FbItem::Bunny, 1);
                put(5, 5, FbItem::Robot, 1);
                put(1, 6, FbItem::Cat, 1);
                self.has_balloon = true;
                self.has_waterfall = true;
            }
            ThemeKit::MushroomVillage => {
                for (gx, gz) in [(3, 6), (3, 5), (3, 4), (4, 4), (2, 4)] {
                    put(gx, gz, FbItem::StonePath, 1);
                }
                put(2, 2, FbItem::MushroomHouse, 1);
                put(4, 2, FbItem::MushroomHouse, 1);
                put(1, 4, FbItem::RedHouse, 1);
                put(3, 4, FbItem::FlowerArch, 1);
                put(5, 3, FbItem::FlowerBush, 1);
                put(2, 5, FbItem::LampPost, 1);
                put(4, 5, FbItem::LampPost, 1);
                put(3, 5, FbItem::Bunny, 1);
                put(2, 6, FbItem::Cat, 1);
                put(5, 5, FbItem::Raccoon, 1);
                self.has_balloon = true;
                self.has_waterfall = true;
            }
            ThemeKit::StarlightHarbor => {
                for (gx, gz) in [(3, 6), (3, 5), (4, 4), (4, 3)] {
                    put(gx, gz, FbItem::StonePath, 1);
                }
                put(3, 1, FbItem::BlueCastle, 1);
                put(5, 2, FbItem::Windmill, 1);
                put(2, 3, FbItem::RedHouse, 2);
                put(3, 4, FbItem::LampPost, 1);
                put(5, 4, FbItem::LampPost, 1);
                put(2, 5, FbItem::LampPost, 1);
                put(4, 5, FbItem::Crystal, 1);
                put(3, 5, FbItem::Robot, 1);
                put(4, 6, FbItem::Bunny, 1);
                self.mood = SkyMood::Night;
                self.lights_on = true;
                self.has_balloon = true;
                self.has_waterfall = true;
            }
            ThemeKit::FreeBlank => {
                put(3, 4, FbItem::StonePath, 1);
                put(4, 4, FbItem::Robot, 1);
                self.has_balloon = false;
                self.has_waterfall = false;
                self.toast = "空白自由空岛 · 任选下方建筑、自然或居民随心创作！".into();
            }
        }
    }

    pub(super) fn resident_count(&self) -> usize {
        self.props.iter().filter(|p| p.item.is_resident()).count()
    }

    pub(super) fn has_windmill(&self) -> bool {
        self.props.iter().any(|p| p.item == FbItem::Windmill)
    }

    pub(super) fn kit_steps(&self) -> (usize, usize) {
        if self.kit == ThemeKit::FreeBlank {
            return (self.props.len().min(4), 4);
        }
        let s1 = self.props.iter().any(|p| p.item == FbItem::StonePath);
        let s2 = self.props.iter().any(|p| p.item.is_house());
        let s3 = self.has_waterfall;
        let s4 = self.has_windmill();
        let done = usize::from(s1) + usize::from(s2) + usize::from(s3) + usize::from(s4);
        (done, 4)
    }

    fn rand_f32(&mut self) -> f32 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        ((self.rng_state >> 8) & 0xFFFF) as f32 / 65535.
    }

    fn spawn_particle(
        &mut self,
        kind: ParticleKind,
        pos: Vec2,
        vel: Vec2,
        gravity: f32,
        size: f32,
        max_life: f32,
        tint: Color,
    ) {
        let rot = self.rand_f32() * std::f32::consts::TAU;
        let vrot = (self.rand_f32() - 0.5) * 4.5;
        if let Some(slot) = self.particles.iter_mut().find(|p| !p.active) {
            *slot = FbParticle {
                active: true,
                kind,
                pos,
                vel,
                gravity,
                size,
                rot,
                vrot,
                life: max_life,
                max_life,
                tint,
            };
        }
    }

    pub(super) fn burst(&mut self, center: Vec2, kind: ParticleKind, count: usize, colors: &[Color]) {
        for i in 0..count {
            let ang = (i as f32 / count.max(1) as f32) * std::f32::consts::TAU
                + (self.rand_f32() - 0.5) * 0.45;
            let spd = match kind {
                ParticleKind::Smoke => 22. + self.rand_f32() * 34.,
                ParticleKind::Petal => 55. + self.rand_f32() * 95.,
                _ => 65. + self.rand_f32() * 145.,
            };
            let vel = match kind {
                ParticleKind::Smoke => Vec2::new(14. + self.rand_f32() * 24., -48. - self.rand_f32() * 44.),
                ParticleKind::Petal => Vec2::new(-80. - self.rand_f32() * 90., 22. + self.rand_f32() * 52.),
                ParticleKind::WaterDrop => Vec2::new(ang.cos() * spd * 0.55, -110. - self.rand_f32() * 70.),
                _ => Vec2::new(ang.cos() * spd, ang.sin() * spd - 45.),
            };
            let grav = match kind {
                ParticleKind::Smoke | ParticleKind::Firefly => -12.,
                ParticleKind::Petal => 16.,
                ParticleKind::WaterDrop => 260.,
                _ => 115.,
            };
            let size = match kind {
                ParticleKind::Smoke => 22. + self.rand_f32() * 14.,
                ParticleKind::Petal => 16. + self.rand_f32() * 8.,
                ParticleKind::Heart => 20. + self.rand_f32() * 8.,
                _ => 16. + self.rand_f32() * 12.,
            };
            let tint = colors[i % colors.len().max(1)];
            let life = 0.95 + self.rand_f32() * 0.55;
            self.spawn_particle(kind, center, vel, grav, size, life, tint);
        }
    }

    pub(super) fn trigger_fireworks(&mut self) {
        self.firework_waves.clear();
        let bursts: [(Vec2, f32, Color, [Color; 3]); 4] = [
            (
                Vec2::new(340., 162.),
                188.,
                Color::srgb(1.0, 0.46, 0.76),
                [
                    Color::srgb(1.0, 0.42, 0.62),
                    Color::srgb(1.0, 0.86, 0.40),
                    Color::WHITE,
                ],
            ),
            (
                Vec2::new(534., 118.),
                162.,
                Color::srgb(1.0, 0.88, 0.34),
                [
                    Color::srgb(1.0, 0.86, 0.36),
                    Color::srgb(1.0, 0.58, 0.36),
                    Color::WHITE,
                ],
            ),
            (
                Vec2::new(966., 144.),
                196.,
                Color::srgb(0.38, 0.88, 1.0),
                [
                    Color::srgb(0.22, 0.78, 0.99),
                    Color::srgb(0.75, 0.96, 1.0),
                    Color::WHITE,
                ],
            ),
            (
                Vec2::new(1152., 224.),
                168.,
                Color::srgb(0.78, 0.58, 1.0),
                [
                    Color::srgb(0.72, 0.56, 0.99),
                    Color::srgb(1.0, 0.54, 0.82),
                    Color::srgb(1.0, 0.90, 0.38),
                ],
            ),
        ];
        for (i, (pos, sz, ring_col, pal)) in bursts.into_iter().enumerate() {
            self.spawn_particle(
                ParticleKind::FireworkBurst,
                pos,
                Vec2::ZERO,
                0.,
                sz,
                3.2 + i as f32 * 0.22,
                ring_col,
            );
            self.burst(pos, ParticleKind::Sparkle, 6, &pal);
        }
        // Scatter warm glowing night fireflies above the meadow
        for (fx, fy) in [
            (468., 384.),
            (548., 318.),
            (638., 446.),
            (748., 312.),
            (844., 412.),
            (912., 348.),
            (604., 254.),
            (814., 278.),
        ] {
            self.spawn_particle(
                ParticleKind::Firefly,
                Vec2::new(fx, fy),
                Vec2::new(6., -8.),
                -3.,
                28.,
                4.8,
                Color::srgb(1.0, 0.94, 0.52),
            );
        }
        self.party_timer = 3.2;
        self.bunny_bubble = "烟花太漂亮啦!".into();
        self.robot_bubble = "砰!五彩星光!".into();
        self.cat_bubble = "全岛亮晶晶~".into();
        self.toast = "五彩星形烟花在云端盛开，全岛小动物欢呼庆祝！".into();
    }

    pub(super) fn trigger_breeze_or_meteor(&mut self) {
        if self.mood == SkyMood::Night {
            for i in 0..4 {
                let start = Vec2::new(420. + i as f32 * 230., 84. + (i % 2) as f32 * 44.);
                self.spawn_particle(
                    ParticleKind::Sparkle,
                    start,
                    Vec2::new(-320., 125.),
                    0.,
                    28.,
                    0.85,
                    Color::srgb(1.0, 0.98, 0.82),
                );
            }
            self.robot_bubble = "快看许愿流星!".into();
            self.toast = "璀璨许愿流星划过夜空，快许个愿吧~".into();
        } else {
            self.breeze_timer = 4.2;
            self.windmill_turbo = 3.6;
            self.burst(
                Vec2::new(836., 224.),
                ParticleKind::Petal,
                16,
                &[
                    Color::srgb(1.0, 0.72, 0.84),
                    Color::srgb(1.0, 0.56, 0.72),
                    Color::srgb(1.0, 0.92, 0.75),
                ],
            );
            self.bunny_bubble = "漫天花瓣好浪漫!".into();
            self.toast = "风车涡轮加速，整座空岛吹起樱花花瓣微风~".into();
        }
    }

    pub(super) fn trigger_party_bell(&mut self) {
        self.party_timer = 3.5;
        let ids: Vec<u32> = self.props.iter().map(|p| p.id).collect();
        for id in ids {
            self.prop_bounces.insert(id, 1.0);
        }
        self.burst(
            Vec2::new(668., 360.),
            ParticleKind::Heart,
            10,
            &[Color::srgb(1.0, 0.36, 0.56), Color::srgb(1.0, 0.62, 0.75)],
        );
        self.burst(
            Vec2::new(790., 368.),
            ParticleKind::Sparkle,
            8,
            &[Color::srgb(1.0, 0.82, 0.25), Color::srgb(0.32, 0.82, 1.0)],
        );
        self.bunny_bubble = "摇铃开派对啦!".into();
        self.robot_bubble = "叮咚~开心跳舞!".into();
        self.cat_bubble = "喵呜~一起玩!".into();
        self.toast = "摇铃召集全岛居民蹦跳开派对！".into();
    }

    pub(super) fn apply(&mut self, a: FbAction) -> bool {
        match a {
            FbAction::SelectTab(t) => {
                self.tab = t;
                self.selected = FbItem::tab_items(t)[0];
                self.erase = false;
                true
            }
            FbAction::SelectItem(item) => {
                self.selected = item;
                self.erase = false;
                if item == FbItem::Balloon {
                    self.has_balloon = true;
                    self.balloon_boost = 1.0;
                    self.burst(
                        Vec2::new(218., 178.),
                        ParticleKind::Sparkle,
                        12,
                        &[Color::srgb(1.0, 0.86, 0.35), Color::WHITE],
                    );
                    self.toast = "热气球已升空！点击它还能喷火拉升~".into();
                } else if item == FbItem::ShootingStar {
                    self.mood = SkyMood::Night;
                    self.lights_on = true;
                    self.trigger_breeze_or_meteor();
                } else if item == FbItem::Fireflies {
                    self.mood = SkyMood::Night;
                    self.lights_on = true;
                    self.burst(
                        Vec2::new(700., 340.),
                        ParticleKind::Firefly,
                        14,
                        &[Color::srgb(1.0, 0.96, 0.58)],
                    );
                    self.toast = "星光萤火虫已放飞，整座空岛亮晶晶！".into();
                } else {
                    self.toast = format!("已选「{}」— 点岛上空地磁吸放置", item.meta().0);
                }
                true
            }
            FbAction::SetMood(m) => {
                self.mood = m;
                if m == SkyMood::Night {
                    self.lights_on = true;
                    self.toast = "星空模式已点亮全岛暖黄灯火 · 可放烟花和流星雨！".into();
                } else if m == SkyMood::Day {
                    self.rainbow_timer = 5.0;
                    self.toast = "晴空万里 · 点风车、小屋或瀑布试试隐藏互动！".into();
                } else {
                    self.toast = "黄金日落 · 风车吹起花瓣，居民正在自由漫游~".into();
                }
                true
            }
            FbAction::CycleKit => {
                let next = self.kit.next();
                let keep_mood = self.mood;
                *self = Self::for_kit(next);
                if next != ThemeKit::StarlightHarbor {
                    self.mood = keep_mood;
                }
                self.toast = format!("已切换套装「{}」", next.label());
                true
            }
            FbAction::BuildMode => {
                self.erase = false;
                self.toast = "摆放模式 · 点空地磁吸放置，点已有建筑触发专属动效".into();
                true
            }
            FbAction::EraseMode => {
                self.erase = !self.erase;
                self.toast = if self.erase {
                    "收起模式 · 点击任意建筑或装饰即可收起"
                } else {
                    "已切回摆放模式"
                }
                .into();
                true
            }
            FbAction::Undo => {
                if let Some(prev) = self.undo.pop() {
                    self.props = prev;
                    self.toast = "已撤销上一步搭建".into();
                } else {
                    self.toast = "当前没有可撤销的操作".into();
                }
                true
            }
            FbAction::ToggleRoam => {
                self.roam_mode = !self.roam_mode;
                if self.roam_mode {
                    self.party_timer = 2.4;
                }
                true
            }
            FbAction::ToggleTopView => {
                self.top_view = !self.top_view;
                self.toast = if self.top_view {
                    "已切换俯瞰视角"
                } else {
                    "已恢复立体浮空岛视角"
                }
                .into();
                true
            }
            FbAction::RotateView => {
                self.view_angle = (self.view_angle + 1) % 4;
                self.toast = format!("已旋转视角 {}°", self.view_angle as u16 * 90);
                true
            }
            FbAction::ResetView => {
                self.view_angle = 0;
                self.top_view = false;
                self.zoom = 1.0;
                self.toast = "视角已回正".into();
                true
            }
            FbAction::ZoomIn => {
                self.zoom = (self.zoom + 0.08).min(1.16);
                true
            }
            FbAction::ZoomOut => {
                self.zoom = (self.zoom - 0.08).max(0.86);
                true
            }
            FbAction::Fireworks => {
                self.trigger_fireworks();
                true
            }
            FbAction::BreezeOrMeteor => {
                self.trigger_breeze_or_meteor();
                true
            }
            FbAction::PartyBell => {
                self.trigger_party_bell();
                true
            }
            FbAction::ToggleLights => {
                self.lights_on = !self.lights_on;
                self.toast = if self.lights_on {
                    "全岛暖黄门窗与花园路灯已点亮！"
                } else {
                    "已切换为自然日照模式"
                }
                .into();
                true
            }
            FbAction::TapBalloon => {
                self.balloon_boost = 1.0;
                self.burst(
                    Vec2::new(218., 178.),
                    ParticleKind::Sparkle,
                    14,
                    &[Color::srgb(1.0, 0.85, 0.30), Color::srgb(0.45, 0.88, 1.0)],
                );
                self.toast = "热气球喷出温暖火苗，载着星屑缓缓拉升！".into();
                true
            }
            FbAction::TapWaterfall => {
                self.rainbow_timer = 5.5;
                self.burst(
                    Vec2::new(910., 406.),
                    ParticleKind::WaterDrop,
                    14,
                    &[Color::srgb(0.65, 0.95, 1.0), Color::WHITE],
                );
                self.robot_bubble = "哇~瀑布出彩虹啦!".into();
                self.toast = "水花四溅！悬崖瀑布腾起七彩小彩虹~".into();
                true
            }
            FbAction::TapKitGhost => {
                self.undo.push(self.props.clone());
                let id = self.next_id;
                self.next_id += 1;
                self.props.push(PlacedProp {
                    id,
                    gx: 5,
                    gz: 2,
                    item: FbItem::Windmill,
                    level: 1,
                });
                self.prop_bounces.insert(id, 1.0);
                self.windmill_turbo = 4.0;
                self.trigger_fireworks();
                self.toast = "套装拼装完成！已解锁动态旋转风车与热气球！".into();
                true
            }
            FbAction::TapProp(id) => {
                if self.erase {
                    self.undo.push(self.props.clone());
                    if let Some(pos) = self.props.iter().position(|p| p.id == id) {
                        let removed = self.props.remove(pos);
                        let screen = cell_to_screen(removed.gx, removed.gz, self.view_angle);
                        self.burst(screen, ParticleKind::Smoke, 8, &[Color::WHITE]);
                        self.toast = format!("已收起「{}」", removed.item.meta().0);
                    }
                    return true;
                }
                if let Some(prop) = self.props.iter_mut().find(|p| p.id == id) {
                    let item = prop.item;
                    let screen = cell_to_screen(prop.gx, prop.gz, self.view_angle);
                    // Smart auto-upgrade: tapping a Lv1 RedHouse while RedHouse is selected upgrades it to Lv2!
                    if item == FbItem::RedHouse && self.selected == FbItem::RedHouse && prop.level == 1 {
                        prop.level = 2;
                        self.prop_bounces.insert(id, 1.0);
                        self.burst(
                            screen - Vec2::new(0., 36.),
                            ParticleKind::Sparkle,
                            12,
                            &[Color::srgb(1.0, 0.84, 0.25), Color::WHITE],
                        );
                        self.toast = "智能升层！红瓦小屋长成了双层花窗楼房！".into();
                        return true;
                    }
                    self.prop_bounces.insert(id, 1.0);
                    match item {
                        FbItem::Windmill => {
                            self.windmill_turbo = 3.8;
                            self.breeze_timer = 3.6;
                            self.burst(
                                screen - Vec2::new(0., 44.),
                                ParticleKind::Petal,
                                16,
                                &[Color::srgb(1.0, 0.72, 0.84), Color::srgb(1.0, 0.90, 0.76)],
                            );
                            self.toast = "风车进入涡轮加速，吹起漫天樱花花瓣！".into();
                        }
                        FbItem::RedHouse | FbItem::BlueCastle | FbItem::MushroomHouse => {
                            self.lights_on = true;
                            self.burst(
                                screen - Vec2::new(0., 56.),
                                ParticleKind::Smoke,
                                6,
                                &[Color::srgba(1., 0.99, 0.96, 0.9)],
                            );
                            self.burst(
                                screen - Vec2::new(0., 66.),
                                ParticleKind::Heart,
                                6,
                                &[Color::srgb(1.0, 0.42, 0.62)],
                            );
                            self.toast = "烟囱噗噗冒出爱心奶油烟，屋窗暖灯亮起来啦！".into();
                        }
                        FbItem::FlowerArch | FbItem::SakuraArch | FbItem::FlowerBush => {
                            self.burst(
                                screen - Vec2::new(0., 30.),
                                ParticleKind::Petal,
                                16,
                                &[Color::srgb(1.0, 0.68, 0.82), Color::srgb(1.0, 0.92, 0.64)],
                            );
                            self.toast = "花枝摇曳，抖落一整片浪漫花瓣雨！".into();
                        }
                        FbItem::LampPost => {
                            self.lights_on = !self.lights_on;
                            self.burst(
                                screen - Vec2::new(0., 32.),
                                ParticleKind::Sparkle,
                                8,
                                &[Color::srgb(1.0, 0.90, 0.35)],
                            );
                            self.toast = if self.lights_on {
                                "花园暖光灯柱点亮啦！"
                            } else {
                                "暖光灯柱已轻轻熄灭"
                            }
                            .into();
                        }
                        FbItem::Bunny => {
                            self.party_timer = 2.0;
                            self.bunny_bubble = "最喜欢空岛啦!".into();
                            self.burst(screen - Vec2::new(0., 28.), ParticleKind::Heart, 10, &[Color::srgb(1.0, 0.38, 0.58)]);
                            self.toast = "垂耳小兔开心得原地高高蹦跳！".into();
                        }
                        FbItem::Robot => {
                            self.party_timer = 2.0;
                            self.robot_bubble = "叮咚~跳机械舞!".into();
                            self.burst(screen - Vec2::new(0., 28.), ParticleKind::Sparkle, 10, &[Color::srgb(0.32, 0.82, 1.0), Color::srgb(1.0, 0.84, 0.25)]);
                            self.toast = "小机器人天线发光，原地跳起机械舞！".into();
                        }
                        FbItem::Cat | FbItem::Raccoon => {
                            self.party_timer = 2.0;
                            self.cat_bubble = "喵呜~蹭蹭你!".into();
                            self.burst(screen - Vec2::new(0., 28.), ParticleKind::Heart, 8, &[Color::srgb(1.0, 0.65, 0.32)]);
                            self.toast = "小动物开心摇尾巴，冒出一串小爱心~".into();
                        }
                        _ => {
                            self.burst(screen - Vec2::new(0., 18.), ParticleKind::Sparkle, 8, &[Color::srgb(0.55, 0.92, 1.0)]);
                            self.toast = format!("「{}」发出清脆叮咚声~", item.meta().0);
                        }
                    }
                }
                true
            }
            FbAction::TapCell(gx, gz) => {
                if self.erase {
                    if let Some(pos) = self.props.iter().position(|p| p.gx == gx && p.gz == gz) {
                        self.undo.push(self.props.clone());
                        let removed = self.props.remove(pos);
                        self.toast = format!("已收起「{}」", removed.item.meta().0);
                    }
                    return true;
                }
                if self.selected == FbItem::Waterfall {
                    self.has_waterfall = true;
                    self.rainbow_timer = 5.0;
                    self.burst(Vec2::new(910., 406.), ParticleKind::WaterDrop, 14, &[Color::srgb(0.65, 0.95, 1.0), Color::WHITE]);
                    self.toast = "崖边自动长出空岛飞瀑与七彩小彩虹！".into();
                    return true;
                }
                if self.props.len() >= 36 {
                    self.toast = "空岛已经满满当当啦，可先收起几件再摆~".into();
                    return true;
                }
                self.undo.push(self.props.clone());
                let id = self.next_id;
                self.next_id += 1;
                self.props.push(PlacedProp {
                    id,
                    gx,
                    gz,
                    item: self.selected,
                    level: 1,
                });
                self.prop_bounces.insert(id, 1.0);
                let screen = cell_to_screen(gx, gz, self.view_angle);
                self.burst(
                    screen - Vec2::new(0., 16.),
                    ParticleKind::Sparkle,
                    10,
                    &[Color::srgb(1.0, 0.88, 0.35), Color::srgb(0.45, 0.88, 1.0)],
                );
                self.toast = format!("磁吸落子！放好了「{}」", self.selected.meta().0);
                true
            }
        }
    }

    pub(super) fn tick(&mut self, dt: f32) {
        let spin_speed = if self.windmill_turbo > 0. {
            self.windmill_turbo = (self.windmill_turbo - dt).max(0.);
            4.6
        } else {
            1.05
        };
        self.windmill_angle += dt * spin_speed;
        if self.balloon_boost > 0. {
            self.balloon_boost = (self.balloon_boost - dt * 0.45).max(0.);
        }
        if self.rainbow_timer > 0. {
            self.rainbow_timer = (self.rainbow_timer - dt).max(0.);
        }
        if self.party_timer > 0. {
            self.party_timer = (self.party_timer - dt).max(0.);
        }
        if self.breeze_timer > 0. {
            self.breeze_timer = (self.breeze_timer - dt).max(0.);
        }
        // Decay individual Q-bounce springs
        self.prop_bounces.retain(|_, v| {
            *v = (*v - dt * 2.4).max(0.);
            *v > 0.
        });
        // Delayed firework wave spawns
        let mut ready = vec![];
        self.firework_waves.retain_mut(|(delay, pos, pal)| {
            *delay -= dt;
            if *delay <= 0. {
                ready.push((*pos, *pal));
                false
            } else {
                true
            }
        });
        for (pos, pal) in ready {
            self.burst(pos, ParticleKind::Sparkle, 12, &pal);
        }
        // Ambient drifting sakura petals / starry fireflies
        self.ambient_clock += dt;
        let interval = if self.breeze_timer > 0. { 0.14 } else { 0.34 };
        if self.ambient_clock >= interval {
            self.ambient_clock = 0.;
            if self.mood == SkyMood::Night {
                let x = 360. + self.rand_f32() * 720.;
                let y = 180. + self.rand_f32() * 320.;
                let vx = (self.rand_f32() - 0.5) * 28.;
                let vy = -16. - self.rand_f32() * 22.;
                self.spawn_particle(
                    ParticleKind::Firefly,
                    Vec2::new(x, y),
                    Vec2::new(vx, vy),
                    0.,
                    16.,
                    2.2,
                    Color::srgb(1.0, 0.96, 0.62),
                );
            } else {
                let x = 1120. + self.rand_f32() * 260.;
                let y = 80. + self.rand_f32() * 360.;
                let vx = -72. - self.rand_f32() * 68.;
                let vy = 26. + self.rand_f32() * 36.;
                self.spawn_particle(
                    ParticleKind::Petal,
                    Vec2::new(x, y),
                    Vec2::new(vx, vy),
                    8.,
                    16.,
                    3.2,
                    Color::srgb(1.0, 0.72, 0.84),
                );
            }
        }
        // Advance live particle physics
        for p in &mut self.particles {
            if !p.active {
                continue;
            }
            p.life -= dt;
            if p.life <= 0. {
                p.active = false;
                continue;
            }
            p.vel.y += p.gravity * dt;
            p.pos += p.vel * dt;
            p.rot += p.vrot * dt;
        }
    }

    pub(super) fn persist(&self) {
        let saved = FbSaved {
            mood: self.mood,
            kit: self.kit,
            lights_on: self.lights_on,
            has_balloon: self.has_balloon,
            has_waterfall: self.has_waterfall,
            props: self.props.clone(),
        };
        let _ = fs::create_dir_all(save_directory());
        let path = save_directory().join("freebuild-v2.json");
        if let Ok(bytes) = serde_json::to_vec_pretty(&saved) {
            let _ = fs::write(path, bytes);
        }
    }

    pub(super) fn load() -> Self {
        let path = save_directory().join("freebuild-v2.json");
        if let Ok(bytes) = fs::read(path) {
            if let Ok(saved) = serde_json::from_slice::<FbSaved>(&bytes) {
                let mut s = Self::for_kit(saved.kit);
                s.mood = saved.mood;
                s.lights_on = saved.lights_on;
                s.has_balloon = saved.has_balloon;
                s.has_waterfall = saved.has_waterfall;
                s.props = saved.props;
                s.next_id = s.props.iter().map(|p| p.id).max().unwrap_or(0) + 1;
                return s;
            }
        }
        Self::default()
    }
}

/// Isometric projection matching `freebuild_island.png` at `[298, 132, 810, 534]` in `1440×810` space.
pub(super) fn cell_to_screen(gx: i32, gz: i32, view_angle: u8) -> Vec2 {
    let (rx, rz) = match view_angle % 4 {
        1 => (7 - gz, gx),
        2 => (7 - gx, 7 - gz),
        3 => (gz, 7 - gx),
        _ => (gx, gz),
    };
    let ox = 703.;
    let oy = 182.;
    let ux = 36.2;
    let uy = 19.3;
    let vx = -36.2;
    let vy = 19.3;
    Vec2::new(
        ox + (rx as f32 + 0.5) * ux + (rz as f32 + 0.5) * vx,
        oy + (rx as f32 + 0.5) * uy + (rz as f32 + 0.5) * vy,
    )
}

#[derive(Component)]
pub(super) struct FbWindmillSails;
#[derive(Component)]
pub(super) struct FbBalloonNode;
#[derive(Component)]
pub(super) struct FbPropNode {
    id: u32,
    is_resident: bool,
    resident_phase: f32,
}
#[derive(Component)]
pub(super) struct FbParticleSlot(usize);
#[derive(Component)]
pub(super) struct FbRainbowNode;

pub(super) fn freebuild_v2_ui(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    let fb = &s.freebuild_v2;
    let k = (w / DESIGN_W).min(h / DESIGN_H);
    let ox = (w - DESIGN_W * k) * 0.5;
    let oy = (h - DESIGN_H * k) * 0.5;
    let night = fb.mood == SkyMood::Night;
    let day = fb.mood == SkyMood::Day;
    let lights = night || fb.lights_on;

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
            // Full-bleed sky backdrop (Day bright sky / Sunset golden sky / Night deep starry indigo!)
            let sky_img = if day {
                art.v3.sky_cloud.clone()
            } else {
                art.v3.sky_sunset.clone()
            };
            screen.spawn((
                ImageNode {
                    image: sky_img,
                    image_mode: NodeImageMode::Stretch,
                    color: if night {
                        Color::srgb(0.36, 0.34, 0.62)
                    } else {
                        Color::WHITE
                    },
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    top: Val::ZERO,
                    width: Val::Px(w),
                    height: Val::Px(h),
                    ..default()
                },
            ));
            if night {
                screen.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::ZERO,
                        top: Val::ZERO,
                        width: Val::Px(w),
                        height: Val::Px(h),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.08, 0.24, 0.52)),
                ));
            }

            // Centered 1440×810 stage
            screen
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(ox),
                    top: Val::Px(oy),
                    width: Val::Px(DESIGN_W * k),
                    height: Val::Px(DESIGN_H * k),
                    ..default()
                })
                .with_children(|p| {
                    // Night Crescent Moon & twinkling stars
                    if night {
                        p.spawn((
                            bn(1022., 62., 164., 164., k),
                            ImageNode::new(art.v3.fb_moon.clone()),
                        ));
                        for (sx, sy, sz) in [
                            (96., 94., 8.),
                            (236., 84., 11.),
                            (468., 90., 9.),
                            (624., 104., 7.),
                            (890., 106., 9.),
                            (1284., 100., 10.),
                            (1358., 168., 8.),
                        ] {
                            p.spawn((
                                bn(sx, sy, sz, sz, k),
                                ImageNode::new(art.v3.vfx_sparkle.clone()),
                            ));
                        }
                    }

                    // Floating Hot Air Balloon (Clickable: Flame Boost!)
                    if fb.has_balloon {
                        p.spawn((
                            FbBalloonNode,
                            Button,
                            Action::FreeBuildV2(FbAction::TapBalloon),
                            bn(162., 94., 114., 148., k),
                            ImageNode::new(art.v3.fb_balloon.clone()),
                        ));
                        if !night && !fb.roam_mode {
                            let tag = [164., 234., 114., 22.];
                            p.spawn((
                                bn(tag[0], tag[1], tag[2], tag[3], k),
                                BackgroundColor(V3_AMBER_FILL),
                                BorderColor(V3_AMBER_BORDER),
                                BorderRadius::all(Val::Px(11. * k)),
                            ))
                            .entry::<Node>()
                            .and_modify(move |mut n| {
                                n.border = UiRect::all(Val::Px((1.5 * k).max(1.)));
                            });
                            centered(p, art, "点我喷火升空!", tag, 11.5, V3_INK, k);
                        }
                    }

                    // Lush 3D flower-rimmed floating cliff island centerpiece!
                    let z_scale = fb.zoom;
                    let iw = 810. * z_scale;
                    let ih = 534. * z_scale * if fb.top_view { 1.08 } else { 1.0 };
                    let ix = 703. - iw * 0.5;
                    let iy = 399. - ih * 0.5;
                    p.spawn((
                        bn(ix, iy, iw, ih, k),
                        ImageNode {
                            image: art.v3.freebuild_island.clone(),
                            color: if night {
                                Color::srgb(0.76, 0.76, 0.88)
                            } else {
                                Color::WHITE
                            },
                            ..default()
                        },
                    ));

                    // Editable isometric grid hit targets on open cells (for tap-to-place!)
                    if !fb.roam_mode {
                        for gx in 0..8 {
                            for gz in 0..8 {
                                if fb.props.iter().any(|pr| pr.gx == gx && pr.gz == gz) {
                                    continue;
                                }
                                let c = cell_to_screen(gx, gz, fb.view_angle);
                                p.spawn((
                                    Button,
                                    Action::FreeBuildV2(FbAction::TapCell(gx, gz)),
                                    bn(c.x - 24., c.y - 14., 48., 28., k),
                                    BackgroundColor(Color::NONE),
                                ));
                            }
                        }
                    }

                    // Sparkling Turquoise Pond + Cliff-Edge Cascading Waterfall (Clickable: Rainbow + Splash!)
                    if fb.has_waterfall {
                        p.spawn((
                            Button,
                            Action::FreeBuildV2(FbAction::TapWaterfall),
                            bn(736., 304., 234., 282., k),
                            ImageNode::new(art.v3.fb_pond_waterfall.clone()),
                        ));
                        if !night && fb.rainbow_timer > 0. {
                            p.spawn((
                                FbRainbowNode,
                                bn(806., 398., 188., 102., k),
                                ImageNode::new(art.v3.fb_rainbow_arc.clone()),
                            ));
                        }
                    }

                    // Sort placed props back-to-front by screen Y for genuine 2.5D depth layering!
                    let mut sorted: Vec<&PlacedProp> = fb.props.iter().collect();
                    sorted.sort_by(|a, b| {
                        let pa = cell_to_screen(a.gx, a.gz, fb.view_angle);
                        let pb = cell_to_screen(b.gx, b.gz, fb.view_angle);
                        let z_a = if a.item == FbItem::StonePath { -1000. } else { pa.y };
                        let z_b = if b.item == FbItem::StonePath { -1000. } else { pb.y };
                        z_a.total_cmp(&z_b)
                    });

                    for prop in sorted {
                        let c = cell_to_screen(prop.gx, prop.gz, fb.view_angle);
                        let tint = if night && !prop.item.is_resident() && prop.item != FbItem::LampPost {
                            Color::srgb(0.82, 0.82, 0.92)
                        } else {
                            Color::WHITE
                        };

                        // Warm window/lamp illumination glow bloom behind houses & lamps when lit!
                        if lights && (prop.item.is_house() || prop.item == FbItem::LampPost || prop.item == FbItem::Windmill) {
                            let gs = if prop.item == FbItem::LampPost { 88. } else { 148. };
                            p.spawn((
                                bn(c.x - gs * 0.5, c.y - gs * 0.72, gs, gs, k),
                                ImageNode {
                                    image: art.v3.fb_glow_warm.clone(),
                                    color: Color::srgba(1.0, 0.94, 0.70, if night { 0.85 } else { 0.48 }),
                                    ..default()
                                },
                            ));
                        }

                        if prop.item == FbItem::Windmill {
                            // Two-part animated Windmill: static tower + smoothly spinning sails!
                            p.spawn((
                                FbPropNode {
                                    id: prop.id,
                                    is_resident: false,
                                    resident_phase: 0.,
                                },
                                Button,
                                Action::FreeBuildV2(FbAction::TapProp(prop.id)),
                                bn(c.x - 62., c.y - 134., 124., 148., k),
                                ImageNode {
                                    image: art.v3.fb_windmill_tower.clone(),
                                    color: tint,
                                    ..default()
                                },
                            ));
                            p.spawn((
                                FbWindmillSails,
                                bn(c.x - 58., c.y - 150., 116., 116., k),
                                Transform::from_rotation(Quat::from_rotation_z(fb.windmill_angle)),
                                ImageNode::new(art.v3.fb_windmill_sails.clone()),
                            ));
                            if !night && !fb.roam_mode {
                                let wt = [c.x - 36., c.y - 170., 128., 23.];
                                p.spawn((
                                    bn(wt[0], wt[1], wt[2], wt[3], k),
                                    BackgroundColor(Color::srgba(0.91, 0.99, 1.0, 0.96)),
                                    BorderColor(Color::srgb(0.06, 0.65, 0.91)),
                                    BorderRadius::all(Val::Px(11.5 * k)),
                                ))
                                .entry::<Node>()
                                .and_modify(move |mut n| {
                                    n.border = UiRect::all(Val::Px((1.6 * k).max(1.)));
                                });
                                centered(p, art, "点风车加速吹花瓣!", wt, 11.5, Color::srgb(0.04, 0.36, 0.52), k);
                            }
                        } else {
                            let (img, rect, pw, ph, ay) = item_sprite(art, prop.item, prop.level);
                            p.spawn((
                                FbPropNode {
                                    id: prop.id,
                                    is_resident: prop.item.is_resident(),
                                    resident_phase: prop.id as f32 * 1.7,
                                },
                                Button,
                                Action::FreeBuildV2(FbAction::TapProp(prop.id)),
                                bn(c.x - pw * 0.5, c.y - ph * ay, pw, ph, k),
                                ImageNode {
                                    image: img,
                                    rect,
                                    color: tint,
                                    ..default()
                                },
                            ));
                            // Cheerful speech bubbles above living residents!
                            if matches!(prop.item, FbItem::Bunny | FbItem::Robot | FbItem::Cat) {
                                let (msg, pink_bd, bx_off, bw) = match prop.item {
                                    FbItem::Bunny => (&fb.bunny_bubble, true, -74., 122.),
                                    FbItem::Robot => (&fb.robot_bubble, false, -38., 146.),
                                    _ => (&fb.cat_bubble, false, -66., 124.),
                                };
                                let bbl = [c.x + bx_off, c.y - ph * ay - 32., bw, 26.];
                                p.spawn((
                                    bn(bbl[0], bbl[1], bbl[2], bbl[3], k),
                                    BackgroundColor(V3_CREAM),
                                    BorderColor(if pink_bd {
                                        Color::srgb(0.95, 0.45, 0.71)
                                    } else {
                                        V3_AMBER_BORDER
                                    }),
                                    BorderRadius::all(Val::Px(13. * k)),
                                ))
                                .entry::<Node>()
                                .and_modify(move |mut n| {
                                    n.border = UiRect::all(Val::Px((1.8 * k).max(1.)));
                                });
                                centered(p, art, msg.clone(), bbl, 12.5, V3_INK, k);
                            }
                        }
                    }

                    // Holographic Blueprint Windmill Ghost when kit lacks Windmill!
                    if fb.kit != ThemeKit::FreeBlank && !fb.has_windmill() && !fb.roam_mode {
                        let c = cell_to_screen(5, 2, fb.view_angle);
                        p.spawn((
                            Button,
                            Action::FreeBuildV2(FbAction::TapKitGhost),
                            bn(c.x - 62., c.y - 134., 124., 148., k),
                            ImageNode::new(art.v3.fb_windmill_holo.clone()),
                        ));
                        let tag = [c.x - 68., c.y - 156., 152., 24.];
                        p.spawn((
                            bn(tag[0], tag[1], tag[2], tag[3], k),
                            BackgroundColor(Color::srgb(0.95, 0.54, 0.10)),
                            BorderColor(Color::srgb(1.0, 0.96, 0.80)),
                            BorderRadius::all(Val::Px(12. * k)),
                        ))
                        .entry::<Node>()
                        .and_modify(move |mut n| {
                            n.border = UiRect::all(Val::Px((1.8 * k).max(1.)));
                        });
                        centered(p, art, "第4步 · 点此装风车", tag, 12., Color::WHITE, k);
                    }

                    // Persistent real-time 60fps particle overlay pool (initialized live so zero 1-frame flicker!)
                    for idx in 0..PARTICLE_POOL {
                        let pt = fb.particles.get(idx);
                        if let Some(pt) = pt.filter(|pt| pt.active) {
                            let frac = (pt.life / pt.max_life).clamp(0., 1.);
                            let sz = if pt.kind == ParticleKind::FireworkBurst {
                                pt.size * (1.08 - 0.30 * frac)
                            } else {
                                pt.size * (0.45 + 0.55 * frac)
                            };
                            let img = match pt.kind {
                                ParticleKind::Heart => art.v3.vfx_heart.clone(),
                                ParticleKind::Petal => art.v3.vfx_petal.clone(),
                                ParticleKind::Smoke => art.v3.vfx_smoke.clone(),
                                ParticleKind::Firefly => art.v3.fb_glow_warm.clone(),
                                ParticleKind::FireworkBurst => art.v3.vfx_firework.clone(),
                                ParticleKind::Sparkle | ParticleKind::WaterDrop => {
                                    art.v3.vfx_sparkle.clone()
                                }
                            };
                            p.spawn((
                                FbParticleSlot(idx),
                                bn(pt.pos.x - sz * 0.5, pt.pos.y - sz * 0.5, sz, sz, k),
                                Transform::from_rotation(Quat::from_rotation_z(pt.rot)),
                                Visibility::Visible,
                                ImageNode {
                                    image: img,
                                    color: pt.tint.with_alpha((frac * 2.2).min(1.0)),
                                    ..default()
                                },
                            ));
                        } else {
                            p.spawn((
                                FbParticleSlot(idx),
                                bn(-100., -100., 18., 18., k),
                                Visibility::Hidden,
                                ImageNode::new(art.v3.vfx_sparkle.clone()),
                            ));
                        }
                    }

                    // ===== HUD LAYER (Hidden smoothly in Roam / Postcard Mode!) =====
                    if fb.roam_mode {
                        v3_button(
                            p,
                            art,
                            [1246., 742., 172., 48.],
                            "返回建造界面",
                            16.,
                            V3_INK,
                            V3_CREAM,
                            V3_CREAM_BORDER,
                            V3_CREAM_LIP,
                            24.,
                            Action::FreeBuildV2(FbAction::ToggleRoam),
                            k,
                        );
                        return;
                    }

                    // TOP FLOATING BAR
                    v3_back_button(p, art, [20., 15., 46., 46.], k);
                    v3_wood_badge(
                        p,
                        art,
                        [76., 15., 182., 46.],
                        art.v3.house_red1.clone(),
                        None,
                        "云端空岛工坊",
                        k,
                    );
                    // Kit Selector Pill
                    v3_button(
                        p,
                        art,
                        [440., 15., 196., 46.],
                        format!("套装：{} ▾", fb.kit.label()),
                        15.,
                        Color::srgb(0.05, 0.36, 0.52),
                        Color::srgb(0.91, 0.98, 1.0),
                        Color::srgb(0.29, 0.71, 0.91),
                        Color::srgb(0.16, 0.52, 0.72),
                        23.,
                        Action::FreeBuildV2(FbAction::CycleKit),
                        k,
                    );
                    // Sky Mood Strip: 晴空 / 日落 / 星空
                    v3_panel(
                        p,
                        [648., 15., 246., 46.],
                        V3_CREAM,
                        V3_CREAM_BORDER,
                        V3_CREAM_LIP,
                        23.,
                        k,
                    );
                    for (i, (m, lbl)) in [
                        (SkyMood::Day, "晴空"),
                        (SkyMood::Sunset, "日落"),
                        (SkyMood::Night, "星空"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let mx = 654. + i as f32 * 78.;
                        let on = fb.mood == m;
                        let (fill, bd, lip, fg) = if on && m == SkyMood::Night {
                            (
                                Color::srgb(0.24, 0.29, 0.78),
                                Color::srgb(0.76, 0.82, 1.0),
                                Color::srgb(0.12, 0.15, 0.48),
                                Color::srgb(1.0, 0.98, 0.84),
                            )
                        } else if on {
                            (
                                Color::srgb(0.95, 0.55, 0.10),
                                Color::srgb(1.0, 0.94, 0.75),
                                Color::srgb(0.66, 0.32, 0.03),
                                Color::WHITE,
                            )
                        } else {
                            (Color::NONE, Color::NONE, Color::NONE, V3_INK_SOFT)
                        };
                        if on {
                            v3_button(
                                p,
                                art,
                                [mx, 20., 76., 35.],
                                lbl,
                                14.5,
                                fg,
                                fill,
                                bd,
                                lip,
                                17.5,
                                Action::FreeBuildV2(FbAction::SetMood(m)),
                                k,
                            );
                        } else {
                            p.spawn((
                                Button,
                                Action::FreeBuildV2(FbAction::SetMood(m)),
                                bn(mx, 20., 76., 35., k),
                                BackgroundColor(Color::NONE),
                            ));
                            centered(p, art, lbl, [mx, 20., 76., 35.], 14.5, fg, k);
                        }
                    }

                    // Right top status pills: 居民 + 已保存, 明信片, ?
                    v3_panel(
                        p,
                        [1078., 15., 162., 46.],
                        V3_CREAM,
                        V3_CREAM_BORDER,
                        V3_CREAM_LIP,
                        23.,
                        k,
                    );
                    centered(
                        p,
                        art,
                        format!("居民 {} · 已保存", fb.resident_count()),
                        [1082., 15., 154., 46.],
                        14.,
                        V3_INK,
                        k,
                    );
                    v3_button(
                        p,
                        art,
                        [1250., 15., 114., 46.],
                        "",
                        14.5,
                        V3_INK,
                        V3_CREAM,
                        V3_CREAM_BORDER,
                        V3_CREAM_LIP,
                        23.,
                        Action::FreeBuildV2(FbAction::ToggleRoam),
                        k,
                    );
                    p.spawn((
                        bn(1264., 27., 22., 22., k),
                        ImageNode::new(art.v3.ico_camera.clone()),
                    ));
                    centered(p, art, "明信片", [1288., 15., 66., 46.], 14.5, V3_INK, k);
                    v3_help_button(p, art, [1374., 15., 46., 46.], k);

                    // LIVE TOAST PILL
                    v3_toast_pill(p, art, [420., 74., 600., 32.], fb.toast.clone(), 13.5, k);

                    // ===== LEFT INTERACTIVE TOY TRIGGER RAIL (放烟花 / 花瓣微风·流星雨 / 摇铃派对 / 全岛点灯) =====
                    let rh = [20., 220., 122., 26.];
                    p.spawn((
                        bn(rh[0], rh[1], rh[2], rh[3], k),
                        BackgroundColor(Color::srgba(0.29, 0.18, 0.08, 0.78)),
                        BorderColor(Color::srgba(1.0, 0.91, 0.69, 0.72)),
                        BorderRadius::all(Val::Px(13. * k)),
                    ))
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.border = UiRect::all(Val::Px((1.4 * k).max(1.)));
                    });
                    centered(p, art, "趣味互动", rh, 12.5, Color::srgb(1.0, 0.98, 0.92), k);

                    let breeze_lbl = if night { "流星雨" } else { "花瓣微风" };
                    let (b_fill, b_bd, b_lip, b_fg) = if night {
                        (
                            Color::srgb(0.84, 0.87, 1.0),
                            Color::srgb(0.39, 0.40, 0.95),
                            Color::srgb(0.26, 0.22, 0.79),
                            Color::srgb(0.19, 0.18, 0.50),
                        )
                    } else {
                        (
                            Color::srgb(1.0, 0.88, 0.94),
                            Color::srgb(0.91, 0.42, 0.64),
                            Color::srgb(0.73, 0.26, 0.48),
                            Color::srgb(0.53, 0.08, 0.30),
                        )
                    };
                    let toys: [(&str, FbAction, Color, Color, Color, Color); 4] = [
                        (
                            "放烟花",
                            FbAction::Fireworks,
                            V3_AMBER_FILL,
                            V3_AMBER_BORDER,
                            V3_AMBER_LIP,
                            Color::srgb(0.42, 0.20, 0.02),
                        ),
                        (breeze_lbl, FbAction::BreezeOrMeteor, b_fill, b_bd, b_lip, b_fg),
                        (
                            "摇铃派对",
                            FbAction::PartyBell,
                            V3_CREAM,
                            V3_CREAM_BORDER,
                            V3_CREAM_LIP,
                            V3_INK,
                        ),
                        (
                            if lights { "已亮灯" } else { "全岛点灯" },
                            FbAction::ToggleLights,
                            if lights { V3_AMBER_FILL } else { V3_CREAM },
                            if lights { V3_AMBER_BORDER } else { V3_CREAM_BORDER },
                            if lights { V3_AMBER_LIP } else { V3_CREAM_LIP },
                            V3_INK,
                        ),
                    ];
                    for (i, (lbl, act, fill, bd, lip, fg)) in toys.into_iter().enumerate() {
                        v3_button(
                            p,
                            art,
                            [20., 256. + i as f32 * 56., 122., 44.],
                            lbl,
                            14.5,
                            fg,
                            fill,
                            bd,
                            lip,
                            22.,
                            Action::FreeBuildV2(act),
                            k,
                        );
                    }

                    // ===== RIGHT KIT PROGRESS CARD + HORIZONTAL CAMERA PILLS =====
                    let (done, total) = fb.kit_steps();
                    v3_panel(
                        p,
                        [1206., 82., 214., 138.],
                        V3_CREAM,
                        V3_CREAM_BORDER,
                        V3_CREAM_LIP,
                        22.,
                        k,
                    );
                    centered(p, art, fb.kit.label(), [1218., 92., 124., 26.], 14.5, V3_INK, k);
                    let pr = [1346., 93., 60., 24.];
                    p.spawn((
                        bn(pr[0], pr[1], pr[2], pr[3], k),
                        BackgroundColor(if done >= total { V3_GREEN_SOFT } else { V3_AMBER_FILL }),
                        BorderColor(if done >= total { V3_GREEN_BORDER } else { V3_AMBER_BORDER }),
                        BorderRadius::all(Val::Px(12. * k)),
                    ))
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.border = UiRect::all(Val::Px((1.4 * k).max(1.)));
                    });
                    centered(
                        p,
                        art,
                        format!("{done}/{total}"),
                        pr,
                        12.5,
                        if done >= total { Color::srgb(0.09, 0.40, 0.17) } else { V3_INK },
                        k,
                    );
                    // Progress bar
                    p.spawn((
                        bn(1220., 126., 186., 8., k),
                        BackgroundColor(Color::srgb(0.90, 0.84, 0.72)),
                        BorderRadius::all(Val::Px(4. * k)),
                    ));
                    p.spawn((
                        bn(1220., 126., 186. * (done as f32 / total as f32), 8., k),
                        BackgroundColor(if done >= total {
                            V3_EMERALD
                        } else {
                            Color::srgb(0.96, 0.56, 0.10)
                        }),
                        BorderRadius::all(Val::Px(4. * k)),
                    ));
                    let tip_r = [1220., 144., 186., 64.];
                    p.spawn((
                        bn(tip_r[0], tip_r[1], tip_r[2], tip_r[3], k),
                        BackgroundColor(Color::srgba(1.0, 0.96, 0.82, 0.78)),
                        BorderColor(Color::srgb(0.87, 0.69, 0.35)),
                        BorderRadius::all(Val::Px(12. * k)),
                    ))
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.border = UiRect::all(Val::Px((1.4 * k).max(1.)));
                    });
                    centered(
                        p,
                        art,
                        "轻点小屋、风车、瀑布\n热气球和小动物都有动效",
                        tip_r,
                        12.,
                        Color::srgb(0.43, 0.27, 0.10),
                        k,
                    );

                    // Clean horizontal camera strip (ZERO squished vertical text!)
                    v3_button(p, art, [1222., 234., 94., 38.], "↻ 旋转", 14., V3_INK, V3_CREAM, V3_CREAM_BORDER, V3_CREAM_LIP, 19., Action::FreeBuildV2(FbAction::RotateView), k);
                    v3_button(p, art, [1324., 234., 94., 38.], "俯瞰", 14., V3_INK, V3_CREAM, V3_CREAM_BORDER, V3_CREAM_LIP, 19., Action::FreeBuildV2(FbAction::ToggleTopView), k);
                    v3_button(p, art, [1222., 282., 94., 38.], "↺ 回正", 14., V3_INK, V3_CREAM, V3_CREAM_BORDER, V3_CREAM_LIP, 19., Action::FreeBuildV2(FbAction::ResetView), k);
                    v3_button(p, art, [1324., 282., 44., 38.], "＋", 17., V3_INK, V3_CREAM, V3_CREAM_BORDER, V3_CREAM_LIP, 19., Action::FreeBuildV2(FbAction::ZoomIn), k);
                    v3_button(p, art, [1374., 282., 44., 38.], "－", 17., V3_INK, V3_CREAM, V3_CREAM_BORDER, V3_CREAM_LIP, 19., Action::FreeBuildV2(FbAction::ZoomOut), k);

                    // ===== BOTTOM 3-TAB CREATIVE TOY DOCK =====
                    v3_panel(
                        p,
                        [20., 688., 1400., 108.],
                        V3_CREAM,
                        V3_CREAM_BORDER,
                        V3_CREAM_LIP,
                        26.,
                        k,
                    );

                    // Left 3 stacked category tabs: 建筑 / 自然 / 居民
                    for (i, (t, lbl, is_pink)) in [
                        (PaletteTab::Building, "建筑", false),
                        (PaletteTab::Nature, "自然", false),
                        (PaletteTab::Residents, "居民", true),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let active = fb.tab == t;
                        let (fill, bd, lip, fg) = if active && is_pink {
                            (
                                Color::srgb(0.92, 0.24, 0.52),
                                Color::srgb(1.0, 0.85, 0.92),
                                Color::srgb(0.62, 0.10, 0.31),
                                Color::WHITE,
                            )
                        } else if active {
                            (
                                Color::srgb(0.95, 0.56, 0.10),
                                Color::srgb(1.0, 0.94, 0.74),
                                Color::srgb(0.66, 0.33, 0.03),
                                Color::WHITE,
                            )
                        } else {
                            (
                                Color::srgb(0.92, 0.85, 0.73),
                                Color::srgb(0.83, 0.70, 0.49),
                                Color::srgb(0.74, 0.60, 0.40),
                                V3_INK_SOFT,
                            )
                        };
                        v3_button(
                            p,
                            art,
                            [34., 698. + i as f32 * 31., 88., 27.],
                            lbl,
                            13.5,
                            fg,
                            fill,
                            bd,
                            lip,
                            11.,
                            Action::FreeBuildV2(FbAction::SelectTab(t)),
                            k,
                        );
                    }

                    // Center 7 illustrated creative cards for active tab
                    for (i, item) in FbItem::tab_items(fb.tab).into_iter().enumerate() {
                        let cx = 132. + i as f32 * 134.;
                        let sel = !fb.erase && fb.selected == item;
                        let cy = if sel { 694. } else { 698. };
                        let (fill, bd, lip) = if sel {
                            (V3_AMBER_FILL, V3_AMBER_BORDER, V3_AMBER_LIP)
                        } else {
                            (V3_CREAM_CARD, V3_CREAM_BORDER, V3_CREAM_LIP)
                        };
                        v3_button(
                            p,
                            art,
                            [cx, cy, 126., 88.],
                            "",
                            13.,
                            V3_INK,
                            fill,
                            bd,
                            lip,
                            18.,
                            Action::FreeBuildV2(FbAction::SelectItem(item)),
                            k,
                        );
                        let (ico_img, ico_rect) = card_icon(art, item);
                        p.spawn((
                            bn(cx + 39., cy + 5., 48., 46., k),
                            ImageNode {
                                image: ico_img,
                                rect: ico_rect,
                                ..default()
                            },
                        ));
                        let (name, tag, ck) = item.meta();
                        centered(p, art, name, [cx + 4., cy + 51., 118., 19.], 13., V3_INK, k);
                        let (tbg, tfg) = match ck {
                            1 => (Color::srgb(1.0, 0.90, 0.66), Color::srgb(0.65, 0.28, 0.02)),
                            2 => (V3_GREEN_SOFT, Color::srgb(0.09, 0.40, 0.17)),
                            3 => (Color::srgb(0.84, 0.95, 1.0), Color::srgb(0.04, 0.38, 0.54)),
                            4 => (Color::srgb(0.99, 0.90, 0.95), Color::srgb(0.61, 0.09, 0.30)),
                            _ => (Color::srgb(0.95, 0.88, 0.75), V3_INK_SOFT),
                        };
                        let tr = [cx + 18., cy + 70., 90., 15.];
                        p.spawn((
                            bn(tr[0], tr[1], tr[2], tr[3], k),
                            BackgroundColor(tbg),
                            BorderRadius::all(Val::Px(7.5 * k)),
                        ));
                        centered(p, art, tag, tr, 10., tfg, k);
                    }

                    // Divider
                    p.spawn((
                        bn(1078., 706., 2., 70., k),
                        BackgroundColor(Color::srgba(0.84, 0.69, 0.48, 0.75)),
                    ));

                    // Right 4 tools: 摆放 / 收起 / 撤销 / 漫游欣赏
                    v3_button(
                        p,
                        art,
                        [1090., 704., 68., 74.],
                        "摆放",
                        14.5,
                        if !fb.erase { Color::srgb(0.08, 0.33, 0.15) } else { V3_INK },
                        if !fb.erase { V3_GREEN_SOFT } else { V3_CREAM_CARD },
                        if !fb.erase { V3_GREEN_BORDER } else { V3_CREAM_BORDER },
                        if !fb.erase { Color::srgb(0.14, 0.48, 0.22) } else { V3_CREAM_LIP },
                        18.,
                        Action::FreeBuildV2(FbAction::BuildMode),
                        k,
                    );
                    v3_button(
                        p,
                        art,
                        [1166., 704., 68., 74.],
                        "收起",
                        14.5,
                        if fb.erase { V3_DANGER_INK } else { V3_INK },
                        if fb.erase { V3_DANGER_FILL } else { V3_CREAM_CARD },
                        if fb.erase { V3_DANGER_BORDER } else { V3_CREAM_BORDER },
                        V3_CREAM_LIP,
                        18.,
                        Action::FreeBuildV2(FbAction::EraseMode),
                        k,
                    );
                    v3_button(
                        p,
                        art,
                        [1242., 704., 68., 74.],
                        "撤销",
                        14.5,
                        V3_INK,
                        V3_CREAM_CARD,
                        V3_CREAM_BORDER,
                        V3_CREAM_LIP,
                        18.,
                        Action::FreeBuildV2(FbAction::Undo),
                        k,
                    );
                    v3_hero_green(
                        p,
                        art,
                        [1318., 704., 88., 74.],
                        "漫游\n欣赏",
                        15.5,
                        Action::FreeBuildV2(FbAction::ToggleRoam),
                        k,
                    );
                });
        });
}

fn card_icon(art: &Art, item: FbItem) -> (Handle<Image>, Option<Rect>) {
    match item {
        FbItem::RedHouse => (art.v3.house_red1.clone(), None),
        FbItem::BlueCastle => (art.v3.house_blue3.clone(), None),
        FbItem::MushroomHouse => (art.v3.treehouse.clone(), None),
        FbItem::Windmill => (art.v3.fb_windmill_ico.clone(), None),
        FbItem::FlowerArch | FbItem::SakuraArch => (art.v3.flower_arch.clone(), None),
        FbItem::Waterfall => (art.v3.fb_waterfall_ico.clone(), None),
        FbItem::LampPost => (art.v3.furn_lamp.clone(), None),
        FbItem::FlowerBush => (
            art.v3.scenery_sheet.clone(),
            Some(Rect::new(14., 156., 530., 576.)),
        ),
        FbItem::Wildflowers => (art.v3.wildflowers.clone(), None),
        FbItem::MossBoulder => (art.v3.boulder.clone(), None),
        FbItem::StonePath => (art.storybook.restaurant_path.clone(), None),
        FbItem::Crystal => (art.v3.ico_gem.clone(), None),
        FbItem::WoodFence => (
            art.v3.scenery_sheet.clone(),
            Some(Rect::new(1120., 120., 1670., 620.)),
        ),
        FbItem::Robot => (
            art.puzzle.actors.clone(),
            Some(Rect::new(82., 48., 356., 402.)),
        ),
        FbItem::Bunny => (
            art.storybook.restaurant_guests.clone(),
            Some(Rect::new(0., 0., 627., 627.)),
        ),
        FbItem::Cat => (
            art.storybook.restaurant_guests.clone(),
            Some(Rect::new(627., 0., 1254., 627.)),
        ),
        FbItem::Raccoon => (
            art.storybook.restaurant_guests.clone(),
            Some(Rect::new(627., 627., 1254., 1254.)),
        ),
        FbItem::Balloon => (art.v3.fb_balloon.clone(), None),
        FbItem::Fireflies => (art.v3.fb_fireflies_ico.clone(), None),
        FbItem::ShootingStar => (art.v3.ico_star_on.clone(), None),
    }
}

fn item_sprite(art: &Art, item: FbItem, level: u8) -> (Handle<Image>, Option<Rect>, f32, f32, f32) {
    // returns (image, rect, width, height, anchor_y_ratio)
    match item {
        FbItem::RedHouse if level >= 2 => (art.v3.house_red2.clone(), None, 112., 136., 0.82),
        FbItem::RedHouse => (art.v3.house_red1.clone(), None, 102., 106., 0.80),
        FbItem::BlueCastle => (art.v3.house_blue3.clone(), None, 146., 150., 0.80),
        FbItem::MushroomHouse => (art.v3.treehouse.clone(), None, 134., 138., 0.80),
        FbItem::FlowerArch | FbItem::SakuraArch => (art.v3.flower_arch.clone(), None, 108., 114., 0.84),
        FbItem::LampPost => (art.v3.furn_lamp.clone(), None, 56., 58., 0.85),
        FbItem::FlowerBush => (
            art.v3.scenery_sheet.clone(),
            Some(Rect::new(14., 156., 530., 576.)),
            66.,
            54.,
            0.76,
        ),
        FbItem::Wildflowers => (art.v3.wildflowers.clone(), None, 72., 34., 0.65),
        FbItem::MossBoulder => (art.v3.boulder.clone(), None, 56., 34., 0.68),
        FbItem::StonePath => (art.storybook.restaurant_path.clone(), None, 60., 38., 0.50),
        FbItem::Crystal => (art.v3.ico_gem.clone(), None, 58., 58., 0.78),
        FbItem::WoodFence => (
            art.v3.scenery_sheet.clone(),
            Some(Rect::new(1120., 120., 1670., 620.)),
            68.,
            58.,
            0.76,
        ),
        FbItem::Robot => (
            art.puzzle.actors.clone(),
            Some(Rect::new(82., 48., 356., 402.)),
            56.,
            68.,
            0.88,
        ),
        FbItem::Bunny => (
            art.storybook.restaurant_guests.clone(),
            Some(Rect::new(0., 0., 627., 627.)),
            64.,
            66.,
            0.88,
        ),
        FbItem::Cat => (
            art.storybook.restaurant_guests.clone(),
            Some(Rect::new(627., 0., 1254., 627.)),
            58.,
            60.,
            0.88,
        ),
        FbItem::Raccoon => (
            art.storybook.restaurant_guests.clone(),
            Some(Rect::new(627., 627., 1254., 1254.)),
            62.,
            62.,
            0.88,
        ),
        _ => (art.v3.ico_star_on.clone(), None, 48., 48., 0.70),
    }
}

/// Real-time 60fps animation driver: spins windmill sails, floats/boosts hot-air balloon,
/// animates resident hopping/dancing & house Q-bounce, and updates the live particle VFX pool!
pub(super) fn animate_freebuild_v2(
    mut s: ResMut<Session>,
    art: Res<Art>,
    layout: Res<Layout>,
    scale: Res<UiScale>,
    time: Res<Time>,
    mut sails: Query<&mut Transform, (With<FbWindmillSails>, Without<FbBalloonNode>, Without<FbPropNode>, Without<FbParticleSlot>)>,
    mut balloons: Query<&mut Node, (With<FbBalloonNode>, Without<FbParticleSlot>)>,
    mut props: Query<(&FbPropNode, &mut Transform), (Without<FbWindmillSails>, Without<FbParticleSlot>)>,
    mut particles_q: Query<
        (&FbParticleSlot, &mut Node, &mut Visibility, &mut ImageNode, &mut Transform),
        (Without<FbWindmillSails>, Without<FbBalloonNode>, Without<FbPropNode>),
    >,
) {
    if s.mode != GameMode::FreeBuild || true {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    s.freebuild_v2.tick(dt);
    let fb = &s.freebuild_v2;
    let w = layout.width / scale.0;
    let h = layout.height / scale.0;
    let k = (w / DESIGN_W).min(h / DESIGN_H);

    // 1. Spin Windmill Sails smoothly
    for mut tr in &mut sails {
        tr.rotation = Quat::from_rotation_z(-fb.windmill_angle);
    }
    // 2. Float + Flame-Boost Hot Air Balloon
    let bob = (t * 1.6).sin() * 9. - fb.balloon_boost * 28.;
    for mut n in &mut balloons {
        n.top = Val::Px((94. + bob) * k);
    }
    // 3. House Q-Bounce & Resident Joyful Hopping / Dancing
    for (pnode, mut tr) in &mut props {
        let mut sx = 1.0f32;
        let mut sy = 1.0f32;
        let mut rot = 0.0f32;
        if let Some(&b) = fb.prop_bounces.get(&pnode.id) {
            let wave = (b * std::f32::consts::PI * 2.).sin();
            sx = 1.0 + wave * 0.14 * b;
            sy = 1.0 - wave * 0.14 * b;
        }
        if pnode.is_resident {
            let speed = if fb.party_timer > 0. { 9.5 } else { 3.4 };
            let amp = if fb.party_timer > 0. { 0.12 } else { 0.045 };
            let ph = t * speed + pnode.resident_phase;
            let hop = ph.sin().abs();
            sy *= 1.0 + hop * amp;
            sx *= 1.0 - hop * amp * 0.5;
            rot = (ph * 0.5).cos() * if fb.party_timer > 0. { 0.14 } else { 0.04 };
        }
        tr.scale = Vec3::new(sx, sy, 1.);
        tr.rotation = Quat::from_rotation_z(rot);
    }
    // 4. Update real-time 60fps Particle Pool (Fireworks, Petals, Hearts, Smoke, Fireflies, Water!)
    for (slot, mut node, mut vis, mut img, mut tr) in &mut particles_q {
        let Some(pt) = fb.particles.get(slot.0) else {
            continue;
        };
        if !pt.active {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let frac = (pt.life / pt.max_life).clamp(0., 1.);
        let sz = if pt.kind == ParticleKind::FireworkBurst {
            pt.size * (1.08 - 0.30 * frac)
        } else {
            pt.size * (0.45 + 0.55 * frac)
        };
        node.left = Val::Px((pt.pos.x - sz * 0.5) * k);
        node.top = Val::Px((pt.pos.y - sz * 0.5) * k);
        node.width = Val::Px(sz * k);
        node.height = Val::Px(sz * k);
        tr.rotation = Quat::from_rotation_z(pt.rot);
        img.image = match pt.kind {
            ParticleKind::Heart => art.v3.vfx_heart.clone(),
            ParticleKind::Petal => art.v3.vfx_petal.clone(),
            ParticleKind::Smoke => art.v3.vfx_smoke.clone(),
            ParticleKind::Firefly => art.v3.fb_glow_warm.clone(),
            ParticleKind::FireworkBurst => art.v3.vfx_firework.clone(),
            ParticleKind::Sparkle | ParticleKind::WaterDrop => art.v3.vfx_sparkle.clone(),
        };
        img.color = pt.tint.with_alpha((frac * 2.2).min(1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freebuild_v2_starts_with_rich_kit_and_interactive_toys() {
        let mut fb = FreeBuildV2::default();
        assert_eq!(fb.kit, ThemeKit::WindmillFlower);
        assert_eq!(fb.kit_steps(), (4, 4));
        assert!(fb.resident_count() >= 3);
        fb.apply(FbAction::Fireworks);
        assert!(fb.particles.iter().any(|p| p.active));
        fb.apply(FbAction::SetMood(SkyMood::Night));
        assert!(fb.lights_on);
        fb.apply(FbAction::BreezeOrMeteor);
        assert!(fb.toast.contains("流星"));
    }

    #[test]
    fn freebuild_v2_smart_place_upgrade_and_undo_work() {
        let mut fb = FreeBuildV2::for_kit(ThemeKit::FreeBlank);
        let initial = fb.props.len();
        fb.apply(FbAction::SelectItem(FbItem::RedHouse));
        fb.apply(FbAction::TapCell(2, 2));
        assert_eq!(fb.props.len(), initial + 1);
        let id = fb.props.last().unwrap().id;
        assert_eq!(fb.props.last().unwrap().level, 1);
        // Second tap on Lv1 RedHouse with RedHouse selected auto-upgrades to Lv2!
        fb.apply(FbAction::TapProp(id));
        assert_eq!(fb.props.last().unwrap().level, 2);
        fb.apply(FbAction::Undo);
        assert_eq!(fb.props.len(), initial);
    }
}
