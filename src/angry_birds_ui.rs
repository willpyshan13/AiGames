//! 《怒鸟弹弓》1:1 设计稿 UI、输入交互、实时 HUD 同步与 60-FPS 矢量画面托管。
//! 支持 5 大主题章节 × 12 关 = 完整 60 关（1-1 ~ 5-12），严格还原已确认设计稿（1568×720）：
//!   - `design_ab_60_levels.png`（5 章节 × 2 页选关 + 5 鸟技能图鉴）
//!   - `design_ab_60_boss.png`（暗夜王城第 60 关终极 Boss 决战）

use super::*;
use crate::angry_birds_canvas::{
    self, HudIcon, AB_CH, AB_CW, ICON_SZ, PORTRAIT_SZ, THUMB_H, THUMB_W,
};
use crate::angry_birds_game::{
    level_def, AbBiome, AbOutcome, AbScreen, BirdKind, TurnPhase, DESIGN_H, DESIGN_W,
    LEVELS_PER_CHAPTER, LEVELS_PER_PAGE, SLING_X, SLING_Y, TOTAL_CHAPTERS, TOTAL_LEVELS,
};
use bevy::image::ImageSampler;
use bevy::render::render_asset::RenderAssetUsages;

const SKY_BG: Color = Color::srgb(0.369, 0.722, 0.941);
const IVORY: Color = Color::srgba(1.0, 0.996, 0.973, 0.96);
const IVORY_SOFT: Color = Color::srgb(0.980, 0.957, 0.894);
const IVORY_LIP: Color = Color::srgba(0.690, 0.596, 0.447, 0.52);
const INK: Color = Color::srgb(0.086, 0.157, 0.243);
const MUTED: Color = Color::srgb(0.361, 0.439, 0.533);
const EMERALD: Color = Color::srgb(0.035, 0.612, 0.420);
const EMERALD_LIP: Color = Color::srgb(0.027, 0.455, 0.310);
const EMERALD_SOFT: Color = Color::srgb(0.925, 0.992, 0.961);
const EMERALD_EDGE: Color = Color::srgb(0.431, 0.906, 0.718);
const GREEN_BTN: Color = Color::srgb(0.055, 0.627, 0.337);
const GREEN_LIP: Color = Color::srgb(0.035, 0.447, 0.235);
const AMBER: Color = Color::srgb(0.961, 0.620, 0.043);
const AMBER_DARK: Color = Color::srgb(0.706, 0.325, 0.035);
const AMBER_CREAM: Color = Color::srgb(1.0, 0.929, 0.753);
const AMBER_TITLE: Color = Color::srgb(0.573, 0.251, 0.055);
const SKY_BTN: Color = Color::srgb(0.145, 0.537, 0.910);
const SKY_LIP: Color = Color::srgb(0.086, 0.365, 0.659);
const CRIMSON: Color = Color::srgb(0.882, 0.114, 0.282);
const CRIMSON_DARK: Color = Color::srgb(0.624, 0.071, 0.224);
const STAR_ON: Color = Color::srgb(0.961, 0.620, 0.043);
const STAR_OFF: Color = Color::srgb(0.796, 0.835, 0.882);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AngryBirdsAction {
    BackToLibrary,
    SelectChapter(usize),
    SelectPage(usize),
    SelectLevel(usize),
    StartSelectedLevel,
    RestartLevel,
    ToggleZoom,
    BackToLevels,
    NextLevel,
}

pub(super) fn apply_angry_birds_action(s: &mut Session, action: AngryBirdsAction) {
    let g = &mut s.angry_birds;
    match action {
        AngryBirdsAction::BackToLibrary => {
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        AngryBirdsAction::SelectChapter(ch) => {
            let ch = ch.min(TOTAL_CHAPTERS - 1);
            g.save.selected_chapter = ch;
            g.save.selected_page = 0;
            g.save.selected_level = ch * LEVELS_PER_CHAPTER;
            g.preview_lock_last = false;
            g.thumbs_dirty = true;
            g.save_dirty = true;
            g.ui_dirty = true;
        }
        AngryBirdsAction::SelectPage(page) => {
            let page = page.min(1);
            g.save.selected_page = page;
            let first = g.save.selected_chapter * LEVELS_PER_CHAPTER + page * LEVELS_PER_PAGE;
            g.save.selected_level = first.min(TOTAL_LEVELS - 1);
            g.thumbs_dirty = true;
            g.save_dirty = true;
            g.ui_dirty = true;
        }
        AngryBirdsAction::SelectLevel(idx) => {
            if g.preview_lock_last && idx == 5 {
                return;
            }
            let idx = idx.min(TOTAL_LEVELS - 1);
            if g.save.selected_level == idx {
                g.load_level(idx, true);
            } else {
                g.save.selected_level = idx;
                g.save.selected_chapter = idx / LEVELS_PER_CHAPTER;
                g.save.selected_page = (idx % LEVELS_PER_CHAPTER) / LEVELS_PER_PAGE;
                g.save_dirty = true;
            }
            g.ui_dirty = true;
        }
        AngryBirdsAction::StartSelectedLevel => {
            let idx = g.save.selected_level.min(TOTAL_LEVELS - 1);
            g.preview_lock_last = false;
            g.thumbs_dirty = true;
            g.load_level(idx, true);
        }
        AngryBirdsAction::RestartLevel => {
            let idx = g.active_level;
            g.load_level(idx, true);
        }
        AngryBirdsAction::ToggleZoom => {
            g.toggle_zoom();
        }
        AngryBirdsAction::BackToLevels => {
            g.screen = AbScreen::LevelSelect;
            g.outcome = AbOutcome::Playing;
            g.save.selected_chapter = g.active_level / LEVELS_PER_CHAPTER;
            g.save.selected_page = (g.active_level % LEVELS_PER_CHAPTER) / LEVELS_PER_PAGE;
            g.thumbs_dirty = true;
            g.ui_dirty = true;
        }
        AngryBirdsAction::NextLevel => {
            let next = (g.active_level + 1).min(TOTAL_LEVELS - 1);
            g.save.selected_chapter = next / LEVELS_PER_CHAPTER;
            g.save.selected_page = (next % LEVELS_PER_CHAPTER) / LEVELS_PER_PAGE;
            g.load_level(next, true);
        }
    }
    if s.angry_birds.save_dirty {
        s.angry_birds.save_dirty = false;
        s.persist_angry_birds();
    }
    if s.angry_birds.ui_dirty {
        s.angry_birds.ui_dirty = false;
        s.ui_dirty = true;
    }
}

#[derive(Resource)]
pub(super) struct AngryBirdsAssets {
    battle_bg_buf: Vec<u8>,
    battle_bg_biome: AbBiome,
    levels_bg_biome: AbBiome,
    battle_canvas: Handle<Image>,
    levels_bg_canvas: Handle<Image>,
    page_thumbs: [Handle<Image>; LEVELS_PER_PAGE],
    thumbs_key: (usize, usize, bool),
    bird_portraits: [Handle<Image>; 5],
    icon_back: Handle<Image>,
    icon_retry: Handle<Image>,
    icon_zoom: Handle<Image>,
}

#[derive(Resource, Default)]
pub(super) struct AngryBirdsInputState {
    dragging: bool,
    active_touch: Option<u64>,
}

#[derive(Component)]
pub(super) struct AbScoreText;

#[derive(Component)]
pub(super) struct AbSubScoreText;

#[derive(Component)]
pub(super) struct AbStarFill;

#[derive(Component)]
pub(super) struct AbStarIcon(u8);

#[derive(Component)]
pub(super) struct AbBirdTitle;

#[derive(Component)]
pub(super) struct AbBirdSub;

#[derive(Component)]
pub(super) struct AbBirdBadgeImg;

#[derive(Component)]
pub(super) struct AbBirdBadgeBox;

fn make_image(w: usize, h: usize, data: Vec<u8>) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    img
}

pub(super) fn setup_angry_birds_assets(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
) {
    let battle_bg_buf = angry_birds_canvas::render_battle_bg(AbBiome::Meadow);
    let battle_canvas = images.add(make_image(AB_CW, AB_CH, battle_bg_buf.clone()));
    let levels_bg_canvas = images.add(make_image(AB_CW, AB_CH, angry_birds_canvas::render_levels_bg(AbBiome::Meadow)));
    let page_thumbs = std::array::from_fn(|i| {
        images.add(make_image(THUMB_W, THUMB_H, angry_birds_canvas::render_level_thumb(i, false)))
    });
    let bird_portraits = std::array::from_fn(|i| {
        images.add(make_image(
            PORTRAIT_SZ,
            PORTRAIT_SZ,
            angry_birds_canvas::render_bird_portrait(BirdKind::ALL[i]),
        ))
    });
    let icon_back = images.add(make_image(ICON_SZ, ICON_SZ, angry_birds_canvas::render_hud_icon(HudIcon::Back)));
    let icon_retry = images.add(make_image(ICON_SZ, ICON_SZ, angry_birds_canvas::render_hud_icon(HudIcon::Retry)));
    let icon_zoom = images.add(make_image(ICON_SZ, ICON_SZ, angry_birds_canvas::render_hud_icon(HudIcon::Zoom)));

    commands.insert_resource(AngryBirdsAssets {
        battle_bg_buf,
        battle_bg_biome: AbBiome::Meadow,
        levels_bg_biome: AbBiome::Meadow,
        battle_canvas,
        levels_bg_canvas,
        page_thumbs,
        thumbs_key: (0, 0, false),
        bird_portraits,
        icon_back,
        icon_retry,
        icon_zoom,
    });
    commands.insert_resource(AngryBirdsInputState::default());
}

pub(super) fn update_angry_birds_camera(
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
) {
    camera.viewport = None;
    camera.clear_color = ClearColorConfig::Custom(SKY_BG);
    ambient.color = Color::WHITE;
    ambient.brightness = 420.0;
    *projection = Projection::Perspective(PerspectiveProjection {
        fov: 0.58,
        near: 0.5,
        far: 120.0,
        ..default()
    });
    *transform = Transform::from_xyz(0.0, 10.0, 22.0).looking_at(Vec3::ZERO, Vec3::Y);
}

fn to_design(pos: Vec2, win_w: f32, win_h: f32) -> (f32, f32) {
    let k = (win_w / DESIGN_W).min(win_h / DESIGN_H).max(0.45);
    let ox = (win_w - DESIGN_W * k) * 0.5;
    let oy = (win_h - DESIGN_H * k) * 0.5;
    ((pos.x - ox) / k, (pos.y - oy) / k)
}

fn in_hud_zone(dx: f32, dy: f32) -> bool {
    (dx < 440.0 && dy < 88.0) || (dx > 1180.0 && dy < 92.0)
}

pub(super) fn angry_birds_input(
    mut s: ResMut<Session>,
    mut st: ResMut<AngryBirdsInputState>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if s.mode != GameMode::AngryBirds || s.library_open {
        st.dragging = false;
        st.active_touch = None;
        return;
    }

    s.angry_birds.tick(time.delta_secs());

    if s.angry_birds.screen == AbScreen::Battle {
        if keys.just_pressed(KeyCode::KeyR) {
            apply_angry_birds_action(&mut s, AngryBirdsAction::RestartLevel);
            return;
        }
        if keys.just_pressed(KeyCode::KeyZ) {
            s.angry_birds.toggle_zoom();
        }
        if keys.just_pressed(KeyCode::Space) {
            s.angry_birds.trigger_skill();
        }
        if keys.just_pressed(KeyCode::Escape) {
            apply_angry_birds_action(&mut s, AngryBirdsAction::BackToLevels);
            return;
        }

        if let Ok(win) = windows.single() {
            let win_w = win.width();
            let win_h = win.height();

            if s.angry_birds.outcome == AbOutcome::Playing {
                // Touch input
                if let Some(id) = st.active_touch {
                    if let Some(t) = touches.get_pressed(id) {
                        let (dx, dy) = to_design(t.position(), win_w, win_h);
                        s.angry_birds.set_pull(dx - SLING_X, dy - SLING_Y);
                    } else {
                        st.active_touch = None;
                        st.dragging = false;
                        s.angry_birds.release_launch();
                    }
                } else if let Some(t) = touches.iter_just_pressed().next() {
                    let (dx, dy) = to_design(t.position(), win_w, win_h);
                    if !in_hud_zone(dx, dy) {
                        match s.angry_birds.phase {
                            TurnPhase::ReadyToAim => {
                                let near_sling = (dx - SLING_X).hypot(dy - SLING_Y) <= 150.0;
                                let in_launch = dx < 440.0 && dy > 320.0 && dy < 630.0;
                                if near_sling || in_launch {
                                    st.active_touch = Some(t.id());
                                    st.dragging = true;
                                    s.angry_birds.set_pull(dx - SLING_X, dy - SLING_Y);
                                }
                            }
                            TurnPhase::InFlight => {
                                s.angry_birds.trigger_skill();
                            }
                            _ => {}
                        }
                    }
                } else if st.dragging {
                    if mouse.pressed(MouseButton::Left) {
                        if let Some(pos) = win.cursor_position() {
                            let (dx, dy) = to_design(pos, win_w, win_h);
                            s.angry_birds.set_pull(dx - SLING_X, dy - SLING_Y);
                        }
                    } else {
                        st.dragging = false;
                        s.angry_birds.release_launch();
                    }
                } else if mouse.just_pressed(MouseButton::Left) {
                    if let Some(pos) = win.cursor_position() {
                        let (dx, dy) = to_design(pos, win_w, win_h);
                        if !in_hud_zone(dx, dy) {
                            match s.angry_birds.phase {
                                TurnPhase::ReadyToAim => {
                                    let near_sling = (dx - SLING_X).hypot(dy - SLING_Y) <= 150.0;
                                    let in_launch = dx < 440.0 && dy > 320.0 && dy < 630.0;
                                    if near_sling || in_launch {
                                        st.dragging = true;
                                        s.angry_birds.set_pull(dx - SLING_X, dy - SLING_Y);
                                    }
                                }
                                TurnPhase::InFlight => {
                                    s.angry_birds.trigger_skill();
                                }
                                _ => {}
                            }
                        }
                    }
                }
            } else {
                st.dragging = false;
                st.active_touch = None;
            }
        }
    } else {
        st.dragging = false;
        st.active_touch = None;
    }

    if s.angry_birds.save_dirty {
        s.angry_birds.save_dirty = false;
        s.persist_angry_birds();
    }
    if s.angry_birds.ui_dirty {
        s.angry_birds.ui_dirty = false;
        s.ui_dirty = true;
    }
}

pub(super) fn sync_angry_birds_canvas(
    s: Res<Session>,
    assets: Option<ResMut<AngryBirdsAssets>>,
    mut images: ResMut<Assets<Image>>,
    mut score_q: Query<&mut Text, (With<AbScoreText>, Without<AbSubScoreText>, Without<AbBirdTitle>, Without<AbBirdSub>)>,
    mut sub_score_q: Query<&mut Text, (With<AbSubScoreText>, Without<AbScoreText>, Without<AbBirdTitle>, Without<AbBirdSub>)>,
    mut star_fill_q: Query<&mut Node, With<AbStarFill>>,
    mut star_icon_q: Query<(&AbStarIcon, &mut TextColor)>,
    mut bird_title_q: Query<&mut Text, (With<AbBirdTitle>, Without<AbScoreText>, Without<AbSubScoreText>, Without<AbBirdSub>)>,
    mut bird_sub_q: Query<&mut Text, (With<AbBirdSub>, Without<AbScoreText>, Without<AbSubScoreText>, Without<AbBirdTitle>)>,
    mut bird_img_q: Query<&mut ImageNode, With<AbBirdBadgeImg>>,
    mut bird_box_q: Query<(&mut BackgroundColor, &mut BorderColor), With<AbBirdBadgeBox>>,
) {
    if s.mode != GameMode::AngryBirds || s.library_open {
        return;
    }
    let Some(mut a) = assets else { return };
    let g = &s.angry_birds;

    if g.screen == AbScreen::LevelSelect {
        let ch = g.save.selected_chapter.min(TOTAL_CHAPTERS - 1);
        let pg = g.save.selected_page.min(1);
        let biome = AbBiome::from_chapter(ch);
        if a.levels_bg_biome != biome {
            a.levels_bg_biome = biome;
            if let Some(img) = images.get_mut(&a.levels_bg_canvas) {
                img.data = Some(angry_birds_canvas::render_levels_bg(biome));
            }
        }
        let key = (ch, pg, g.preview_lock_last);
        if g.thumbs_dirty || a.thumbs_key != key {
            a.thumbs_key = key;
            let base = ch * LEVELS_PER_CHAPTER + pg * LEVELS_PER_PAGE;
            for i in 0..LEVELS_PER_PAGE {
                let idx = (base + i).min(TOTAL_LEVELS - 1);
                let locked = g.preview_lock_last && idx == 5;
                if let Some(img) = images.get_mut(&a.page_thumbs[i]) {
                    img.data = Some(angry_birds_canvas::render_level_thumb(idx, locked));
                }
            }
        }
        return;
    }

    // Lazily swap pre-baked biome panorama when changing chapters
    let biome = AbBiome::from_level(g.active_level);
    if a.battle_bg_biome != biome {
        a.battle_bg_biome = biome;
        a.battle_bg_buf = angry_birds_canvas::render_battle_bg(biome);
    }

    // Live 60-FPS battle frame render
    let mut buf = vec![0u8; AB_CW * AB_CH * 4];
    angry_birds_canvas::render_battle_frame(g, &a.battle_bg_buf, &mut buf);
    if let Some(img) = images.get_mut(&a.battle_canvas) {
        img.data = Some(buf);
    }

    // Lightweight in-place HUD updates
    let def = level_def(g.active_level);
    let best = g.save.best_scores[g.active_level];
    let pigs = g.alive_pigs();
    let score_str = format!("得分 {}", format_num(g.score));
    for mut t in &mut score_q {
        if t.0 != score_str {
            t.0 = score_str.clone();
        }
    }
    let sub_str = format!("最高 {} · 剩 {} 猪", format_num(best), pigs);
    for mut t in &mut sub_score_q {
        if t.0 != sub_str {
            t.0 = sub_str.clone();
        }
    }
    let (_, _, s3) = def.star_thresholds;
    let pct = ((g.score as f32 / s3.max(1) as f32) * 100.0).clamp(0.0, 100.0);
    for mut node in &mut star_fill_q {
        node.width = Val::Percent(pct);
    }
    let lit = if g.score >= def.star_thresholds.2 {
        3
    } else if g.score >= def.star_thresholds.1 {
        2
    } else if g.score >= def.star_thresholds.0 {
        1
    } else {
        0
    };
    for (st_idx, mut col) in &mut star_icon_q {
        col.0 = if st_idx.0 < lit { STAR_ON } else { STAR_OFF };
    }

    let badge_bird = g
        .active_bird
        .or_else(|| g.birds.iter().find(|b| b.alive).map(|b| b.kind))
        .unwrap_or(BirdKind::Red);
    let (bg_c, bd_c, txt_c) = bird_tint(badge_bird);
    let title_str = format!("{} · {}", badge_bird.name(), badge_bird.skill_title());
    let sub_str = if g.queue.is_empty() {
        "最后一只小鸟".to_string()
    } else {
        let list = g.queue.iter().map(|b| b.short_char()).collect::<Vec<_>>().join("/");
        format!("待命 {} 只（{}）", g.queue.len(), list)
    };
    for mut t in &mut bird_title_q {
        if t.0 != title_str {
            t.0 = title_str.clone();
        }
    }
    for mut t in &mut bird_sub_q {
        if t.0 != sub_str {
            t.0 = sub_str.clone();
        }
    }
    for mut img in &mut bird_img_q {
        img.image = a.bird_portraits[badge_bird.index()].clone();
    }
    for (mut bg, mut bd) in &mut bird_box_q {
        bg.0 = bg_c;
        bd.0 = bd_c;
    }
    let _ = txt_c;
}

fn bird_tint(kind: BirdKind) -> (Color, Color, Color) {
    match kind {
        BirdKind::Red => (
            Color::srgb(0.996, 0.886, 0.886),
            Color::srgb(0.988, 0.647, 0.647),
            Color::srgb(0.600, 0.106, 0.106),
        ),
        BirdKind::Blue => (
            Color::srgb(0.878, 0.949, 0.996),
            Color::srgb(0.490, 0.827, 0.988),
            Color::srgb(0.012, 0.412, 0.631),
        ),
        BirdKind::Yellow => (
            Color::srgb(0.996, 0.976, 0.765),
            Color::srgb(0.992, 0.878, 0.278),
            Color::srgb(0.706, 0.325, 0.035),
        ),
        BirdKind::Black => (
            Color::srgb(0.886, 0.910, 0.941),
            Color::srgb(0.580, 0.639, 0.722),
            Color::srgb(0.118, 0.161, 0.231),
        ),
        BirdKind::White => (
            Color::srgb(0.961, 0.953, 1.0),
            Color::srgb(0.769, 0.710, 0.992),
            Color::srgb(0.427, 0.157, 0.851),
        ),
    }
}

fn bird_tag_colors(kind: BirdKind) -> (Color, Color) {
    match kind {
        BirdKind::Red => (Color::srgb(0.996, 0.886, 0.886), Color::srgb(0.725, 0.110, 0.110)),
        BirdKind::Blue => (Color::srgb(0.878, 0.949, 0.996), Color::srgb(0.012, 0.412, 0.631)),
        BirdKind::Yellow => (Color::srgb(0.996, 0.953, 0.780), Color::srgb(0.706, 0.325, 0.035)),
        BirdKind::Black => (Color::srgb(0.945, 0.961, 0.976), Color::srgb(0.200, 0.255, 0.333)),
        BirdKind::White => (Color::srgb(0.929, 0.914, 0.996), Color::srgb(0.427, 0.157, 0.851)),
    }
}

fn format_num(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + 4);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn txt(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    value: impl Into<String>,
    size: f32,
    color: Color,
) {
    parent.spawn((
        Text::new(value),
        TextFont {
            font: font.clone(),
            font_size: size,
            ..default()
        },
        TextColor(color),
    ));
}

pub(super) fn angry_birds_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    assets: Option<&AngryBirdsAssets>,
    view_w: f32,
    view_h: f32,
) {
    let Some(a) = assets else { return };
    let k = (view_w / DESIGN_W).min(view_h / DESIGN_H).max(0.45);
    let stage_w = DESIGN_W * k;
    let stage_h = DESIGN_H * k;

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(SKY_BG),
        ))
        .with_children(|outer| {
            outer
                .spawn((
                    Node {
                        width: Val::Px(stage_w),
                        height: Val::Px(stage_h),
                        overflow: Overflow::clip(),
                        position_type: PositionType::Relative,
                        ..default()
                    },
                    BackgroundColor(SKY_BG),
                ))
                .with_children(|stage| match s.angry_birds.screen {
                    AbScreen::LevelSelect => build_level_select(stage, &s.angry_birds, art, a, k),
                    AbScreen::Battle => build_battle_hud(stage, &s.angry_birds, art, a, k),
                });
        });
}

fn biome_accent(biome: AbBiome) -> (Color, Color, Color) {
    match biome {
        AbBiome::Meadow => (EMERALD, EMERALD_LIP, Color::srgb(0.051, 0.549, 0.388)),
        AbBiome::Canyon => (Color::srgb(0.918, 0.345, 0.047), Color::srgb(0.604, 0.204, 0.071), Color::srgb(0.761, 0.255, 0.047)),
        AbBiome::Glacier => (Color::srgb(0.055, 0.647, 0.914), Color::srgb(0.012, 0.412, 0.631), Color::srgb(0.012, 0.412, 0.631)),
        AbBiome::Volcano => (Color::srgb(0.937, 0.267, 0.267), Color::srgb(0.600, 0.106, 0.106), Color::srgb(0.725, 0.110, 0.110)),
        AbBiome::NightCastle => (Color::srgb(0.427, 0.157, 0.851), Color::srgb(0.231, 0.027, 0.392), Color::srgb(0.427, 0.157, 0.851)),
    }
}

fn build_level_select(
    stage: &mut ChildSpawnerCommands,
    g: &crate::angry_birds_game::AngryBirdsGame,
    art: &Art,
    a: &AngryBirdsAssets,
    k: f32,
) {
    let f = &art.font;
    let ch = g.save.selected_chapter.min(TOTAL_CHAPTERS - 1);
    let pg = g.save.selected_page.min(1);
    let biome = AbBiome::from_chapter(ch);
    let (accent, _accent_lip, brand_sub_col) = biome_accent(biome);

    // Full biome-themed sky & hills background
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Px(DESIGN_W * k),
            height: Val::Px(DESIGN_H * k),
            ..default()
        },
        ImageNode::new(a.levels_bg_canvas.clone()),
    ));

    // Top-left back-to-library ivory pill
    stage
        .spawn((
            Button,
            ButtonTone(IVORY),
            Action::AngryBirds(AngryBirdsAction::BackToLibrary),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(22.0 * k),
                top: Val::Px(14.0 * k),
                height: Val::Px(60.0 * k),
                padding: UiRect {
                    left: Val::Px(9.0 * k),
                    right: Val::Px(20.0 * k),
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                },
                align_items: AlignItems::Center,
                column_gap: Val::Px(11.0 * k),
                border: UiRect {
                    left: Val::Px(1.8 * k),
                    right: Val::Px(1.8 * k),
                    top: Val::Px(1.8 * k),
                    bottom: Val::Px(3.5 * k),
                },
                ..default()
            },
            BackgroundColor(IVORY),
            BorderColor(IVORY_LIP),
            BorderRadius::all(Val::Px(18.0 * k)),
        ))
        .with_children(|pill| {
            pill.spawn((
                Node {
                    width: Val::Px(44.0 * k),
                    height: Val::Px(44.0 * k),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect {
                        bottom: Val::Px(3.0 * k),
                        ..UiRect::all(Val::Px(1.2 * k))
                    },
                    ..default()
                },
                BackgroundColor(CRIMSON),
                BorderColor(CRIMSON_DARK),
                BorderRadius::all(Val::Px(13.0 * k)),
            ))
            .with_children(|crest| txt(crest, f, "库", 19.0 * k, Color::WHITE));
            pill.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(1.0 * k),
                ..default()
            })
            .with_children(|col| {
                txt(col, f, "怒鸟弹弓", 21.0 * k, INK);
                txt(col, f, "返回游戏库", 12.0 * k, brand_sub_col);
            });
        });

    // Top-center 5-chapter navigation bar (matching design_ab_60_levels.png)
    stage
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(404.0 * k),
                top: Val::Px(14.0 * k),
                width: Val::Px(760.0 * k),
                height: Val::Px(60.0 * k),
                padding: UiRect::all(Val::Px(6.0 * k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(5.0 * k),
                border: UiRect {
                    left: Val::Px(1.8 * k),
                    right: Val::Px(1.8 * k),
                    top: Val::Px(1.8 * k),
                    bottom: Val::Px(3.5 * k),
                },
                ..default()
            },
            BackgroundColor(IVORY),
            BorderColor(IVORY_LIP),
            BorderRadius::all(Val::Px(18.0 * k)),
        ))
        .with_children(|nav| {
            for (ci, bm) in AbBiome::ALL.iter().copied().enumerate() {
                let active = ci == ch;
                let (bm_col, bm_lip, _) = biome_accent(bm);
                nav.spawn((
                    Button,
                    ButtonTone(if active { bm_col } else { Color::NONE }),
                    Action::AngryBirds(AngryBirdsAction::SelectChapter(ci)),
                    Node {
                        height: Val::Px(46.0 * k),
                        padding: UiRect::horizontal(Val::Px(14.0 * k)),
                        flex_grow: 1.0,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(6.0 * k),
                        border: if active { UiRect::bottom(Val::Px(3.0 * k)) } else { UiRect::ZERO },
                        ..default()
                    },
                    BackgroundColor(if active { bm_col } else { Color::NONE }),
                    BorderColor(if active { bm_lip } else { Color::NONE }),
                    BorderRadius::all(Val::Px(12.0 * k)),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Node {
                            width: Val::Px(8.0 * k),
                            height: Val::Px(8.0 * k),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(if active { Color::srgb(0.992, 0.878, 0.278) } else { bm_col }),
                        BorderRadius::all(Val::Px(99.0 * k)),
                    ));
                    btn.spawn((
                        Text::new(bm.short_name()),
                        TextLayout::new_with_no_wrap(),
                        TextFont { font: f.clone(), font_size: 14.5 * k, ..default() },
                        TextColor(if active { Color::WHITE } else { Color::srgb(0.290, 0.353, 0.439) }),
                    ));
                });
            }
        });

    // Top-right star total pill (X / 180 星)
    let star_text = format!("{} / {} 星", g.earned_stars(), g.max_stars());
    stage
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(22.0 * k),
                top: Val::Px(14.0 * k),
                height: Val::Px(60.0 * k),
                padding: UiRect::horizontal(Val::Px(20.0 * k)),
                align_items: AlignItems::Center,
                column_gap: Val::Px(9.0 * k),
                border: UiRect {
                    left: Val::Px(1.8 * k),
                    right: Val::Px(1.8 * k),
                    top: Val::Px(1.8 * k),
                    bottom: Val::Px(3.5 * k),
                },
                ..default()
            },
            BackgroundColor(IVORY),
            BorderColor(IVORY_LIP),
            BorderRadius::all(Val::Px(18.0 * k)),
        ))
        .with_children(|pill| {
            txt(pill, f, "★", 21.0 * k, STAR_ON);
            txt(pill, f, star_text, 17.5 * k, AMBER_DARK);
        });

    // Sub-bar: Chapter badge + 2-page toggle (matching design_ab_60_levels.png)
    let ch_start = ch * LEVELS_PER_CHAPTER + 1;
    let p0_label = format!("前 6 关（{}~{}）", ch_start, ch_start + 5);
    let p1_label = format!("后 6 关（{}~{}）", ch_start + 6, ch_start + 11);
    stage
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(22.0 * k),
            top: Val::Px(86.0 * k),
            width: Val::Px(938.0 * k),
            height: Val::Px(42.0 * k),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|sub| {
            sub.spawn((
                Node {
                    height: Val::Px(38.0 * k),
                    padding: UiRect::horizontal(Val::Px(16.0 * k)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0 * k),
                    border: UiRect::all(Val::Px(1.4 * k)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.094, 0.078, 0.220, 0.72)),
                BorderColor(Color::srgba(0.769, 0.710, 0.992, 0.36)),
                BorderRadius::all(Val::Px(12.0 * k)),
            ))
            .with_children(|cl| {
                cl.spawn((
                    Node {
                        height: Val::Px(22.0 * k),
                        padding: UiRect::horizontal(Val::Px(9.0 * k)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(accent),
                    BorderRadius::all(Val::Px(99.0 * k)),
                ))
                .with_children(|bd| {
                    bd.spawn((
                        Text::new(format!("第 {} 章", ch + 1)),
                        TextLayout::new_with_no_wrap(),
                        TextFont { font: f.clone(), font_size: 12.0 * k, ..default() },
                        TextColor(Color::srgb(0.996, 0.941, 0.541)),
                    ));
                });
                txt(cl, f, format!("{} · {}", biome.chapter_name(), biome.tagline()), 15.0 * k, Color::srgb(0.961, 0.953, 1.0));
            });

            sub.spawn((
                Node {
                    height: Val::Px(38.0 * k),
                    padding: UiRect::all(Val::Px(3.0 * k)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(4.0 * k),
                    border: UiRect::all(Val::Px(1.4 * k)),
                    ..default()
                },
                BackgroundColor(IVORY),
                BorderColor(IVORY_LIP),
                BorderRadius::all(Val::Px(12.0 * k)),
            ))
            .with_children(|pt| {
                for (pi, label) in [(0, p0_label), (1, p1_label)] {
                    let act = pi == pg;
                    pt.spawn((
                        Button,
                        ButtonTone(if act { AMBER } else { Color::NONE }),
                        Action::AngryBirds(AngryBirdsAction::SelectPage(pi)),
                        Node {
                            height: Val::Px(30.0 * k),
                            padding: UiRect::horizontal(Val::Px(15.0 * k)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: if act { UiRect::bottom(Val::Px(2.0 * k)) } else { UiRect::ZERO },
                            ..default()
                        },
                        BackgroundColor(if act { AMBER } else { Color::NONE }),
                        BorderColor(if act { AMBER_DARK } else { Color::NONE }),
                        BorderRadius::all(Val::Px(9.0 * k)),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(label),
                            TextLayout::new_with_no_wrap(),
                            TextFont { font: f.clone(), font_size: 13.5 * k, ..default() },
                            TextColor(if act { Color::WHITE } else { Color::srgb(0.278, 0.333, 0.412) }),
                        ));
                    });
                }
            });
        });

    // Left 2×3 Stage Cards Grid (left 22, top 136, w 938, h 558, gap 16)
    let page_start = ch * LEVELS_PER_CHAPTER + pg * LEVELS_PER_PAGE;
    stage
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(22.0 * k),
            top: Val::Px(136.0 * k),
            width: Val::Px(938.0 * k),
            height: Val::Px(558.0 * k),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(16.0 * k),
            row_gap: Val::Px(16.0 * k),
            align_content: AlignContent::FlexStart,
            ..default()
        })
        .with_children(|grid| {
            let card_w = (938.0 - 32.0) / 3.0;
            let card_h = (558.0 - 16.0) / 2.0;
            for slot in 0..LEVELS_PER_PAGE {
                let idx = (page_start + slot).min(TOTAL_LEVELS - 1);
                let def = level_def(idx);
                let is_sel = g.save.selected_level == idx;
                let locked = g.preview_lock_last && idx == 5;
                let is_final_boss = idx == TOTAL_LEVELS - 1;
                let stars = g.save.stars.get(idx).copied().unwrap_or(0);
                let best = g.save.best_scores.get(idx).copied().unwrap_or(0);

                let gold_card = (is_sel || is_final_boss) && !locked;
                let card_bg = if locked {
                    Color::srgb(0.878, 0.910, 0.941)
                } else if gold_card {
                    AMBER_CREAM
                } else {
                    IVORY
                };
                let card_edge = if gold_card { AMBER } else if locked { Color::srgb(0.702, 0.761, 0.820) } else { IVORY_LIP };

                grid.spawn((
                    Button,
                    ButtonTone(card_bg),
                    Action::AngryBirds(AngryBirdsAction::SelectLevel(idx)),
                    Node {
                        width: Val::Px(card_w * k),
                        height: Val::Px(card_h * k),
                        padding: UiRect::axes(Val::Px(18.0 * k), Val::Px(14.0 * k)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        border: UiRect {
                            left: Val::Px((if gold_card { 3.0 } else { 2.0 }) * k),
                            right: Val::Px((if gold_card { 3.0 } else { 2.0 }) * k),
                            top: Val::Px((if gold_card { 3.0 } else { 2.0 }) * k),
                            bottom: Val::Px(5.0 * k),
                        },
                        ..default()
                    },
                    BackgroundColor(card_bg),
                    BorderColor(card_edge),
                    BorderRadius::all(Val::Px(22.0 * k)),
                ))
                .with_children(|card| {
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|top| {
                        top.spawn(Node {
                            align_items: AlignItems::Baseline,
                            column_gap: Val::Px(7.0 * k),
                            ..default()
                        })
                        .with_children(|nw| {
                            txt(nw, f, &def.code, 22.0 * k, if gold_card { AMBER_TITLE } else { INK });
                            txt(nw, f, format!("第 {} 关", idx + 1), 12.5 * k, if gold_card { AMBER_DARK } else { MUTED });
                        });
                        let (badge_txt, b_bg, b_fg, b_bd) = if locked {
                            ("未解锁", Color::srgb(0.796, 0.835, 0.882), Color::srgb(0.278, 0.333, 0.412), Color::srgb(0.580, 0.639, 0.722))
                        } else if is_final_boss {
                            ("终极BOSS", CRIMSON, Color::srgb(0.996, 0.941, 0.541), Color::srgb(0.992, 0.878, 0.278))
                        } else if def.is_boss {
                            ("关底BOSS", CRIMSON, Color::WHITE, Color::srgb(0.996, 0.886, 0.886))
                        } else if is_sel {
                            ("正在挑战", AMBER, Color::WHITE, Color::srgb(1.0, 0.969, 0.839))
                        } else if stars > 0 {
                            ("已通关", EMERALD_SOFT, Color::srgb(0.020, 0.588, 0.412), EMERALD_EDGE)
                        } else {
                            ("待挑战", Color::srgb(1.0, 0.984, 0.922), AMBER_DARK, Color::srgb(0.988, 0.827, 0.302))
                        };
                        top.spawn((
                            Node {
                                height: Val::Px(23.0 * k),
                                padding: UiRect::horizontal(Val::Px(10.0 * k)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(Val::Px(1.2 * k)),
                                ..default()
                            },
                            BackgroundColor(b_bg),
                            BorderColor(b_bd),
                            BorderRadius::all(Val::Px(99.0 * k)),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(badge_txt),
                                TextLayout::new_with_no_wrap(),
                                TextFont { font: f.clone(), font_size: 11.5 * k, ..default() },
                                TextColor(b_fg),
                            ));
                        });
                    });

                    // Mini fortress preview image
                    card.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(112.0 * k),
                            border: UiRect::all(Val::Px(1.5 * k)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BorderColor(if is_final_boss { Color::srgb(0.992, 0.878, 0.278) } else { Color::srgba(1.0, 1.0, 1.0, 0.92) }),
                        BorderRadius::all(Val::Px(15.0 * k)),
                        ImageNode::new(a.page_thumbs[slot].clone()),
                    ));

                    txt(card, f, def.title, 17.5 * k, INK);

                    card.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(4.0 * k),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|sr| {
                        for st in 0..3u8 {
                            txt(sr, f, "★", 23.0 * k, if st < stars { STAR_ON } else { STAR_OFF });
                        }
                    });

                    let score_label = if locked {
                        "通关 1-5 解锁".to_string()
                    } else if best > 0 {
                        format!("最高 {}", format_num(best))
                    } else {
                        "未通关".to_string()
                    };
                    txt(card, f, score_label, 13.0 * k, MUTED);
                });
            }
        });

    // Right 5-Bird Guide Card (right 22, top 86, w 562, h 608)
    let sel_def = level_def(g.save.selected_level);
    stage
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(22.0 * k),
                top: Val::Px(86.0 * k),
                width: Val::Px(562.0 * k),
                height: Val::Px(608.0 * k),
                flex_direction: FlexDirection::Column,
                overflow: Overflow::clip(),
                border: UiRect {
                    left: Val::Px(2.0 * k),
                    right: Val::Px(2.0 * k),
                    top: Val::Px(2.0 * k),
                    bottom: Val::Px(5.0 * k),
                },
                ..default()
            },
            BackgroundColor(IVORY),
            BorderColor(IVORY_LIP),
            BorderRadius::all(Val::Px(26.0 * k)),
        ))
        .with_children(|guide| {
            let head_bg = if biome == AbBiome::NightCastle { Color::srgb(0.357, 0.129, 0.714) } else { Color::srgb(0.894, 0.145, 0.251) };
            let head_bd = if biome == AbBiome::NightCastle { AMBER } else { CRIMSON_DARK };
            guide
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect {
                            left: Val::Px(24.0 * k),
                            right: Val::Px(24.0 * k),
                            top: Val::Px(18.0 * k),
                            bottom: Val::Px(14.0 * k),
                        },
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0 * k),
                        border: UiRect::bottom(Val::Px(3.0 * k)),
                        ..default()
                    },
                    BackgroundColor(head_bg),
                    BorderColor(head_bd),
                ))
                .with_children(|head| {
                    txt(head, f, "怒鸟小队 · 技能图鉴", 23.0 * k, Color::WHITE);
                    txt(head, f, "全 60 关五大主题 · 飞行中点屏触发专属技能", 13.5 * k, Color::srgba(1.0, 0.961, 0.922, 0.94));
                });

            guide
                .spawn(Node {
                    flex_grow: 1.0,
                    padding: UiRect {
                        left: Val::Px(20.0 * k),
                        right: Val::Px(20.0 * k),
                        top: Val::Px(12.0 * k),
                        bottom: Val::Px(6.0 * k),
                    },
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(9.0 * k),
                    ..default()
                })
                .with_children(|list| {
                    for kind in BirdKind::ALL {
                        let (bg_c, bd_c, _) = bird_tint(kind);
                        let (tag_bg, tag_fg) = bird_tag_colors(kind);
                        list.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(13.0 * k), Val::Px(8.0 * k)),
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(13.0 * k),
                                border: UiRect::all(Val::Px(1.5 * k)),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                            BorderColor(Color::srgb(0.898, 0.906, 0.922)),
                            BorderRadius::all(Val::Px(16.0 * k)),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                Node {
                                    width: Val::Px(50.0 * k),
                                    height: Val::Px(50.0 * k),
                                    flex_shrink: 0.0,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border: UiRect::all(Val::Px(1.5 * k)),
                                    ..default()
                                },
                                BackgroundColor(bg_c),
                                BorderColor(bd_c),
                                BorderRadius::all(Val::Px(14.0 * k)),
                            ))
                            .with_children(|icon| {
                                icon.spawn((
                                    Node {
                                        width: Val::Px(40.0 * k),
                                        height: Val::Px(40.0 * k),
                                        ..default()
                                    },
                                    ImageNode::new(a.bird_portraits[kind.index()].clone()),
                                ));
                            });

                            row.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(2.0 * k),
                                flex_grow: 1.0,
                                ..default()
                            })
                            .with_children(|info| {
                                info.spawn(Node {
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(8.0 * k),
                                    ..default()
                                })
                                .with_children(|nr| {
                                    txt(nr, f, kind.title(), 16.5 * k, INK);
                                    nr.spawn((
                                        Node {
                                            padding: UiRect::axes(Val::Px(8.0 * k), Val::Px(2.0 * k)),
                                            ..default()
                                        },
                                        BackgroundColor(tag_bg),
                                        BorderRadius::all(Val::Px(99.0 * k)),
                                    ))
                                    .with_children(|tg| txt(tg, f, kind.counter_tag(), 11.5 * k, tag_fg));
                                });
                                txt(info, f, kind.desc(), 13.0 * k, Color::srgb(0.294, 0.369, 0.451));
                            });
                        });
                    }
                });

            // New mechanic strip
            guide
                .spawn((
                    Node {
                        margin: UiRect {
                            left: Val::Px(20.0 * k),
                            right: Val::Px(20.0 * k),
                            top: Val::Px(2.0 * k),
                            bottom: Val::Px(6.0 * k),
                        },
                        padding: UiRect::axes(Val::Px(14.0 * k), Val::Px(8.0 * k)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        border: UiRect::all(Val::Px(1.2 * k)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.961, 0.953, 1.0)),
                    BorderColor(Color::srgb(0.867, 0.839, 0.996)),
                    BorderRadius::all(Val::Px(13.0 * k)),
                ))
                .with_children(|strip| {
                    txt(strip, f, "● 新机关：滚石巨球（砸掉木楔滚落）", 12.5 * k, Color::srgb(0.298, 0.114, 0.584));
                    txt(strip, f, "● 悬空石台（双层立体堡垒）", 12.5 * k, Color::srgb(0.298, 0.114, 0.584));
                });

            // CTA button
            guide
                .spawn(Node {
                    padding: UiRect {
                        left: Val::Px(20.0 * k),
                        right: Val::Px(20.0 * k),
                        top: Val::Px(6.0 * k),
                        bottom: Val::Px(16.0 * k),
                    },
                    ..default()
                })
                .with_children(|wrap| {
                    wrap.spawn((
                        Button,
                        ButtonTone(AMBER),
                        Action::AngryBirds(AngryBirdsAction::StartSelectedLevel),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(56.0 * k),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect {
                                left: Val::Px(1.5 * k),
                                right: Val::Px(1.5 * k),
                                top: Val::Px(1.5 * k),
                                bottom: Val::Px(4.5 * k),
                            },
                            ..default()
                        },
                        BackgroundColor(AMBER),
                        BorderColor(AMBER_DARK),
                        BorderRadius::all(Val::Px(17.0 * k)),
                    ))
                    .with_children(|btn| {
                        txt(
                            btn,
                            f,
                            format!("▶ 开始第 {} 关 · {}", sel_def.idx + 1, sel_def.title),
                            19.5 * k,
                            Color::WHITE,
                        );
                    });
                });
        });
}

fn build_battle_hud(
    stage: &mut ChildSpawnerCommands,
    g: &crate::angry_birds_game::AngryBirdsGame,
    art: &Art,
    a: &AngryBirdsAssets,
    k: f32,
) {
    let f = &art.font;
    let def = level_def(g.active_level);

    // Full-bleed live battle canvas
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Px(DESIGN_W * k),
            height: Val::Px(DESIGN_H * k),
            ..default()
        },
        ImageNode::new(a.battle_canvas.clone()),
    ));

    // Top-left Controls
    stage
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(18.0 * k),
            top: Val::Px(14.0 * k),
            align_items: AlignItems::Center,
            column_gap: Val::Px(10.0 * k),
            ..default()
        })
        .with_children(|left| {
            spawn_hud_icon_btn(left, a.icon_back.clone(), GREEN_BTN, GREEN_LIP, AngryBirdsAction::BackToLevels, k);
            spawn_hud_icon_btn(left, a.icon_retry.clone(), AMBER, AMBER_DARK, AngryBirdsAction::RestartLevel, k);
            spawn_hud_icon_btn(left, a.icon_zoom.clone(), SKY_BTN, SKY_LIP, AngryBirdsAction::ToggleZoom, k);

            left.spawn((
                Node {
                    height: Val::Px(48.0 * k),
                    padding: UiRect::horizontal(Val::Px(20.0 * k)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0 * k),
                    border: UiRect {
                        left: Val::Px(1.8 * k),
                        right: Val::Px(1.8 * k),
                        top: Val::Px(1.8 * k),
                        bottom: Val::Px(3.5 * k),
                    },
                    ..default()
                },
                BackgroundColor(IVORY),
                BorderColor(IVORY_LIP),
                BorderRadius::all(Val::Px(15.0 * k)),
            ))
            .with_children(|sp| {
                if def.is_boss {
                    sp.spawn((
                        Node {
                            height: Val::Px(22.0 * k),
                            padding: UiRect::horizontal(Val::Px(9.0 * k)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(CRIMSON),
                        BorderRadius::all(Val::Px(99.0 * k)),
                    ))
                    .with_children(|tg| {
                        tg.spawn((
                            Text::new(if g.active_level == TOTAL_LEVELS - 1 { "最终决战" } else { "关底" }),
                            TextLayout::new_with_no_wrap(),
                            TextFont { font: f.clone(), font_size: 11.5 * k, ..default() },
                            TextColor(Color::srgb(0.996, 0.941, 0.541)),
                        ));
                    });
                    txt(sp, f, format!("第 {} 关 · {}", g.active_level + 1, def.title), 16.5 * k, INK);
                } else {
                    sp.spawn((
                        Node {
                            width: Val::Px(11.0 * k),
                            height: Val::Px(11.0 * k),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.937, 0.267, 0.267)),
                        BorderRadius::all(Val::Px(99.0 * k)),
                    ));
                    txt(sp, f, format!("第 {} 关 · {}", def.code, def.title), 16.5 * k, INK);
                }
            });
        });

    // Top-right Score & Stars Pill
    let best = g.save.best_scores[g.active_level];
    let lit = if g.score >= def.star_thresholds.2 {
        3
    } else if g.score >= def.star_thresholds.1 {
        2
    } else if g.score >= def.star_thresholds.0 {
        1
    } else {
        0
    };
    let fill_pct = ((g.score as f32 / def.star_thresholds.2.max(1) as f32) * 100.0).clamp(0.0, 100.0);

    stage
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(18.0 * k),
                top: Val::Px(14.0 * k),
                height: Val::Px(64.0 * k),
                padding: UiRect::horizontal(Val::Px(20.0 * k)),
                align_items: AlignItems::Center,
                column_gap: Val::Px(18.0 * k),
                border: UiRect {
                    left: Val::Px(1.8 * k),
                    right: Val::Px(1.8 * k),
                    top: Val::Px(1.8 * k),
                    bottom: Val::Px(3.5 * k),
                },
                ..default()
            },
            BackgroundColor(IVORY),
            BorderColor(IVORY_LIP),
            BorderRadius::all(Val::Px(18.0 * k)),
        ))
        .with_children(|right| {
            // Stars + progress track
            right
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0 * k),
                    width: Val::Px(132.0 * k),
                    ..default()
                })
                .with_children(|track| {
                    track
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::horizontal(Val::Px(4.0 * k)),
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        })
                        .with_children(|si| {
                            for idx in 0..3u8 {
                                si.spawn((
                                    AbStarIcon(idx),
                                    Text::new("★"),
                                    TextFont { font: f.clone(), font_size: 18.0 * k, ..default() },
                                    TextColor(if idx < lit { STAR_ON } else { STAR_OFF }),
                                ));
                            }
                        });
                    track
                        .spawn((
                            Node {
                                width: Val::Px(132.0 * k),
                                height: Val::Px(9.0 * k),
                                overflow: Overflow::clip(),
                                border: UiRect::all(Val::Px(1.0 * k)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.886, 0.910, 0.941)),
                            BorderColor(Color::srgb(0.796, 0.835, 0.882)),
                            BorderRadius::all(Val::Px(99.0 * k)),
                        ))
                        .with_children(|bar| {
                            bar.spawn((
                                AbStarFill,
                                Node {
                                    height: Val::Percent(100.0),
                                    width: Val::Percent(fill_pct),
                                    ..default()
                                },
                                BackgroundColor(AMBER),
                                BorderRadius::all(Val::Px(99.0 * k)),
                            ));
                        });
                });

            // Score text column
            right
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::End,
                    row_gap: Val::Px(2.0 * k),
                    ..default()
                })
                .with_children(|sc| {
                    sc.spawn((
                        AbScoreText,
                        Text::new(format!("得分 {}", format_num(g.score))),
                        TextFont { font: f.clone(), font_size: 21.5 * k, ..default() },
                        TextColor(AMBER_DARK),
                    ));
                    sc.spawn((
                        AbSubScoreText,
                        Text::new(format!("最高 {} · 剩 {} 猪", format_num(best), g.alive_pigs())),
                        TextFont { font: f.clone(), font_size: 12.0 * k, ..default() },
                        TextColor(MUTED),
                    ));
                });
        });

    // Bottom-left Tip Pill
    stage
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(20.0 * k),
                top: Val::Px(652.0 * k),
                height: Val::Px(46.0 * k),
                padding: UiRect {
                    left: Val::Px(10.0 * k),
                    right: Val::Px(20.0 * k),
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                },
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0 * k),
                border: UiRect {
                    left: Val::Px(1.8 * k),
                    right: Val::Px(1.8 * k),
                    top: Val::Px(1.8 * k),
                    bottom: Val::Px(3.0 * k),
                },
                ..default()
            },
            BackgroundColor(IVORY),
            BorderColor(IVORY_LIP),
            BorderRadius::all(Val::Px(15.0 * k)),
        ))
        .with_children(|tip| {
            let (tag_label, tag_col, tip_msg) = if let Some(msg) = def.tip {
                ("提示", Color::srgb(0.427, 0.157, 0.851), msg)
            } else {
                ("操作", CRIMSON, "按住弹弓向后拉瞄准 · 松手发射 · 飞行中点屏放技能")
            };
            tip.spawn((
                Node {
                    width: Val::Px(50.0 * k),
                    height: Val::Px(26.0 * k),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(tag_col),
                BorderRadius::all(Val::Px(10.0 * k)),
            ))
            .with_children(|tag| {
                tag.spawn((
                    Text::new(tag_label),
                    TextLayout::new_with_no_wrap(),
                    TextFont { font: f.clone(), font_size: 13.5 * k, ..default() },
                    TextColor(Color::WHITE),
                ));
            });
            txt(tip, f, tip_msg, 14.5 * k, Color::srgb(0.141, 0.220, 0.302));
        });

    // Bottom-right Active Bird Badge
    let badge_bird = g
        .active_bird
        .or_else(|| g.birds.iter().find(|b| b.alive).map(|b| b.kind))
        .unwrap_or(BirdKind::Red);
    let (bg_c, bd_c, txt_c) = bird_tint(badge_bird);
    let sub_str = if g.queue.is_empty() {
        "最后一只小鸟".to_string()
    } else {
        let list = g.queue.iter().map(|b| b.short_char()).collect::<Vec<_>>().join("/");
        format!("待命 {} 只（{}）", g.queue.len(), list)
    };

    stage
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(20.0 * k),
                top: Val::Px(646.0 * k),
                height: Val::Px(54.0 * k),
                padding: UiRect {
                    left: Val::Px(10.0 * k),
                    right: Val::Px(18.0 * k),
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                },
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0 * k),
                border: UiRect {
                    left: Val::Px(1.8 * k),
                    right: Val::Px(1.8 * k),
                    top: Val::Px(1.8 * k),
                    bottom: Val::Px(3.0 * k),
                },
                ..default()
            },
            BackgroundColor(IVORY),
            BorderColor(IVORY_LIP),
            BorderRadius::all(Val::Px(16.0 * k)),
        ))
        .with_children(|badge| {
            badge
                .spawn((
                    AbBirdBadgeBox,
                    Node {
                        width: Val::Px(38.0 * k),
                        height: Val::Px(38.0 * k),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(Val::Px(1.5 * k)),
                        ..default()
                    },
                    BackgroundColor(bg_c),
                    BorderColor(bd_c),
                    BorderRadius::all(Val::Px(12.0 * k)),
                ))
                .with_children(|wrap| {
                    wrap.spawn((
                        AbBirdBadgeImg,
                        Node {
                            width: Val::Px(30.0 * k),
                            height: Val::Px(30.0 * k),
                            ..default()
                        },
                        ImageNode::new(a.bird_portraits[badge_bird.index()].clone()),
                    ));
                });

            badge
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(1.0 * k),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn((
                        AbBirdTitle,
                        Text::new(format!("{} · {}", badge_bird.name(), badge_bird.skill_title())),
                        TextFont { font: f.clone(), font_size: 15.5 * k, ..default() },
                        TextColor(txt_c),
                    ));
                    col.spawn((
                        AbBirdSub,
                        Text::new(sub_str),
                        TextFont { font: f.clone(), font_size: 12.0 * k, ..default() },
                        TextColor(MUTED),
                    ));
                });
        });

    // Victory / Defeat Modal Overlay
    if g.outcome != AbOutcome::Playing {
        build_outcome_modal(stage, g, f, k);
    }
}

fn spawn_hud_icon_btn(
    parent: &mut ChildSpawnerCommands,
    icon: Handle<Image>,
    bg: Color,
    lip: Color,
    action: AngryBirdsAction,
    k: f32,
) {
    parent
        .spawn((
            Button,
            ButtonTone(bg),
            Action::AngryBirds(action),
            Node {
                width: Val::Px(48.0 * k),
                height: Val::Px(48.0 * k),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect {
                    left: Val::Px(1.6 * k),
                    right: Val::Px(1.6 * k),
                    top: Val::Px(1.6 * k),
                    bottom: Val::Px(3.5 * k),
                },
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(lip),
            BorderRadius::all(Val::Px(15.0 * k)),
        ))
        .with_children(|btn| {
            btn.spawn((
                Node {
                    width: Val::Px(24.0 * k),
                    height: Val::Px(24.0 * k),
                    ..default()
                },
                ImageNode::new(icon),
            ));
        });
}

fn build_outcome_modal(
    stage: &mut ChildSpawnerCommands,
    g: &crate::angry_birds_game::AngryBirdsGame,
    f: &Handle<Font>,
    k: f32,
) {
    let def = level_def(g.active_level);
    stage
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.14, 0.24, 0.56)),
            GlobalZIndex(40),
        ))
        .with_children(|dim| {
            dim.spawn((
                Node {
                    width: Val::Px(480.0 * k),
                    padding: UiRect::all(Val::Px(28.0 * k)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(16.0 * k),
                    border: UiRect {
                        left: Val::Px(2.5 * k),
                        right: Val::Px(2.5 * k),
                        top: Val::Px(2.5 * k),
                        bottom: Val::Px(6.0 * k),
                    },
                    ..default()
                },
                BackgroundColor(IVORY),
                BorderColor(IVORY_LIP),
                BorderRadius::all(Val::Px(26.0 * k)),
            ))
            .with_children(|card| match g.outcome {
                AbOutcome::Victory { stars, bird_bonus, total_score } => {
                    let v_title = if g.active_level == TOTAL_LEVELS - 1 {
                        "全 60 关终极通关！".to_string()
                    } else {
                        format!("第 {} 关 · 通关成功", g.active_level + 1)
                    };
                    txt(card, f, v_title, 26.0 * k, EMERALD);
                    card.spawn(Node { column_gap: Val::Px(12.0 * k), ..default() }).with_children(|sr| {
                        for st in 0..3u8 {
                            txt(sr, f, "★", 46.0 * k, if st < stars { STAR_ON } else { STAR_OFF });
                        }
                    });
                    txt(card, f, format!("总得分 {}", format_num(total_score)), 24.0 * k, AMBER_DARK);
                    txt(
                        card,
                        f,
                        format!("剩余小鸟奖励 +{}", format_num(bird_bonus)),
                        14.5 * k,
                        MUTED,
                    );
                    card.spawn(Node { column_gap: Val::Px(12.0 * k), margin: UiRect::top(Val::Px(6.0 * k)), ..default() })
                        .with_children(|row| {
                            modal_btn(row, f, "返回选关", IVORY_SOFT, IVORY_LIP, INK, AngryBirdsAction::BackToLevels, 126.0, k);
                            modal_btn(row, f, "重玩本关", SKY_BTN, SKY_LIP, Color::WHITE, AngryBirdsAction::RestartLevel, 126.0, k);
                            if g.active_level + 1 < TOTAL_LEVELS {
                                modal_btn(row, f, "下一关 ▶", AMBER, AMBER_DARK, Color::WHITE, AngryBirdsAction::NextLevel, 138.0, k);
                            }
                        });
                }
                AbOutcome::Defeat => {
                    txt(card, f, format!("第 {} 关 · 再试一次", def.code), 26.0 * k, CRIMSON);
                    txt(
                        card,
                        f,
                        format!("还有 {} 只小猪守在堡垒里", g.alive_pigs()),
                        16.5 * k,
                        MUTED,
                    );
                    txt(card, f, format!("本局得分 {}", format_num(g.score)), 20.0 * k, INK);
                    card.spawn(Node { column_gap: Val::Px(14.0 * k), margin: UiRect::top(Val::Px(6.0 * k)), ..default() })
                        .with_children(|row| {
                            modal_btn(row, f, "返回选关", IVORY_SOFT, IVORY_LIP, INK, AngryBirdsAction::BackToLevels, 150.0, k);
                            modal_btn(row, f, "重新挑战", AMBER, AMBER_DARK, Color::WHITE, AngryBirdsAction::RestartLevel, 150.0, k);
                        });
                }
                AbOutcome::Playing => {}
            });
        });
}

fn modal_btn(
    row: &mut ChildSpawnerCommands,
    f: &Handle<Font>,
    label: &str,
    bg: Color,
    lip: Color,
    fg: Color,
    action: AngryBirdsAction,
    width: f32,
    k: f32,
) {
    row.spawn((
        Button,
        ButtonTone(bg),
        Action::AngryBirds(action),
        Node {
            width: Val::Px(width * k),
            height: Val::Px(48.0 * k),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect {
                left: Val::Px(1.5 * k),
                right: Val::Px(1.5 * k),
                top: Val::Px(1.5 * k),
                bottom: Val::Px(4.0 * k),
            },
            ..default()
        },
        BackgroundColor(bg),
        BorderColor(lip),
        BorderRadius::all(Val::Px(14.0 * k)),
    ))
    .with_children(|btn| txt(btn, f, label, 16.0 * k, fg));
}
