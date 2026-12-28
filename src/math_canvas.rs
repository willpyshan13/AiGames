//! 《数形秘境》60-FPS 抗锯齿矢量几何渲染引擎（纯 Rust RGBA8 光栅化 + 动态控制栏元数据）。
//! 支持全部 12 套数形结合互动模型：
//!   1. PerimeterShift   — 阶梯平移补全 / 凹字形红竖壁警示
//!   2. BarModel         — 剪刀剪多补齐 / 份数对齐线段图
//!   3. SeatReplace      — 鸡兔同笼/租船三幕逐艘替换席位动画
//!   4. PlantIntervals   — 逐棵萌芽 + 弧线间隔计数 / 环形花坛
//!   5. SurplusDeficit   — 盈亏剪拼合差条 / 双盈对比
//!   6. MotionTrack      — 刻度公路双车相向相遇 / 同向追及
//!   7. ParallelArea     — 拉窗帘等积变形 / 蝴蝶模型 / 赵爽弦图 / 三角形剪角拼180°
//!   8. AreaGridCut      — 平行四边形沿高剪拼长方形 / (a+b)² 四色面积拼图
//!   9. BalanceScale     — 倾斜天平同步拿走砝码解方程
//!  10. CircleWater      — 圆切 12 扇形展开长方形 / 方中圆 4∶π / 排水法量杯水位上升
//!  11. NumberLineJump   — 数轴抛物线跳格 / |x−a| 绝对值卡尺
//!  12. VennMirror       — 将军饮马对称翻折化折为直 / 双圆维恩图滑动交集

use crate::math_odyssey_game::{GeneratedProblem, GradeStage, LessonDef, ProblemFamily, VisualKind};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
    pub const fn with_alpha(self, a: u8) -> Self {
        Self { r: self.r, g: self.g, b: self.b, a }
    }
    pub fn to_array(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

// Academy vector palette matching approved mockups
pub const BG_PAPER: Rgba = Rgba::rgb(250, 251, 253);
pub const BG_MINI: Rgba = Rgba::rgb(245, 248, 253);
pub const GRID_LINE: Rgba = Rgba::rgb(226, 232, 240);
pub const GRID_MAJOR: Rgba = Rgba::rgb(209, 219, 233);
pub const INK: Rgba = Rgba::rgb(22, 36, 58);
pub const MUTED: Rgba = Rgba::rgb(82, 102, 128);
pub const BLUE: Rgba = Rgba::rgb(37, 99, 235);
pub const BLUE_DARK: Rgba = Rgba::rgb(29, 78, 216);
pub const BLUE_SOFT: Rgba = Rgba::rgb(239, 246, 255);
pub const SKY: Rgba = Rgba::rgb(14, 165, 233);
pub const SKY_SOFT: Rgba = Rgba::rgb(224, 242, 254);
pub const TEAL: Rgba = Rgba::rgb(13, 148, 136);
pub const EMERALD: Rgba = Rgba::rgb(5, 150, 105);
pub const EMERALD_SOFT: Rgba = Rgba::rgb(236, 253, 245);
pub const AMBER: Rgba = Rgba::rgb(217, 119, 6);
pub const AMBER_BRIGHT: Rgba = Rgba::rgb(245, 158, 11);
pub const AMBER_SOFT: Rgba = Rgba::rgb(255, 251, 235);
pub const SAND_FILL: Rgba = Rgba::rgb(254, 243, 199);
pub const CORAL: Rgba = Rgba::rgb(225, 29, 72);
pub const CORAL_SOFT: Rgba = Rgba::rgb(255, 241, 242);
pub const VIOLET: Rgba = Rgba::rgb(124, 58, 237);
pub const VIOLET_SOFT: Rgba = Rgba::rgb(245, 243, 255);
pub const WHITE: Rgba = Rgba::rgb(255, 255, 255);
pub const SLATE_LIGHT: Rgba = Rgba::rgb(203, 213, 225);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelAlign {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug)]
pub struct CanvasLabel {
    pub text: String,
    pub x: f32, // in canvas logical coordinates [0..logical_w]
    pub y: f32, // in canvas logical coordinates [0..logical_h]
    pub size: f32,
    pub color: Rgba,
    pub bg: Option<Rgba>,
    pub border: Option<Rgba>,
    pub align: LabelAlign,
}

impl CanvasLabel {
    pub fn plain(text: impl Into<String>, x: f32, y: f32, size: f32, color: Rgba, align: LabelAlign) -> Self {
        Self { text: text.into(), x, y, size, color, bg: None, border: None, align }
    }
    pub fn pill(text: impl Into<String>, x: f32, y: f32, size: f32, color: Rgba, bg: Rgba, border: Rgba) -> Self {
        Self { text: text.into(), x, y, size, color, bg: Some(bg), border: Some(border), align: LabelAlign::Center }
    }
}

#[derive(Clone, Debug)]
pub struct VisualControlMeta {
    pub toolbar_pills: [(String, u8); 3], // (label, tone: 0=neutral, 1=amber, 2=emerald, 3=blue, 4=coral, 5=violet)
    pub slider_prompt: String,
    pub play_label: String,
    pub alt_label: String,
}

pub fn visual_control_meta(
    def: &LessonDef,
    prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    auto_animating: bool,
) -> VisualControlMeta {
    let pct = (t.clamp(0.0, 1.0) * 100.0).round() as i32;
    let play_label = if auto_animating {
        "暂停演示".into()
    } else {
        match def.visual_kind {
            VisualKind::PerimeterShift => "一键演示平移".into(),
            VisualKind::BarModel => "一键演示剪拼".into(),
            VisualKind::SeatReplace => "一键逐船替换".into(),
            VisualKind::PlantIntervals => "一键逐棵种树".into(),
            VisualKind::SurplusDeficit => "一键合差计算".into(),
            VisualKind::MotionTrack => "一键发车演示".into(),
            VisualKind::ParallelArea if def.id == 111 => "一键验证等积".into(),
            VisualKind::ParallelArea if def.id == 119 || def.family == ProblemFamily::Pythagoras => "一键拼出弦图".into(),
            VisualKind::ParallelArea => "一键拉动顶点".into(),
            VisualKind::AreaGridCut => "一键剪拼长方".into(),
            VisualKind::BalanceScale => "一键平衡天平".into(),
            VisualKind::CircleWater if matches!(def.id, 106..=108) || alt => "一键展开扇形".into(),
            VisualKind::CircleWater if def.family == ProblemFamily::CircleSquare => "一键比对方圆".into(),
            VisualKind::CircleWater => "一键投放升水".into(),
            VisualKind::NumberLineJump => "一键数轴跳格".into(),
            VisualKind::VennMirror if def.id == 120 || def.family == ProblemFamily::MirrorShortest => "一键翻折拉直".into(),
            VisualKind::VennMirror => "一键叠合交集".into(),
        }
    };

    let (toolbar_pills, slider_prompt, alt_label) = match def.visual_kind {
        VisualKind::PerimeterShift => {
            let w = prob.visual_params[0].max(6);
            let h = prob.visual_params[1].max(4);
            let d = if alt { (h / 3).max(2) } else { 0 };
            let p_val = (w + h) * 2 + d * 2;
            (
                [
                    (if alt { "变式：凹字形".into() } else { "原图：缺角阶梯".into() }, if alt { 4 } else { 1 }),
                    (format!("底 {w} × 高 {h}"), 0),
                    (format!("周长 = {p_val}"), 2),
                ],
                "拖动把折边推向边框".into(),
                if alt { "切回阶梯形".into() } else { "切凹字变式".into() },
            )
        }
        VisualKind::BarModel => {
            let total = prob.visual_params[0].max(10);
            let mult = prob.visual_params[1].clamp(2, 6);
            let extra = prob.visual_params[2];
            let small = prob.visual_params[3].max(1);
            let mode = if def.family == ProblemFamily::SumDiff {
                "和差对齐"
            } else if matches!(def.family, ProblemFamily::DiffMultiple | ProblemFamily::AgeDiff) {
                "差倍对齐"
            } else {
                "和倍线段"
            };
            (
                [
                    (mode.into(), 3),
                    (format!("{}倍 多{extra} · 共{total}", mult), 1),
                    (format!("1份 = {small}"), 2),
                ],
                "拖动观察剪掉多余凑整份".into(),
                if alt { "切剪多凑整".into() } else { "切补少对比".into() },
            )
        }
        VisualKind::SeatReplace => {
            let total = prob.visual_params[0].clamp(4, 12);
            let legs = prob.visual_params[1];
            let big_w = prob.visual_params[2].max(2);
            let sm_w = prob.visual_params[3];
            let diff = (big_w - sm_w).max(1);
            let small_cnt = ((total * big_w - legs) / diff).clamp(0, total);
            (
                [
                    (if alt { "假设：全按小额".into() } else { "假设：全按大额".into() }, 3),
                    (format!("共 {total} · 实 {legs}"), 0),
                    (format!("小额 = {small_cnt} · 进度 {pct}%"), 4),
                ],
                "拖动逐个替换看差值".into(),
                if alt { "切假设全大".into() } else { "切假设全小".into() },
            )
        }
        VisualKind::PlantIntervals => {
            let total_len = prob.visual_params[0].max(12);
            let gap = prob.visual_params[1].max(2);
            let segs = prob.visual_params[2].max(2);
            (
                [
                    (if alt { "变式：环形花坛".into() } else { "原图：两端都种".into() }, 2),
                    (format!("长 {total_len} ÷ 距 {gap}"), 0),
                    (format!("{segs} 间隔 · {} 棵", if alt { segs } else { segs + 1 }), 1),
                ],
                "拖动逐棵种树数间隔".into(),
                if alt { "切直线两端".into() } else { "切环形花坛".into() },
            )
        }
        VisualKind::SurplusDeficit => {
            let s = prob.visual_params[0].max(1);
            let d = prob.visual_params[1].max(1);
            let step_d = prob.visual_params[2].max(1);
            let kids = prob.visual_params[3].max(1);
            (
                [
                    (if alt { "变式：双盈对比".into() } else { "经典：一盈一亏".into() }, 3),
                    (if alt { format!("总差 = 大盈−小盈") } else { format!("总差 {s}+{d}={}", s + d) }, 4),
                    (format!("分差 {step_d} → {kids}份"), 2),
                ],
                "拖动合并盈亏看总差".into(),
                if alt { "切一盈一亏".into() } else { "切双盈变式".into() },
            )
        }
        VisualKind::MotionTrack => {
            let dist = prob.visual_params[0].max(60);
            let v1 = prob.visual_params[1].max(10);
            let v2 = prob.visual_params[2].max(10);
            let is_chase = alt || def.family == ProblemFamily::ChaseMotion;
            let rel = if is_chase { (v1 - v2).abs().max(1) } else { v1 + v2 };
            (
                [
                    (if is_chase { "同向追及模型".into() } else { "相向相遇模型".into() }, 4),
                    (format!("距 {dist} · {} {rel}", if is_chase { "速差" } else { "速和" }), 3),
                    (format!("进度 {pct}%"), 2),
                ],
                "拖动控制时间看车距变化".into(),
                if alt { "切相向相遇".into() } else { "切同向追及".into() },
            )
        }
        VisualKind::ParallelArea => {
            if def.id == 111 {
                let s1 = prob.visual_params[0].max(4);
                let s3 = prob.visual_params[2].max(2);
                let s4 = prob.visual_params[3].max(4);
                (
                    [
                        ("梯形蝴蝶模型".into(), 5),
                        (format!("两翼 S1=S2={s1}"), 3),
                        (format!("积 {s1}×{s1}={s3}×{s4}"), 1),
                    ],
                    "拖动查看对角交叉等积".into(),
                    if alt { "显示交叉积".into() } else { "高亮双翼".into() },
                )
            } else if def.id == 119 || def.family == ProblemFamily::Pythagoras {
                let a = prob.visual_params[0].max(3);
                let b = prob.visual_params[1].max(4);
                let c = prob.visual_params[2].max(5);
                (
                    [
                        ("赵爽弦图证明".into(), 5),
                        (format!("直角边 {a} · {b}"), 0),
                        (format!("{a}²+{b}²={c}²"), 1),
                    ],
                    "拖动把 4 个直角三角拼成弦图".into(),
                    if alt { "切外弦图".into() } else { "切内弦图".into() },
                )
            } else if def.family == ProblemFamily::TriangleAngle {
                (
                    [
                        ("三角形内角和".into(), 3),
                        ("剪下三角拼平角".into(), 1),
                        ("∠1+∠2+∠3=180°".into(), 2),
                    ],
                    "拖动把三个角拼成一条直线".into(),
                    if alt { "切直角三角".into() } else { "切锐角三角".into() },
                )
            } else {
                (
                    [
                        ("拉窗帘等积变形".into(), 3),
                        ("底 b 固定 · 高 h 恒定".into(), 0),
                        (format!("面积 S 始终不变"), 2),
                    ],
                    "拖动顶点沿平行线自由滑动".into(),
                    if alt { "显示网格高线".into() } else { "隐藏辅助框".into() },
                )
            }
        }
        VisualKind::AreaGridCut => {
            let show_sq = alt || def.id == 118 || matches!(def.family, ProblemFamily::FastMul);
            (
                [
                    (if show_sq { "完全平方拼图".into() } else { "平行四边形割补".into() }, 3),
                    (if show_sq { "(a+b)² 四色块".into() } else { "沿高剪下左三角".into() }, 1),
                    (if show_sq { "a²+2ab+b²".into() } else { "面积 = 底 × 高".into() }, 2),
                ],
                if show_sq { "拖动拆开四色面积块".into() } else { "拖动剪下三角拼成长方形".into() },
                if show_sq { "切平行四边形".into() } else { "切(a+b)²拼图".into() },
            )
        }
        VisualKind::BalanceScale => (
            [
                ("天平平衡方程".into(), 3),
                ("两边同减常数".into(), 1),
                (format!("演示进度 {pct}%"), 2),
            ],
            "拖动同步拿走砝码看平衡".into(),
            if alt { "切减法演示".into() } else { "切加倍演示".into() },
        ),
        VisualKind::CircleWater => {
            if matches!(def.id, 106..=108) || (def.family == ProblemFamily::CircleSquare && alt) {
                (
                    [
                        ("扇形拼长方形".into(), 1),
                        ("长 ≈ πr · 宽 = r".into(), 3),
                        ("面积 S = πr²".into(), 2),
                    ],
                    "拖动把 12 块扇形展开插拼".into(),
                    if alt { "切方中圆4∶π".into() } else { "切圆切扇形".into() },
                )
            } else if def.family == ProblemFamily::CircleSquare {
                let r = prob.visual_params[0].max(2);
                (
                    [
                        ("方中圆黄金比例".into(), 1),
                        (format!("r = {r} · d = {}", r * 2), 0),
                        ("S正 ∶ S圆 = 4 ∶ π".into(), 2),
                    ],
                    "拖动切出四块角余面积".into(),
                    if alt { "切方中圆".into() } else { "切展开扇形".into() },
                )
            } else {
                (
                    [
                        ("排水法等积量杯".into(), 3),
                        ("水面上升 Δh".into(), 1),
                        ("V物 = S底 × Δh".into(), 2),
                    ],
                    "拖动投放石块观察水位升高".into(),
                    if alt { "切石块浸没".into() } else { "切圆扇形展开".into() },
                )
            }
        }
        VisualKind::NumberLineJump => (
            [
                ("数轴跳格与距离".into(), 3),
                (if alt { "绝对值 |x−a| 卡尺".into() } else { "抛物线跳步凑整".into() }, 1),
                (format!("进度 {pct}%"), 2),
            ],
            "拖动看青蛙沿数轴跳跃".into(),
            if alt { "切凑整跳步".into() } else { "切距离卡尺".into() },
        ),
        VisualKind::VennMirror => {
            if def.id == 120 || def.family == ProblemFamily::MirrorShortest {
                (
                    [
                        ("将军饮马最值".into(), 5),
                        ("A(-2,3) 翻折 A'(-2,-3)".into(), 3),
                        ("A'B = √(6²+8²) = 10".into(), 2),
                    ],
                    "拖动河边动点 P 找最短折线".into(),
                    if alt { "显示实时折线".into() } else { "聚焦直角勾股".into() },
                )
            } else {
                (
                    [
                        ("双圆容斥维恩图".into(), 5),
                        ("中间重叠多算一次".into(), 4),
                        ("A∪B = A+B−A∩B".into(), 2),
                    ],
                    "拖动两圆靠拢看重叠区".into(),
                    if alt { "切维恩重叠".into() } else { "切将军饮马".into() },
                )
            }
        }
    };

    VisualControlMeta { toolbar_pills, slider_prompt, play_label, alt_label }
}

// =========================================================================
// Pure-Rust Anti-Aliased Canvas2D Rasterizer
// =========================================================================

pub struct Canvas2D {
    pub w: usize,
    pub h: usize,
    pub data: Vec<u8>,
}

impl Canvas2D {
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, h, data: vec![255; w * h * 4] }
    }

    pub fn resize_clear(&mut self, bg: Rgba) {
        for px in self.data.chunks_exact_mut(4) {
            px[0] = bg.r;
            px[1] = bg.g;
            px[2] = bg.b;
            px[3] = bg.a;
        }
    }

    #[inline]
    fn blend_px(&mut self, x: i32, y: i32, c: Rgba, coverage: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let src_a = (c.a as f32 / 255.0) * coverage.clamp(0.0, 1.0);
        if src_a <= 0.002 {
            return;
        }
        let idx = (y as usize * self.w + x as usize) * 4;
        let dst_a = self.data[idx + 3] as f32 / 255.0;
        let out_a = src_a + dst_a * (1.0 - src_a);
        if out_a <= 0.001 {
            return;
        }
        if dst_a >= 0.998 {
            let inv = 1.0 - src_a;
            self.data[idx] = (self.data[idx] as f32 * inv + c.r as f32 * src_a + 0.5) as u8;
            self.data[idx + 1] = (self.data[idx + 1] as f32 * inv + c.g as f32 * src_a + 0.5) as u8;
            self.data[idx + 2] = (self.data[idx + 2] as f32 * inv + c.b as f32 * src_a + 0.5) as u8;
            self.data[idx + 3] = 255;
        } else {
            let w_dst = dst_a * (1.0 - src_a);
            self.data[idx] = ((self.data[idx] as f32 * w_dst + c.r as f32 * src_a) / out_a + 0.5).min(255.0) as u8;
            self.data[idx + 1] = ((self.data[idx + 1] as f32 * w_dst + c.g as f32 * src_a) / out_a + 0.5).min(255.0) as u8;
            self.data[idx + 2] = ((self.data[idx + 2] as f32 * w_dst + c.b as f32 * src_a) / out_a + 0.5).min(255.0) as u8;
            self.data[idx + 3] = (out_a * 255.0 + 0.5).min(255.0) as u8;
        }
    }

    pub fn draw_grid(&mut self, step: f32, c: Rgba, major_every: usize, major_c: Rgba) {
        let mut i = 1usize;
        let mut x = step;
        while x < self.w as f32 {
            let col = if major_every > 0 && i % major_every == 0 { major_c } else { c };
            self.draw_line(x, 0.0, x, self.h as f32, 1.0, col);
            x += step;
            i += 1;
        }
        let mut j = 1usize;
        let mut y = step;
        while y < self.h as f32 {
            let col = if major_every > 0 && j % major_every == 0 { major_c } else { c };
            self.draw_line(0.0, y, self.w as f32, y, 1.0, col);
            y += step;
            j += 1;
        }
    }

    pub fn draw_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, c: Rgba) {
        let r = (width * 0.5).max(0.5);
        let pad = r + 1.5;
        let min_x = (x0.min(x1) - pad).floor().max(0.0) as i32;
        let max_x = (x0.max(x1) + pad).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (y0.min(y1) - pad).floor().max(0.0) as i32;
        let max_y = (y0.max(y1) + pad).ceil().min(self.h as f32 - 1.0) as i32;
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len2 = dx * dx + dy * dy;
        for y in min_y..=max_y {
            let py = y as f32 + 0.5;
            for x in min_x..=max_x {
                let px = x as f32 + 0.5;
                let t = if len2 > 1e-6 {
                    (((px - x0) * dx + (py - y0) * dy) / len2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let cx = x0 + dx * t;
                let cy = y0 + dy * t;
                let d = ((px - cx) * (px - cx) + (py - cy) * (py - cy)).sqrt();
                if d < r + 0.85 {
                    let cov = (r + 0.5 - d).clamp(0.0, 1.0);
                    self.blend_px(x, y, c, cov);
                }
            }
        }
    }

    pub fn draw_dashed_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, c: Rgba, dash: f32, gap: f32) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.5 {
            return;
        }
        let ux = dx / len;
        let uy = dy / len;
        let period = (dash + gap).max(2.0);
        let mut s = 0.0;
        while s < len {
            let e = (s + dash).min(len);
            self.draw_line(x0 + ux * s, y0 + uy * s, x0 + ux * e, y0 + uy * e, width, c);
            s += period;
        }
    }

    pub fn draw_arrow(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, head: f32, c: Rgba) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 2.0 {
            return;
        }
        let ux = dx / len;
        let uy = dy / len;
        let sx1 = x1 - ux * (head * 0.65);
        let sy1 = y1 - uy * (head * 0.65);
        self.draw_line(x0, y0, sx1, sy1, width, c);
        let px = -uy;
        let py = ux;
        let tip = (x1, y1);
        let l = (x1 - ux * head + px * head * 0.56, y1 - uy * head + py * head * 0.56);
        let r = (x1 - ux * head - px * head * 0.56, y1 - uy * head - py * head * 0.56);
        self.fill_polygon(&[tip, l, r], c);
    }

    pub fn draw_dashed_arrow(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, head: f32, c: Rgba, dash: f32, gap: f32) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 4.0 {
            return;
        }
        let ux = dx / len;
        let uy = dy / len;
        self.draw_dashed_line(x0, y0, x1 - ux * (head * 0.6), y1 - uy * (head * 0.6), width, c, dash, gap);
        let px = -uy;
        let py = ux;
        self.fill_polygon(
            &[
                (x1, y1),
                (x1 - ux * head + px * head * 0.55, y1 - uy * head + py * head * 0.55),
                (x1 - ux * head - px * head * 0.55, y1 - uy * head - py * head * 0.55),
            ],
            c,
        );
    }

    pub fn draw_quad_bezier(&mut self, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), width: f32, c: Rgba, dashed: bool) {
        let segs = 28usize;
        let mut prev = p0;
        for i in 1..=segs {
            let t = i as f32 / segs as f32;
            let it = 1.0 - t;
            let x = it * it * p0.0 + 2.0 * it * t * p1.0 + t * t * p2.0;
            let y = it * it * p0.1 + 2.0 * it * t * p1.1 + t * t * p2.1;
            if !dashed || (i % 2 == 1) {
                self.draw_line(prev.0, prev.1, x, y, width, c);
            }
            prev = (x, y);
        }
    }

    pub fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgba) {
        let min_x = (cx - r - 1.5).floor().max(0.0) as i32;
        let max_x = (cx + r + 1.5).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (cy - r - 1.5).floor().max(0.0) as i32;
        let max_y = (cy + r + 1.5).ceil().min(self.h as f32 - 1.0) as i32;
        for y in min_y..=max_y {
            let dy = y as f32 + 0.5 - cy;
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let d = (dx * dx + dy * dy).sqrt();
                if d < r + 0.85 {
                    self.blend_px(x, y, c, (r + 0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }

    pub fn stroke_circle(&mut self, cx: f32, cy: f32, r: f32, width: f32, c: Rgba) {
        let hw = (width * 0.5).max(0.5);
        let min_x = (cx - r - hw - 1.5).floor().max(0.0) as i32;
        let max_x = (cx + r + hw + 1.5).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (cy - r - hw - 1.5).floor().max(0.0) as i32;
        let max_y = (cy + r + hw + 1.5).ceil().min(self.h as f32 - 1.0) as i32;
        for y in min_y..=max_y {
            let dy = y as f32 + 0.5 - cy;
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let d = ((dx * dx + dy * dy).sqrt() - r).abs();
                if d < hw + 0.85 {
                    self.blend_px(x, y, c, (hw + 0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }

    pub fn stroke_dashed_circle(&mut self, cx: f32, cy: f32, r: f32, width: f32, c: Rgba, dashes: usize) {
        let step = (2.0 * PI) / dashes.max(6) as f32;
        for i in 0..dashes.max(6) {
            let a0 = i as f32 * step;
            let a1 = a0 + step * 0.55;
            self.draw_arc(cx, cy, r, a0, a1, width, c);
        }
    }

    pub fn draw_arc(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, width: f32, c: Rgba) {
        let span = (a1 - a0).abs();
        let segs = ((span * r) / 4.0).ceil().clamp(6.0, 72.0) as usize;
        let mut px = cx + r * a0.cos();
        let mut py = cy + r * a0.sin();
        for i in 1..=segs {
            let a = a0 + (a1 - a0) * (i as f32 / segs as f32);
            let nx = cx + r * a.cos();
            let ny = cy + r * a.sin();
            self.draw_line(px, py, nx, ny, width, c);
            px = nx;
            py = ny;
        }
    }

    pub fn fill_pie_sector(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, c: Rgba) {
        let segs = (((a1 - a0).abs() * r) / 5.0).ceil().clamp(8.0, 48.0) as usize;
        let mut pts = Vec::with_capacity(segs + 2);
        pts.push((cx, cy));
        for i in 0..=segs {
            let a = a0 + (a1 - a0) * (i as f32 / segs as f32);
            pts.push((cx + r * a.cos(), cy + r * a.sin()));
        }
        self.fill_polygon(&pts, c);
    }

    pub fn fill_polygon(&mut self, pts: &[(f32, f32)], c: Rgba) {
        if pts.len() < 3 {
            return;
        }
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        for &(x, y) in pts {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let x0 = (min_x - 1.0).floor().max(0.0) as i32;
        let x1 = (max_x + 1.0).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (min_y - 1.0).floor().max(0.0) as i32;
        let y1 = (max_y + 1.0).ceil().min(self.h as f32 - 1.0) as i32;
        // 2x2 supersampled coverage for razor-clean diagonal edges
        let offsets = [(-0.25f32, -0.25f32), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)];
        for y in y0..=y1 {
            for x in x0..=x1 {
                let mut hits = 0u8;
                for (ox, oy) in offsets {
                    if point_in_poly(x as f32 + 0.5 + ox, y as f32 + 0.5 + oy, pts) {
                        hits += 1;
                    }
                }
                if hits > 0 {
                    self.blend_px(x, y, c, hits as f32 * 0.25);
                }
            }
        }
    }

    pub fn stroke_polygon(&mut self, pts: &[(f32, f32)], width: f32, c: Rgba) {
        if pts.len() < 2 {
            return;
        }
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            self.draw_line(a.0, a.1, b.0, b.1, width, c);
        }
    }

    pub fn fill_rounded_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Rgba) {
        let rad = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let hx = w * 0.5;
        let hy = h * 0.5;
        let cx = x + hx;
        let cy = y + hy;
        let x0 = (x - 1.5).floor().max(0.0) as i32;
        let x1 = (x + w + 1.5).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (y - 1.5).floor().max(0.0) as i32;
        let y1 = (y + h + 1.5).ceil().min(self.h as f32 - 1.0) as i32;
        for py in y0..=y1 {
            let dy = (py as f32 + 0.5 - cy).abs() - (hy - rad);
            for px in x0..=x1 {
                let dx = (px as f32 + 0.5 - cx).abs() - (hx - rad);
                let out = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
                let ins = dx.max(dy).min(0.0);
                let d = out + ins - rad;
                if d < 0.85 {
                    self.blend_px(px, py, c, (0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }

    pub fn stroke_rounded_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, bw: f32, c: Rgba) {
        let rad = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let hw = (bw * 0.5).max(0.5);
        let hx = w * 0.5;
        let hy = h * 0.5;
        let cx = x + hx;
        let cy = y + hy;
        let x0 = (x - hw - 1.5).floor().max(0.0) as i32;
        let x1 = (x + w + hw + 1.5).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (y - hw - 1.5).floor().max(0.0) as i32;
        let y1 = (y + h + hw + 1.5).ceil().min(self.h as f32 - 1.0) as i32;
        for py in y0..=y1 {
            let dy = (py as f32 + 0.5 - cy).abs() - (hy - rad);
            for px in x0..=x1 {
                let dx = (px as f32 + 0.5 - cx).abs() - (hx - rad);
                let out = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
                let ins = dx.max(dy).min(0.0);
                let d = (out + ins - rad).abs();
                if d < hw + 0.85 {
                    self.blend_px(px, py, c, (hw + 0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }

    pub fn stroke_dashed_rect(&mut self, x: f32, y: f32, w: f32, h: f32, bw: f32, c: Rgba, dash: f32, gap: f32) {
        self.draw_dashed_line(x, y, x + w, y, bw, c, dash, gap);
        self.draw_dashed_line(x + w, y, x + w, y + h, bw, c, dash, gap);
        self.draw_dashed_line(x + w, y + h, x, y + h, bw, c, dash, gap);
        self.draw_dashed_line(x, y + h, x, y, bw, c, dash, gap);
    }

    // Domain icon helpers
    pub fn draw_right_angle(&mut self, vx: f32, vy: f32, sx: f32, sy: f32, sz: f32, c: Rgba) {
        let p1 = (vx + sx * sz, vy);
        let p2 = (vx + sx * sz, vy + sy * sz);
        let p3 = (vx, vy + sy * sz);
        self.draw_line(p1.0, p1.1, p2.0, p2.1, 2.0, c);
        self.draw_line(p2.0, p2.1, p3.0, p3.1, 2.0, c);
    }

    pub fn draw_scissors(&mut self, cx: f32, cy: f32, sz: f32, c: Rgba) {
        self.stroke_circle(cx - sz * 0.42, cy - sz * 0.28, sz * 0.26, 2.2, c);
        self.stroke_circle(cx + sz * 0.42, cy - sz * 0.28, sz * 0.26, 2.2, c);
        self.draw_line(cx - sz * 0.25, cy - sz * 0.08, cx + sz * 0.35, cy + sz * 0.72, 2.6, c);
        self.draw_line(cx + sz * 0.25, cy - sz * 0.08, cx - sz * 0.35, cy + sz * 0.72, 2.6, c);
    }

    pub fn draw_car(&mut self, cx: f32, cy: f32, scale: f32, facing_right: bool, body: Rgba, accent: Rgba) {
        let d = if facing_right { 1.0 } else { -1.0 };
        let bw = 48.0 * scale;
        let bh = 16.0 * scale;
        // Shadow
        self.fill_rounded_rect(cx - bw * 0.55, cy + 7.0 * scale, bw * 1.1, 6.0 * scale, 3.0 * scale, Rgba::new(15, 23, 42, 34));
        // Cabin
        let cab = [
            (cx - 14.0 * scale * d, cy - 3.0 * scale),
            (cx - 7.0 * scale * d, cy - 16.0 * scale),
            (cx + 10.0 * scale * d, cy - 16.0 * scale),
            (cx + 16.0 * scale * d, cy - 3.0 * scale),
        ];
        self.fill_polygon(&cab, body);
        let win = [
            (cx - 9.0 * scale * d, cy - 5.0 * scale),
            (cx - 4.0 * scale * d, cy - 13.0 * scale),
            (cx + 8.0 * scale * d, cy - 13.0 * scale),
            (cx + 12.0 * scale * d, cy - 5.0 * scale),
        ];
        self.fill_polygon(&win, Rgba::rgb(224, 242, 254));
        // Body
        self.fill_rounded_rect(cx - bw * 0.5, cy - 5.0 * scale, bw, bh, 6.0 * scale, body);
        self.fill_rounded_rect(cx + 15.0 * scale * d - 4.0 * scale, cy - 1.0 * scale, 8.0 * scale, 5.0 * scale, 2.0 * scale, accent);
        // Wheels
        for wx in [cx - 14.0 * scale, cx + 14.0 * scale] {
            self.fill_circle(wx, cy + 10.0 * scale, 6.5 * scale, INK);
            self.fill_circle(wx, cy + 10.0 * scale, 3.0 * scale, WHITE);
        }
    }

    pub fn draw_tree(&mut self, cx: f32, base_y: f32, h: f32, grow: f32) {
        let g = grow.clamp(0.0, 1.0);
        if g <= 0.02 {
            return;
        }
        let s = ease_out_back(g);
        let tw = (h * 0.12).max(3.5);
        let th = h * 0.48 * s;
        self.fill_rounded_rect(cx - tw * 0.5, base_y - th, tw, th, 2.0, Rgba::rgb(146, 86, 40));
        let cr = h * 0.34 * s;
        self.fill_circle(cx, base_y - th - cr * 0.65, cr, EMERALD);
        self.fill_circle(cx - cr * 0.55, base_y - th - cr * 0.25, cr * 0.72, Rgba::rgb(16, 185, 129));
        self.fill_circle(cx + cr * 0.52, base_y - th - cr * 0.30, cr * 0.68, Rgba::rgb(52, 211, 153));
    }

    pub fn draw_brace_right(&mut self, x: f32, y0: f32, y1: f32, c: Rgba) {
        let my = (y0 + y1) * 0.5;
        let arm = 8.0;
        self.draw_line(x, y0, x + arm, y0, 2.2, c);
        self.draw_line(x + arm, y0, x + arm, my - 4.0, 2.2, c);
        self.draw_line(x + arm, my - 4.0, x + arm + 7.0, my, 2.2, c);
        self.draw_line(x + arm + 7.0, my, x + arm, my + 4.0, 2.2, c);
        self.draw_line(x + arm, my + 4.0, x + arm, y1, 2.2, c);
        self.draw_line(x + arm, y1, x, y1, 2.2, c);
    }

    pub fn draw_cross_mark(&mut self, cx: f32, cy: f32, r: f32, width: f32, c: Rgba) {
        self.draw_line(cx - r, cy - r, cx + r, cy + r, width, c);
        self.draw_line(cx + r, cy - r, cx - r, cy + r, width, c);
    }

    pub fn draw_starburst(&mut self, cx: f32, cy: f32, r_in: f32, r_out: f32, spikes: usize, c: Rgba) {
        let mut pts = Vec::with_capacity(spikes * 2);
        for i in 0..spikes * 2 {
            let a = (i as f32 / (spikes * 2) as f32) * 2.0 * PI - PI * 0.5;
            let r = if i % 2 == 0 { r_out } else { r_in };
            pts.push((cx + r * a.cos(), cy + r * a.sin()));
        }
        self.fill_polygon(&pts, c);
    }
}

fn point_in_poly(px: f32, py: f32, pts: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let n = pts.len();
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = pts[i];
        let (xj, yj) = pts[j];
        if ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi + 1e-9) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) * 0.5 }
}

fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

// =========================================================================
// Main Rendering Entrypoint: All 12 Dynamic Vector Geometry Engines
// =========================================================================

pub fn render_model(
    canvas: &mut Canvas2D,
    def: &LessonDef,
    prob: &GeneratedProblem,
    prog: f32,
    alt: bool,
    mini: bool,
) -> Vec<CanvasLabel> {
    let t = prog.clamp(0.0, 1.0);
    let w = canvas.w as f32;
    let h = canvas.h as f32;
    canvas.resize_clear(if mini { BG_MINI } else { BG_PAPER });
    if !mini {
        canvas.draw_grid(44.0, GRID_LINE, 4, GRID_MAJOR);
    } else {
        canvas.draw_grid(28.0, Rgba::rgb(233, 238, 246), 0, GRID_LINE);
    }

    let mut labels = Vec::new();
    match def.visual_kind {
        VisualKind::PerimeterShift => render_perimeter_shift(canvas, &mut labels, prob, t, alt, mini, w, h),
        VisualKind::BarModel => render_bar_model(canvas, &mut labels, def, prob, t, alt, mini, w, h),
        VisualKind::SeatReplace => render_seat_replace(canvas, &mut labels, prob, t, alt, mini, w, h),
        VisualKind::PlantIntervals => render_plant_intervals(canvas, &mut labels, prob, t, alt, mini, w, h),
        VisualKind::SurplusDeficit => render_surplus_deficit(canvas, &mut labels, prob, t, alt, mini, w, h),
        VisualKind::MotionTrack => render_motion_track(canvas, &mut labels, def, prob, t, alt, mini, w, h),
        VisualKind::ParallelArea => render_parallel_area(canvas, &mut labels, def, prob, t, alt, mini, w, h),
        VisualKind::AreaGridCut => render_area_grid_cut(canvas, &mut labels, def, prob, t, alt, mini, w, h),
        VisualKind::BalanceScale => render_balance_scale(canvas, &mut labels, prob, t, alt, mini, w, h),
        VisualKind::CircleWater => render_circle_water(canvas, &mut labels, def, prob, t, alt, mini, w, h),
        VisualKind::NumberLineJump => render_number_line_jump(canvas, &mut labels, prob, t, alt, mini, w, h),
        VisualKind::VennMirror => render_venn_mirror(canvas, &mut labels, def, prob, t, alt, mini, w, h),
    }
    labels
}

// -------------------------------------------------------------------------
// 1. PerimeterShift — Staircase Translation & Concave 2-Red-Wall Variant
// -------------------------------------------------------------------------
fn render_perimeter_shift(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    let et = ease_in_out(t);
    let pw = prob.visual_params[0].max(8);
    let ph = prob.visual_params[1].max(6);
    if mini {
        let rw = w * 0.56;
        let rh = h * 0.62;
        let x0 = (w - rw) * 0.5;
        let y0 = (h - rh) * 0.5 + 2.0;
        let poly = [
            (x0, y0),
            (x0 + rw * 0.42, y0),
            (x0 + rw * 0.42, y0 + rh * 0.34),
            (x0 + rw * 0.72, y0 + rh * 0.34),
            (x0 + rw * 0.72, y0 + rh * 0.64),
            (x0 + rw, y0 + rh * 0.64),
            (x0 + rw, y0 + rh),
            (x0, y0 + rh),
        ];
        c.fill_polygon(&poly, SAND_FILL);
        c.stroke_dashed_rect(x0, y0, rw, rh, 1.8, SKY, 6.0, 4.0);
        c.draw_line(x0, y0, x0, y0 + rh, 3.2, BLUE);
        c.draw_line(x0, y0 + rh, x0 + rw, y0 + rh, 3.2, BLUE);
        c.draw_line(x0, y0, x0 + rw * 0.42, y0, 3.2, BLUE);
        c.draw_line(x0 + rw, y0 + rh * 0.64, x0 + rw, y0 + rh, 3.2, BLUE);
        c.draw_line(x0 + rw * 0.42, y0 + rh * 0.34 * (1.0 - et), x0 + rw * 0.72, y0 + rh * 0.34 * (1.0 - et), 3.4, EMERALD);
        c.draw_line(x0 + rw * 0.72, y0 + rh * 0.64 * (1.0 - et), x0 + rw, y0 + rh * 0.64 * (1.0 - et), 3.4, EMERALD);
        c.draw_line(x0 + lerp(rw * 0.42, rw, et), y0, x0 + lerp(rw * 0.42, rw, et), y0 + rh * 0.34, 3.4, CORAL);
        c.draw_line(x0 + lerp(rw * 0.72, rw, et), y0 + rh * 0.34, x0 + lerp(rw * 0.72, rw, et), y0 + rh * 0.64, 3.4, CORAL);
        return;
    }

    let rw = (w * 0.56).min(480.0);
    let rh = (h * 0.60).min(300.0);
    let x0 = (w - rw) * 0.5 - 24.0;
    let y0 = (h - rh) * 0.5 + 8.0;

    if alt {
        let s1 = x0 + rw * 0.29;
        let s2 = x0 + rw * 0.71;
        let d_y = y0 + rh * 0.38;
        let poly = [
            (x0, y0), (s1, y0), (s1, d_y), (s2, d_y), (s2, y0),
            (x0 + rw, y0), (x0 + rw, y0 + rh), (x0, y0 + rh),
        ];
        c.fill_polygon(&poly, SAND_FILL);
        c.stroke_dashed_rect(x0, y0, rw, rh, 2.5, SKY, 9.0, 6.0);
        // Fixed outer edges
        c.draw_line(x0, y0, x0, y0 + rh, 5.0, BLUE);
        c.draw_line(x0, y0 + rh, x0 + rw, y0 + rh, 5.0, BLUE);
        c.draw_line(x0 + rw, y0, x0 + rw, y0 + rh, 5.0, BLUE);
        c.draw_line(x0, y0, s1, y0, 5.0, BLUE);
        c.draw_line(s2, y0, x0 + rw, y0, 5.0, BLUE);
        // Sliding bottom edge of concavity upward
        let gy = lerp(d_y, y0, et);
        c.draw_dashed_arrow(x0 + rw * 0.5, d_y - 6.0, x0 + rw * 0.5, y0 + 4.0, 2.6, 12.0, EMERALD, 7.0, 5.0);
        c.draw_line(s1, gy, s2, gy, 6.0, EMERALD);
        // 2 unmovable coral vertical inner walls!
        c.draw_line(s1, y0, s1, d_y, 6.5, CORAL);
        c.draw_line(s2, y0, s2, d_y, 6.5, CORAL);
        c.draw_right_angle(s1, d_y, 1.0, -1.0, 12.0, MUTED);
        c.draw_right_angle(s2, d_y, -1.0, -1.0, 12.0, MUTED);

        let depth = (ph / 3).max(2);
        labels.push(CanvasLabel::pill(
            "底边上推补平顶边，但 2 条红竖壁推不掉！",
            x0 + rw * 0.5,
            y0 - 34.0,
            12.5,
            CORAL,
            CORAL_SOFT,
            CORAL,
        ));
        labels.push(CanvasLabel::pill(format!("+{depth}"), s1 - 28.0, (y0 + d_y) * 0.5, 12.0, CORAL, CORAL_SOFT, CORAL));
        labels.push(CanvasLabel::pill(format!("+{depth}"), s2 + 28.0, (y0 + d_y) * 0.5, 12.0, CORAL, CORAL_SOFT, CORAL));
        labels.push(CanvasLabel::pill(
            format!("周长 = ({pw}+{ph})×2 + 2×{depth} = {}", (pw + ph) * 2 + depth * 2),
            x0 + rw * 0.5,
            y0 + rh + 28.0,
            13.0,
            AMBER,
            AMBER_SOFT,
            AMBER_BRIGHT,
        ));
    } else {
        let sx1 = x0 + rw * 0.42;
        let sx2 = x0 + rw * 0.71;
        let sy1 = y0 + rh * 0.31;
        let sy2 = y0 + rh * 0.62;
        let poly = [
            (x0, y0), (sx1, y0), (sx1, sy1), (sx2, sy1), (sx2, sy2),
            (x0 + rw, sy2), (x0 + rw, y0 + rh), (x0, y0 + rh),
        ];
        c.fill_polygon(&poly, SAND_FILL);
        // Subtle diagonal hatching in upper-right empty cutout
        c.stroke_dashed_rect(x0, y0, rw, rh, 2.5, SKY, 10.0, 6.0);
        // Fixed edges
        c.draw_line(x0, y0, x0, y0 + rh, 5.2, BLUE);
        c.draw_line(x0, y0 + rh, x0 + rw, y0 + rh, 5.2, BLUE);
        c.draw_line(x0, y0, sx1, y0, 5.2, BLUE);
        c.draw_line(x0 + rw, sy2, x0 + rw, y0 + rh, 5.2, BLUE);
        // Right angles showing staircase is orthogonal
        c.draw_right_angle(x0, y0 + rh, 1.0, -1.0, 14.0, BLUE);
        c.draw_right_angle(sx1, sy1, 1.0, -1.0, 11.0, MUTED);
        c.draw_right_angle(sx2, sy2, 1.0, -1.0, 11.0, MUTED);

        // Original ghost lines for reference
        c.draw_dashed_line(sx1, sy1, sx2, sy1, 2.2, EMERALD.with_alpha(120), 6.0, 5.0);
        c.draw_dashed_line(sx2, sy2, x0 + rw, sy2, 2.2, EMERALD.with_alpha(120), 6.0, 5.0);
        c.draw_dashed_line(sx1, y0, sx1, sy1, 2.2, CORAL.with_alpha(120), 6.0, 5.0);
        c.draw_dashed_line(sx2, sy1, sx2, sy2, 2.2, CORAL.with_alpha(120), 6.0, 5.0);

        // Arrows showing push direction
        let g1y = lerp(sy1, y0, et);
        let g2y = lerp(sy2, y0, et);
        if et > 0.05 {
            c.draw_dashed_arrow((sx1 + sx2) * 0.5, sy1 - 4.0, (sx1 + sx2) * 0.5, y0 + 5.0, 2.4, 11.0, EMERALD, 6.0, 4.0);
            c.draw_dashed_arrow((sx2 + x0 + rw) * 0.5, sy2 - 4.0, (sx2 + x0 + rw) * 0.5, y0 + 5.0, 2.4, 11.0, EMERALD, 6.0, 4.0);
        }
        // Moving emerald horizontal edges
        c.draw_line(sx1, g1y, sx2, g1y, 6.2, EMERALD);
        c.draw_line(sx2, g2y, x0 + rw, g2y, 6.2, EMERALD);

        // Arrows & moving coral vertical edges
        let r1x = lerp(sx1, x0 + rw, et);
        let r2x = lerp(sx2, x0 + rw, et);
        if et > 0.05 {
            c.draw_dashed_arrow(sx1 + 4.0, (y0 + sy1) * 0.5, x0 + rw - 5.0, (y0 + sy1) * 0.5, 2.4, 11.0, CORAL, 6.0, 4.0);
            c.draw_dashed_arrow(sx2 + 4.0, (sy1 + sy2) * 0.5, x0 + rw - 5.0, (sy1 + sy2) * 0.5, 2.4, 11.0, CORAL, 6.0, 4.0);
        }
        c.draw_line(r1x, y0, r1x, sy1, 6.2, CORAL);
        c.draw_line(r2x, sy1, r2x, sy2, 6.2, CORAL);

        // Corner endpoint dots
        for &(px, py, col) in &[(x0, y0, BLUE), (x0, y0 + rh, BLUE), (x0 + rw, y0 + rh, BLUE), (sx1, g1y, EMERALD), (r1x, y0, CORAL)] {
            c.fill_circle(px, py, 4.5, col);
        }

        let top_txt = if et > 0.92 {
            format!("绿边已补齐！顶长 = {pw} 米 ✓")
        } else {
            format!("绿横边上推 → 凑齐 {pw} 米")
        };
        labels.push(CanvasLabel::pill(top_txt, x0 + rw * 0.65, y0 - 34.0, 12.2, EMERALD, EMERALD_SOFT, EMERALD));
        labels.push(CanvasLabel::pill(
            if et > 0.92 { format!("右高 = {ph} 米 ✓") } else { format!("红竖边右推 → {ph} 米") },
            x0 + rw + 86.0,
            y0 + rh * 0.34,
            12.0,
            CORAL,
            CORAL_SOFT,
            CORAL,
        ));
        labels.push(CanvasLabel::plain("长度未知?", (sx1 + sx2) * 0.5, sy1 + 18.0, 11.5, MUTED, LabelAlign::Center));
        labels.push(CanvasLabel::plain("长度未知?", (sx2 + x0 + rw) * 0.5, sy2 + 18.0, 11.5, MUTED, LabelAlign::Center));
        labels.push(CanvasLabel::pill(format!("底长 {pw} 米"), x0 + rw * 0.5, y0 + rh + 28.0, 12.5, BLUE, BLUE_SOFT, BLUE));
    }
    labels.push(CanvasLabel::pill(format!("左高 {ph} 米"), x0 - 48.0, y0 + rh * 0.5, 12.2, BLUE, BLUE_SOFT, BLUE));
}

// -------------------------------------------------------------------------
// 2. BarModel — Real visual_params + Scissors Detach/Align 3-Phase
// -------------------------------------------------------------------------
fn render_bar_model(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    def: &LessonDef,
    prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    let total = prob.visual_params[0].max(10);
    let mult = prob.visual_params[1].clamp(2, 5);
    let extra = prob.visual_params[2].max(0);
    let small = prob.visual_params[3].max(1);
    let is_diff = matches!(def.family, ProblemFamily::DiffMultiple | ProblemFamily::AgeDiff);
    let is_sum_diff = def.family == ProblemFamily::SumDiff;

    let et = ease_in_out(t);
    let cut_t = ((t - 0.35) / 0.35).clamp(0.0, 1.0);
    let glow_t = ((t - 0.70) / 0.30).clamp(0.0, 1.0);

    let compact = !mini && h < 260.0;
    let x0 = if mini { w * 0.24 } else if compact { w * 0.14 } else { w * 0.16 };
    let max_bar = if mini { w * 0.62 } else if compact { w * 0.56 } else { (w * 0.58).min(470.0) };
    let unit_w = (max_bar / (mult as f32 + 0.85)).max(if mini { 28.0 } else if compact { 44.0 } else { 64.0 });
    let bh = if mini { 22.0 } else if compact { 34.0 } else { 44.0 };
    let gap = 5.0;
    let y1 = if mini { h * 0.26 } else if compact { 26.0 } else { h * 0.28 };
    let y2 = y1 + bh + (if mini { 22.0 } else if compact { 28.0 } else { 46.0 });

    if is_sum_diff {
        let diff = prob.visual_params[1].max(2);
        let big = prob.visual_params[2].max(diff + 2);
        let sm = prob.visual_params[3].max(1);
        let sm_w = max_bar * 0.58;
        let diff_w = (max_bar * 0.28).max(46.0);
        c.fill_rounded_rect(x0, y1, sm_w, bh, 8.0, EMERALD);
        c.fill_rounded_rect(x0, y2, sm_w, bh, 8.0, BLUE);
        let slide = ease_out_cubic(cut_t) * if alt { -16.0 } else { 26.0 };
        c.fill_rounded_rect(x0 + sm_w + gap + slide.max(0.0), y2 - slide.abs() * 0.2, diff_w, bh, 8.0, AMBER_SOFT);
        c.stroke_rounded_rect(x0 + sm_w + gap + slide.max(0.0), y2 - slide.abs() * 0.2, diff_w, bh, 8.0, 2.2, AMBER_BRIGHT);
        c.draw_dashed_line(x0 + sm_w, y1 - 10.0, x0 + sm_w, y2 + bh + 10.0, 2.2, CORAL, 5.0, 4.0);
        if !mini {
            c.draw_scissors(x0 + sm_w, y1 - 24.0, 14.0, CORAL);
            c.draw_brace_right(x0 + sm_w + diff_w + 38.0, y1 + 4.0, y2 + bh - 4.0, INK);
            labels.push(CanvasLabel::plain("小数", x0 - 44.0, y1 + bh * 0.5, 14.0, EMERALD, LabelAlign::Center));
            labels.push(CanvasLabel::plain("大数", x0 - 44.0, y2 + bh * 0.5, 14.0, BLUE, LabelAlign::Center));
            labels.push(CanvasLabel::plain(format!("{sm}"), x0 + sm_w * 0.5, y1 + bh * 0.5, 14.0, WHITE, LabelAlign::Center));
            labels.push(CanvasLabel::plain(format!("{sm}"), x0 + sm_w * 0.5, y2 + bh * 0.5, 14.0, WHITE, LabelAlign::Center));
            labels.push(CanvasLabel::plain(format!("差 {diff}"), x0 + sm_w + gap + diff_w * 0.5 + slide.max(0.0), y2 + bh * 0.5, 13.0, AMBER, LabelAlign::Center));
            labels.push(CanvasLabel::plain(format!("共 {total}"), x0 + sm_w + diff_w + 88.0, (y1 + y2 + bh) * 0.5, 15.0, INK, LabelAlign::Center));
            labels.push(CanvasLabel::pill(
                format!("小数 = ({total}−{diff})÷2 = {sm}   ·   大数 = ({total}+{diff})÷2 = {big}"),
                w * 0.5,
                y2 + bh + 64.0,
                13.5,
                EMERALD,
                EMERALD_SOFT,
                EMERALD,
            ));
        }
        return;
    }

    // Small bar (1 unit)
    let unit_col = if glow_t > 0.2 { Rgba::rgb(16, 185, 129) } else { EMERALD };
    c.fill_rounded_rect(x0, y1, unit_w, bh, 8.0, unit_col);
    if glow_t > 0.2 && !mini {
        c.stroke_rounded_rect(x0 - 3.0, y1 - 3.0, unit_w + 6.0, bh + 6.0, 10.0, 2.5, AMBER_BRIGHT);
    }

    // Large bar (mult units + extra/patch)
    for i in 0..mult {
        let bx = x0 + i as f32 * (unit_w + gap);
        let shade = (235 - i * 14).max(170) as u8;
        c.fill_rounded_rect(bx, y2, unit_w, bh, 8.0, Rgba::rgb(37, 99, shade));
        if glow_t > 0.2 && !mini {
            c.stroke_rounded_rect(bx - 2.0, y2 - 2.0, unit_w + 4.0, bh + 4.0, 9.0, 2.0, AMBER_BRIGHT.with_alpha((glow_t * 220.0) as u8));
        }
        if !mini {
            labels.push(CanvasLabel::plain("1 份", bx + unit_w * 0.5, y2 + bh * 0.5, 13.0, WHITE, LabelAlign::Center));
        }
    }

    let ex_x0 = x0 + mult as f32 * (unit_w + gap);
    let ex_w = if mini { 32.0 } else if compact { 48.0 } else { 66.0 };
    if extra > 0 {
        let detach_x = ease_out_cubic(cut_t) * if mini { 8.0 } else if compact { 18.0 } else { 32.0 };
        let detach_y = ease_out_cubic(cut_t) * if mini { -4.0 } else if compact { -6.0 } else { -12.0 };
        if alt {
            // Patch missing mode
            c.stroke_dashed_rect(ex_x0, y2, ex_w, bh, 2.2, CORAL, 6.0, 4.0);
            if !mini {
                labels.push(CanvasLabel::plain(format!("少 {extra}"), ex_x0 + ex_w * 0.5, y2 + bh * 0.5, if compact { 11.2 } else { 12.5 }, CORAL, LabelAlign::Center));
            }
        } else {
            // Scissors cut & detach extra
            c.fill_rounded_rect(ex_x0 + detach_x, y2 + detach_y, ex_w, bh, 8.0, AMBER_SOFT);
            c.stroke_rounded_rect(ex_x0 + detach_x, y2 + detach_y, ex_w, bh, 8.0, 2.4, AMBER_BRIGHT);
            c.draw_dashed_line(ex_x0 - 2.5, y2 - 12.0, ex_x0 - 2.5, y2 + bh + 10.0, 2.4, CORAL, 5.0, 4.0);
            if !mini {
                c.draw_scissors(ex_x0 - 2.5, y2 - (if compact { 18.0 } else { 26.0 }), if compact { 10.5 } else { 14.0 }, CORAL);
                labels.push(CanvasLabel::plain(format!("多 {extra}"), ex_x0 + detach_x + ex_w * 0.5, y2 + detach_y + bh * 0.5, if compact { 11.0 } else { 13.0 }, AMBER, LabelAlign::Center));
                labels.push(CanvasLabel::pill(format!("先剪 {extra}"), ex_x0 + detach_x + ex_w * 0.5, y2 + detach_y - (if compact { 15.0 } else { 18.0 }), if compact { 10.0 } else { 11.2 }, CORAL, CORAL_SOFT, CORAL));
            }
        }
    }

    // Align dashed vertical guide between 1 unit and mult units
    if et > 0.15 {
        c.draw_dashed_line(x0 + unit_w + gap * 0.5, y1, x0 + unit_w + gap * 0.5, y2 + bh, 2.0, EMERALD.with_alpha(150), 5.0, 4.0);
    }

    if !mini {
        let lbl_dx = if compact { 32.0 } else { 44.0 };
        let fs_lbl = if compact { 12.0 } else { 14.5 };
        labels.push(CanvasLabel::plain("小数", x0 - lbl_dx, y1 + bh * 0.5, fs_lbl, EMERALD, LabelAlign::Center));
        labels.push(CanvasLabel::plain("1 份", x0 + unit_w * 0.5, y1 + bh * 0.5, if compact { 11.5 } else { 13.5 }, WHITE, LabelAlign::Center));
        labels.push(CanvasLabel::plain("大数", x0 - lbl_dx, y2 + bh * 0.5, fs_lbl, BLUE, LabelAlign::Center));

        let brace_x = ex_x0 + (if extra > 0 { ex_w + (if compact { 28.0 } else { 46.0 }) } else { 18.0 });
        let eq_y = if compact { h - 26.0 } else { y2 + bh + 66.0 };
        let eq_fs = if compact { 11.4 } else { 13.5 };
        if is_diff {
            c.draw_dashed_line(x0 + unit_w, y2 + bh + 14.0, ex_x0, y2 + bh + 14.0, 2.6, CORAL, 6.0, 4.0);
            if !compact {
                labels.push(CanvasLabel::pill(format!("相差 {total}（占 {}−1={} 份）", mult, mult - 1), (x0 + unit_w + ex_x0) * 0.5, y2 + bh + 34.0, 12.0, CORAL, CORAL_SOFT, CORAL));
            }
            labels.push(CanvasLabel::pill(format!("1 份 = {total} ÷ {} = {small}   ⇒   大数 = {}", mult - 1, small * mult), w * 0.5, eq_y, eq_fs, EMERALD, EMERALD_SOFT, EMERALD));
        } else {
            c.draw_brace_right(brace_x, y1 + 2.0, y2 + bh - 2.0, INK);
            labels.push(CanvasLabel::plain("共", brace_x + (if compact { 28.0 } else { 34.0 }), (y1 + y2 + bh) * 0.5 - 10.0, if compact { 11.5 } else { 13.5 }, MUTED, LabelAlign::Center));
            labels.push(CanvasLabel::plain(format!("{total}"), brace_x + (if compact { 28.0 } else { 34.0 }), (y1 + y2 + bh) * 0.5 + 10.0, if compact { 14.5 } else { 18.0 }, INK, LabelAlign::Center));
            let eq = if extra > 0 {
                format!("1 份 = ({total} − {extra}) ÷ (1 + {mult}) = {small}   ⇒   大数 = {}", small * mult + extra)
            } else {
                format!("1 份 = {total} ÷ (1 + {mult}) = {small}   ⇒   大数 = {}", small * mult)
            };
            labels.push(CanvasLabel::pill(eq, w * 0.5, eq_y, eq_fs, EMERALD, EMERALD_SOFT, EMERALD));
        }
    }
}

// -------------------------------------------------------------------------
// 3. SeatReplace — Chicken-Rabbit / Boat 3-Act Animated Replacement Grid
// -------------------------------------------------------------------------
fn render_seat_replace(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    let total = prob.visual_params[0].clamp(6, 12) as usize;
    let legs = prob.visual_params[1];
    let big_cap = prob.visual_params[2].clamp(4, 6);
    let sm_cap = prob.visual_params[3].clamp(-2, 4);
    let diff = (big_cap - sm_cap).max(1);
    let sm_target = ((total as i32 * big_cap - legs) / diff).clamp(0, total as i32) as usize;
    let big_target = total - sm_target;

    if mini {
        let cw = 96.0;
        let ch = 56.0;
        let x0 = (w - cw * 2.0 - 28.0) * 0.5;
        let y0 = (h - ch) * 0.5;
        c.fill_rounded_rect(x0, y0, cw, ch, 10.0, BLUE_SOFT);
        c.stroke_rounded_rect(x0, y0, cw, ch, 10.0, 2.0, BLUE);
        for i in 0..3 {
            c.fill_circle(x0 + 24.0 + i as f32 * 24.0, y0 + ch * 0.5, 8.0, BLUE);
        }
        c.draw_arrow(x0 + cw + 4.0, y0 + ch * 0.5, x0 + cw + 24.0, y0 + ch * 0.5, 2.4, 8.0, AMBER_BRIGHT);
        let rx = x0 + cw + 28.0;
        c.fill_rounded_rect(rx, y0, cw, ch, 10.0, EMERALD_SOFT);
        c.stroke_rounded_rect(rx, y0, cw, ch, 10.0, 2.0, EMERALD);
        c.fill_circle(rx + 24.0, y0 + ch * 0.5, 8.0, EMERALD);
        c.fill_circle(rx + 48.0, y0 + ch * 0.5, 8.0, EMERALD);
        c.fill_circle(rx + 72.0, y0 + ch * 0.5, 8.0, CORAL_SOFT);
        c.stroke_dashed_circle(rx + 72.0, y0 + ch * 0.5, 8.0, 1.8, CORAL, 8);
        c.draw_cross_mark(rx + 72.0, y0 + ch * 0.5, 4.0, 1.6, CORAL);
        return;
    }

    // Animated conversion progress: convert items one by one!
    let converted = if alt {
        ((t * big_target as f32).round() as usize).min(big_target)
    } else {
        ((t * sm_target as f32).round() as usize).min(sm_target)
    };
    let cols = 5usize;
    let rows = (total + cols - 1) / cols;
    let gap = 14.0;
    let cw = ((w - 64.0 - (cols - 1) as f32 * gap) / cols as f32).min(144.0);
    let ch = ((h - 92.0 - (rows - 1) as f32 * gap) / rows as f32).min(112.0);
    let sx = (w - (cols as f32 * cw + (cols - 1) as f32 * gap)) * 0.5;
    let sy = (h - 54.0 - (rows as f32 * ch + (rows - 1) as f32 * gap)) * 0.5 + 8.0;

    let seats_per_card = big_cap.max(4) as usize;
    let sm_seats = sm_cap.max(0) as usize;
    let mut excess_shown = 0i32;

    for i in 0..total {
        let col = i % cols;
        let row = i / cols;
        let x = sx + col as f32 * (cw + gap);
        let y = sy + row as f32 * (ch + gap);
        let is_big = if alt {
            i < converted
        } else {
            i < total - converted
        };
        let bc = if is_big { BLUE } else { EMERALD };
        let bg = if is_big { BLUE_SOFT } else { Rgba::rgb(248, 250, 252) };
        c.fill_rounded_rect(x, y, cw, ch, 14.0, bg);
        c.stroke_rounded_rect(x, y, cw, ch, 14.0, 2.3, bc);
        let title = if is_big {
            format!("大组 #{} ({big_cap})", i + 1)
        } else {
            excess_shown += diff;
            format!("小组 ({sm_cap})")
        };
        labels.push(CanvasLabel::plain(title, x + cw * 0.5, y + 18.0, 11.2, bc, LabelAlign::Center));

        let s_cols = 3usize;
        let s_gap_x = cw / (s_cols as f32 + 0.8);
        let r_start_y = y + 48.0;
        let dot_r = (ch * 0.105).clamp(8.0, 12.0);
        for s_idx in 0..seats_per_card {
            let sc = s_idx % s_cols;
            let sr = s_idx / s_cols;
            let dx = x + cw * 0.5 + (sc as f32 - 1.0) * s_gap_x;
            let dy = r_start_y + sr as f32 * (dot_r * 2.8);
            if is_big || s_idx < sm_seats {
                c.fill_circle(dx, dy, dot_r, bc);
            } else {
                c.fill_circle(dx, dy, dot_r, CORAL_SOFT);
                c.stroke_dashed_circle(dx, dy, dot_r, 1.9, CORAL, 8);
                c.draw_cross_mark(dx, dy, dot_r * 0.44, 1.9, CORAL);
            }
        }
    }

    let summary = if alt {
        format!("假设全小：{total}×{sm_cap}={}，缺口 {} → 逐个补 +{diff}，已补 {converted}/{big_target}", total as i32 * sm_cap, legs - total as i32 * sm_cap)
    } else {
        format!("假设全大：{total}×{big_cap}={}，多出 {} → 逐个退 −{diff}，已退 {excess_shown}", total as i32 * big_cap, total as i32 * big_cap - legs)
    };
    labels.push(CanvasLabel::pill(summary, w * 0.5, h - 26.0, 12.2, if converted >= sm_target { EMERALD } else { CORAL }, if converted >= sm_target { EMERALD_SOFT } else { CORAL_SOFT }, if converted >= sm_target { EMERALD } else { CORAL }));
}

// -------------------------------------------------------------------------
// 4. PlantIntervals — Sprouting Trees + Curved Interval Arcs / Circular Ring
// -------------------------------------------------------------------------
fn render_plant_intervals(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    let segs = prob.visual_params[2].clamp(4, 7) as usize;
    let gap_m = prob.visual_params[1].max(2);
    if alt && !mini {
        let cx = w * 0.5;
        let cy = h * 0.48;
        let r = (h * 0.28).min(130.0);
        c.fill_circle(cx, cy, r - 6.0, EMERALD_SOFT);
        c.stroke_circle(cx, cy, r, 4.5, SLATE_LIGHT);
        c.stroke_dashed_circle(cx, cy, r, 2.0, EMERALD, segs * 4);
        let vis_n = ((t * segs as f32).ceil() as usize).max(1).min(segs);
        for i in 0..segs {
            let a = (i as f32 / segs as f32) * 2.0 * PI - PI * 0.5;
            let px = cx + r * a.cos();
            let py = cy + r * a.sin();
            let grow = ((t * segs as f32 - i as f32) * 1.4).clamp(0.0, 1.0);
            if grow > 0.02 {
                c.draw_tree(px, py + 8.0, 42.0, grow);
            }
            if i < vis_n {
                let am = a + PI / segs as f32;
                labels.push(CanvasLabel::plain(format!("{gap_m}m"), cx + (r + 22.0) * am.cos(), cy + (r + 22.0) * am.sin(), 11.2, EMERALD, LabelAlign::Center));
            }
        }
        labels.push(CanvasLabel::pill(format!("环形种树：{segs} 个间隔 = {segs} 棵树（首尾相连！）"), cx, h - 30.0, 13.0, EMERALD, EMERALD_SOFT, EMERALD));
        return;
    }

    let span = (w - if mini { 76.0 } else { 150.0 }).max(140.0);
    let x0 = (w - span) * 0.5;
    let gy = if mini { h * 0.72 } else { h * 0.62 };
    let dx = span / segs as f32;
    let tree_cnt = segs + 1;

    // Ground road
    c.fill_rounded_rect(x0 - 16.0, gy - 3.0, span + 32.0, 8.0, 4.0, Rgba::rgb(148, 163, 184));
    // Trees sprout one by one
    for i in 0..tree_cnt {
        let tx = x0 + i as f32 * dx;
        let grow = if mini { 1.0 } else { ((t * tree_cnt as f32 - i as f32) * 1.25).clamp(0.0, 1.0) };
        c.draw_tree(tx, gy, if mini { 34.0 } else { 78.0 }, grow);
        if !mini && grow > 0.25 {
            labels.push(CanvasLabel::plain(format!("{}", i + 1), tx, gy + 24.0, 12.0, INK, LabelAlign::Center));
        }
    }
    // Curved emerald interval arcs beneath road
    for i in 0..segs {
        let a = x0 + i as f32 * dx;
        let b = a + dx;
        let show = mini || t * tree_cnt as f32 > i as f32 + 0.6;
        if show {
            c.draw_quad_bezier((a + 4.0, gy + 6.0), ((a + b) * 0.5, gy + if mini { 18.0 } else { 42.0 }), (b - 4.0, gy + 6.0), if mini { 2.0 } else { 2.8 }, EMERALD, false);
            if !mini {
                labels.push(CanvasLabel::plain(format!("间隔{}", i + 1), (a + b) * 0.5, gy + 44.0, 11.2, EMERALD, LabelAlign::Center));
            }
        }
    }
    if !mini {
        let grown = (t * tree_cnt as f32).ceil().clamp(1.0, tree_cnt as f32) as usize;
        labels.push(CanvasLabel::pill(
            format!("两端都种：已种 {grown} 棵 · 间隔 {} 段 ⇒ 棵数 = 间隔数 + 1", grown.saturating_sub(1)),
            w * 0.5,
            h - 32.0,
            13.0,
            EMERALD,
            EMERALD_SOFT,
            EMERALD,
        ));
    }
}

// -------------------------------------------------------------------------
// 5. SurplusDeficit — Detach & Merge Surplus + Deficit Bar
// -------------------------------------------------------------------------
fn render_surplus_deficit(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    let surplus = prob.visual_params[0].max(4);
    let deficit = prob.visual_params[1].max(2);
    let step_d = prob.visual_params[2].max(1);
    let kids = prob.visual_params[3].max(2);
    let et = ease_in_out(t);

    let base_w = if mini { w * 0.48 } else { w * 0.42 };
    let sw = if mini { 42.0 } else { 96.0 };
    let dw = if mini { 42.0 } else { 108.0 };
    let x0 = if mini { w * 0.14 } else { w * 0.16 };
    let y1 = if mini { h * 0.24 } else { h * 0.24 };
    let bh = if mini { 20.0 } else { 42.0 };
    let y2 = y1 + bh + (if mini { 14.0 } else { 28.0 });

    // Row 1: needed + surplus
    c.fill_rounded_rect(x0, y1, base_w, bh, 7.0, BLUE);
    c.fill_rounded_rect(x0 + base_w + 6.0, y1, sw, bh, 7.0, EMERALD);
    // Row 2: needed + deficit
    c.fill_rounded_rect(x0, y2, base_w, bh, 7.0, Rgba::rgb(68, 134, 244));
    c.fill_rounded_rect(x0 + base_w + 6.0, y2, dw, bh, 7.0, CORAL_SOFT);
    c.stroke_dashed_rect(x0 + base_w + 6.0, y2, dw, bh, 2.2, CORAL, 6.0, 4.0);

    if mini {
        return;
    }

    labels.push(CanvasLabel::plain("方案1 (每人4颗)", x0 - 66.0, y1 + bh * 0.5, 12.2, BLUE, LabelAlign::Center));
    labels.push(CanvasLabel::plain("总糖果（实际数量）", x0 + base_w * 0.5, y1 + bh * 0.5, 13.0, WHITE, LabelAlign::Center));
    labels.push(CanvasLabel::plain(format!("盈 {surplus}"), x0 + base_w + 6.0 + sw * 0.5, y1 + bh * 0.5, 13.0, WHITE, LabelAlign::Center));

    labels.push(CanvasLabel::plain("方案2 (每人6颗)", x0 - 66.0, y2 + bh * 0.5, 12.2, CORAL, LabelAlign::Center));
    labels.push(CanvasLabel::plain("总糖果（实际数量）", x0 + base_w * 0.5, y2 + bh * 0.5, 13.0, WHITE, LabelAlign::Center));
    labels.push(CanvasLabel::plain(if alt { "大盈" } else { "亏 " }.to_string() + &if alt { format!("{}", surplus + deficit) } else { format!("{deficit}") }, x0 + base_w + 6.0 + dw * 0.5, y2 + bh * 0.5, 13.0, CORAL, LabelAlign::Center));

    // Merged diff bar below!
    let my = y2 + bh + 66.0;
    let total_dw = sw + dw;
    let sx_m = lerp(x0 + base_w + 6.0, (w - total_dw) * 0.5, et);
    let sy_m = lerp(y1, my, et);
    let dx_m = lerp(x0 + base_w + 6.0, (w - total_dw) * 0.5 + sw + 4.0, et);
    let dy_m = lerp(y2, my, et);
    c.fill_rounded_rect(sx_m, sy_m, sw, bh, 7.0, EMERALD.with_alpha(220));
    c.fill_rounded_rect(dx_m, dy_m, dw, bh, 7.0, CORAL.with_alpha(220));

    if et > 0.6 {
        let slice_w = total_dw / kids.min(8) as f32;
        for i in 1..kids.min(8) {
            let px = (w - total_dw) * 0.5 + i as f32 * slice_w;
            c.draw_dashed_line(px, my + 4.0, px, my + bh - 4.0, 1.8, WHITE, 4.0, 3.0);
        }
        labels.push(CanvasLabel::plain(format!("总差 = {surplus} + {deficit} = {}", surplus + deficit), w * 0.5, my - 18.0, 13.5, INK, LabelAlign::Center));
        labels.push(CanvasLabel::pill(
            format!("份数 = ({surplus}+{deficit}) ÷ {step_d} = {kids} 人"),
            w * 0.5,
            h - 34.0,
            13.5,
            EMERALD,
            EMERALD_SOFT,
            EMERALD,
        ));
    }
}

// -------------------------------------------------------------------------
// 6. MotionTrack — Graduated Road, Stylized Moving Cars & Starburst Meet
// -------------------------------------------------------------------------
fn render_motion_track(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    def: &LessonDef,
    prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    let dist = prob.visual_params[0].max(100);
    let v1 = prob.visual_params[1].max(30);
    let v2 = prob.visual_params[2].max(20);
    let is_chase = alt || def.family == ProblemFamily::ChaseMotion;
    let total_t = prob.visual_params[3].max(1);

    let x0 = if mini { 24.0 } else { 88.0 };
    let x1 = w - x0;
    let span = x1 - x0;
    let ry = if mini { h * 0.56 } else { h * 0.56 };

    // Road deck + lane dashes
    c.fill_rounded_rect(x0 - 12.0, ry - 12.0, span + 24.0, if mini { 18.0 } else { 28.0 }, 8.0, Rgba::rgb(226, 232, 240));
    c.draw_dashed_line(x0, ry + (if mini { -3.0 } else { 2.0 }), x1, ry + (if mini { -3.0 } else { 2.0 }), 2.2, WHITE, 10.0, 8.0);
    // Start/end pins
    c.fill_circle(x0, ry + 2.0, if mini { 5.0 } else { 8.0 }, BLUE);
    c.fill_circle(x1, ry + 2.0, if mini { 5.0 } else { 8.0 }, CORAL);

    if is_chase {
        let fast_x = x0 + span * 0.88 * t;
        let slow_x = x0 + span * (0.40 + 0.48 * t);
        c.draw_line(x0, ry - 32.0, fast_x, ry - 32.0, 4.5, BLUE);
        c.draw_line(x0 + span * 0.40, ry - 48.0, slow_x, ry - 48.0, 4.5, CORAL);
        let sc = if mini { 0.55 } else { 1.0 };
        c.draw_car(fast_x, ry - 10.0, sc, true, BLUE, AMBER_BRIGHT);
        c.draw_car(slow_x, ry - 10.0, sc, true, CORAL, WHITE);
        if t > 0.94 {
            c.draw_starburst(slow_x, ry - 26.0, 8.0, 18.0, 8, AMBER_BRIGHT);
        }
        if !mini {
            labels.push(CanvasLabel::pill(format!("快车 {v1} km/h"), fast_x, ry - 68.0, 11.5, BLUE, BLUE_SOFT, BLUE));
            labels.push(CanvasLabel::pill(format!("慢车 {v2} km/h"), slow_x, ry + 38.0, 11.5, CORAL, CORAL_SOFT, CORAL));
            labels.push(CanvasLabel::pill(format!("追及时间 = {dist} ÷ ({v1}−{v2}) = {total_t} 小时"), w * 0.5, h - 34.0, 13.0, EMERALD, EMERALD_SOFT, EMERALD));
        }
    } else {
        let meet_frac = v1 as f32 / (v1 + v2) as f32;
        let ax = x0 + span * meet_frac * t;
        let bx = x1 - span * (1.0 - meet_frac) * t;
        // Distance trails
        c.draw_line(x0, ry - 44.0, ax, ry - 44.0, if mini { 3.5 } else { 6.0 }, BLUE);
        c.draw_line(bx, ry - 44.0, x1, ry - 44.0, if mini { 3.5 } else { 6.0 }, CORAL);
        if !mini {
            c.draw_arrow(ax, ry - 44.0, (ax + 12.0).min(bx), ry - 44.0, 3.0, 10.0, BLUE);
            c.draw_arrow(bx, ry - 44.0, (bx - 12.0).max(ax), ry - 44.0, 3.0, 10.0, CORAL);
        }
        let sc = if mini { 0.55 } else { 1.05 };
        c.draw_car(ax, ry - 10.0, sc, true, BLUE, AMBER_BRIGHT);
        c.draw_car(bx, ry - 10.0, sc, false, CORAL, WHITE);
        if t > 0.94 {
            let mx = x0 + span * meet_frac;
            c.draw_starburst(mx, ry - 38.0, 9.0, 22.0, 8, AMBER_BRIGHT);
            if !mini {
                labels.push(CanvasLabel::pill("相遇!", mx, ry - 76.0, 12.5, AMBER, AMBER_SOFT, AMBER_BRIGHT));
            }
        }
        if !mini {
            let cur_t = total_t as f32 * t;
            labels.push(CanvasLabel::plain(format!("总距 {dist} km"), w * 0.5, ry + 34.0, 13.5, INK, LabelAlign::Center));
            labels.push(CanvasLabel::pill(format!("甲车 {v1} km/h"), ax.clamp(100.0, w - 100.0), ry - 76.0, 11.5, BLUE, BLUE_SOFT, BLUE));
            labels.push(CanvasLabel::pill(format!("乙车 {v2} km/h"), bx.clamp(100.0, w - 100.0), ry + 64.0, 11.5, CORAL, CORAL_SOFT, CORAL));
            labels.push(CanvasLabel::pill(
                format!("已走 {:.1} 时 · 剩余 {:.0} km · 相遇时间 = {dist} ÷ ({v1}+{v2}) = {total_t} 时", cur_t, (dist as f32 * (1.0 - t)).max(0.0)),
                w * 0.5,
                h - 30.0,
                12.5,
                EMERALD,
                EMERALD_SOFT,
                EMERALD,
            ));
        }
    }
}

// -------------------------------------------------------------------------
// 7. ParallelArea — Butterfly / Pythagoras / TriangleAngle / 拉窗帘
// -------------------------------------------------------------------------
fn render_parallel_area(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    def: &LessonDef,
    prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    if def.id == 111 || def.family == ProblemFamily::ButterflyArea && def.id != 85 && def.id != 88 {
        // True Trapezoid Butterfly Model with diagonals & exact intersection O
        let s1 = prob.visual_params[0].max(6);
        let s3 = prob.visual_params[2].max(3);
        let s4 = prob.visual_params[3].max(8);
        let tw = if mini { w * 0.62 } else { (w * 0.54).min(410.0) };
        let th = if mini { h * 0.64 } else { (h * 0.60).min(270.0) };
        let x0 = (w - tw) * 0.5;
        let y0 = (h - th) * 0.5 - (if mini { 4.0 } else { 12.0 });
        let a = (x0 + tw * 0.22, y0);
        let b = (x0 + tw * 0.78, y0);
        let d_pt = (x0, y0 + th);
        let c_pt = (x0 + tw, y0 + th);
        // Intersect AC & BD
        let r_top = b.0 - a.0;
        let r_bot = c_pt.0 - d_pt.0;
        let frac = r_top / (r_top + r_bot);
        let o = (lerp(a.0, c_pt.0, frac), lerp(a.1, c_pt.1, frac));

        let glow = (150.0 + (t * 80.0)) as u8;
        c.fill_polygon(&[a, d_pt, o], VIOLET.with_alpha(glow));
        c.fill_polygon(&[b, c_pt, o], VIOLET.with_alpha(glow));
        c.fill_polygon(&[a, b, o], AMBER_SOFT);
        c.fill_polygon(&[d_pt, c_pt, o], BLUE_SOFT);
        c.stroke_polygon(&[a, b, c_pt, d_pt], if mini { 2.2 } else { 3.5 }, INK);
        c.draw_line(a.0, a.1, c_pt.0, c_pt.1, if mini { 1.8 } else { 2.8 }, VIOLET);
        c.draw_line(b.0, b.1, d_pt.0, d_pt.1, if mini { 1.8 } else { 2.8 }, VIOLET);
        c.fill_circle(o.0, o.1, if mini { 4.0 } else { 6.5 }, AMBER_BRIGHT);

        if !mini {
            labels.push(CanvasLabel::plain("A", a.0 - 14.0, a.1 - 10.0, 14.0, INK, LabelAlign::Center));
            labels.push(CanvasLabel::plain("B", b.0 + 14.0, b.1 - 10.0, 14.0, INK, LabelAlign::Center));
            labels.push(CanvasLabel::plain("C", c_pt.0 + 14.0, c_pt.1 + 10.0, 14.0, INK, LabelAlign::Center));
            labels.push(CanvasLabel::plain("D", d_pt.0 - 14.0, d_pt.1 + 10.0, 14.0, INK, LabelAlign::Center));
            labels.push(CanvasLabel::plain("O", o.0, o.1 - 16.0, 13.0, AMBER, LabelAlign::Center));
            labels.push(CanvasLabel::plain(format!("S1={s1}"), (a.0 + d_pt.0 + o.0) / 3.0 - 6.0, o.1, 14.5, WHITE, LabelAlign::Center));
            labels.push(CanvasLabel::plain(format!("S2={s1}"), (b.0 + c_pt.0 + o.0) / 3.0 + 6.0, o.1, 14.5, WHITE, LabelAlign::Center));
            labels.push(CanvasLabel::plain(format!("S3={s3}"), o.0, (a.1 + o.1) * 0.52, 13.5, AMBER, LabelAlign::Center));
            labels.push(CanvasLabel::plain(format!("S4={s4}"), o.0, (c_pt.1 + o.1) * 0.54, 14.5, BLUE, LabelAlign::Center));
            labels.push(CanvasLabel::pill(
                if alt { format!("交叉积：S1×S2 = {} = S3×S4", s1 * s1) } else { "梯形两翼面积相等：S1 = S2 且 S1×S2 = S3×S4".into() },
                w * 0.5,
                h - 32.0,
                13.0,
                VIOLET,
                VIOLET_SOFT,
                VIOLET,
            ));
        } else {
            labels.push(CanvasLabel::plain("S1=S2", w * 0.5, h - 14.0, 10.5, VIOLET, LabelAlign::Center));
        }
        return;
    }

    if def.id == 119 || def.family == ProblemFamily::Pythagoras {
        // Zhao Shuang Xian Tu: (a+b)² outer square + 4 right triangles + tilted yellow c²
        let a_v = prob.visual_params[0].max(3);
        let b_v = prob.visual_params[1].max(4);
        let c_v = prob.visual_params[2].max(5);
        let sz = if mini { h * 0.72 } else { (h * 0.66).min(300.0) };
        let x0 = (w - sz) * 0.5;
        let y0 = (h - sz) * 0.5 - (if mini { 2.0 } else { 14.0 });
        let f = a_v as f32 / (a_v + b_v) as f32;
        let s = sz * f;
        let p0 = (x0, y0);
        let p1 = (x0 + sz, y0);
        let p2 = (x0 + sz, y0 + sz);
        let p3 = (x0, y0 + sz);
        let q0 = (x0 + s, y0);
        let q1 = (x0 + sz, y0 + s);
        let q2 = (x0 + sz - s, y0 + sz);
        let q3 = (x0, y0 + sz - s);

        let alpha = (lerp(90.0, 225.0, t)) as u8;
        c.fill_polygon(&[p0, q0, q3], BLUE.with_alpha(alpha));
        c.fill_polygon(&[p1, q1, q0], EMERALD.with_alpha(alpha));
        c.fill_polygon(&[p2, q2, q1], SKY.with_alpha(alpha));
        c.fill_polygon(&[p3, q3, q2], TEAL.with_alpha(alpha));
        c.fill_polygon(&[q0, q1, q2, q3], SAND_FILL);
        c.stroke_polygon(&[q0, q1, q2, q3], 2.8, AMBER);
        c.stroke_polygon(&[p0, p1, p2, p3], 3.0, INK);
        if !mini {
            c.draw_right_angle(p0.0, p0.1, 1.0, 1.0, 12.0, WHITE);
            labels.push(CanvasLabel::plain(format!("c² = {}", c_v * c_v), x0 + sz * 0.5, y0 + sz * 0.5, 16.5, AMBER, LabelAlign::Center));
            labels.push(CanvasLabel::plain(format!("a={a_v}"), x0 + s * 0.5, y0 - 16.0, 12.5, BLUE, LabelAlign::Center));
            labels.push(CanvasLabel::plain(format!("b={b_v}"), x0 + s + (sz - s) * 0.5, y0 - 16.0, 12.5, EMERALD, LabelAlign::Center));
            labels.push(CanvasLabel::pill(
                format!("(a+b)² = 4×½ab + c²  ⇒  {a_v}² + {b_v}² = {c_v}²"),
                w * 0.5,
                h - 30.0,
                13.5,
                VIOLET,
                VIOLET_SOFT,
                VIOLET,
            ));
        }
        return;
    }

    if def.family == ProblemFamily::TriangleAngle {
        let et = ease_in_out(t);
        let base_y = h * 0.68;
        let bx0 = w * 0.28;
        let bx1 = w * 0.72;
        let apex = (w * (if alt { 0.34 } else { 0.46 }), h * 0.24);
        c.fill_polygon(&[(bx0, base_y), (bx1, base_y), apex], BLUE_SOFT);
        c.stroke_polygon(&[(bx0, base_y), (bx1, base_y), apex], 3.0, INK);
        // 3 colored wedges flying up to straight line!
        let r = if mini { 18.0 } else { 40.0 };
        let l_ang = (apex.1 - base_y).atan2(apex.0 - bx0);
        let r_ang = (apex.1 - base_y).atan2(apex.0 - bx1);
        c.fill_pie_sector(lerp(bx0, w * 0.5, et), lerp(base_y, base_y - 90.0, et), r, l_ang, 0.0, CORAL.with_alpha(200));
        c.fill_pie_sector(lerp(bx1, w * 0.5, et), lerp(base_y, base_y - 90.0, et), r, -PI, r_ang, EMERALD.with_alpha(200));
        c.fill_pie_sector(lerp(apex.0, w * 0.5, et), lerp(apex.1, base_y - 90.0, et), r, PI + l_ang, PI + r_ang, AMBER_BRIGHT.with_alpha(210));
        if et > 0.7 && !mini {
            c.draw_line(w * 0.32, base_y - 90.0, w * 0.68, base_y - 90.0, 3.0, INK);
            labels.push(CanvasLabel::pill("拼成平角 = 180° ✓", w * 0.5, base_y - 142.0, 13.0, EMERALD, EMERALD_SOFT, EMERALD));
        }
        if !mini {
            labels.push(CanvasLabel::plain("∠1", bx0 + 28.0, base_y - 18.0, 12.5, CORAL, LabelAlign::Center));
            labels.push(CanvasLabel::plain("∠2", bx1 - 28.0, base_y - 18.0, 12.5, EMERALD, LabelAlign::Center));
            labels.push(CanvasLabel::plain("∠3", apex.0, apex.1 + 36.0, 12.5, AMBER, LabelAlign::Center));
        }
        return;
    }

    // Default: "拉窗帘" Triangle sliding apex along parallel line
    let top_y = if mini { h * 0.28 } else { h * 0.24 };
    let bot_y = if mini { h * 0.72 } else { h * 0.72 };
    let span = w - if mini { 44.0 } else { 140.0 };
    let lx0 = (w - span) * 0.5;
    c.draw_dashed_line(lx0, top_y, lx0 + span, top_y, if mini { 2.0 } else { 2.6 }, SKY, 8.0, 5.0);
    c.draw_line(lx0, bot_y, lx0 + span, bot_y, if mini { 2.6 } else { 3.5 }, INK);

    let bl = (lx0 + span * 0.22, bot_y);
    let br = (lx0 + span * 0.62, bot_y);
    let apex_x = lerp(lx0 + span * 0.16, lx0 + span * 0.86, t);
    let ap = (apex_x, top_y);

    // Ghost initial triangle for visual comparison
    let g_ap = (lx0 + span * 0.28, top_y);
    c.fill_polygon(&[bl, br, g_ap], SLATE_LIGHT.with_alpha(65));
    c.fill_polygon(&[bl, br, ap], BLUE.with_alpha(95));
    c.stroke_polygon(&[bl, br, ap], if mini { 2.0 } else { 3.0 }, BLUE);
    // Perpendicular height drop
    c.draw_dashed_line(ap.0, ap.1, ap.0, bot_y, 2.2, EMERALD, 6.0, 4.0);
    c.draw_right_angle(ap.0, bot_y, if ap.0 > bl.0 { -1.0 } else { 1.0 }, -1.0, if mini { 8.0 } else { 13.0 }, EMERALD);
    // Sliding apex knob
    c.fill_circle(ap.0, ap.1, if mini { 6.0 } else { 10.0 }, CORAL);
    c.stroke_circle(ap.0, ap.1, if mini { 6.0 } else { 10.0 }, 2.2, WHITE);

    if !mini {
        labels.push(CanvasLabel::pill("沿平行线拉动红点", ap.0.clamp(120.0, w - 120.0), top_y - 30.0, 12.0, CORAL, CORAL_SOFT, CORAL));
        labels.push(CanvasLabel::pill("高 h 恒定", ap.0 + 46.0, (top_y + bot_y) * 0.5, 11.8, EMERALD, EMERALD_SOFT, EMERALD));
        labels.push(CanvasLabel::pill("底边 b 固定", (bl.0 + br.0) * 0.5, bot_y + 28.0, 12.5, BLUE, BLUE_SOFT, BLUE));
        labels.push(CanvasLabel::pill("底不变、高不变 ⇒ 面积 S = b×h÷2 永远不变！", w * 0.5, h - 32.0, 13.0, EMERALD, EMERALD_SOFT, EMERALD));
    }
}

// -------------------------------------------------------------------------
// 8. AreaGridCut — Parallelogram Cut & Slide OR (a+b)² 4-Tile Identity
// -------------------------------------------------------------------------
fn render_area_grid_cut(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    def: &LessonDef,
    _prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    let show_sq = alt || def.id == 118 || def.family == ProblemFamily::FastMul;
    let et = ease_in_out(t);
    if show_sq {
        let sz = if mini { h * 0.68 } else { (h * 0.62).min(276.0) };
        let gap = lerp(0.0, if mini { 6.0 } else { 16.0 }, et);
        let a_s = sz * 0.62;
        let b_s = sz * 0.38;
        let x0 = (w - sz - gap) * 0.5;
        let y0 = (h - sz - gap) * 0.5 - (if mini { 2.0 } else { 12.0 });
        c.fill_rounded_rect(x0, y0, a_s, a_s, 6.0, BLUE);
        c.fill_rounded_rect(x0 + a_s + gap, y0, b_s, a_s, 6.0, AMBER_BRIGHT);
        c.fill_rounded_rect(x0, y0 + a_s + gap, a_s, b_s, 6.0, AMBER_BRIGHT);
        c.fill_rounded_rect(x0 + a_s + gap, y0 + a_s + gap, b_s, b_s, 6.0, EMERALD);
        if !mini {
            labels.push(CanvasLabel::plain("a²", x0 + a_s * 0.5, y0 + a_s * 0.5, 22.0, WHITE, LabelAlign::Center));
            labels.push(CanvasLabel::plain("ab", x0 + a_s + gap + b_s * 0.5, y0 + a_s * 0.5, 16.0, WHITE, LabelAlign::Center));
            labels.push(CanvasLabel::plain("ab", x0 + a_s * 0.5, y0 + a_s + gap + b_s * 0.5, 16.0, WHITE, LabelAlign::Center));
            labels.push(CanvasLabel::plain("b²", x0 + a_s + gap + b_s * 0.5, y0 + a_s + gap + b_s * 0.5, 18.0, WHITE, LabelAlign::Center));
            labels.push(CanvasLabel::pill("(a + b)² = a² + 2ab + b²（千万别漏中间 2ab！）", w * 0.5, h - 32.0, 13.5, EMERALD, EMERALD_SOFT, EMERALD));
        }
        return;
    }

    // Parallelogram cut along vertical height -> slide triangle to right -> exact Rectangle!
    let pw = if mini { w * 0.48 } else { (w * 0.46).min(360.0) };
    let ph = if mini { h * 0.54 } else { (h * 0.48).min(210.0) };
    let skew = pw * 0.28;
    let x0 = (w - pw - skew) * 0.5;
    let y0 = (h - ph) * 0.5 - (if mini { 2.0 } else { 10.0 });
    let cut_x = x0 + skew;

    // Stationary body trapezoid: right slope from (x0+pw, y0+ph) to (x0+pw+skew, y0)
    c.fill_polygon(&[(cut_x, y0), (x0 + pw + skew, y0), (x0 + pw, y0 + ph), (cut_x, y0 + ph)], BLUE_SOFT);
    c.stroke_polygon(&[(cut_x, y0), (x0 + pw + skew, y0), (x0 + pw, y0 + ph), (cut_x, y0 + ph)], 2.6, BLUE);
    // Sliding left right-triangle snaps seamlessly onto right edge at t=1!
    let sx = pw * et;
    c.fill_polygon(&[(x0 + sx, y0 + ph), (cut_x + sx, y0 + ph), (cut_x + sx, y0)], AMBER_SOFT);
    c.stroke_polygon(&[(x0 + sx, y0 + ph), (cut_x + sx, y0 + ph), (cut_x + sx, y0)], 2.6, AMBER_BRIGHT);
    c.draw_dashed_line(cut_x, y0 - 8.0, cut_x, y0 + ph + 8.0, 2.4, CORAL, 6.0, 4.0);
    if !mini {
        c.draw_scissors(cut_x, y0 - 20.0, 14.0, CORAL);
        c.draw_right_angle(cut_x, y0 + ph, 1.0, -1.0, 12.0, CORAL);
        labels.push(CanvasLabel::pill(
            if et > 0.9 { "拼成完整长方形：S = 底 × 高 ✓" } else { "沿高剪下三角 → 右移补成完整长方形" },
            w * 0.5,
            h - 32.0,
            13.2,
            EMERALD,
            EMERALD_SOFT,
            EMERALD,
        ));
    }
}

// -------------------------------------------------------------------------
// 9. BalanceScale — Fulcrum, Tilting Beam & Weights Floating Off
// -------------------------------------------------------------------------
fn render_balance_scale(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    prob: &GeneratedProblem,
    t: f32,
    _alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    let et = ease_in_out(t);
    let cx = w * 0.5;
    let pivot_y = h * (if mini { 0.42 } else { 0.36 });
    let beam_half = if mini { w * 0.34 } else { (w * 0.32).min(250.0) };
    let angle = lerp(0.11, 0.0, et);
    let dx = beam_half * angle.cos();
    let dy = beam_half * angle.sin();
    let l_end = (cx - dx, pivot_y - dy);
    let r_end = (cx + dx, pivot_y + dy);

    // Pedestal fulcrum triangle
    c.fill_polygon(&[(cx, pivot_y), (cx - 26.0, pivot_y + 58.0), (cx + 26.0, pivot_y + 58.0)], SLATE_LIGHT);
    c.fill_rounded_rect(cx - 56.0, pivot_y + 54.0, 112.0, 14.0, 6.0, MUTED);
    c.draw_line(l_end.0, l_end.1, r_end.0, r_end.1, if mini { 5.0 } else { 8.0 }, INK);
    c.fill_circle(cx, pivot_y, if mini { 7.0 } else { 11.0 }, AMBER_BRIGHT);

    let chain_len = if mini { 28.0 } else { 58.0 };
    let pan_w = if mini { 58.0 } else { 128.0 };
    let ly = l_end.1 + chain_len;
    let ry = r_end.1 + chain_len;
    for &(ex, ey, py) in &[(l_end.0, l_end.1, ly), (r_end.0, r_end.1, ry)] {
        c.draw_line(ex, ey, ex - pan_w * 0.42, py, 2.0, MUTED);
        c.draw_line(ex, ey, ex + pan_w * 0.42, py, 2.0, MUTED);
        c.fill_rounded_rect(ex - pan_w * 0.5, py, pan_w, 9.0, 4.5, INK);
    }

    // Left pan: 2 blue x boxes + orange constant weight floating off
    let float_y = et * (if mini { 22.0 } else { 52.0 });
    let fade = (1.0 - et * 0.65).max(0.35);
    let box_s = if mini { 18.0 } else { 36.0 };
    c.fill_rounded_rect(l_end.0 - box_s - 4.0, ly - box_s - 2.0, box_s, box_s, 6.0, BLUE);
    c.fill_rounded_rect(l_end.0 + 4.0, ly - box_s - 2.0, box_s, box_s, 6.0, BLUE);
    c.fill_rounded_rect(l_end.0 - 16.0, ly - box_s - 28.0 - float_y, 32.0, 22.0, 5.0, AMBER_BRIGHT.with_alpha((255.0 * fade) as u8));

    // Right pan: value blocks + matching weight floating off
    let right_v = prob.visual_params[2].max(6);
    c.fill_rounded_rect(r_end.0 - box_s * 1.15, ry - box_s - 2.0, box_s * 2.3, box_s, 6.0, EMERALD);
    c.fill_rounded_rect(r_end.0 - 16.0, ry - box_s - 28.0 - float_y, 32.0, 22.0, 5.0, AMBER_BRIGHT.with_alpha((255.0 * fade) as u8));

    if !mini {
        labels.push(CanvasLabel::plain("x", l_end.0 - box_s * 0.5 - 4.0, ly - box_s * 0.5 - 2.0, 15.0, WHITE, LabelAlign::Center));
        labels.push(CanvasLabel::plain("x", l_end.0 + box_s * 0.5 + 4.0, ly - box_s * 0.5 - 2.0, 15.0, WHITE, LabelAlign::Center));
        labels.push(CanvasLabel::plain("−6", l_end.0, ly - box_s - 17.0 - float_y, 11.5, WHITE, LabelAlign::Center));
        labels.push(CanvasLabel::plain(format!("{}", right_v * 2 - 6), r_end.0, ry - box_s * 0.5 - 2.0, 14.5, WHITE, LabelAlign::Center));
        labels.push(CanvasLabel::plain("−6", r_end.0, ry - box_s - 17.0 - float_y, 11.5, WHITE, LabelAlign::Center));
        labels.push(CanvasLabel::pill(
            if et > 0.85 { format!("天平依然平衡！2x = {}  ⇒  x = {right_v} ✓", right_v * 2) } else { "两边同时拿走相同砝码，天平始终平衡！".into() },
            cx,
            h - 32.0,
            13.2,
            EMERALD,
            EMERALD_SOFT,
            EMERALD,
        ));
    }
}

// -------------------------------------------------------------------------
// 10. CircleWater — 12-Wedge Unroll / 4∶π CircleSquare / Water Beaker
// -------------------------------------------------------------------------
fn render_circle_water(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    def: &LessonDef,
    prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    let et = ease_in_out(t);
    if matches!(def.id, 106..=108) || (def.family == ProblemFamily::CircleSquare && alt) {
        // 12-wedge circle unrolling smoothly into a πr × r rectangle!
        let r = if mini { 34.0 } else { 78.0 };
        let cx = lerp(w * 0.5, w * 0.25, et);
        let cy = h * 0.48;
        let slices = 12usize;
        let d_ang = 2.0 * PI / slices as f32;
        if et < 0.72 {
            for i in 0..slices {
                let a0 = i as f32 * d_ang;
                let col = if i % 2 == 0 { BLUE } else { AMBER_BRIGHT };
                c.fill_pie_sector(cx, cy, r, a0, a0 + d_ang, col.with_alpha(((1.0 - et * 0.5) * 235.0) as u8));
            }
            c.stroke_circle(cx, cy, r, 2.0, INK);
        }
        // Target interleaved wedges rectangle on right
        if et > 0.15 {
            let rx0 = w * 0.44;
            let base_y = h * 0.5 + r * 0.45;
            let step_x = (r * PI / (slices / 2) as f32) * 0.85;
            let show = ((et - 0.1) / 0.9).clamp(0.0, 1.0);
            let n_show = ((slices as f32 * show).ceil() as usize).min(slices);
            for i in 0..n_show {
                let k = (i / 2) as f32;
                let bx = rx0 + k * step_x + (if i % 2 == 1 { step_x * 0.5 } else { 0.0 });
                let col = if i % 2 == 0 { BLUE } else { AMBER_BRIGHT };
                if i % 2 == 0 {
                    c.fill_polygon(&[(bx, base_y), (bx + step_x, base_y), (bx + step_x * 0.5, base_y - r)], col);
                } else {
                    c.fill_polygon(&[(bx, base_y - r), (bx + step_x, base_y - r), (bx + step_x * 0.5, base_y)], col);
                }
            }
            if !mini && et > 0.65 {
                labels.push(CanvasLabel::pill("长 ≈ πr", rx0 + step_x * 3.2, base_y + 22.0, 12.2, BLUE, BLUE_SOFT, BLUE));
                labels.push(CanvasLabel::pill("宽 = r", rx0 + step_x * 6.9, base_y - r * 0.5, 12.2, AMBER, AMBER_SOFT, AMBER_BRIGHT));
                labels.push(CanvasLabel::pill("S = 长 × 宽 = πr × r = πr²", w * 0.5, h - 30.0, 13.5, EMERALD, EMERALD_SOFT, EMERALD));
            }
        }
        return;
    }

    if def.family == ProblemFamily::CircleSquare {
        let r_val = prob.visual_params[0].max(2);
        let sz = if mini { 66.0 } else { (h * 0.56).min(240.0) };
        let cx = w * 0.5;
        let cy = h * 0.48 - (if mini { 2.0 } else { 8.0 });
        let x0 = cx - sz * 0.5;
        let y0 = cy - sz * 0.5;
        c.fill_rounded_rect(x0, y0, sz, sz, 2.0, BLUE_SOFT);
        c.stroke_rounded_rect(x0, y0, sz, sz, 2.0, if mini { 2.2 } else { 3.5 }, BLUE);
        c.fill_circle(cx, cy, sz * 0.5, SAND_FILL);
        c.stroke_circle(cx, cy, sz * 0.5, if mini { 2.2 } else { 3.5 }, AMBER_BRIGHT);
        c.draw_line(cx - sz * 0.5, cy, cx + sz * 0.5, cy, 2.6, CORAL);
        c.fill_circle(cx, cy, 4.5, CORAL);
        if !mini {
            labels.push(CanvasLabel::pill(format!("d = 2r = {}", r_val * 2), cx, cy - 22.0, 12.5, CORAL, CORAL_SOFT, CORAL));
            labels.push(CanvasLabel::pill(format!("边长 = {} cm", r_val * 2), cx, y0 + sz + 24.0, 12.5, BLUE, BLUE_SOFT, BLUE));
            labels.push(CanvasLabel::pill(format!("方中圆比例 S正∶S圆 = 4∶π   ·   S正 = {} cm²", 4 * r_val * r_val), cx, h - 30.0, 13.0, AMBER, AMBER_SOFT, AMBER_BRIGHT));
        }
        return;
    }

    // Default: Graduated water beaker with dropping rock raising water Δh
    let bw = if mini { 66.0 } else { 156.0 };
    let bh = if mini { 66.0 } else { 220.0 };
    let bx = (w - bw) * 0.5;
    let by = (h - bh) * 0.5;
    let water_base = bh * 0.48;
    let rise = et * bh * 0.24;
    let wy = by + bh - water_base - rise;
    c.fill_rounded_rect(bx + 3.0, wy, bw - 6.0, water_base + rise - 3.0, 4.0, SKY.with_alpha(135));
    // Dropping stone
    let rock_y = lerp(by - 18.0, by + bh - 26.0, et);
    c.fill_circle(bx + bw * 0.5, rock_y, if mini { 12.0 } else { 28.0 }, Rgba::rgb(100, 116, 139));
    // Glass beaker walls
    c.draw_line(bx, by, bx, by + bh, 3.5, INK);
    c.draw_line(bx, by + bh, bx + bw, by + bh, 3.5, INK);
    c.draw_line(bx + bw, by, bx + bw, by + bh, 3.5, INK);
    for i in 1..=5 {
        let ty = by + bh - i as f32 * (bh * 0.16);
        c.draw_line(bx, ty, bx + 14.0, ty, 2.0, INK);
    }
    if !mini && et > 0.2 {
        c.draw_dashed_line(bx - 24.0, by + bh - water_base, bx + bw + 34.0, by + bh - water_base, 2.0, CORAL, 5.0, 4.0);
        labels.push(CanvasLabel::pill("升水高 Δh", bx + bw + 66.0, wy + rise * 0.5, 12.0, CORAL, CORAL_SOFT, CORAL));
        labels.push(CanvasLabel::pill("物体体积 V = 底面积 S × 升高 Δh", w * 0.5, h - 30.0, 13.0, BLUE, BLUE_SOFT, BLUE));
    }
}

// -------------------------------------------------------------------------
// 11. NumberLineJump — Graduated Line + Parabolic Arcs / |x−a| Caliper
// -------------------------------------------------------------------------
fn render_number_line_jump(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    _prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    let x0 = if mini { 20.0 } else { 78.0 };
    let x1 = w - x0;
    let ly = h * 0.62;
    c.draw_arrow(x0, ly, x1, ly, 3.0, if mini { 8.0 } else { 12.0 }, INK);
    let ticks = 8usize;
    let dx = (x1 - x0 - 20.0) / ticks as f32;
    for i in 0..=ticks {
        let tx = x0 + i as f32 * dx;
        let is_zero = i == 4;
        c.draw_line(tx, ly - (if is_zero { 12.0 } else { 6.0 }), tx, ly + (if is_zero { 12.0 } else { 6.0 }), if is_zero { 2.8 } else { 1.8 }, if is_zero { CORAL } else { INK });
        if !mini {
            let val = i as i32 - 4;
            labels.push(CanvasLabel::plain(format!("{val}"), tx, ly + 24.0, 12.0, if is_zero { CORAL } else { MUTED }, LabelAlign::Center));
        }
    }
    if alt {
        // |x − a| caliper showing distance to origin
        let target_x = lerp(x0 + 4.0 * dx, x0 + 1.0 * dx, t);
        c.draw_line(x0 + 4.0 * dx, ly - 38.0, target_x, ly - 38.0, 4.0, VIOLET);
        c.fill_circle(target_x, ly, 7.0, VIOLET);
        if !mini {
            labels.push(CanvasLabel::pill("绝对值 |−3| = 到原点距离 = 3", w * 0.5, ly - 74.0, 13.0, VIOLET, VIOLET_SOFT, VIOLET));
        }
    } else {
        // Parabolic jumps: e.g. 0 -> +4 -> +3 (like +100 - 1 fast-add!)
        let p0 = (x0 + 4.0 * dx, ly - 4.0);
        let p1 = (x0 + 7.0 * dx, ly - 4.0);
        let p2 = (x0 + 6.0 * dx, ly - 4.0);
        c.draw_quad_bezier(p0, ((p0.0 + p1.0) * 0.5, ly - if mini { 38.0 } else { 112.0 }), p1, 3.2, EMERALD, false);
        if t > 0.45 {
            c.draw_quad_bezier(p1, ((p1.0 + p2.0) * 0.5, ly - if mini { 24.0 } else { 68.0 }), p2, 3.2, CORAL, true);
        }
        let fx = if t <= 0.5 { lerp(p0.0, p1.0, t * 2.0) } else { lerp(p1.0, p2.0, (t - 0.5) * 2.0) };
        c.fill_circle(fx, ly - 10.0, if mini { 6.0 } else { 10.0 }, BLUE);
        if !mini {
            labels.push(CanvasLabel::pill("凑整大步 +100", (p0.0 + p1.0) * 0.5, ly - 92.0, 12.2, EMERALD, EMERALD_SOFT, EMERALD));
            labels.push(CanvasLabel::pill("回调 −1", (p1.0 + p2.0) * 0.5, ly - 46.0, 11.8, CORAL, CORAL_SOFT, CORAL));
            labels.push(CanvasLabel::pill("数轴右大左小：减去负数 = 向右跳正数", w * 0.5, h - 32.0, 13.0, BLUE, BLUE_SOFT, BLUE));
        }
    }
}

// -------------------------------------------------------------------------
// 12. VennMirror — 将军饮马 Symmetry Reflection OR Overlapping Dual Venn
// -------------------------------------------------------------------------
fn render_venn_mirror(
    c: &mut Canvas2D,
    labels: &mut Vec<CanvasLabel>,
    def: &LessonDef,
    _prob: &GeneratedProblem,
    t: f32,
    alt: bool,
    mini: bool,
    w: f32,
    h: f32,
) {
    let et = ease_in_out(t);
    let is_mirror = def.id == 120 || def.family == ProblemFamily::MirrorShortest;
    if !is_mirror {
        let r = if mini { 28.0 } else { 88.0 };
        let cy = h * 0.48;
        let sep = lerp(r * 2.1, r * 1.12, et);
        let ax = w * 0.5 - sep * 0.5;
        let bx = w * 0.5 + sep * 0.5;
        c.fill_circle(ax, cy, r, BLUE.with_alpha(95));
        c.fill_circle(bx, cy, r, CORAL.with_alpha(95));
        c.stroke_circle(ax, cy, r, 3.0, BLUE);
        c.stroke_circle(bx, cy, r, 3.0, CORAL);
        if !mini {
            labels.push(CanvasLabel::plain("集合 A", ax - r * 0.42, cy, 14.5, BLUE, LabelAlign::Center));
            labels.push(CanvasLabel::plain("集合 B", bx + r * 0.42, cy, 14.5, CORAL, LabelAlign::Center));
            if et > 0.35 {
                labels.push(CanvasLabel::pill("重叠 A∩B", w * 0.5, cy, 12.0, VIOLET, VIOLET_SOFT, VIOLET));
            }
            labels.push(CanvasLabel::pill("容斥原理：A∪B = A + B − A∩B（减去重复算的那块）", w * 0.5, h - 30.0, 13.0, EMERALD, EMERALD_SOFT, EMERALD));
        }
        return;
    }

    // 将军饮马: River y=0 (x-axis), A(-2,3), B(4,5), A'(-2,-3), optimal P(0.25,0)
    let sx = if mini { 22.0 } else { 54.0 };
    let sy = if mini { 10.0 } else { 28.0 };
    let ox = w * 0.43;
    let oy = h * 0.54;
    let to_px = |gx: f32, gy: f32| (ox + gx * sx, oy - gy * sy);

    // Blue river band along x-axis
    let river_h = if mini { 10.0 } else { 22.0 };
    c.fill_rounded_rect(20.0, oy - river_h * 0.5, w - 40.0, river_h, 6.0, SKY_SOFT);
    c.draw_line(20.0, oy, w - 20.0, oy, if mini { 2.0 } else { 3.2 }, SKY);

    let a_pt = to_px(-2.0, 3.0);
    let b_pt = to_px(4.0, 5.0);
    let ap_pt = to_px(-2.0, lerp(3.0, -3.0, et));
    let ap_full = to_px(-2.0, -3.0);
    let p_opt = to_px(0.25, 0.0);
    let p_cur_gx = lerp(-3.2, 0.25, t);
    let p_cur = to_px(p_cur_gx, 0.0);

    // Right triangle showing Δx=6, Δy=8 for A'B=10
    if et > 0.55 || alt {
        let corner = to_px(4.0, -3.0);
        c.draw_dashed_line(ap_full.0, ap_full.1, corner.0, corner.1, 2.2, TEAL, 6.0, 4.0);
        c.draw_dashed_line(corner.0, corner.1, b_pt.0, b_pt.1, 2.2, TEAL, 6.0, 4.0);
        c.draw_right_angle(corner.0, corner.1, -1.0, -1.0, if mini { 7.0 } else { 13.0 }, TEAL);
        if !mini {
            labels.push(CanvasLabel::pill("Δx = 6", (ap_full.0 + corner.0) * 0.5, corner.1 + 18.0, 12.0, TEAL, EMERALD_SOFT, TEAL));
            labels.push(CanvasLabel::pill("Δy = 8", corner.0 + 42.0, (corner.1 + b_pt.1) * 0.5, 12.0, TEAL, EMERALD_SOFT, TEAL));
        }
    }

    // Vertical reflection line + curved purple reflection arc
    c.draw_dashed_line(a_pt.0, a_pt.1, ap_full.0, ap_full.1, 2.0, VIOLET, 5.0, 4.0);
    c.draw_right_angle(a_pt.0, oy, 1.0, -1.0, if mini { 6.0 } else { 11.0 }, VIOLET);
    c.draw_quad_bezier(a_pt, (a_pt.0 - if mini { 20.0 } else { 52.0 }, oy), ap_pt, 2.4, VIOLET, true);

    // Candidate broken path A -> P -> B (amber/coral) vs straight optimal A' -> B (emerald)
    if !alt {
        c.draw_line(a_pt.0, a_pt.1, p_cur.0, p_cur.1, if mini { 1.8 } else { 2.8 }, AMBER_BRIGHT);
        c.draw_line(p_cur.0, p_cur.1, b_pt.0, b_pt.1, if mini { 1.8 } else { 2.8 }, AMBER_BRIGHT);
    }
    if et > 0.35 {
        c.draw_line(ap_full.0, ap_full.1, b_pt.0, b_pt.1, if mini { 2.2 } else { 3.6 }, EMERALD);
    }

    // Key points
    c.fill_circle(a_pt.0, a_pt.1, if mini { 4.5 } else { 8.0 }, BLUE);
    c.fill_circle(b_pt.0, b_pt.1, if mini { 4.5 } else { 8.0 }, BLUE);
    c.fill_circle(ap_pt.0, ap_pt.1, if mini { 4.5 } else { 8.0 }, VIOLET);
    c.fill_circle(p_cur.0, p_cur.1, if mini { 4.5 } else { 8.5 }, CORAL);
    c.stroke_circle(p_cur.0, p_cur.1, if mini { 4.5 } else { 8.5 }, 2.0, WHITE);
    c.fill_circle(p_opt.0, p_opt.1, if mini { 3.0 } else { 5.0 }, EMERALD);

    if !mini {
        let pa = ((p_cur_gx + 2.0).powi(2) + 9.0).sqrt();
        let pb = ((p_cur_gx - 4.0).powi(2) + 25.0).sqrt();
        let sum_len = pa + pb;
        labels.push(CanvasLabel::pill("A(-2, 3)", a_pt.0 - 44.0, a_pt.1 - 14.0, 12.0, BLUE, BLUE_SOFT, BLUE));
        labels.push(CanvasLabel::pill("B(4, 5)", b_pt.0 + 42.0, b_pt.1 - 14.0, 12.0, BLUE, BLUE_SOFT, BLUE));
        labels.push(CanvasLabel::pill("A'(-2, −3)", ap_full.0 - 52.0, ap_full.1 + 14.0, 12.0, VIOLET, VIOLET_SOFT, VIOLET));
        labels.push(CanvasLabel::pill(format!("动点 P"), p_cur.0, oy + 26.0, 11.2, CORAL, CORAL_SOFT, CORAL));
        labels.push(CanvasLabel::pill(
            format!("当前折线 PA+PB = {sum_len:.2}   ·   最短直线 A'B = √(6²+8²) = 10.00"),
            w * 0.5,
            h - 30.0,
            13.0,
            if (sum_len - 10.0).abs() < 0.08 { EMERALD } else { AMBER },
            if (sum_len - 10.0).abs() < 0.08 { EMERALD_SOFT } else { AMBER_SOFT },
            if (sum_len - 10.0).abs() < 0.08 { EMERALD } else { AMBER_BRIGHT },
        ));
    }
}

// =========================================================================
// V4 Sunlit Storybook Archipelago Map & 3D Geometric Teaching-Aid Preview
// =========================================================================

pub const MAP_CW: usize = 1176;      // 0.75× of 1568 design width
pub const MAP_CH: usize = 540;       // 0.75× of 720 design height
pub const MAP_PREV_CW: usize = 414;
pub const MAP_PREV_CH: usize = 144;
pub const MAP_HERO_CW: usize = 496;
pub const MAP_HERO_CH: usize = 128;

#[derive(Clone, Copy, Debug)]
pub struct MapIslandSlot {
    pub island_id: usize,
    pub order_num: usize,
    pub x: f32,      // 1568×720 design coordinates
    pub y: f32,
    pub r: f32,
    pub h: f32,
    pub pin_y: f32,  // bottom anchor y of plaque
}

pub fn grade_map_layout(grade: GradeStage) -> Vec<MapIslandSlot> {
    match grade {
        GradeStage::Grade3 => vec![
            MapIslandSlot { island_id: 0, order_num: 1, x: 162.0, y: 472.0, r: 98.0,  h: 50.0, pin_y: 374.0 },
            MapIslandSlot { island_id: 1, order_num: 2, x: 422.0, y: 344.0, r: 114.0, h: 58.0, pin_y: 216.0 },
            MapIslandSlot { island_id: 2, order_num: 3, x: 682.0, y: 492.0, r: 100.0, h: 52.0, pin_y: 382.0 },
            MapIslandSlot { island_id: 3, order_num: 4, x: 896.0, y: 326.0, r: 94.0,  h: 48.0, pin_y: 222.0 },
        ],
        GradeStage::Grade4 => vec![
            MapIslandSlot { island_id: 4, order_num: 1, x: 210.0, y: 466.0, r: 104.0, h: 52.0, pin_y: 356.0 },
            MapIslandSlot { island_id: 5, order_num: 2, x: 520.0, y: 342.0, r: 112.0, h: 56.0, pin_y: 224.0 },
            MapIslandSlot { island_id: 6, order_num: 3, x: 825.0, y: 468.0, r: 104.0, h: 52.0, pin_y: 358.0 },
        ],
        GradeStage::Grade5 => vec![
            MapIslandSlot { island_id: 7, order_num: 1, x: 300.0, y: 444.0, r: 116.0, h: 56.0, pin_y: 328.0 },
            MapIslandSlot { island_id: 8, order_num: 2, x: 735.0, y: 366.0, r: 116.0, h: 56.0, pin_y: 250.0 },
        ],
        GradeStage::Grade6 => vec![
            MapIslandSlot { island_id: 9,  order_num: 1, x: 300.0, y: 444.0, r: 116.0, h: 56.0, pin_y: 328.0 },
            MapIslandSlot { island_id: 10, order_num: 2, x: 735.0, y: 366.0, r: 116.0, h: 56.0, pin_y: 250.0 },
        ],
        GradeStage::Bridge => vec![
            MapIslandSlot { island_id: 11, order_num: 1, x: 520.0, y: 422.0, r: 128.0, h: 62.0, pin_y: 282.0 },
        ],
    }
}

fn lerp_rgba(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    Rgba::new(
        (a.r as f32 + (b.r as f32 - a.r as f32) * t + 0.5) as u8,
        (a.g as f32 + (b.g as f32 - a.g as f32) * t + 0.5) as u8,
        (a.b as f32 + (b.b as f32 - a.b as f32) * t + 0.5) as u8,
        (a.a as f32 + (b.a as f32 - a.a as f32) * t + 0.5) as u8,
    )
}

fn grad_stops(stops: &[(f32, Rgba)], t: f32) -> Rgba {
    if t <= stops[0].0 { return stops[0].1; }
    for w in stops.windows(2) {
        if t <= w[1].0 {
            let local = (t - w[0].0) / (w[1].0 - w[0].0).max(1e-5);
            return lerp_rgba(w[0].1, w[1].1, local);
        }
    }
    stops[stops.len() - 1].1
}

impl Canvas2D {
    fn fill_rect_grad_stops_v(&mut self, x: f32, y: f32, w: f32, h: f32, stops: &[(f32, Rgba)]) {
        let x0 = x.floor().max(0.0) as i32;
        let x1 = (x + w).ceil().min(self.w as f32) as i32;
        let y0 = y.floor().max(0.0) as i32;
        let y1 = (y + h).ceil().min(self.h as f32) as i32;
        let hf = h.max(1.0);
        for py in y0..y1 {
            let c = grad_stops(stops, (py as f32 + 0.5 - y) / hf);
            let row = py as usize * self.w;
            if c.a == 255 {
                for px in x0..x1 {
                    let i = (row + px as usize) * 4;
                    self.data[i] = c.r;
                    self.data[i + 1] = c.g;
                    self.data[i + 2] = c.b;
                    self.data[i + 3] = 255;
                }
            } else {
                for px in x0..x1 {
                    self.blend_px(px, py, c, 1.0);
                }
            }
        }
    }

    fn fill_rect_diag_grad(&mut self, c0: Rgba, c1: Rgba, c2: Rgba) {
        let wf = self.w.max(1) as f32;
        let hf = self.h.max(1) as f32;
        for py in 0..self.h {
            let ty = py as f32 / hf;
            let row = py * self.w;
            for px in 0..self.w {
                let tx = px as f32 / wf;
                let t = (tx * 0.68 + ty * 0.32).clamp(0.0, 1.0);
                let col = if t < 0.55 {
                    lerp_rgba(c0, c1, t / 0.55)
                } else {
                    lerp_rgba(c1, c2, (t - 0.55) / 0.45)
                };
                let i = (row + px) * 4;
                self.data[i] = col.r;
                self.data[i + 1] = col.g;
                self.data[i + 2] = col.b;
                self.data[i + 3] = 255;
            }
        }
    }

    fn fill_radial_glow(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, inner: Rgba, mid: Option<(f32, Rgba)>) {
        let x0 = (cx - rx - 1.0).floor().max(0.0) as i32;
        let x1 = (cx + rx + 1.0).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (cy - ry - 1.0).floor().max(0.0) as i32;
        let y1 = (cy + ry + 1.0).ceil().min(self.h as f32 - 1.0) as i32;
        let irx = 1.0 / rx.max(1.0);
        let iry = 1.0 / ry.max(1.0);
        for py in y0..=y1 {
            let dy = (py as f32 + 0.5 - cy) * iry;
            let dy2 = dy * dy;
            if dy2 >= 1.0 { continue; }
            for px in x0..=x1 {
                let dx = (px as f32 + 0.5 - cx) * irx;
                let d2 = dx * dx + dy2;
                if d2 >= 1.0 { continue; }
                let d = d2.sqrt();
                let (c, a) = if let Some((mt, mc)) = mid {
                    if d < mt {
                        let k = d / mt.max(1e-4);
                        (lerp_rgba(inner, mc, k), 1.0)
                    } else {
                        let k = (d - mt) / (1.0 - mt).max(1e-4);
                        (mc, (1.0 - k) * (1.0 - k * 0.35))
                    }
                } else {
                    (inner, (1.0 - d) * (1.0 - d))
                };
                self.blend_px(px, py, c, a);
            }
        }
    }

    fn fill_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgba) {
        let x0 = (cx - rx - 1.5).floor().max(0.0) as i32;
        let x1 = (cx + rx + 1.5).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (cy - ry - 1.5).floor().max(0.0) as i32;
        let y1 = (cy + ry + 1.5).ceil().min(self.h as f32 - 1.0) as i32;
        let rx_s = rx.max(0.5);
        let ry_s = ry.max(0.5);
        let r_avg = (rx_s + ry_s) * 0.5;
        for py in y0..=y1 {
            let dy = (py as f32 + 0.5 - cy) / ry_s;
            for px in x0..=x1 {
                let dx = (px as f32 + 0.5 - cx) / rx_s;
                let nd = (dx * dx + dy * dy).sqrt();
                let px_dist = (nd - 1.0) * r_avg;
                if px_dist < 0.85 {
                    self.blend_px(px, py, c, (0.5 - px_dist).clamp(0.0, 1.0));
                }
            }
        }
    }

    fn stroke_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, width: f32, c: Rgba) {
        let segs = ((rx + ry) * 0.42).ceil().clamp(28.0, 96.0) as usize;
        let mut prev = (cx + rx, cy);
        for i in 1..=segs {
            let a = (i as f32 / segs as f32) * 2.0 * PI;
            let pt = (cx + rx * a.cos(), cy + ry * a.sin());
            self.draw_line(prev.0, prev.1, pt.0, pt.1, width, c);
            prev = pt;
        }
    }

    fn draw_ellipse_arc(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32, width: f32, c: Rgba) {
        let segs = (((a1 - a0).abs() * (rx + ry) * 0.28)).ceil().clamp(10.0, 64.0) as usize;
        let mut prev = (cx + rx * a0.cos(), cy + ry * a0.sin());
        for i in 1..=segs {
            let a = a0 + (a1 - a0) * (i as f32 / segs as f32);
            let pt = (cx + rx * a.cos(), cy + ry * a.sin());
            self.draw_line(prev.0, prev.1, pt.0, pt.1, width, c);
            prev = pt;
        }
    }

    fn fill_rounded_rect_grad_v(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, top: Rgba, bot: Rgba) {
        let rad = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let hx = w * 0.5;
        let hy = h * 0.5;
        let cx = x + hx;
        let cy = y + hy;
        let x0 = (x - 1.5).floor().max(0.0) as i32;
        let x1 = (x + w + 1.5).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (y - 1.5).floor().max(0.0) as i32;
        let y1 = (y + h + 1.5).ceil().min(self.h as f32 - 1.0) as i32;
        let hf = h.max(1.0);
        for py in y0..=y1 {
            let c = lerp_rgba(top, bot, (py as f32 + 0.5 - y) / hf);
            let dy = (py as f32 + 0.5 - cy).abs() - (hy - rad);
            for px in x0..=x1 {
                let dx = (px as f32 + 0.5 - cx).abs() - (hx - rad);
                let out = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
                let ins = dx.max(dy).min(0.0);
                let d = out + ins - rad;
                if d < 0.85 {
                    self.blend_px(px, py, c, (0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }
}

fn hex_pts(cx: f32, cy: f32, r: f32, sy: f32) -> [(f32, f32); 6] {
    let mut pts = [(0.0, 0.0); 6];
    for (i, slot) in pts.iter_mut().enumerate() {
        let a = (PI / 3.0) * i as f32 + PI / 6.0;
        *slot = (cx + a.cos() * r, cy + a.sin() * r * sy);
    }
    pts
}

fn map_cloud(c: &mut Canvas2D, cx: f32, cy: f32, s: f32, alpha: u8) {
    c.fill_ellipse(cx, cy + 7.0 * s, 60.0 * s, 14.0 * s, Rgba::new(213, 234, 248, alpha));
    let puffs: [(f32, f32, f32, f32); 5] = [
        (-42.0, 4.0, 22.0, 14.0),
        (-19.0, -8.0, 28.0, 22.0),
        (10.0, -12.0, 32.0, 25.0),
        (38.0, -2.0, 24.0, 16.0),
        (56.0, 6.0, 15.0, 10.0),
    ];
    for (ox, oy, rx, ry) in puffs {
        c.fill_ellipse(cx + ox * s, cy + oy * s, rx * s, ry * s, Rgba::new(236, 245, 252, alpha));
        c.fill_ellipse(cx + (ox - 2.0) * s, cy + (oy - 3.0) * s, rx * s * 0.86, ry * s * 0.82, Rgba::new(255, 253, 247, alpha));
    }
}

fn map_gull(c: &mut Canvas2D, x: f32, y: f32, s: f32) {
    let col = Rgba::new(255, 255, 255, 224);
    c.draw_quad_bezier((x - 10.0 * s, y), (x - 5.0 * s, y - 5.0 * s), (x, y), 1.8 * s, col, false);
    c.draw_quad_bezier((x, y), (x + 5.0 * s, y - 5.0 * s), (x + 10.0 * s, y), 1.8 * s, col, false);
}

fn map_sailboat(c: &mut Canvas2D, x: f32, y: f32, s: f32, stripe: Rgba) {
    c.fill_ellipse(x - 10.0 * s, y + 6.0 * s, 18.0 * s, 3.2 * s, Rgba::new(235, 252, 255, 145));
    c.fill_polygon(
        &[(x - 16.0 * s, y), (x + 18.0 * s, y), (x + 12.0 * s, y + 7.0 * s), (x - 12.0 * s, y + 7.0 * s)],
        Rgba::rgb(140, 82, 46),
    );
    c.fill_rounded_rect(x - 13.0 * s, y + 1.0 * s, 26.0 * s, 2.4 * s, 0.8 * s, stripe);
    c.draw_line(x + 1.0 * s, y, x + 1.0 * s, y - 30.0 * s, 2.0 * s, Rgba::rgb(92, 52, 25));
    c.fill_polygon(
        &[(x + 2.0 * s, y - 29.0 * s), (x + 15.0 * s, y - 12.0 * s), (x + 13.0 * s, y - 3.0 * s), (x + 2.0 * s, y - 3.0 * s)],
        Rgba::rgb(255, 253, 245),
    );
    c.fill_polygon(
        &[(x, y - 24.0 * s), (x - 10.0 * s, y - 10.0 * s), (x - 9.0 * s, y - 3.0 * s), (x, y - 3.0 * s)],
        Rgba::rgb(254, 243, 199),
    );
}

fn map_tree(c: &mut Canvas2D, x: f32, y: f32, s: f32, tint: Rgba, hi: Rgba) {
    c.fill_ellipse(x + 4.0 * s, y + 1.0 * s, 9.0 * s, 4.0 * s, Rgba::new(10, 62, 42, 52));
    c.fill_rounded_rect(x - 2.3 * s, y - 10.0 * s, 4.6 * s, 11.0 * s, 1.0 * s, Rgba::rgb(124, 81, 51));
    c.fill_ellipse(x, y - 19.0 * s, 10.0 * s, 14.0 * s, tint);
    c.fill_ellipse(x - 3.0 * s, y - 22.0 * s, 5.0 * s, 8.0 * s, hi);
}

fn map_box3d(c: &mut Canvas2D, x: f32, y: f32, w: f32, d: f32, h: f32, tc: Rgba, lc: Rgba, rc: Rgba) {
    let dx = d * 0.65;
    let dy = d * 0.34;
    c.fill_polygon(&[(x, y), (x + w, y), (x + w + dx, y - dy), (x + dx, y - dy)], tc);
    c.fill_polygon(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], lc);
    c.fill_polygon(&[(x + w, y), (x + w + dx, y - dy), (x + w + dx, y - dy + h), (x + w, y + h)], rc);
}

fn map_waterfall(c: &mut Canvas2D, x: f32, y: f32, h: f32, w: f32) {
    c.fill_rect_grad_stops_v(
        x - w * 0.5,
        y,
        w,
        h,
        &[
            (0.0, Rgba::new(154, 242, 255, 244)),
            (0.7, Rgba::new(86, 212, 242, 218)),
            (1.0, Rgba::new(255, 255, 255, 238)),
        ],
    );
    c.fill_rounded_rect(x - w * 0.28, y + 3.0, 2.0, (h - 8.0).max(4.0), 1.0, Rgba::new(255, 255, 255, 165));
    c.fill_rounded_rect(x + w * 0.14, y + 7.0, 1.6, (h - 14.0).max(4.0), 0.8, Rgba::new(255, 255, 255, 145));
    c.fill_ellipse(x, y + h, w * 1.15, 6.2, Rgba::new(244, 253, 255, 224));
    c.fill_ellipse(x - 6.0, y + h + 2.0, 6.5, 4.2, Rgba::new(244, 253, 255, 200));
    c.fill_ellipse(x + 7.0, y + h + 1.0, 7.0, 4.4, Rgba::new(244, 253, 255, 200));
}

fn map_landmark(c: &mut Canvas2D, id: usize, x: f32, y: f32, s: f32) {
    let t_dark = Rgba::rgb(27, 154, 104);
    let t_hi = Rgba::rgb(56, 200, 141);
    let t_deep = Rgba::rgb(23, 138, 94);
    match id {
        0 => {
            // Wooden harbor pier + moored sailboat
            c.fill_polygon(
                &[(x - 86.0 * s, y + 26.0 * s), (x - 58.0 * s, y + 18.0 * s), (x - 52.0 * s, y + 24.0 * s), (x - 80.0 * s, y + 34.0 * s)],
                Rgba::rgb(196, 138, 86),
            );
            c.fill_rounded_rect(x - 82.0 * s, y + 30.0 * s, 4.0 * s, 14.0 * s, 1.0, Rgba::rgb(110, 69, 36));
            c.fill_rounded_rect(x - 62.0 * s, y + 25.0 * s, 4.0 * s, 14.0 * s, 1.0, Rgba::rgb(110, 69, 36));
            map_sailboat(c, x - 104.0 * s, y + 42.0 * s, 0.72 * s, AMBER_BRIGHT);
            // Glossy colorful math blocks
            map_box3d(c, x - 32.0 * s, y - 22.0 * s, 30.0 * s, 21.0 * s, 25.0 * s, Rgba::rgb(254, 240, 138), AMBER_BRIGHT, AMBER);
            map_box3d(c, x + 4.0 * s, y - 20.0 * s, 28.0 * s, 19.0 * s, 23.0 * s, Rgba::rgb(191, 219, 254), Rgba::rgb(59, 130, 246), Rgba::rgb(29, 78, 216));
            map_box3d(c, x - 14.0 * s, y - 46.0 * s, 28.0 * s, 19.0 * s, 24.0 * s, Rgba::rgb(254, 205, 211), Rgba::rgb(244, 63, 94), Rgba::rgb(190, 18, 60));
            map_tree(c, x - 58.0 * s, y + 5.0 * s, 1.02 * s, t_dark, t_hi);
            map_tree(c, x + 56.0 * s, y + 4.0 * s, 0.94 * s, t_dark, t_hi);
            map_tree(c, x + 40.0 * s, y - 14.0 * s, 0.72 * s, t_deep, Rgba::rgb(45, 180, 125));
        }
        1 => {
            // Cascading waterfall reaching the lagoon
            map_waterfall(c, x + 36.0 * s, y + 29.0 * s, 44.0 * s, 13.0 * s);
            let layers = [
                (62.0, 14.0, Rgba::rgb(250, 208, 92), Rgba::rgb(236, 166, 27), Rgba::rgb(194, 126, 9)),
                (43.0, 15.0, Rgba::rgb(252, 223, 122), Rgba::rgb(242, 178, 38), Rgba::rgb(202, 135, 15)),
                (24.0, 16.0, Rgba::rgb(255, 240, 178), Rgba::rgb(248, 197, 60), Rgba::rgb(216, 150, 20)),
            ];
            let mut cy = y - 1.0 * s;
            for (hw, hh, tc, lc, rc) in layers {
                let hws = hw * s;
                let hhs = hh * s;
                c.fill_polygon(&[(x - hws, cy), (x, cy + hws * 0.28), (x + hws, cy), (x, cy - hws * 0.28)], tc);
                c.fill_polygon(&[(x - hws, cy), (x, cy + hws * 0.28), (x, cy + hws * 0.28 - hhs), (x - hws, cy - hhs)], lc);
                c.fill_polygon(&[(x, cy + hws * 0.28), (x + hws, cy), (x + hws, cy - hhs), (x, cy + hws * 0.28 - hhs)], rc);
                cy -= hhs + 1.0 * s;
            }
            // Arched doorway
            c.fill_ellipse(x - 14.0 * s, y + 5.0 * s, 6.5 * s, 6.5 * s, Rgba::rgb(124, 67, 8));
            c.fill_rounded_rect(x - 20.5 * s, y + 4.0 * s, 13.0 * s, 7.0 * s, 1.0, Rgba::rgb(124, 67, 8));
            // Shining capstone + glow
            c.fill_polygon(&[(x, cy - 26.0 * s), (x - 18.0 * s, cy + 2.0 * s), (x, cy + 9.0 * s)], Rgba::rgb(254, 240, 138));
            c.fill_polygon(&[(x, cy - 26.0 * s), (x + 18.0 * s, cy + 2.0 * s), (x, cy + 9.0 * s)], AMBER);
            c.fill_radial_glow(x, cy - 26.0 * s, 22.0 * s, 22.0 * s, Rgba::new(255, 255, 232, 235), Some((0.45, Rgba::new(253, 224, 71, 95))));
            // Levitating cyan halo
            c.stroke_ellipse(x, y - 54.0 * s, 62.0 * s, 19.0 * s, 9.0 * s, Rgba::new(125, 226, 255, 132));
            c.stroke_ellipse(x, y - 54.0 * s, 62.0 * s, 19.0 * s, 3.8 * s, Rgba::rgb(224, 247, 255));
            map_tree(c, x - 72.0 * s, y + 7.0 * s, 1.16 * s, t_dark, t_hi);
            map_tree(c, x + 70.0 * s, y + 5.0 * s, 1.08 * s, t_dark, t_hi);
            map_tree(c, x - 54.0 * s, y - 16.0 * s, 0.78 * s, t_deep, Rgba::rgb(52, 193, 135));
            map_tree(c, x + 56.0 * s, y - 14.0 * s, 0.80 * s, t_deep, Rgba::rgb(52, 193, 135));
        }
        2 => {
            map_waterfall(c, x - 32.0 * s, y + 26.0 * s, 41.0 * s, 11.0 * s);
            c.fill_ellipse(x, y + 1.0 * s, 46.0 * s, 18.0 * s, Rgba::new(255, 248, 226, 158));
            c.fill_rounded_rect(x - 5.5 * s, y - 50.0 * s, 11.0 * s, 50.0 * s, 2.0 * s, Rgba::rgb(180, 83, 9));
            c.fill_polygon(&[(x - 26.0 * s, y + 4.0 * s), (x + 26.0 * s, y + 4.0 * s), (x + 17.0 * s, y - 7.0 * s), (x - 17.0 * s, y - 7.0 * s)], AMBER_BRIGHT);
            c.draw_line(x - 45.0 * s, y - 46.0 * s, x + 45.0 * s, y - 52.0 * s, 6.8 * s, Rgba::rgb(252, 211, 77));
            c.draw_line(x - 42.0 * s, y - 46.0 * s, x - 42.0 * s, y - 20.0 * s, 1.9 * s, Rgba::rgb(120, 53, 15));
            c.draw_line(x + 42.0 * s, y - 52.0 * s, x + 42.0 * s, y - 26.0 * s, 1.9 * s, Rgba::rgb(120, 53, 15));
            c.fill_circle(x - 42.0 * s, y - 18.0 * s, 13.0 * s, Rgba::rgb(29, 78, 216));
            c.fill_circle(x - 45.5 * s, y - 21.5 * s, 5.2 * s, Rgba::rgb(147, 197, 253));
            c.fill_circle(x + 42.0 * s, y - 24.0 * s, 13.0 * s, Rgba::rgb(190, 18, 60));
            c.fill_circle(x + 38.5 * s, y - 27.5 * s, 5.2 * s, Rgba::rgb(253, 164, 175));
            map_tree(c, x - 62.0 * s, y + 5.0 * s, 0.96 * s, t_dark, t_hi);
            map_tree(c, x + 60.0 * s, y + 3.0 * s, 0.92 * s, t_dark, t_hi);
        }
        3 => {
            c.draw_ellipse_arc(x, y - 10.0 * s, 38.0 * s, 38.0 * s, PI, 2.0 * PI, 14.5 * s, AMBER);
            c.draw_ellipse_arc(x, y - 10.0 * s, 38.0 * s, 38.0 * s, PI, 2.0 * PI, 8.0 * s, Rgba::rgb(252, 211, 77));
            c.draw_ellipse_arc(x, y - 10.0 * s, 38.0 * s, 38.0 * s, PI, 2.0 * PI, 2.5 * s, Rgba::rgb(255, 247, 214));
            map_box3d(c, x - 46.0 * s, y - 14.0 * s, 17.0 * s, 10.0 * s, 17.0 * s, Rgba::rgb(253, 230, 138), AMBER_BRIGHT, Rgba::rgb(180, 83, 9));
            map_box3d(c, x + 29.0 * s, y - 14.0 * s, 17.0 * s, 10.0 * s, 17.0 * s, Rgba::rgb(253, 230, 138), AMBER_BRIGHT, Rgba::rgb(180, 83, 9));
            c.fill_polygon(&[(x, y - 42.0 * s), (x - 9.0 * s, y - 30.0 * s), (x, y - 18.0 * s), (x + 9.0 * s, y - 30.0 * s)], Rgba::rgb(125, 211, 252));
            c.stroke_polygon(&[(x, y - 42.0 * s), (x - 9.0 * s, y - 30.0 * s), (x, y - 18.0 * s), (x + 9.0 * s, y - 30.0 * s)], 1.5 * s, WHITE);
            map_tree(c, x - 60.0 * s, y + 8.0 * s, 0.96 * s, t_dark, t_hi);
            map_tree(c, x + 58.0 * s, y + 6.0 * s, 0.92 * s, t_dark, t_hi);
        }
        4 => {
            map_box3d(c, x - 34.0 * s, y - 48.0 * s, 28.0 * s, 18.0 * s, 48.0 * s, WHITE, Rgba::rgb(226, 232, 240), Rgba::rgb(148, 163, 184));
            map_box3d(c, x + 4.0 * s, y - 64.0 * s, 30.0 * s, 18.0 * s, 64.0 * s, Rgba::rgb(147, 197, 253), Rgba::rgb(59, 130, 246), Rgba::rgb(29, 78, 216));
            c.fill_rounded_rect(x + 13.0 * s, y - 48.0 * s, 9.0 * s, 13.0 * s, 2.0 * s, Rgba::rgb(30, 58, 138));
            c.fill_rounded_rect(x + 13.0 * s, y - 26.0 * s, 9.0 * s, 13.0 * s, 2.0 * s, Rgba::rgb(30, 58, 138));
            map_tree(c, x - 58.0 * s, y + 5.0 * s, 0.92 * s, BLUE_DARK, Rgba::rgb(96, 165, 250));
        }
        5 => {
            c.stroke_ellipse(x, y - 2.0 * s, 46.0 * s, 18.0 * s, 2.5 * s, Rgba::new(255, 255, 255, 165));
            let pts = [(-38.0, -8.0), (-22.0, -28.0), (0.0, -36.0), (22.0, -28.0), (38.0, -8.0)];
            for w_pair in pts.windows(2) {
                c.draw_line(x + w_pair[0].0 * s, y + w_pair[0].1 * s, x + w_pair[1].0 * s, y + w_pair[1].1 * s, 3.0 * s, Rgba::rgb(191, 219, 254));
            }
            for (ox, oy) in pts {
                c.fill_circle(x + ox * s, y + oy * s, 7.2 * s, Rgba::rgb(252, 211, 77));
                c.stroke_circle(x + ox * s, y + oy * s, 7.2 * s, 1.5 * s, Rgba::rgb(180, 83, 9));
            }
        }
        6 => {
            c.fill_polygon(&[(x - 28.0 * s, y - 60.0 * s), (x - 50.0 * s, y - 2.0 * s), (x - 6.0 * s, y - 2.0 * s)], WHITE);
            c.fill_polygon(&[(x - 28.0 * s, y - 60.0 * s), (x - 6.0 * s, y - 2.0 * s), (x - 28.0 * s, y + 4.0 * s)], Rgba::rgb(203, 213, 225));
            c.fill_polygon(&[(x + 20.0 * s, y - 44.0 * s), (x, y), (x + 40.0 * s, y)], Rgba::rgb(253, 230, 138));
            c.fill_polygon(&[(x + 20.0 * s, y - 44.0 * s), (x + 40.0 * s, y), (x + 20.0 * s, y + 4.0 * s)], AMBER);
            map_waterfall(c, x + 28.0 * s, y + 28.0 * s, 40.0 * s, 11.0 * s);
        }
        7 => {
            c.fill_rounded_rect(x - 36.0 * s, y - 24.0 * s, 72.0 * s, 26.0 * s, 3.0 * s, Rgba::rgb(226, 232, 240));
            c.fill_rounded_rect(x - 36.0 * s, y - 24.0 * s, 38.0 * s, 26.0 * s, 3.0 * s, WHITE);
            c.fill_ellipse(x, y - 24.0 * s, 29.0 * s, 28.0 * s, Rgba::rgb(59, 130, 246));
            c.fill_ellipse(x - 6.0 * s, y - 30.0 * s, 15.0 * s, 13.0 * s, Rgba::rgb(96, 165, 250));
            c.fill_circle(x, y - 55.0 * s, 6.0 * s, AMBER_BRIGHT);
        }
        8 => {
            c.fill_polygon(&[(x, y - 62.0 * s), (x - 28.0 * s, y - 5.0 * s), (x, y + 6.0 * s)], Rgba::rgb(221, 214, 254));
            c.fill_polygon(&[(x, y - 62.0 * s), (x + 28.0 * s, y - 5.0 * s), (x, y + 6.0 * s)], VIOLET);
            c.stroke_ellipse(x, y - 30.0 * s, 46.0 * s, 15.0 * s, 5.2 * s, Rgba::rgb(252, 211, 77));
        }
        9 => {
            c.fill_rounded_rect(x - 38.0 * s, y - 24.0 * s, 76.0 * s, 26.0 * s, 3.0 * s, WHITE);
            c.fill_rounded_rect(x + 2.0 * s, y - 24.0 * s, 36.0 * s, 26.0 * s, 3.0 * s, Rgba::rgb(226, 232, 240));
            c.fill_polygon(&[(x, y - 68.0 * s), (x - 36.0 * s, y - 26.0 * s), (x, y - 18.0 * s)], Rgba::rgb(254, 240, 138));
            c.fill_polygon(&[(x, y - 68.0 * s), (x + 36.0 * s, y - 26.0 * s), (x, y - 18.0 * s)], AMBER);
        }
        10 => {
            c.fill_rounded_rect(x - 30.0 * s, y - 22.0 * s, 60.0 * s, 24.0 * s, 3.0 * s, WHITE);
            c.fill_rounded_rect(x, y - 22.0 * s, 30.0 * s, 24.0 * s, 3.0 * s, Rgba::rgb(203, 213, 225));
            c.fill_ellipse(x, y - 22.0 * s, 28.0 * s, 28.0 * s, AMBER_BRIGHT);
            c.fill_ellipse(x - 6.0 * s, y - 28.0 * s, 15.0 * s, 13.0 * s, Rgba::rgb(253, 230, 138));
        }
        _ => {
            // Grand starlight spire beacon for Bridge Island #11
            c.fill_rounded_rect(x - 22.0 * s, y - 68.0 * s, 22.0 * s, 70.0 * s, 3.0 * s, WHITE);
            c.fill_rounded_rect(x, y - 68.0 * s, 22.0 * s, 70.0 * s, 3.0 * s, Rgba::rgb(203, 213, 225));
            c.fill_polygon(&[(x, y - 110.0 * s), (x - 26.0 * s, y - 66.0 * s), (x, y - 60.0 * s)], Rgba::rgb(254, 240, 138));
            c.fill_polygon(&[(x, y - 110.0 * s), (x + 26.0 * s, y - 66.0 * s), (x, y - 60.0 * s)], AMBER);
            c.fill_radial_glow(x, y - 112.0 * s, 28.0 * s, 28.0 * s, Rgba::new(255, 252, 220, 250), Some((0.45, Rgba::new(253, 224, 71, 120))));
        }
    }
}

pub fn render_archipelago_map(c: &mut Canvas2D, grade: GradeStage, selected_island: usize) {
    let s = c.w as f32 / 1568.0;
    let hz = 186.0 * s;

    // 1. Rich Sunlit Sky Gradient
    c.fill_rect_grad_stops_v(
        0.0,
        0.0,
        c.w as f32,
        hz + 10.0 * s,
        &[
            (0.0, Rgba::rgb(92, 180, 235)),
            (0.45, Rgba::rgb(158, 217, 247)),
            (0.82, Rgba::rgb(220, 242, 253)),
            (1.0, Rgba::rgb(254, 247, 228)),
        ],
    );

    // Warm sun halo upper-left
    c.fill_radial_glow(
        330.0 * s,
        122.0 * s,
        360.0 * s,
        290.0 * s,
        Rgba::new(255, 253, 232, 235),
        Some((0.28, Rgba::new(255, 244, 198, 125))),
    );

    // Soft diagonal volumetric sunbeams
    for i in 0..4 {
        let bx = (210.0 + i as f32 * 115.0) * s;
        c.fill_polygon(
            &[
                (bx, 0.0),
                (bx + 76.0 * s, 0.0),
                (bx + 290.0 * s, 460.0 * s),
                (bx + 150.0 * s, 460.0 * s),
            ],
            Rgba::new(255, 250, 218, 30),
        );
    }

    // Soft cumulus horizon clouds
    map_cloud(c, 130.0 * s, 146.0 * s, 1.15 * s, 224);
    map_cloud(c, 515.0 * s, 134.0 * s, 1.25 * s, 234);
    map_cloud(c, 895.0 * s, 142.0 * s, 1.12 * s, 224);
    map_cloud(c, 1140.0 * s, 152.0 * s, 0.86 * s, 184);
    map_cloud(c, 760.0 * s, 160.0 * s, 0.68 * s, 158);

    // Distant misty coastal silhouettes
    for (cx, rw, rh, col) in [
        (190.0, 110.0, 26.0, Rgba::new(138, 198, 224, 128)),
        (735.0, 140.0, 32.0, Rgba::new(128, 190, 220, 112)),
        (995.0, 95.0, 22.0, Rgba::new(148, 200, 224, 102)),
    ] {
        c.fill_ellipse(cx * s, hz + 3.0 * s, rw * s, rh * s, col);
    }

    // Gliding seagulls
    map_gull(c, 270.0 * s, 108.0 * s, 0.85 * s);
    map_gull(c, 292.0 * s, 118.0 * s, 0.65 * s);
    map_gull(c, 632.0 * s, 110.0 * s, 0.78 * s);
    map_gull(c, 656.0 * s, 100.0 * s, 0.58 * s);

    // 2. Luminous Mediterranean Ocean
    c.fill_rect_grad_stops_v(
        0.0,
        hz,
        c.w as f32,
        c.h as f32 - hz,
        &[
            (0.0, Rgba::rgb(98, 204, 227)),
            (0.14, Rgba::rgb(54, 173, 207)),
            (0.46, Rgba::rgb(30, 134, 182)),
            (0.80, Rgba::rgb(18, 100, 148)),
            (1.0, Rgba::rgb(12, 76, 120)),
        ],
    );

    // Horizon sun shimmer
    c.fill_radial_glow(
        340.0 * s,
        hz + 100.0 * s,
        420.0 * s,
        220.0 * s,
        Rgba::new(255, 250, 212, 92),
        Some((0.35, Rgba::new(130, 232, 245, 38))),
    );

    // Deterministic gentle ripples & sunlit glints
    let mut rng: u32 = 23;
    let mut next_r = || {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (rng as f32) / (u32::MAX as f32)
    };
    for _ in 0..86 {
        let wy = hz + (14.0 + next_r().powf(1.28) * (534.0 - 22.0)) * s;
        let depth = (wy - hz) / (c.h as f32 - hz).max(1.0);
        let wx = next_r() * 1100.0 * s;
        let wlen = (24.0 + depth * 70.0 + next_r() * 34.0) * s;
        let is_glint = (wx / s - 340.0).abs() < 230.0 && wy / s < 360.0 && next_r() > 0.45;
        let col = if is_glint {
            Rgba::new(255, 248, 200, (66.0 + next_r() * 76.0) as u8)
        } else {
            Rgba::new(195, 244, 255, (20.0 + next_r() * 28.0) as u8)
        };
        c.draw_quad_bezier((wx, wy), (wx + wlen * 0.5, wy - (1.8 + depth * 2.5) * s), (wx + wlen, wy), (if is_glint { 2.0 } else { 1.3 + depth * 1.4 }) * s, col, false);
    }
    for _ in 0..18 {
        let gx = (150.0 + next_r() * 380.0) * s;
        let gy = hz + (12.0 + next_r() * 130.0) * s;
        let r = (2.0 + next_r() * 3.0) * s;
        c.fill_ellipse(gx, gy, r * 2.1, r * 0.55, Rgba::new(255, 253, 224, (102.0 + next_r() * 112.0) as u8));
    }

    // Two tiny distant sailboats
    map_sailboat(c, 612.0 * s, 240.0 * s, 0.85 * s, Rgba::rgb(244, 63, 94));
    map_sailboat(c, 990.0 * s, 560.0 * s, 0.92 * s, Rgba::rgb(59, 130, 246));

    // 3. Layout Islands for Active Grade
    let slots = grade_map_layout(grade);
    for isl in &slots {
        let ix = isl.x * s;
        let iy = isl.y * s;
        let ir = isl.r * s;
        let ih = isl.h * s;
        let sh_y = iy + ih + 10.0 * s;
        c.fill_radial_glow(ix, sh_y, ir * 1.56, ir * 0.65, Rgba::new(94, 242, 236, 174), Some((0.42, Rgba::new(60, 214, 224, 86))));
        c.stroke_ellipse(ix, sh_y - 2.0 * s, ir * 1.04, ir * 0.43, 2.5 * s, Rgba::new(244, 253, 255, 184));
        c.stroke_ellipse(ix, sh_y, ir * 1.24, ir * 0.51, 1.5 * s, Rgba::new(218, 250, 255, 82));
        if isl.island_id == selected_island {
            c.fill_radial_glow(ix, sh_y - 12.0 * s, ir * 1.72, ir * 0.74, Rgba::new(255, 222, 110, 148), Some((0.55, Rgba::new(251, 191, 36, 46))));
        }
    }

    // 4. Glowing Golden-Pearl Sailing Route connecting grade islands in order
    if slots.len() >= 2 {
        for pair in slots.windows(2) {
            let a = (pair[0].x * s, pair[0].y * s + 4.0 * s);
            let b = (pair[1].x * s, pair[1].y * s + 4.0 * s);
            let mid_x = (a.0 + b.0) * 0.5;
            let dip = if pair[0].y < pair[1].y { -22.0 } else { 36.0 };
            let ctrl = (mid_x, (a.1 + b.1) * 0.5 + dip * s);
            c.draw_quad_bezier(a, ctrl, b, 15.0 * s, Rgba::new(255, 232, 148, 72), false);
            c.draw_quad_bezier(a, ctrl, b, 6.2 * s, Rgba::rgb(255, 245, 196), true);
            for t in [0.32f32, 0.68] {
                let it = 1.0 - t;
                let bx = it * it * a.0 + 2.0 * it * t * ctrl.0 + t * t * b.0;
                let by = it * it * a.1 + 2.0 * it * t * ctrl.1 + t * t * b.1;
                c.fill_circle(bx, by, 4.4 * s, Rgba::rgb(253, 224, 71));
                c.stroke_circle(bx, by, 4.4 * s, 1.5 * s, WHITE);
            }
        }
    }

    // 5. Render Sculpted Multi-Tier Storybook Islands Back-to-Front
    let (top_col, top_hi) = match grade {
        GradeStage::Grade3 => (Rgba::rgb(48, 190, 130), Rgba::rgb(75, 224, 158)),
        GradeStage::Grade4 => (Rgba::rgb(68, 142, 228), Rgba::rgb(112, 178, 245)),
        GradeStage::Grade5 => (Rgba::rgb(88, 104, 218), Rgba::rgb(130, 144, 238)),
        GradeStage::Grade6 => (Rgba::rgb(232, 168, 42), Rgba::rgb(250, 206, 98)),
        GradeStage::Bridge => (Rgba::rgb(132, 92, 216), Rgba::rgb(172, 134, 240)),
    };
    let mut sorted = slots;
    sorted.sort_by(|a, b| a.y.total_cmp(&b.y));
    for isl in sorted {
        let ix = isl.x * s;
        let iy = isl.y * s;
        let ir = isl.r * s;
        let ih = isl.h * s;
        let top = hex_pts(ix, iy, ir, 0.43);
        let rim = hex_pts(ix, iy + 13.0 * s, ir * 0.99, 0.43);
        let mid = hex_pts(ix, iy + ih * 0.56, ir * 0.86, 0.40);
        let base = hex_pts(ix, iy + ih, ir * 0.68, 0.36);

        if isl.island_id == selected_island {
            c.stroke_ellipse(ix, iy + 4.0 * s, ir * 1.22, ir * 0.54, 9.5 * s, Rgba::new(255, 224, 102, 140));
            c.stroke_ellipse(ix, iy + 4.0 * s, ir * 1.22, ir * 0.54, 4.2 * s, Rgba::rgb(251, 191, 36));
            c.stroke_ellipse(ix, iy + 4.0 * s, ir * 1.22, ir * 0.54, 1.5 * s, Rgba::rgb(255, 253, 240));
        }
        // Lower terracotta cliff tier
        c.fill_polygon(&[mid[0], mid[1], base[1], base[0]], Rgba::rgb(152, 113, 79));
        c.fill_polygon(&[mid[1], mid[2], base[2], base[1]], Rgba::rgb(126, 94, 67));
        c.fill_polygon(&[mid[2], mid[3], base[3], base[2]], Rgba::rgb(184, 141, 100));
        // Upper warm limestone tier
        c.fill_polygon(&[rim[0], rim[1], mid[1], mid[0]], Rgba::rgb(185, 146, 104));
        c.fill_polygon(&[rim[1], rim[2], mid[2], mid[1]], Rgba::rgb(160, 124, 87));
        c.fill_polygon(&[rim[2], rim[3], mid[3], mid[2]], Rgba::rgb(217, 182, 138));
        // Creamy sandy bevel ledge
        c.fill_polygon(&[top[0], top[1], rim[1], rim[0]], Rgba::rgb(229, 209, 178));
        c.fill_polygon(&[top[1], top[2], rim[2], rim[1]], Rgba::rgb(243, 228, 197));
        c.fill_polygon(&[top[2], top[3], rim[3], rim[2]], Rgba::rgb(251, 242, 222));
        // Sunlit grade-colored terrace top
        c.fill_polygon(&top, top_col);
        c.fill_polygon(&hex_pts(ix - 1.0 * s, iy - 2.0 * s, ir * 0.72, 0.40), top_hi);
        c.stroke_polygon(&top, 1.4 * s, Rgba::new(255, 255, 255, 140));

        map_landmark(c, isl.island_id, ix, iy, s * (isl.r / 100.0).clamp(0.92, 1.16));
    }
}

pub fn render_map_hero_banner(c: &mut Canvas2D, grade: GradeStage) {
    let (c0, c1, c2) = match grade {
        GradeStage::Grade3 => (Rgba::rgb(23, 186, 132), Rgba::rgb(11, 150, 107), Rgba::rgb(11, 127, 110)),
        GradeStage::Grade4 => (Rgba::rgb(59, 130, 246), Rgba::rgb(37, 99, 235), Rgba::rgb(29, 78, 216)),
        GradeStage::Grade5 => (Rgba::rgb(99, 102, 241), Rgba::rgb(79, 70, 229), Rgba::rgb(67, 56, 202)),
        GradeStage::Grade6 => (Rgba::rgb(245, 158, 11), Rgba::rgb(217, 119, 6), Rgba::rgb(180, 83, 9)),
        GradeStage::Bridge => (Rgba::rgb(139, 92, 246), Rgba::rgb(124, 58, 237), Rgba::rgb(109, 40, 217)),
    };
    c.fill_rect_diag_grad(c0, c1, c2);
    // Subtle translucent geometric compass/triangle watermark on right
    let wm = Rgba::new(255, 255, 255, 42);
    c.stroke_circle(431.0, 52.0, 62.0, 2.5, wm);
    c.stroke_circle(431.0, 52.0, 42.0, 1.8, wm);
    c.stroke_polygon(&[(431.0, 0.0), (474.0, 74.0), (388.0, 74.0)], 2.5, wm);
    c.stroke_polygon(&[(321.0, 102.0), (366.0, 22.0), (411.0, 102.0)], 2.0, wm);
    c.fill_circle(431.0, 52.0, 5.0, wm);
    // Subtle darker bottom lip
    c.fill_rect_grad_stops_v(0.0, c.h as f32 - 3.0, c.w as f32, 3.0, &[(0.0, Rgba::new(0, 0, 0, 45)), (1.0, Rgba::new(0, 0, 0, 65))]);
}

pub fn render_map_preview(
    c: &mut Canvas2D,
    def: &LessonDef,
    prob: &GeneratedProblem,
) -> Vec<CanvasLabel> {
    if def.visual_kind != VisualKind::PerimeterShift {
        let mut labels = render_model(c, def, prob, 0.78, false, true);
        labels.retain(|l| l.x >= 12.0 && l.x <= c.w as f32 - 12.0 && l.y >= 12.0 && l.y <= c.h as f32 - 12.0);
        return labels;
    }

    // Exact V4 3D Geometric Teaching-Aid (立体几何教具风) — zero grass/flowers!
    let mut labels = Vec::new();
    c.fill_rect_grad_stops_v(
        0.0,
        0.0,
        c.w as f32,
        c.h as f32,
        &[
            (0.0, Rgba::rgb(248, 251, 255)),
            (1.0, Rgba::rgb(238, 244, 250)),
        ],
    );

    let ox = 130.0f32;
    let oy = 24.0f32;
    let cell = 11.0f32;
    let cols = 12usize;
    let rows = 8usize;
    let bw = cols as f32 * cell; // 132
    let bh = rows as f32 * cell; // 88

    // Soft tabletop shadow under 12x8 acrylic board
    c.fill_rounded_rect(ox + 2.0, oy + 5.0, bw, bh, 4.0, Rgba::new(15, 42, 74, 26));
    // White recessed cutout base & sky-blue dashed frame
    c.fill_rounded_rect(ox, oy, bw, bh, 2.5, WHITE);
    c.stroke_dashed_rect(ox, oy, bw, bh, 1.6, Rgba::rgb(56, 189, 248), 4.5, 3.5);

    // 12×8 beveled amber acrylic unit tiles + clean empty square cells
    for r in 0..rows {
        for col in 0..cols {
            let x = ox + col as f32 * cell;
            let y = oy + r as f32 * cell;
            let filled = (col < 5) || (col < 9 && r >= 3) || (r >= 5);
            if filled {
                c.fill_rounded_rect_grad_v(
                    x + 0.5,
                    y + 0.5,
                    cell - 1.0,
                    cell - 1.0,
                    1.6,
                    Rgba::rgb(253, 230, 138),
                    Rgba::rgb(245, 185, 58),
                );
                c.stroke_rounded_rect(x + 0.5, y + 0.5, cell - 1.0, cell - 1.0, 1.6, 0.7, Rgba::new(217, 119, 6, 86));
                c.draw_line(x + 1.8, y + 1.6, x + cell - 2.2, y + 1.6, 0.9, Rgba::new(255, 255, 255, 158));
            } else {
                c.fill_rounded_rect(x + 0.5, y + 0.5, cell - 1.0, cell - 1.0, 1.0, Rgba::new(224, 242, 254, 68));
                c.stroke_rounded_rect(x + 0.5, y + 0.5, cell - 1.0, cell - 1.0, 1.0, 0.6, Rgba::new(148, 163, 184, 82));
            }
        }
    }

    // Solid 3D extruded amber acrylic bottom lip (depth=4px)
    c.fill_rounded_rect(ox, oy + bh, bw, 4.0, 1.5, Rgba::rgb(201, 127, 13));

    // Left vertical graduated ivory-acrylic ruler (0..8)
    c.fill_rounded_rect(98.0, 24.0, 21.0, 92.0, 4.0, Rgba::new(15, 23, 42, 28));
    c.fill_rounded_rect_grad_v(97.0, 22.0, 21.0, 92.0, 4.0, WHITE, Rgba::rgb(237, 231, 217));
    c.stroke_rounded_rect(97.0, 22.0, 21.0, 92.0, 4.0, 1.2, Rgba::rgb(199, 191, 176));
    for i in 0..=8 {
        let ty = oy + i as f32 * cell;
        let major = i == 0 || i == 4 || i == 8;
        c.draw_line(if major { 110.0 } else { 113.0 }, ty, 118.0, ty, if major { 1.3 } else { 0.9 }, if major { Rgba::rgb(71, 85, 105) } else { Rgba::rgb(140, 133, 119) });
    }
    labels.push(CanvasLabel::plain("8", 104.0, oy + 0.0, 7.6, Rgba::rgb(71, 85, 105), LabelAlign::Center));
    labels.push(CanvasLabel::plain("4", 104.0, oy + 4.0 * cell, 7.6, Rgba::rgb(71, 85, 105), LabelAlign::Center));
    labels.push(CanvasLabel::plain("0", 104.0, oy + 8.0 * cell, 7.6, Rgba::rgb(71, 85, 105), LabelAlign::Center));

    // Bottom horizontal graduated ivory-acrylic ruler (0..12)
    c.fill_rounded_rect(129.0, 122.0, 136.0, 19.0, 4.0, Rgba::new(15, 23, 42, 28));
    c.fill_rounded_rect_grad_v(128.0, 120.0, 136.0, 19.0, 4.0, WHITE, Rgba::rgb(237, 231, 217));
    c.stroke_rounded_rect(128.0, 120.0, 136.0, 19.0, 4.0, 1.2, Rgba::rgb(199, 191, 176));
    for i in 0..=12 {
        let tx = ox + i as f32 * cell;
        let major = i == 0 || i == 6 || i == 12;
        c.draw_line(tx, 120.0, tx, if major { 127.5 } else { 124.5 }, if major { 1.3 } else { 0.9 }, if major { Rgba::rgb(71, 85, 105) } else { Rgba::rgb(140, 133, 119) });
    }
    labels.push(CanvasLabel::plain("0", ox, 132.5, 7.6, Rgba::rgb(71, 85, 105), LabelAlign::Center));
    labels.push(CanvasLabel::plain("6", ox + 6.0 * cell, 132.5, 7.6, Rgba::rgb(71, 85, 105), LabelAlign::Center));
    labels.push(CanvasLabel::plain("12", ox + 12.0 * cell, 132.5, 7.6, Rgba::rgb(71, 85, 105), LabelAlign::Center));

    // Ghost dotted original recessed staircase steps
    let ghost = Rgba::new(51, 65, 85, 92);
    c.draw_dashed_line(185.0, 24.0, 185.0, 57.0, 1.4, ghost, 3.0, 2.5);
    c.draw_dashed_line(185.0, 57.0, 229.0, 57.0, 1.4, ghost, 3.0, 2.5);
    c.draw_dashed_line(229.0, 57.0, 229.0, 79.0, 1.4, ghost, 3.0, 2.5);
    c.draw_dashed_line(229.0, 79.0, 262.0, 79.0, 1.4, ghost, 3.0, 2.5);

    // Fixed Cobalt-Blue 3D Acrylic Rods
    c.fill_rounded_rect_grad_v(127.0, 21.5, 5.5, 93.0, 2.75, Rgba::rgb(96, 165, 250), BLUE);
    c.fill_rounded_rect_grad_v(127.0, 109.5, 138.0, 5.5, 2.75, Rgba::rgb(96, 165, 250), BLUE);
    c.fill_rounded_rect_grad_v(127.0, 21.5, 60.5, 5.5, 2.75, Rgba::rgb(96, 165, 250), BLUE);
    c.fill_rounded_rect_grad_v(259.5, 76.5, 5.5, 38.0, 2.75, Rgba::rgb(96, 165, 250), BLUE);
    c.draw_line(129.2, 24.0, 129.2, 112.0, 1.0, Rgba::new(255, 255, 255, 165));
    c.draw_line(129.5, 111.4, 262.5, 111.4, 1.0, Rgba::new(255, 255, 255, 165));
    c.draw_right_angle(133.0, 109.5, 1.0, -1.0, 6.5, BLUE_DARK);

    // Upward emerald motion arrows
    c.draw_dashed_arrow(207.0, 54.0, 207.0, 34.0, 2.0, 7.5, EMERALD, 2.5, 2.0);
    c.draw_dashed_arrow(245.5, 76.0, 245.5, 34.0, 2.0, 7.5, EMERALD, 2.5, 2.0);
    // Rightward coral motion arrows
    c.draw_dashed_arrow(188.0, 40.5, 256.0, 40.5, 2.0, 7.5, CORAL, 2.5, 2.0);
    c.draw_dashed_arrow(232.0, 68.0, 256.0, 68.0, 2.0, 7.5, CORAL, 2.5, 2.0);

    // 2 Glowing 3D-Beveled Emerald-Jade Sliding Bars (flush at top)
    c.fill_rounded_rect(186.0, 22.8, 42.0, 6.2, 3.1, Rgba::new(15, 23, 42, 36));
    c.fill_rounded_rect_grad_v(186.0, 21.0, 42.0, 6.2, 3.1, Rgba::rgb(110, 231, 183), EMERALD);
    c.stroke_rounded_rect(186.0, 21.0, 42.0, 6.2, 3.1, 0.6, Rgba::rgb(4, 120, 87));
    c.draw_line(189.0, 22.8, 225.0, 22.8, 1.2, Rgba::new(255, 255, 255, 184));

    c.fill_rounded_rect(230.0, 22.8, 32.0, 6.2, 3.1, Rgba::new(15, 23, 42, 36));
    c.fill_rounded_rect_grad_v(230.0, 21.0, 32.0, 6.2, 3.1, Rgba::rgb(110, 231, 183), EMERALD);
    c.stroke_rounded_rect(230.0, 21.0, 32.0, 6.2, 3.1, 0.6, Rgba::rgb(4, 120, 87));
    c.draw_line(233.0, 22.8, 259.0, 22.8, 1.2, Rgba::new(255, 255, 255, 184));

    // 2 Glowing 3D-Beveled Coral-Red Sliding Bars (flush at right)
    c.fill_rounded_rect(259.0, 26.0, 6.2, 31.5, 3.1, Rgba::new(15, 23, 42, 36));
    c.fill_rounded_rect_grad_v(259.0, 24.5, 6.2, 31.5, 3.1, Rgba::rgb(253, 164, 175), CORAL);
    c.stroke_rounded_rect(259.0, 24.5, 6.2, 31.5, 3.1, 0.6, Rgba::rgb(159, 18, 57));
    c.draw_line(260.9, 27.5, 260.9, 53.0, 1.2, Rgba::new(255, 255, 255, 176));

    c.fill_rounded_rect(259.0, 59.0, 6.2, 20.5, 3.1, Rgba::new(15, 23, 42, 36));
    c.fill_rounded_rect_grad_v(259.0, 57.5, 6.2, 20.5, 3.1, Rgba::rgb(253, 164, 175), CORAL);
    c.stroke_rounded_rect(259.0, 57.5, 6.2, 20.5, 3.1, 0.6, Rgba::rgb(159, 18, 57));
    c.draw_line(260.9, 60.5, 260.9, 75.0, 1.2, Rgba::new(255, 255, 255, 176));

    let pw = prob.visual_params[0].max(8);
    let ph = prob.visual_params[1].max(6);
    labels.push(CanvasLabel::pill(format!("高 {ph}"), 55.0, 68.0, 12.6, BLUE_DARK, WHITE, Rgba::rgb(96, 165, 250)));
    labels.push(CanvasLabel::pill(format!("底 {pw}"), 312.0, 128.0, 12.4, BLUE_DARK, WHITE, Rgba::rgb(96, 165, 250)));
    labels.push(CanvasLabel::pill("绿条上推", 224.0, 10.5, 11.2, Rgba::rgb(4, 120, 87), EMERALD_SOFT, Rgba::rgb(52, 211, 153)));
    labels.push(CanvasLabel::pill("红条右推", 322.0, 54.0, 12.2, Rgba::rgb(190, 18, 60), CORAL_SOFT, Rgba::rgb(251, 113, 133)));
    labels
}

// =========================================================================
// V5 Living Picture-Book Characters & Interactive Stage Renderers
// =========================================================================

pub const V5_BLUE: Rgba = Rgba::rgb(45, 140, 255);
pub const V5_BLUE_LIP: Rgba = Rgba::rgb(24, 96, 198);
pub const V5_BLUE_SOFT: Rgba = Rgba::rgb(232, 244, 255);
pub const V5_EMERALD: Rgba = Rgba::rgb(20, 184, 122);
pub const V5_EMERALD_LIP: Rgba = Rgba::rgb(12, 132, 86);
pub const V5_EMERALD_SOFT: Rgba = Rgba::rgb(228, 251, 240);
pub const V5_AMBER: Rgba = Rgba::rgb(255, 174, 26);
pub const V5_AMBER_LIGHT: Rgba = Rgba::rgb(255, 206, 86);
pub const V5_AMBER_LIP: Rgba = Rgba::rgb(208, 124, 8);
pub const V5_AMBER_SOFT: Rgba = Rgba::rgb(255, 246, 218);
pub const V5_AMBER_TEXT: Rgba = Rgba::rgb(146, 72, 6);
pub const V5_CORAL: Rgba = Rgba::rgb(255, 90, 110);
pub const V5_CORAL_LIP: Rgba = Rgba::rgb(198, 48, 72);
pub const V5_CORAL_SOFT: Rgba = Rgba::rgb(255, 234, 238);
pub const V5_WOOD_LIGHT: Rgba = Rgba::rgb(224, 172, 112);
pub const V5_WOOD_MID: Rgba = Rgba::rgb(186, 126, 70);
pub const V5_WOOD_DARK: Rgba = Rgba::rgb(138, 86, 42);
pub const V5_INK: Rgba = Rgba::rgb(30, 44, 68);

pub struct ModelRenderCtx<'a> {
    pub prog: f32,
    pub clock: f32,
    pub alt: bool,
    pub mini: bool,
    pub transparent_bg: bool,
    pub hide_answer: bool,
    pub seat_is_chick: &'a [bool; 12],
    pub seat_pop_idx: Option<usize>,
    pub seat_pop_timer: f32,
    pub seat_pop_delta: i32,
    pub dog_run_t: f32,
}

fn fill_star_shape(c: &mut Canvas2D, cx: f32, cy: f32, r_out: f32, r_in: f32, fill: Rgba, outline: Option<(Rgba, f32)>) {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let ang = -PI * 0.5 + i as f32 * PI / 5.0;
        let r = if i % 2 == 0 { r_out } else { r_in };
        pts.push((cx + r * ang.cos(), cy + r * ang.sin()));
    }
    c.fill_polygon(&pts, fill);
    if let Some((oc, ow)) = outline {
        c.stroke_polygon(&pts, ow, oc);
    }
}

fn draw_flower(c: &mut Canvas2D, cx: f32, cy: f32, sc: f32, petal: Rgba) {
    for i in 0..5 {
        let ang = i as f32 * 2.0 * PI / 5.0 - PI * 0.5;
        c.fill_circle(cx + 6.5 * sc * ang.cos(), cy + 6.5 * sc * ang.sin(), 4.5 * sc, petal);
    }
    c.fill_circle(cx, cy, 4.0 * sc, Rgba::rgb(255, 148, 42));
}

fn draw_carrot(c: &mut Canvas2D, cx: f32, cy: f32, sc: f32) {
    c.fill_polygon(&[(cx, cy - 10.0 * sc), (cx - 7.0 * sc, cy - 22.0 * sc), (cx - 2.0 * sc, cy - 14.0 * sc)], Rgba::rgb(44, 178, 76));
    c.fill_polygon(&[(cx, cy - 10.0 * sc), (cx, cy - 24.0 * sc), (cx + 4.0 * sc, cy - 12.0 * sc)], Rgba::rgb(66, 200, 96));
    c.fill_polygon(&[(cx, cy - 10.0 * sc), (cx + 8.0 * sc, cy - 21.0 * sc), (cx + 2.0 * sc, cy - 12.0 * sc)], Rgba::rgb(44, 178, 76));
    let body = [(cx - 7.0 * sc, cy - 9.0 * sc), (cx + 7.0 * sc, cy - 9.0 * sc), (cx + 1.0 * sc, cy + 12.0 * sc)];
    c.fill_polygon(&body, Rgba::rgb(255, 128, 36));
    c.stroke_polygon(&body, 1.5 * sc, Rgba::rgb(218, 92, 18));
    c.draw_line(cx - 3.5 * sc, cy - 2.0 * sc, cx + 1.5 * sc, cy - 2.0 * sc, 1.4 * sc, Rgba::rgb(222, 96, 18));
    c.draw_line(cx - 2.0 * sc, cy + 4.0 * sc, cx + 2.0 * sc, cy + 4.0 * sc, 1.4 * sc, Rgba::rgb(222, 96, 18));
}

fn draw_tuft(c: &mut Canvas2D, cx: f32, cy: f32, sc: f32) {
    let col = Rgba::rgb(104, 178, 56);
    c.draw_line(cx - 5.0 * sc, cy + 4.0 * sc, cx - 9.0 * sc, cy - 6.0 * sc, 2.4 * sc, col);
    c.draw_line(cx, cy + 4.0 * sc, cx, cy - 9.0 * sc, 2.4 * sc, col);
    c.draw_line(cx + 5.0 * sc, cy + 4.0 * sc, cx + 9.0 * sc, cy - 5.0 * sc, 2.4 * sc, col);
}

fn draw_bunny(c: &mut Canvas2D, cx: f32, cy: f32, sc: f32, highlighted: bool) {
    c.fill_ellipse(cx, cy + 44.0 * sc, 42.0 * sc, 11.0 * sc, Rgba::new(76, 134, 42, 88));
    if highlighted {
        c.fill_circle(cx, cy + 4.0 * sc, 56.0 * sc, Rgba::new(255, 250, 200, 145));
        c.stroke_circle(cx, cy + 4.0 * sc, 56.0 * sc, 3.6 * sc, V5_AMBER);
    }
    let outline_soft = Rgba::rgb(146, 158, 178);
    // Back 2 legs
    for lx in [-23.0 * sc, 23.0 * sc] {
        c.fill_rounded_rect(cx + lx - 7.0 * sc, cy + 16.0 * sc, 14.0 * sc, 26.0 * sc, 7.0 * sc, Rgba::rgb(232, 236, 244));
        c.stroke_rounded_rect(cx + lx - 7.0 * sc, cy + 16.0 * sc, 14.0 * sc, 26.0 * sc, 7.0 * sc, 1.9 * sc, outline_soft);
        c.fill_ellipse(cx + lx, cy + 41.0 * sc, 9.0 * sc, 5.5 * sc, Rgba::rgb(232, 236, 244));
        c.stroke_ellipse(cx + lx, cy + 41.0 * sc, 9.0 * sc, 5.5 * sc, 1.7 * sc, outline_soft);
    }
    // Tail
    c.fill_circle(cx + 33.0 * sc, cy + 16.0 * sc, 10.0 * sc, WHITE);
    c.stroke_circle(cx + 33.0 * sc, cy + 16.0 * sc, 10.0 * sc, 1.9 * sc, Rgba::rgb(164, 176, 196));
    // Body
    c.fill_ellipse(cx, cy + 12.0 * sc, 31.0 * sc, 24.0 * sc, WHITE);
    c.stroke_ellipse(cx, cy + 12.0 * sc, 31.0 * sc, 24.0 * sc, 2.2 * sc, outline_soft);
    // Front 2 legs (crystal clear!)
    for lx in [-11.0 * sc, 11.0 * sc] {
        c.fill_rounded_rect(cx + lx - 6.5 * sc, cy + 20.0 * sc, 13.0 * sc, 26.0 * sc, 6.5 * sc, WHITE);
        c.stroke_rounded_rect(cx + lx - 6.5 * sc, cy + 20.0 * sc, 13.0 * sc, 26.0 * sc, 6.5 * sc, 2.1 * sc, Rgba::rgb(136, 148, 170));
        c.fill_ellipse(cx + lx, cy + 45.0 * sc, 8.5 * sc, 5.5 * sc, WHITE);
        c.stroke_ellipse(cx + lx, cy + 45.0 * sc, 8.5 * sc, 5.5 * sc, 1.8 * sc, Rgba::rgb(136, 148, 170));
    }
    // Long ears
    for sx in [-1.0f32, 1.0] {
        let ex = cx + sx * 13.0 * sc;
        let ey = cy - 39.0 * sc;
        c.fill_ellipse(ex, ey, 9.5 * sc, 23.0 * sc, WHITE);
        c.stroke_ellipse(ex, ey, 9.5 * sc, 23.0 * sc, 2.1 * sc, outline_soft);
        c.fill_ellipse(ex, ey + 2.0 * sc, 5.2 * sc, 15.0 * sc, Rgba::rgb(255, 192, 206));
    }
    // Head
    c.fill_ellipse(cx, cy - 13.0 * sc, 25.0 * sc, 21.0 * sc, WHITE);
    c.stroke_ellipse(cx, cy - 13.0 * sc, 25.0 * sc, 21.0 * sc, 2.1 * sc, outline_soft);
    // Eyes
    for sx in [-1.0f32, 1.0] {
        c.fill_ellipse(cx + sx * 9.5 * sc, cy - 16.0 * sc, 3.6 * sc, 4.0 * sc, V5_INK);
        c.fill_circle(cx + sx * 8.2 * sc, cy - 17.5 * sc, 1.3 * sc, WHITE);
    }
    // Cheeks & nose
    c.fill_ellipse(cx - 15.0 * sc, cy - 8.0 * sc, 5.2 * sc, 3.2 * sc, Rgba::rgb(255, 188, 200));
    c.fill_ellipse(cx + 15.0 * sc, cy - 8.0 * sc, 5.2 * sc, 3.2 * sc, Rgba::rgb(255, 188, 200));
    c.fill_ellipse(cx, cy - 10.0 * sc, 3.4 * sc, 2.5 * sc, Rgba::rgb(255, 134, 156));
}

fn draw_chick(c: &mut Canvas2D, cx: f32, cy: f32, sc: f32, sparkle: bool) {
    c.fill_ellipse(cx, cy + 44.0 * sc, 32.0 * sc, 9.0 * sc, Rgba::new(76, 134, 42, 88));
    if sparkle {
        fill_star_shape(c, cx, cy + 4.0 * sc, 60.0 * sc, 44.0 * sc, Rgba::new(255, 242, 168, 185), Some((V5_AMBER, 2.5 * sc)));
        for (dx, dy, sr) in [(-46.0f32, -24.0f32, 9.0f32), (48.0, -18.0, 10.0), (42.0, 26.0, 7.0)] {
            fill_star_shape(c, cx + dx * sc, cy + dy * sc, sr * sc, sr * 0.42 * sc, V5_AMBER_LIGHT, Some((WHITE, 1.3 * sc)));
        }
    }
    let leg_col = Rgba::rgb(238, 122, 22);
    for sx in [-1.0f32, 1.0] {
        let lx = cx + sx * 12.0 * sc;
        c.draw_line(lx, cy + 20.0 * sc, lx, cy + 43.0 * sc, 4.6 * sc, leg_col);
        c.draw_line(lx, cy + 43.0 * sc, lx + sx * 7.0 * sc, cy + 45.0 * sc, 3.6 * sc, leg_col);
        c.draw_line(lx, cy + 43.0 * sc, lx - sx * 5.0 * sc, cy + 45.0 * sc, 3.6 * sc, leg_col);
    }
    let body_out = Rgba::rgb(218, 152, 16);
    // Tuft
    c.fill_polygon(&[(cx - 3.0 * sc, cy - 29.0 * sc), (cx - 10.0 * sc, cy - 42.0 * sc), (cx + 1.0 * sc, cy - 32.0 * sc)], Rgba::rgb(255, 214, 58));
    c.fill_polygon(&[(cx + 1.0 * sc, cy - 29.0 * sc), (cx + 8.0 * sc, cy - 41.0 * sc), (cx + 7.0 * sc, cy - 28.0 * sc)], Rgba::rgb(255, 214, 58));
    // Body
    c.fill_ellipse(cx, cy - 2.0 * sc, 29.0 * sc, 28.0 * sc, Rgba::rgb(255, 222, 72));
    c.stroke_ellipse(cx, cy - 2.0 * sc, 29.0 * sc, 28.0 * sc, 2.2 * sc, body_out);
    // Wings
    c.fill_ellipse(cx - 26.0 * sc, cy + 3.0 * sc, 9.0 * sc, 13.0 * sc, Rgba::rgb(255, 200, 42));
    c.stroke_ellipse(cx - 26.0 * sc, cy + 3.0 * sc, 9.0 * sc, 13.0 * sc, 1.7 * sc, body_out);
    c.fill_ellipse(cx + 26.0 * sc, cy + 3.0 * sc, 9.0 * sc, 13.0 * sc, Rgba::rgb(255, 200, 42));
    c.stroke_ellipse(cx + 26.0 * sc, cy + 3.0 * sc, 9.0 * sc, 13.0 * sc, 1.7 * sc, body_out);
    // Eyes
    for sx in [-1.0f32, 1.0] {
        c.fill_ellipse(cx + sx * 10.0 * sc, cy - 8.0 * sc, 3.8 * sc, 4.2 * sc, V5_INK);
        c.fill_circle(cx + sx * 8.6 * sc, cy - 9.5 * sc, 1.3 * sc, WHITE);
    }
    // Cheeks & beak
    c.fill_ellipse(cx - 16.0 * sc, cy + 1.0 * sc, 5.2 * sc, 3.2 * sc, Rgba::rgb(255, 168, 148));
    c.fill_ellipse(cx + 16.0 * sc, cy + 1.0 * sc, 5.2 * sc, 3.2 * sc, Rgba::rgb(255, 168, 148));
    let beak = [(cx - 6.0 * sc, cy - 3.0 * sc), (cx + 6.0 * sc, cy - 3.0 * sc), (cx, cy + 7.0 * sc)];
    c.fill_polygon(&beak, Rgba::rgb(255, 136, 26));
    c.stroke_polygon(&beak, 1.5 * sc, Rgba::rgb(206, 94, 8));
}

fn draw_shiba_puppy(c: &mut Canvas2D, cx: f32, cy: f32, sc: f32) {
    let fur = Rgba::rgb(244, 168, 82);
    let edge = Rgba::rgb(176, 102, 34);
    c.fill_ellipse(cx, cy + 36.0 * sc, 32.0 * sc, 8.5 * sc, Rgba::new(76, 134, 42, 88));
    c.fill_ellipse(cx - 26.0 * sc, cy + 8.0 * sc, 10.0 * sc, 12.0 * sc, fur);
    c.stroke_ellipse(cx - 26.0 * sc, cy + 8.0 * sc, 10.0 * sc, 12.0 * sc, 1.9 * sc, edge);
    for lx in [-14.0 * sc, 8.0 * sc] {
        c.fill_rounded_rect(cx + lx - 5.5 * sc, cy + 18.0 * sc, 11.0 * sc, 19.0 * sc, 5.5 * sc, Rgba::rgb(248, 224, 186));
        c.stroke_rounded_rect(cx + lx - 5.5 * sc, cy + 18.0 * sc, 11.0 * sc, 19.0 * sc, 5.5 * sc, 1.9 * sc, edge);
    }
    c.fill_ellipse(cx - 2.0 * sc, cy + 14.0 * sc, 24.0 * sc, 17.0 * sc, fur);
    c.stroke_ellipse(cx - 2.0 * sc, cy + 14.0 * sc, 24.0 * sc, 17.0 * sc, 2.1 * sc, edge);
    c.draw_line(cx - 10.0 * sc, cy + 2.0 * sc, cx + 16.0 * sc, cy + 5.0 * sc, 5.8 * sc, V5_CORAL);
    c.fill_circle(cx + 11.0 * sc, cy + 9.0 * sc, 5.0 * sc, V5_AMBER_LIGHT);
    c.stroke_circle(cx + 11.0 * sc, cy + 9.0 * sc, 5.0 * sc, 1.5 * sc, V5_AMBER_LIP);
    let e1 = [(cx - 10.0 * sc, cy - 22.0 * sc), (cx - 18.0 * sc, cy - 42.0 * sc), (cx + 2.0 * sc, cy - 28.0 * sc)];
    let e2 = [(cx + 12.0 * sc, cy - 24.0 * sc), (cx + 28.0 * sc, cy - 40.0 * sc), (cx + 24.0 * sc, cy - 16.0 * sc)];
    c.fill_polygon(&e1, fur);
    c.stroke_polygon(&e1, 2.0 * sc, edge);
    c.fill_polygon(&e2, fur);
    c.stroke_polygon(&e2, 2.0 * sc, edge);
    c.fill_ellipse(cx + 8.0 * sc, cy - 12.0 * sc, 23.0 * sc, 20.0 * sc, Rgba::rgb(246, 174, 92));
    c.stroke_ellipse(cx + 8.0 * sc, cy - 12.0 * sc, 23.0 * sc, 20.0 * sc, 2.1 * sc, edge);
    c.fill_ellipse(cx + 11.0 * sc, cy - 5.0 * sc, 17.0 * sc, 12.0 * sc, Rgba::rgb(255, 246, 224));
    c.fill_ellipse(cx + 2.0 * sc, cy - 15.0 * sc, 3.2 * sc, 3.5 * sc, V5_INK);
    c.fill_ellipse(cx + 18.0 * sc, cy - 15.0 * sc, 3.2 * sc, 3.5 * sc, V5_INK);
    c.fill_ellipse(cx + 10.0 * sc, cy - 8.0 * sc, 4.0 * sc, 3.0 * sc, V5_INK);
    c.fill_ellipse(cx + 10.0 * sc, cy + 1.0 * sc, 4.0 * sc, 4.8 * sc, Rgba::rgb(255, 118, 134));
}

fn draw_pointer_hand(c: &mut Canvas2D, x: f32, y: f32, sc: f32) {
    c.fill_rounded_rect(x - 6.0 * sc, y + 6.0 * sc, 20.0 * sc, 42.0 * sc, 10.0 * sc, Rgba::new(30, 44, 68, 52));
    c.fill_rounded_rect(x - 15.0 * sc, y + 26.0 * sc, 42.0 * sc, 34.0 * sc, 14.0 * sc, Rgba::new(30, 44, 68, 52));
    c.fill_rounded_rect(x - 8.0 * sc, y, 16.0 * sc, 38.0 * sc, 8.0 * sc, WHITE);
    c.stroke_rounded_rect(x - 8.0 * sc, y, 16.0 * sc, 38.0 * sc, 8.0 * sc, 2.3 * sc, V5_INK);
    c.fill_rounded_rect(x - 18.0 * sc, y + 20.0 * sc, 40.0 * sc, 32.0 * sc, 13.0 * sc, WHITE);
    c.stroke_rounded_rect(x - 18.0 * sc, y + 20.0 * sc, 40.0 * sc, 32.0 * sc, 13.0 * sc, 2.3 * sc, V5_INK);
    c.fill_ellipse(x - 18.0 * sc, y + 32.0 * sc, 8.0 * sc, 12.0 * sc, WHITE);
    c.stroke_ellipse(x - 18.0 * sc, y + 32.0 * sc, 8.0 * sc, 12.0 * sc, 2.1 * sc, V5_INK);
    c.draw_line(x + 4.0 * sc, y + 22.0 * sc, x + 4.0 * sc, y + 35.0 * sc, 1.8 * sc, Rgba::rgb(186, 198, 214));
    c.draw_line(x + 12.0 * sc, y + 22.0 * sc, x + 12.0 * sc, y + 35.0 * sc, 1.8 * sc, Rgba::rgb(186, 198, 214));
    c.stroke_circle(x, y, 16.0 * sc, 2.4 * sc, V5_AMBER);
    c.stroke_circle(x, y, 25.0 * sc, 1.8 * sc, Rgba::new(255, 174, 26, 150));
}

fn draw_wood_fence_segment(c: &mut Canvas2D, x1: f32, y1: f32, x2: f32, y2: f32, main_col: Rgba, edge_col: Rgba, vertical: bool) {
    let thick = 15.0;
    if vertical {
        let top_y = y1.min(y2);
        let bot_y = y1.max(y2);
        c.fill_rounded_rect(x1 - thick * 0.5, top_y, thick, (bot_y - top_y).max(6.0), 7.0, main_col);
        c.stroke_rounded_rect(x1 - thick * 0.5, top_y, thick, (bot_y - top_y).max(6.0), 7.0, 2.2, edge_col);
        for py in [top_y + 4.0, bot_y - 4.0] {
            c.fill_rounded_rect(x1 - 10.0, py - 10.0, 20.0, 20.0, 6.0, V5_WOOD_LIGHT);
            c.stroke_rounded_rect(x1 - 10.0, py - 10.0, 20.0, 20.0, 6.0, 2.0, edge_col);
        }
    } else {
        let lx = x1.min(x2);
        let rx = x1.max(x2);
        c.fill_rounded_rect(lx, y1 - thick * 0.5, (rx - lx).max(6.0), thick, 7.0, main_col);
        c.stroke_rounded_rect(lx, y1 - thick * 0.5, (rx - lx).max(6.0), thick, 7.0, 2.2, edge_col);
        for px in [lx + 4.0, rx - 4.0] {
            c.fill_rounded_rect(px - 10.0, y1 - 10.0, 20.0, 20.0, 6.0, V5_WOOD_LIGHT);
            c.stroke_rounded_rect(px - 10.0, y1 - 10.0, 20.0, 20.0, 6.0, 2.0, edge_col);
        }
    }
}

fn draw_boat(c: &mut Canvas2D, cx: f32, cy: f32, w: f32, h: f32, is_big: bool) {
    let hull_col = if is_big { V5_BLUE_SOFT } else { V5_EMERALD_SOFT };
    let rim_col = if is_big { V5_BLUE } else { V5_EMERALD };
    let lip_col = if is_big { V5_BLUE_LIP } else { V5_EMERALD_LIP };
    c.fill_ellipse(cx, cy + h * 0.42, w * 0.56, h * 0.24, Rgba::new(14, 122, 168, 62));
    c.stroke_ellipse(cx, cy + h * 0.14, w * 0.58, h * 0.48, 2.2, Rgba::new(255, 255, 255, 165));
    let hw = w * 0.5;
    let hh = h * 0.45;
    let outer = [
        (cx - hw, cy),
        (cx - hw * 0.65, cy - hh),
        (cx + hw * 0.65, cy - hh),
        (cx + hw, cy),
        (cx + hw * 0.65, cy + hh),
        (cx - hw * 0.65, cy + hh),
    ];
    let lip: Vec<(f32, f32)> = outer.iter().map(|&(px, py)| (px, py + 7.0)).collect();
    c.fill_polygon(&lip, lip_col);
    c.fill_polygon(&outer, rim_col);
    c.stroke_polygon(&outer, 2.3, WHITE);
    let inner = [
        (cx - hw * 0.84, cy),
        (cx - hw * 0.56, cy - hh * 0.72),
        (cx + hw * 0.56, cy - hh * 0.72),
        (cx + hw * 0.84, cy),
        (cx + hw * 0.56, cy + hh * 0.72),
        (cx - hw * 0.56, cy + hh * 0.72),
    ];
    c.fill_polygon(&inner, hull_col);
    let seats = if is_big { 6usize } else { 4usize };
    let cols = if is_big { 3usize } else { 2usize };
    let gx = if is_big { 28.0 } else { 34.0 };
    let gy = 21.0;
    for i in 0..seats {
        let ci = i % cols;
        let ri = i / cols;
        let sx = cx + (ci as f32 - (cols as f32 - 1.0) * 0.5) * gx;
        let sy = cy + (ri as f32 - 0.5) * gy;
        c.fill_circle(sx, sy, 9.5, rim_col);
        c.stroke_circle(sx, sy, 9.5, 1.8, WHITE);
        c.fill_circle(sx - 2.5, sy - 2.5, 2.5, Rgba::new(255, 255, 255, 165));
    }
}

pub fn render_owl_portrait(c: &mut Canvas2D, happy: bool) {
    c.resize_clear(Rgba::new(0, 0, 0, 0));
    let cx = c.w as f32 * 0.5;
    let cy = c.h as f32 * 0.54;
    let r = (c.w.min(c.h) as f32) * 0.37;
    c.fill_circle(cx, cy, r * 1.12, Rgba::rgb(255, 240, 200));
    c.stroke_circle(cx, cy, r * 1.12, 2.6, Rgba::rgb(255, 214, 122));
    // Ears
    c.fill_polygon(&[(cx - r * 0.70, cy - r * 0.45), (cx - r * 0.88, cy - r * 0.92), (cx - r * 0.28, cy - r * 0.70)], Rgba::rgb(142, 92, 54));
    c.fill_polygon(&[(cx + r * 0.70, cy - r * 0.45), (cx + r * 0.88, cy - r * 0.92), (cx + r * 0.28, cy - r * 0.70)], Rgba::rgb(142, 92, 54));
    // Body
    c.fill_ellipse(cx, cy + r * 0.08, r * 0.78, r * 0.74, Rgba::rgb(164, 108, 64));
    c.stroke_ellipse(cx, cy + r * 0.08, r * 0.78, r * 0.74, 2.4, Rgba::rgb(112, 68, 36));
    c.fill_ellipse(cx, cy + r * 0.36, r * 0.50, r * 0.38, Rgba::rgb(248, 232, 202));
    c.fill_ellipse(cx - r * 0.68, cy + r * 0.22, r * 0.18, r * 0.34, Rgba::rgb(134, 84, 48));
    c.fill_ellipse(cx + r * 0.68, cy + r * 0.22, r * 0.18, r * 0.34, Rgba::rgb(134, 84, 48));
    // Eyes + round glasses
    let glass = Rgba::rgb(46, 86, 152);
    for sx in [-1.0f32, 1.0] {
        let ex = cx + sx * r * 0.30;
        let ey = cy - r * 0.06;
        c.fill_circle(ex, ey, r * 0.27, WHITE);
        c.stroke_circle(ex, ey, r * 0.27, 1.8, Rgba::rgb(120, 74, 40));
        if happy {
            c.draw_arc(ex, ey + r * 0.06, r * 0.14, PI * 1.15, PI * 1.85, 3.0, V5_INK);
        } else {
            c.fill_ellipse(ex, ey + r * 0.02, r * 0.11, r * 0.12, V5_INK);
            c.fill_circle(ex - r * 0.04, ey - r * 0.02, r * 0.04, WHITE);
        }
        c.stroke_circle(ex, ey, r * 0.30, 2.8, glass);
    }
    c.draw_line(cx - r * 0.03, cy - r * 0.06, cx + r * 0.03, cy - r * 0.06, 2.8, glass);
    // Cheeks + beak
    c.fill_ellipse(cx - r * 0.46, cy + r * 0.18, r * 0.12, r * 0.075, Rgba::rgb(255, 162, 168));
    c.fill_ellipse(cx + r * 0.46, cy + r * 0.18, r * 0.12, r * 0.075, Rgba::rgb(255, 162, 168));
    let beak = [(cx - r * 0.10, cy + r * 0.10), (cx + r * 0.10, cy + r * 0.10), (cx, cy + r * 0.28)];
    c.fill_polygon(&beak, Rgba::rgb(255, 168, 32));
    c.stroke_polygon(&beak, 1.5, Rgba::rgb(212, 114, 12));
    // Graduation cap
    let cap_y = cy - r * 0.68;
    let cap = [(cx, cap_y - r * 0.24), (cx + r * 0.56, cap_y - r * 0.02), (cx, cap_y + r * 0.16), (cx - r * 0.56, cap_y - r * 0.02)];
    c.fill_polygon(&cap, Rgba::rgb(42, 68, 122));
    c.stroke_polygon(&cap, 1.8, Rgba::rgb(26, 44, 84));
    c.draw_line(cx + r * 0.42, cap_y + r * 0.04, cx + r * 0.52, cap_y + r * 0.32, 2.4, Rgba::rgb(255, 198, 48));
    c.fill_circle(cx + r * 0.52, cap_y + r * 0.34, r * 0.06, Rgba::rgb(255, 198, 48));
}

pub fn seat_slot_center(idx: usize, total: usize, w: f32, h: f32) -> (f32, f32) {
    let cols = if total <= 8 { 4 } else if total <= 10 { 5 } else { 6 };
    let rows = total.div_ceil(cols).max(1);
    let col = idx % cols;
    let row = idx / cols;
    let dx = (w - 180.0) / (cols.max(2) - 1) as f32;
    let x0 = (w - dx * (cols - 1) as f32) * 0.5;
    let y0 = if rows == 1 { h * 0.50 } else { h * 0.41 };
    let dy = if rows == 1 { 0.0 } else { 184.0 };
    (x0 + col as f32 * dx, y0 + row as f32 * dy)
}

fn point_on_rect_perimeter(x0: f32, y0: f32, w: f32, h: f32, u: f32) -> (f32, f32) {
    let u = u.clamp(0.0, 1.0);
    let dist = u * 2.0 * (w + h);
    if dist <= h {
        return (x0, y0 + h - dist);
    }
    let d1 = dist - h;
    if d1 <= w {
        return (x0 + d1, y0);
    }
    let d2 = d1 - w;
    if d2 <= h {
        return (x0 + w, y0 + d2);
    }
    (x0 + w - (d2 - h), y0 + h)
}

pub fn render_model_v5(
    c: &mut Canvas2D,
    def: &LessonDef,
    prob: &GeneratedProblem,
    ctx: &ModelRenderCtx<'_>,
) -> Vec<CanvasLabel> {
    let w = c.w as f32;
    let h = c.h as f32;
    let mut labels = Vec::new();

    match def.visual_kind {
        VisualKind::SeatReplace if ctx.hide_answer => {
            // Sunny lake challenge stage with adorable boats (NO answer formula leaked!)
            c.fill_rect_grad_stops_v(0.0, 0.0, w, h * 0.24, &[(0.0, Rgba::rgb(172, 228, 255)), (1.0, Rgba::rgb(222, 246, 255))]);
            c.fill_rect_grad_stops_v(0.0, h * 0.16, w, h * 0.84, &[(0.0, Rgba::rgb(94, 198, 232)), (1.0, Rgba::rgb(44, 152, 202))]);
            // Soft clouds & lake shore bushes
            map_cloud(c, 120.0 + (ctx.clock * 8.0).sin() * 14.0, 48.0, 0.72, 225);
            map_cloud(c, w - 120.0 - (ctx.clock * 6.0).sin() * 12.0, 54.0, 0.78, 220);
            for (hx, hr) in [(70.0, 52.0), (140.0, 38.0), (w - 110.0, 48.0), (w - 50.0, 42.0)] {
                c.fill_ellipse(hx, h * 0.16, hr, hr * 0.52, Rgba::rgb(134, 212, 92));
            }
            for (wx, wy, ww) in [(54.0, 156.0, 46.0), (w - 130.0, 152.0, 54.0), (318.0, 290.0, 62.0), (165.0, 430.0, 68.0)] {
                c.draw_line(wx, wy, wx + ww, wy, 3.0, Rgba::new(255, 255, 255, 118));
            }
            let total = (prob.visual_params[0].clamp(4, 10)) as usize;
            let big_w = prob.visual_params[2].max(2);
            let sm_w = prob.visual_params[3];
            let is_boat = prob.variation_idx == 2;
            let cols = if total <= 8 { 4 } else { 5 };
            let rows = total.div_ceil(cols).max(1);
            let bw = if cols == 4 { 142.0 } else { 118.0 };
            let dx = if cols == 4 { 166.0 } else { 134.0 };
            let x0 = (w - dx * (cols - 1) as f32) * 0.5;
            let y0 = if rows == 1 { h * 0.52 } else { h * 0.41 };
            let dy = 148.0;
            // Neutral mixed showcase: half big, half small (does NOT spoil the exact answer!)
            let show_big_cnt = total / 2;
            for i in 0..total {
                let is_big = i < show_big_cnt;
                let cx = x0 + (i % cols) as f32 * dx;
                let bob = (ctx.clock * 2.4 + i as f32 * 0.8).sin() * 3.5;
                let cy = y0 + (i / cols) as f32 * dy + bob;
                if is_boat {
                    draw_boat(c, cx, cy, bw, 74.0, is_big);
                    let txt = if is_big { format!("大船 · {big_w}座") } else { format!("小船 · {sm_w}座") };
                    let rim = if is_big { V5_BLUE } else { V5_EMERALD };
                    labels.push(CanvasLabel::pill(txt, cx, cy + 56.0, 13.0, rim, WHITE, rim));
                } else if is_big {
                    draw_bunny(c, cx, cy - 8.0, 0.72, false);
                    labels.push(CanvasLabel::pill(format!("{big_w}条腿"), cx, cy + 44.0, 12.5, WHITE, V5_BLUE, WHITE));
                } else {
                    draw_chick(c, cx, cy - 8.0, 0.72, false);
                    labels.push(CanvasLabel::pill(format!("{sm_w}条腿"), cx, cy + 44.0, 12.5, WHITE, V5_EMERALD, WHITE));
                }
            }
            return labels;
        }
        VisualKind::SeatReplace => {
            if ctx.transparent_bg {
                c.resize_clear(Rgba::new(0, 0, 0, 0));
            } else {
                c.resize_clear(Rgba::rgb(245, 250, 232));
            }
            let total = (prob.visual_params[0].clamp(4, 12)) as usize;
            let big_w = prob.visual_params[2].max(2);
            let sm_w = prob.visual_params[3];
            let target_legs = prob.visual_params[1];
            let cur_legs: i32 = (0..total).map(|i| if ctx.seat_is_chick[i] { sm_w } else { big_w }).sum();
            let solved = cur_legs == target_legs;
            let next_hint_idx = if !solved && cur_legs > target_legs {
                (0..total).rev().find(|&i| !ctx.seat_is_chick[i])
            } else if !solved && cur_legs < target_legs {
                (0..total).find(|&i| ctx.seat_is_chick[i])
            } else {
                None
            };
            let base_sc = if total <= 10 { 0.94 } else { 0.80 };

            for i in 0..total {
                let (cx, cy_base) = seat_slot_center(i, total, w, h);
                let bob = (ctx.clock * 2.8 + i as f32 * 0.75).sin() * if solved { 4.5 } else { 2.2 };
                let cy = cy_base + bob;
                let is_chick = ctx.seat_is_chick[i];
                let is_pop = ctx.seat_pop_idx == Some(i) && ctx.seat_pop_timer > 0.0;
                let pop_boost = if is_pop { 1.0 + 0.16 * (ctx.seat_pop_timer / 0.70 * PI).sin() } else { 1.0 };
                let sc = base_sc * pop_boost;
                if is_chick {
                    draw_chick(c, cx, cy, sc, is_pop || (solved && (ctx.clock * 4.0) as i32 % 2 == (i as i32 % 2)));
                    labels.push(CanvasLabel::pill(format!("{sm_w}条腿"), cx, cy + 66.0 * base_sc, 13.5, WHITE, V5_EMERALD, WHITE));
                } else {
                    let hl = next_hint_idx == Some(i) && !solved;
                    draw_bunny(c, cx, cy, sc, hl);
                    labels.push(CanvasLabel::pill(format!("{big_w}条腿"), cx, cy + 66.0 * base_sc, 13.5, WHITE, V5_BLUE, WHITE));
                }
                if is_pop && ctx.seat_pop_delta != 0 {
                    let lift = (1.0 - ctx.seat_pop_timer / 0.70) * 28.0;
                    let txt = if ctx.seat_pop_delta < 0 { format!("{} 条腿!", ctx.seat_pop_delta) } else { format!("+{} 条腿!", ctx.seat_pop_delta) };
                    let bg = if ctx.seat_pop_delta < 0 { V5_CORAL } else { V5_BLUE };
                    labels.push(CanvasLabel::pill(txt, cx, cy - 72.0 - lift, 17.5, WHITE, bg, WHITE));
                }
            }
            if let Some(hi) = next_hint_idx {
                if !solved && ctx.seat_pop_timer <= 0.1 {
                    let (hx, hy) = seat_slot_center(hi, total, w, h);
                    let tap = (ctx.clock * 4.0).sin().abs() * 6.0;
                    draw_pointer_hand(c, hx + 40.0, hy + 4.0 + tap, 0.85);
                    labels.push(CanvasLabel::pill(
                        if ctx.seat_is_chick[hi] { "点一下变小兔!" } else { "点一下变小鸡!" },
                        hx,
                        hy - 88.0,
                        16.5,
                        V5_AMBER_TEXT,
                        V5_AMBER_SOFT,
                        V5_AMBER,
                    ));
                }
            }
            if solved {
                for (si, &(sx_o, sy_o, sr)) in [(110.0f32, 130.0f32, 13.0f32), (w - 110.0, 135.0, 15.0), (w * 0.5, 110.0, 12.0)].iter().enumerate() {
                    let pulse = 0.82 + 0.25 * (ctx.clock * 4.5 + si as f32).sin();
                    fill_star_shape(c, sx_o, sy_o, sr * pulse, sr * 0.44 * pulse, V5_AMBER_LIGHT, Some((WHITE, 1.4)));
                }
            }
            return labels;
        }
        VisualKind::PerimeterShift => {
            if ctx.transparent_bg {
                c.resize_clear(Rgba::new(0, 0, 0, 0));
            } else {
                c.resize_clear(Rgba::rgb(232, 248, 212));
            }
            let pw = prob.visual_params[0].max(8);
            let ph = prob.visual_params[1].max(6);
            let gw = if ctx.hide_answer { 420.0 } else { 540.0 };
            let gh = if ctx.hide_answer { 252.0 } else { 324.0 };
            let x0 = (w - gw) * 0.5 + if ctx.hide_answer { 10.0 } else { 20.0 };
            let y0 = (h - gh) * 0.5 + if ctx.hide_answer { 8.0 } else { 12.0 };
            let t_green = ease_in_out((ctx.prog * 2.0).clamp(0.0, 1.0));
            let t_red = ease_in_out(((ctx.prog - 0.5) * 2.0).clamp(0.0, 1.0));
            let done = ctx.prog >= 0.96;

            if ctx.alt {
                let s1x = x0 + gw * 0.29;
                let s2x = x0 + gw * 0.71;
                let dy = y0 + gh * 0.38;
                c.fill_rounded_rect(x0, y0, gw, gh, 6.0, Rgba::new(255, 255, 255, 110));
                c.stroke_dashed_rect(x0, y0, gw, gh, 3.0, Rgba::rgb(56, 152, 232), 12.0, 9.0);
                let poly = [(x0, y0), (s1x, y0), (s1x, dy), (s2x, dy), (s2x, y0), (x0 + gw, y0), (x0 + gw, y0 + gh), (x0, y0 + gh)];
                c.fill_polygon(&poly, Rgba::rgb(144, 218, 92));
                draw_flower(c, x0 + 90.0, y0 + gh * 0.65, 1.0, WHITE);
                draw_flower(c, x0 + gw - 90.0, y0 + gh * 0.70, 1.0, Rgba::rgb(255, 222, 108));
                draw_carrot(c, x0 + gw * 0.5, y0 + gh * 0.72, 0.92);
                draw_wood_fence_segment(c, x0, y0, x0, y0 + gh, V5_WOOD_MID, V5_WOOD_DARK, true);
                draw_wood_fence_segment(c, x0, y0 + gh, x0 + gw, y0 + gh, V5_WOOD_MID, V5_WOOD_DARK, false);
                draw_wood_fence_segment(c, x0 + gw, y0, x0 + gw, y0 + gh, V5_WOOD_MID, V5_WOOD_DARK, true);
                draw_wood_fence_segment(c, x0, y0, s1x, y0, V5_WOOD_MID, V5_WOOD_DARK, false);
                draw_wood_fence_segment(c, s2x, y0, x0 + gw, y0, V5_WOOD_MID, V5_WOOD_DARK, false);
                let gy = lerp(dy, y0, t_green);
                c.draw_dashed_arrow(x0 + gw * 0.5, dy - 10.0, x0 + gw * 0.5, y0 + 10.0, 3.8, 13.0, V5_EMERALD, 9.0, 6.0);
                draw_wood_fence_segment(c, s1x + 3.0, gy, s2x - 3.0, gy, V5_EMERALD, V5_EMERALD_LIP, false);
                draw_wood_fence_segment(c, s1x, y0 + 3.0, s1x, dy - 3.0, V5_CORAL, V5_CORAL_LIP, true);
                draw_wood_fence_segment(c, s2x, y0 + 3.0, s2x, dy - 3.0, V5_CORAL, V5_CORAL_LIP, true);
                let depth = (ph / 3).max(2);
                labels.push(CanvasLabel::pill("绿底板往上推，2根红竖板推不掉!", x0 + gw * 0.5, y0 - 30.0, 15.5, WHITE, V5_CORAL, WHITE));
                labels.push(CanvasLabel::pill(format!("+{depth}米"), s1x - 42.0, (y0 + dy) * 0.5, 14.5, WHITE, V5_CORAL, WHITE));
                labels.push(CanvasLabel::pill(format!("+{depth}米"), s2x + 42.0, (y0 + dy) * 0.5, 14.5, WHITE, V5_CORAL, WHITE));
                labels.push(CanvasLabel::pill(format!("底长 {pw}米"), x0 + gw * 0.5, y0 + gh + 32.0, 16.5, WHITE, V5_WOOD_MID, V5_WOOD_DARK));
                labels.push(CanvasLabel::pill(format!("左高 {ph}米"), x0 - 62.0, y0 + gh * 0.5, 16.0, WHITE, V5_WOOD_MID, V5_WOOD_DARK));
                return labels;
            }

            let s1x = x0 + gw * 0.42;
            let s2x = x0 + gw * 0.72;
            let s1y = y0 + gh * 0.36;
            let s2y = y0 + gh * 0.68;
            c.fill_rounded_rect(x0, y0, gw, gh, 6.0, Rgba::new(255, 255, 255, if done { 130 } else { 96 }));
            c.stroke_dashed_rect(x0, y0, gw, gh, if done { 3.8 } else { 3.2 }, if done { V5_AMBER } else { Rgba::rgb(56, 152, 232) }, 14.0, 10.0);

            let garden_pts = [(x0, y0), (s1x, y0), (s1x, s1y), (s2x, s1y), (s2x, s2y), (x0 + gw, s2y), (x0 + gw, y0 + gh), (x0, y0 + gh)];
            c.fill_polygon(&garden_pts, Rgba::rgb(144, 218, 92));
            let inner_pts = [(x0 + 10.0, y0 + 10.0), (s1x - 10.0, y0 + 10.0), (s1x - 10.0, s1y + 10.0), (s2x - 10.0, s1y + 10.0),
                             (s2x - 10.0, s2y + 10.0), (x0 + gw - 10.0, s2y + 10.0), (x0 + gw - 10.0, y0 + gh - 10.0), (x0 + 10.0, y0 + gh - 10.0)];
            c.fill_polygon(&inner_pts, Rgba::rgb(166, 228, 110));
            if done {
                c.fill_polygon(&[(s1x, y0), (x0 + gw, y0), (x0 + gw, s2y), (s2x, s2y), (s2x, s1y), (s1x, s1y)], Rgba::rgb(206, 248, 182));
            }
            draw_carrot(c, x0 + gw * 0.14, y0 + gh * 0.28, 0.90);
            draw_carrot(c, x0 + gw * 0.28, y0 + gh * 0.55, 0.90);
            draw_carrot(c, x0 + gw * 0.18, y0 + gh * 0.76, 0.90);
            draw_flower(c, x0 + gw * 0.46, y0 + gh * 0.66, 1.0, Rgba::rgb(255, 222, 108));
            draw_flower(c, x0 + gw * 0.63, y0 + gh * 0.78, 1.0, WHITE);
            draw_flower(c, x0 + gw * 0.81, y0 + gh * 0.84, 0.95, Rgba::rgb(255, 194, 212));
            draw_tuft(c, x0 + gw * 0.42, y0 + gh * 0.84, 1.0);

            // Original ghost step lines
            c.draw_dashed_line(s1x, s1y, s2x, s1y, 2.2, V5_EMERALD.with_alpha(180), 8.0, 7.0);
            c.draw_dashed_line(s2x, s2y, x0 + gw, s2y, 2.2, V5_EMERALD.with_alpha(180), 8.0, 7.0);
            c.draw_dashed_line(s1x, y0, s1x, s1y, 2.2, V5_CORAL.with_alpha(180), 8.0, 7.0);
            c.draw_dashed_line(s2x, s1y, s2x, s2y, 2.2, V5_CORAL.with_alpha(180), 8.0, 7.0);

            // Fixed wooden fences
            draw_wood_fence_segment(c, x0, y0, x0, y0 + gh, V5_WOOD_MID, V5_WOOD_DARK, true);
            draw_wood_fence_segment(c, x0, y0 + gh, x0 + gw, y0 + gh, V5_WOOD_MID, V5_WOOD_DARK, false);
            draw_wood_fence_segment(c, x0, y0, s1x, y0, V5_WOOD_MID, V5_WOOD_DARK, false);
            draw_wood_fence_segment(c, x0 + gw, s2y, x0 + gw, y0 + gh, V5_WOOD_MID, V5_WOOD_DARK, true);

            // Moving green horizontal fences
            let g1y = lerp(s1y, y0, t_green);
            let g2y = lerp(s2y, y0, t_green);
            if t_green < 0.96 {
                c.draw_dashed_arrow((s1x + s2x) * 0.5, s1y - 8.0, (s1x + s2x) * 0.5, y0 + 10.0, 3.8, 13.0, V5_EMERALD, 9.0, 6.0);
                c.draw_dashed_arrow((s2x + x0 + gw) * 0.5, s2y - 8.0, (s2x + x0 + gw) * 0.5, y0 + 10.0, 3.8, 13.0, V5_EMERALD, 9.0, 6.0);
            }
            draw_wood_fence_segment(c, s1x + 4.0, g1y, s2x - 4.0, g1y, V5_EMERALD, V5_EMERALD_LIP, false);
            draw_wood_fence_segment(c, s2x + 4.0, g2y, x0 + gw - 4.0, g2y, V5_EMERALD, V5_EMERALD_LIP, false);

            // Moving red vertical fences
            let r1x = lerp(s1x, x0 + gw, t_red);
            let r2x = lerp(s2x, x0 + gw, t_red);
            if t_red < 0.96 {
                c.draw_dashed_arrow(s1x + 8.0, (y0 + s1y) * 0.5, x0 + gw - 10.0, (y0 + s1y) * 0.5, 3.8, 13.0, V5_CORAL, 9.0, 6.0);
                c.draw_dashed_arrow(s2x + 8.0, (s1y + s2y) * 0.5, x0 + gw - 10.0, (s1y + s2y) * 0.5, 3.8, 13.0, V5_CORAL, 9.0, 6.0);
            }
            draw_wood_fence_segment(c, r1x, y0 + 4.0, r1x, s1y - 4.0, V5_CORAL, V5_CORAL_LIP, true);
            draw_wood_fence_segment(c, r2x, s1y + 4.0, r2x, s2y - 4.0, V5_CORAL, V5_CORAL_LIP, true);

            if !done && !ctx.hide_answer {
                let hand_x = if t_green < 0.95 { (s2x + x0 + gw) * 0.5 } else { r2x + 6.0 };
                let hand_y = if t_green < 0.95 { g2y + 4.0 } else { (s1y + s2y) * 0.5 };
                draw_pointer_hand(c, hand_x, hand_y, 0.85);
            }

            labels.push(CanvasLabel::pill(
                if t_green >= 0.96 { format!("顶边齐啦 = {pw}米!") } else { "往上推!".into() },
                (s1x + x0 + gw) * 0.5,
                y0 - 30.0,
                15.5,
                WHITE,
                V5_EMERALD,
                WHITE,
            ));
            labels.push(CanvasLabel::pill(
                if t_red >= 0.96 { format!("右边齐啦 = {ph}米!") } else { "往右推!".into() },
                x0 + gw + 68.0,
                (y0 + s2y) * 0.5,
                15.0,
                WHITE,
                V5_CORAL,
                WHITE,
            ));
            labels.push(CanvasLabel::pill(format!("左高 {ph}米"), x0 - 60.0, y0 + gh * 0.5, 16.0, WHITE, V5_WOOD_MID, V5_WOOD_DARK));
            labels.push(CanvasLabel::pill(format!("底长 {pw}米"), x0 + gw * 0.5, y0 + gh + 32.0, 16.5, WHITE, V5_WOOD_MID, V5_WOOD_DARK));

            if done && !ctx.hide_answer {
                let steps = (ctx.dog_run_t * 28.0) as usize;
                for st in 0..steps {
                    let (px, py) = point_on_rect_perimeter(x0, y0, gw, gh, st as f32 / 28.0);
                    c.fill_circle(px, py, 5.5, V5_AMBER_LIGHT);
                    c.stroke_circle(px, py, 5.5, 1.2, V5_AMBER_LIP);
                }
                let (dx, dy) = point_on_rect_perimeter(x0, y0, gw, gh, ctx.dog_run_t);
                let hop = (ctx.dog_run_t * PI * 8.0).sin().abs() * 6.5;
                draw_shiba_puppy(c, dx, dy - 14.0 - hop, 0.92);
                if ctx.dog_run_t >= 0.92 {
                    labels.push(CanvasLabel::pill(format!("一圈正好 {} 米!", (pw + ph) * 2), x0 + gw * 0.5, y0 + gh * 0.5, 22.0, V5_AMBER_TEXT, V5_AMBER_SOFT, V5_AMBER));
                }
            } else {
                let hop = (ctx.clock * 3.8).sin().abs() * 4.5;
                draw_shiba_puppy(c, x0 - 52.0, y0 + gh - 2.0 - hop, 1.02);
            }
            return labels;
        }
        _ => {
            // Upgrade remaining 10 models to warm picture-book cream backdrop (no cold gray grid!)
            let mut out = render_model(c, def, prob, ctx.prog, ctx.alt, ctx.mini);
            // Softly tint away cold gray background corners with subtle warm cream vignette when non-mini
            if !ctx.mini && ctx.hide_answer {
                out.retain(|l| !l.text.contains("⇒") && !l.text.contains('=') && !l.text.contains("答案"));
            }
            out
        }
    }
}

pub fn render_map_preview_v5(
    c: &mut Canvas2D,
    def: &LessonDef,
    prob: &GeneratedProblem,
) -> Vec<CanvasLabel> {
    let w = c.w as f32;
    let mut labels = Vec::new();
    match def.visual_kind {
        VisualKind::SeatReplace => {
            c.resize_clear(Rgba::new(0, 0, 0, 0));
            draw_bunny(c, 66.0, 78.0, 0.60, false);
            draw_bunny(c, 156.0, 78.0, 0.60, false);
            draw_chick(c, 258.0, 78.0, 0.60, false);
            draw_chick(c, 348.0, 78.0, 0.60, false);
            labels.push(CanvasLabel::pill("4条腿 vs 2条腿", w * 0.5, 22.0, 13.0, V5_AMBER_TEXT, V5_AMBER_SOFT, V5_AMBER));
            labels
        }
        VisualKind::PerimeterShift => {
            c.resize_clear(Rgba::new(0, 0, 0, 0));
            let gw = 190.0;
            let gh = 92.0;
            let x0 = (w - gw) * 0.5 + 10.0;
            let y0 = 20.0;
            let s1x = x0 + gw * 0.44;
            let s2x = x0 + gw * 0.72;
            let s1y = y0 + gh * 0.38;
            let s2y = y0 + gh * 0.70;
            c.fill_rounded_rect(x0, y0, gw, gh, 4.0, Rgba::new(255, 255, 255, 115));
            c.stroke_dashed_rect(x0, y0, gw, gh, 2.0, Rgba::rgb(56, 152, 232), 6.0, 5.0);
            c.fill_polygon(&[(x0, y0), (s1x, y0), (s1x, s1y), (s2x, s1y), (s2x, s2y), (x0 + gw, s2y), (x0 + gw, y0 + gh), (x0, y0 + gh)], Rgba::rgb(144, 218, 92));
            c.draw_line(x0, y0, x0, y0 + gh, 4.5, V5_WOOD_DARK);
            c.draw_line(x0, y0 + gh, x0 + gw, y0 + gh, 4.5, V5_WOOD_DARK);
            c.draw_line(x0, y0, s1x, y0, 4.5, V5_WOOD_DARK);
            c.draw_line(x0 + gw, s2y, x0 + gw, y0 + gh, 4.5, V5_WOOD_DARK);
            c.draw_dashed_arrow((s1x + s2x) * 0.5, s1y - 2.0, (s1x + s2x) * 0.5, y0 + 2.0, 2.2, 7.0, V5_EMERALD, 4.0, 3.0);
            c.draw_line(s1x, s1y, s2x, s1y, 5.0, V5_EMERALD);
            c.draw_line(s2x, s2y, x0 + gw, s2y, 5.0, V5_EMERALD);
            c.draw_dashed_arrow(s1x + 2.0, (y0 + s1y) * 0.5, x0 + gw - 2.0, (y0 + s1y) * 0.5, 2.2, 7.0, V5_CORAL, 4.0, 3.0);
            c.draw_line(s1x, y0, s1x, s1y, 5.0, V5_CORAL);
            c.draw_line(s2x, s1y, s2x, s2y, 5.0, V5_CORAL);
            draw_shiba_puppy(c, x0 - 28.0, y0 + gh - 20.0, 0.52);
            labels.push(CanvasLabel::pill("绿板上推", (s1x + x0 + gw) * 0.5, 10.0, 11.2, WHITE, V5_EMERALD, WHITE));
            labels.push(CanvasLabel::pill("红板右推", x0 + gw + 42.0, y0 + gh * 0.36, 11.2, WHITE, V5_CORAL, WHITE));
            labels
        }
        _ => render_map_preview(c, def, prob),
    }
}
