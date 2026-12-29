//! 《三国战纪 · 风云再起（张辽版）》五大武将、四神剑、天书道具、降将与 7 大经典战役定义。

pub const KOV_DESIGN_W: f32 = 1568.0;
pub const KOV_DESIGN_H: f32 = 720.0;
pub const KOV_LANE_TOP: f32 = 395.0;
pub const KOV_LANE_BOT: f32 = 650.0;
pub const KOV_TOTAL_CHAPTERS: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KovHeroKind {
    ZhangLiao,
    ZhugeLiang,
    ZhaoYun,
    GuanYu,
    DiaoChan,
}

impl KovHeroKind {
    pub const ALL: [Self; 5] = [
        Self::ZhangLiao,
        Self::ZhugeLiang,
        Self::ZhaoYun,
        Self::GuanYu,
        Self::DiaoChan,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::ZhangLiao => "张辽",
            Self::ZhugeLiang => "诸葛亮",
            Self::ZhaoYun => "赵云",
            Self::GuanYu => "关羽",
            Self::DiaoChan => "貂蝉",
        }
    }

    pub fn role(self) -> &'static str {
        match self {
            Self::ZhangLiao => "速攻连段王",
            Self::ZhugeLiang => "法术控场王",
            Self::ZhaoYun => "机动突刺王",
            Self::GuanYu => "重斩爆发王",
            Self::DiaoChan => "灵动刺客",
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            Self::ZhangLiao => 355.0,
            Self::DiaoChan => 365.0,
            Self::ZhaoYun => 345.0,
            Self::ZhugeLiang => 305.0,
            Self::GuanYu => 295.0,
        }
    }

    pub fn atk_mul(self) -> f32 {
        match self {
            Self::GuanYu => 1.24,
            Self::ZhangLiao => 1.12,
            Self::ZhaoYun => 1.08,
            Self::ZhugeLiang => 0.96,
            Self::DiaoChan => 1.02,
        }
    }

    pub fn tome_mul(self) -> f32 {
        match self {
            Self::ZhugeLiang => 1.45,
            _ => 1.0,
        }
    }

    pub fn skill_names(self) -> (&'static str, &'static str, &'static str, &'static str, &'static str) {
        // (neutral, forward, up, super_normal, super_burst)
        match self {
            Self::ZhangLiao => ("秦王鞭石!", "追风腿!", "霸王击鼎!", "翻雷滚天!", "风卷残云!"),
            Self::ZhugeLiang => ("呼风唤雨!", "雷霆万钧!", "霹雳火!", "八卦阵!", "天罡雷暴!"),
            Self::ZhaoYun => ("大鹏展翅!", "白鹤亮翅!", "哪吒探海!", "倒转昆仑!", "龙腾四海!"),
            Self::GuanYu => ("飞龙在天!", "单刀赴会!", "回风拂柳!", "亢龙有悔!", "青龙啸天!"),
            Self::DiaoChan => ("飞燕回廊!", "织女穿梭!", "天女散花!", "倾国倾城!", "绝世风华!"),
        }
    }

    pub fn armor_color(self) -> ([u8; 3], [u8; 3]) {
        // (primary armor, cape/accent)
        match self {
            Self::ZhangLiao => ([68, 98, 178], [224, 52, 46]),
            Self::ZhugeLiang => ([226, 232, 238], [58, 138, 168]),
            Self::ZhaoYun => ([218, 224, 232], [48, 118, 198]),
            Self::GuanYu => ([46, 136, 78], [224, 178, 52]),
            Self::DiaoChan => ([214, 78, 136], [248, 206, 98]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KovSwordKind {
    Normal,
    Fire,      // 倚天剑
    Ice,       // 青釭剑
    Lightning, // 太阿剑
    Explosive, // 干将剑
}

impl KovSwordKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "百炼剑",
            Self::Fire => "火剑·倚天",
            Self::Ice => "冰剑·青釭",
            Self::Lightning => "电剑·太阿",
            Self::Explosive => "爆剑·干将",
        }
    }

    pub fn color(self) -> [u8; 3] {
        match self {
            Self::Normal => [216, 224, 234],
            Self::Fire => [255, 112, 36],
            Self::Ice => [96, 224, 255],
            Self::Lightning => [255, 240, 72],
            Self::Explosive => [255, 76, 112],
        }
    }

    pub fn dmg_bonus(self) -> f32 {
        match self {
            Self::Normal => 1.0,
            Self::Fire => 1.25,
            Self::Ice => 1.18,
            Self::Lightning => 1.22,
            Self::Explosive => 1.38,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KovItemKind {
    FireTome,
    RainTome,
    ThunderTome,
    InvisCloak,
    ThunderHammer,
    RecruitScroll,
    SteamedBun,
}

impl KovItemKind {
    pub const ALL: [Self; 7] = [
        Self::FireTome,
        Self::RainTome,
        Self::ThunderTome,
        Self::InvisCloak,
        Self::ThunderHammer,
        Self::RecruitScroll,
        Self::SteamedBun,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::FireTome => "火书",
            Self::RainTome => "雨书",
            Self::ThunderTome => "雷书",
            Self::InvisCloak => "隐身衣",
            Self::ThunderHammer => "雷神锤",
            Self::RecruitScroll => "招安状",
            Self::SteamedBun => "包子",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KovEnemyKind {
    Infantry,   // 曹军刀兵
    Spearman,   // 长枪兵
    Archer,     // 弓箭手
    HeavyGuard, // 铁甲重兵
    Boss,       // 守关名将
}

impl KovEnemyKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Infantry => "曹军刀兵",
            Self::Spearman => "长枪兵",
            Self::Archer => "弓箭手",
            Self::HeavyGuard => "铁甲重兵",
            Self::Boss => "敌将",
        }
    }

    pub fn hp_mul(self) -> f32 {
        match self {
            Self::Infantry => 1.0,
            Self::Spearman => 0.95,
            Self::Archer => 0.78,
            Self::HeavyGuard => 1.45,
            Self::Boss => 1.0,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            Self::Infantry => 128.0,
            Self::Spearman => 118.0,
            Self::Archer => 108.0,
            Self::HeavyGuard => 96.0,
            Self::Boss => 134.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KovBossKind {
    SunJi,
    XiahouYuan,
    CaoZhang,
    LuBu,
    ShaMoKe,
    XuChu,
    CaoCao,
}

impl KovBossKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::SunJi => "孙姬",
            Self::XiahouYuan => "夏侯渊",
            Self::CaoZhang => "曹彰",
            Self::LuBu => "吕布",
            Self::ShaMoKe => "沙摩柯",
            Self::XuChu => "许褚",
            Self::CaoCao => "曹操",
        }
    }

    pub fn recruitable(self) -> bool {
        matches!(self, Self::XiahouYuan | Self::LuBu | Self::ShaMoKe)
    }

    pub fn boss_bars(self) -> u8 {
        match self {
            Self::SunJi | Self::XiahouYuan | Self::CaoZhang => 2,
            Self::LuBu | Self::ShaMoKe | Self::XuChu => 3,
            Self::CaoCao => 4,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct KovPalette {
    pub sky_top: [u8; 3],
    pub sky_bot: [u8; 3],
    pub far_mtn: [u8; 3],
    pub road: [u8; 3],
    pub accent: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct KovChapterDef {
    pub index: usize,
    pub code: &'static str,
    pub name: &'static str,
    pub world_w: f32,
    pub boss_kind: KovBossKind,
    pub boss_hp: f32,
    pub boss_bars: u8,
    pub secret_sword: Option<KovSwordKind>,
    pub secret_x: f32,
    pub palette: KovPalette,
}

pub fn chapter_def(index: usize) -> KovChapterDef {
    let idx = index.min(KOV_TOTAL_CHAPTERS - 1);
    match idx {
        0 => KovChapterDef {
            index: 0, code: "01", name: "截江救阿斗", world_w: 3200.0,
            boss_kind: KovBossKind::SunJi, boss_hp: 460.0, boss_bars: KovBossKind::SunJi.boss_bars(),
            secret_sword: None, secret_x: 0.0,
            palette: KovPalette { sky_top: [62, 118, 168], sky_bot: [228, 206, 162], far_mtn: [62, 92, 112], road: [132, 114, 86], accent: [238, 186, 62] },
        },
        1 => KovChapterDef {
            index: 1, code: "02", name: "定军斩夏侯", world_w: 3400.0,
            boss_kind: KovBossKind::XiahouYuan, boss_hp: 580.0, boss_bars: KovBossKind::XiahouYuan.boss_bars(),
            secret_sword: Some(KovSwordKind::Fire), secret_x: 1180.0,
            palette: KovPalette { sky_top: [148, 72, 48], sky_bot: [244, 186, 102], far_mtn: [92, 58, 46], road: [122, 96, 68], accent: [255, 112, 36] },
        },
        2 => KovChapterDef {
            index: 2, code: "03", name: "威震汉中王", world_w: 3400.0,
            boss_kind: KovBossKind::CaoZhang, boss_hp: 680.0, boss_bars: KovBossKind::CaoZhang.boss_bars(),
            secret_sword: None, secret_x: 0.0,
            palette: KovPalette { sky_top: [72, 104, 128], sky_bot: [198, 214, 218], far_mtn: [66, 84, 98], road: [118, 114, 108], accent: [242, 198, 72] },
        },
        3 => KovChapterDef {
            index: 3, code: "04", name: "大意失荆州", world_w: 3600.0,
            boss_kind: KovBossKind::LuBu, boss_hp: 860.0, boss_bars: KovBossKind::LuBu.boss_bars(),
            secret_sword: Some(KovSwordKind::Ice), secret_x: 1320.0,
            palette: KovPalette { sky_top: [44, 78, 118], sky_bot: [148, 198, 224], far_mtn: [48, 68, 92], road: [104, 122, 134], accent: [96, 224, 255] },
        },
        4 => KovChapterDef {
            index: 4, code: "05", name: "智破八阵图", world_w: 3500.0,
            boss_kind: KovBossKind::ShaMoKe, boss_hp: 940.0, boss_bars: KovBossKind::ShaMoKe.boss_bars(),
            secret_sword: Some(KovSwordKind::Lightning), secret_x: 1450.0,
            palette: KovPalette { sky_top: [62, 54, 108], sky_bot: [158, 134, 186], far_mtn: [54, 48, 86], road: [112, 108, 124], accent: [255, 240, 72] },
        },
        5 => KovChapterDef {
            index: 5, code: "06", name: "雪战夺荆州", world_w: 3500.0,
            boss_kind: KovBossKind::XuChu, boss_hp: 1040.0, boss_bars: KovBossKind::XuChu.boss_bars(),
            secret_sword: Some(KovSwordKind::Explosive), secret_x: 1280.0,
            palette: KovPalette { sky_top: [92, 128, 168], sky_bot: [226, 238, 248], far_mtn: [122, 148, 174], road: [204, 214, 224], accent: [255, 76, 112] },
        },
        _ => KovChapterDef {
            index: 6, code: "07", name: "傲视天下群雄", world_w: 3700.0,
            boss_kind: KovBossKind::CaoCao, boss_hp: 1320.0, boss_bars: KovBossKind::CaoCao.boss_bars(),
            secret_sword: None, secret_x: 0.0,
            palette: KovPalette { sky_top: [108, 26, 28], sky_bot: [232, 126, 42], far_mtn: [72, 34, 34], road: [124, 98, 76], accent: [255, 212, 68] },
        },
    }
}
