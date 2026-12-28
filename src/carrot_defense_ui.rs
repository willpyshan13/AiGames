//! 《保卫萝卜 · 萌系塔防》1:1 Pixar-3D 设计稿 UI、无底栏点选建塔/射程圈/集火交互与实时精灵池同步。
//! 严格还原已确认的 3 张 1568×720 手机横屏正式稿：
//!   - `design_carrot_01_levels.png`（天际浮岛选关大地图 + 5 主题 + 12 点阵）
//!   - `design_carrot_02_battle.png`（无底栏核心战斗 + 原地建塔条 + 白射程圈升级/卖 + 红准星集火）
//!   - `design_carrot_03_victory.png`（3D 金萝卜吉祥物勋章 + 双徽章结算板）

use super::*;
use crate::carrot_defense_canvas::{self, CD_CH, CD_CW, MINI_H, MINI_W};
use crate::carrot_defense_game::{
    CarrotDefenseGame, CarrotMedal, CdOutcome, CdScreen, SelectionState,
};
use crate::carrot_defense_levels::{
    cell_center, iso_range_radii, level_def, CdTheme, MonsterKind, PropKind, TurretKind, CELL_H,
    DESIGN_H, DESIGN_W, LEVELS_PER_CHAPTER, TOTAL_CHAPTERS, TOTAL_LEVELS,
};
use bevy::image::ImageSampler;
use bevy::render::render_asset::RenderAssetUsages;

const MAX_PROPS: usize = 24;
const MAX_TURRETS: usize = 52;
const MAX_MONSTERS: usize = 28;
const MAX_POPUPS: usize = 12;

const SKY_BG: Color = Color::srgb(0.60, 0.78, 0.44);
const CREAM_TOP: Color = Color::srgba(1.0, 0.984, 0.935, 0.96);
const CREAM_PANEL: Color = Color::srgb(0.992, 0.968, 0.906);
const WOOD_RIM: Color = Color::srgb(0.76, 0.54, 0.28);
const WOOD_DARK: Color = Color::srgb(0.58, 0.36, 0.16);
const INK_BROWN: Color = Color::srgb(0.30, 0.17, 0.07);
const MUTED_BROWN: Color = Color::srgb(0.45, 0.30, 0.16);
const GOLD_BTN: Color = Color::srgb(0.96, 0.62, 0.14);
const GOLD_LIP: Color = Color::srgb(0.69, 0.36, 0.05);
const EMERALD: Color = Color::srgb(0.18, 0.72, 0.32);
const EMERALD_LIP: Color = Color::srgb(0.09, 0.47, 0.18);
const CORAL: Color = Color::srgb(0.91, 0.28, 0.23);
const CORAL_LIP: Color = Color::srgb(0.62, 0.14, 0.11);
const ESPRESSO_BAR: Color = Color::srgba(0.188, 0.122, 0.078, 0.92);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CarrotDefenseAction {
    BackToLibrary,
    SelectChapter(usize),
    SelectLevel(usize),
    StepLevel(isize),
    StartSelectedLevel,
    RestartLevel,
    BackToLevels,
    NextLevel,
    ToggleSpeed,
    TogglePause,
    ToggleMenu,
    CloseMenu,
    BuildTurret(TurretKind),
    UpgradeSelected,
    SellSelected,
    #[allow(dead_code)]
    QaTapGrid(u8, u8),
    #[allow(dead_code)]
    QaSelectEmpty,
    #[allow(dead_code)]
    QaSelectChest,
    #[allow(dead_code)]
    QaSelectTurret,
    #[allow(dead_code)]
    QaTriggerVictory,
}

pub(super) fn apply_carrot_defense_action(s: &mut Session, action: CarrotDefenseAction) {
    let g = &mut s.carrot_defense;
    match action {
        CarrotDefenseAction::BackToLibrary => {
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        CarrotDefenseAction::SelectChapter(ch) => g.select_chapter(ch),
        CarrotDefenseAction::SelectLevel(idx) => {
            if g.save.selected_level == idx {
                g.load_level(idx, true);
            } else {
                g.select_level_in_carousel(idx);
            }
        }
        CarrotDefenseAction::StepLevel(delta) => g.step_selected_level(delta),
        CarrotDefenseAction::StartSelectedLevel => {
            let idx = g.save.selected_level;
            g.load_level(idx, true);
        }
        CarrotDefenseAction::RestartLevel => {
            let idx = g.active_level;
            g.load_level(idx, true);
        }
        CarrotDefenseAction::BackToLevels => {
            g.screen = CdScreen::LevelSelect;
            g.outcome = CdOutcome::Playing;
            g.menu_open = false;
            g.save.selected_level = g.active_level;
            g.save.selected_chapter = g.active_level / LEVELS_PER_CHAPTER;
            g.ui_dirty = true;
        }
        CarrotDefenseAction::NextLevel => {
            let next = (g.active_level + 1).min(TOTAL_LEVELS - 1);
            g.load_level(next, true);
        }
        CarrotDefenseAction::ToggleSpeed => g.toggle_speed(),
        CarrotDefenseAction::TogglePause => g.toggle_pause(),
        CarrotDefenseAction::ToggleMenu => {
            g.menu_open = !g.menu_open;
            g.ui_dirty = true;
        }
        CarrotDefenseAction::CloseMenu => {
            g.menu_open = false;
            g.ui_dirty = true;
        }
        CarrotDefenseAction::BuildTurret(kind) => {
            g.build_on_selected(kind);
        }
        CarrotDefenseAction::UpgradeSelected => {
            g.upgrade_selected();
        }
        CarrotDefenseAction::SellSelected => {
            g.sell_selected();
        }
        CarrotDefenseAction::QaTapGrid(col, row) => {
            g.tap_grid(col, row);
        }
        CarrotDefenseAction::QaSelectEmpty => {
            // Prefer central scenic open bend tiles for balanced isometric composition
            let candidates = [(3u8, 4u8), (6u8, 3u8), (4u8, 2u8), (7u8, 4u8), (5u8, 2u8), (9u8, 3u8)];
            let target = candidates
                .into_iter()
                .find(|&(c, r)| !g.is_tile_occupied(c, r))
                .or_else(|| {
                    (0..crate::carrot_defense_levels::GRID_COLS as u8)
                        .flat_map(|c| (0..crate::carrot_defense_levels::GRID_ROWS as u8).map(move |r| (c, r)))
                        .find(|&(c, r)| !g.is_tile_occupied(c, r))
                });
            if let Some((c, r)) = target {
                g.tap_grid(c, r);
            }
        }
        CarrotDefenseAction::QaSelectChest => {
            let target = g
                .props
                .iter()
                .find(|p| p.kind == PropKind::Chest)
                .or_else(|| g.props.first())
                .map(|p| (p.col, p.row));
            if let Some((c, r)) = target {
                g.tap_grid(c, r);
            }
        }
        CarrotDefenseAction::QaSelectTurret => {
            if let Some((c, r)) = g.turrets.first().map(|t| (t.col, t.row)) {
                g.tap_grid(c, r);
            }
        }
        CarrotDefenseAction::QaTriggerVictory => {
            g.trigger_victory_for_qa();
        }
    }
    if g.save_dirty {
        g.save_dirty = false;
        s.persist_carrot_defense();
    }
    s.ui_dirty = true;
}

#[derive(Resource)]
pub(super) struct CarrotDefenseAssets {
    bg_map: Handle<Image>,
    diorama_sky: Handle<Image>,
    bg_victory_bokeh: Handle<Image>,
    bg_themes: [Handle<Image>; TOTAL_CHAPTERS],
    turrets: [Handle<Image>; 8],
    props: [Handle<Image>; 6],
    monsters: [Handle<Image>; 5],
    portal_arch: Handle<Image>,
    carrot_normal: Handle<Image>,
    golden_medallion: Handle<Image>,
    ui_coin: Handle<Image>,
    ui_heart: Handle<Image>,
    ui_crown: Handle<Image>,
    ui_pause: Handle<Image>,
    ui_play: Handle<Image>,
    ui_menu: Handle<Image>,
    ui_sparkles: Handle<Image>,

    battle_canvas: Handle<Image>,
    vfx_top_canvas: Handle<Image>,
    terrain_buf: Vec<u8>,
    terrain_level: usize,

    minimap_canvas: Handle<Image>,
    minimap_prev: Handle<Image>,
    minimap_next: Handle<Image>,
    minimap_level: usize,
}

#[derive(Component)]
pub(super) struct CdGoldText;
#[derive(Component)]
pub(super) struct CdWaveText;
#[derive(Component)]
pub(super) struct CdPropCountText;
#[derive(Component)]
pub(super) struct CdCarrotHpText;

#[derive(Component)]
pub(super) struct CdPropSprite(usize);
#[derive(Component)]
pub(super) struct CdTurretSprite(usize);
#[derive(Component)]
pub(super) struct CdTurretTierText(usize);
#[derive(Component)]
pub(super) struct CdMonsterSprite(usize);
#[derive(Component)]
pub(super) struct CdPopupText(usize);
#[derive(Component)]
pub(super) struct CdCarrotSprite;

fn make_image_from_rgba(w: usize, h: usize, data: Vec<u8>) -> Image {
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

pub(super) fn setup_carrot_defense_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    let bg_map = asset_server.load("carrot_defense/bg_map.webp");
    let diorama_sky = asset_server.load("carrot_defense/diorama_sky.webp");
    let bg_victory_bokeh = asset_server.load("carrot_defense/bg_victory_bokeh.webp");
    let bg_themes = std::array::from_fn(|i| asset_server.load(CdTheme::from_chapter(i).bg_asset()));
    let turrets = std::array::from_fn(|i| asset_server.load(TurretKind::ALL[i].asset_path()));
    let props = [
        asset_server.load(PropKind::Chest.asset_path()),
        asset_server.load(PropKind::Lollipop.asset_path()),
        asset_server.load(PropKind::IceCream.asset_path()),
        asset_server.load(PropKind::Pine.asset_path()),
        asset_server.load(PropKind::Mushroom.asset_path()),
        asset_server.load(PropKind::Crystal.asset_path()),
    ];
    let monsters = [
        asset_server.load(MonsterKind::Pink.asset_path()),
        asset_server.load(MonsterKind::Purple.asset_path()),
        asset_server.load(MonsterKind::BlueFast.asset_path()),
        asset_server.load(MonsterKind::Green.asset_path()),
        asset_server.load(MonsterKind::Boss.asset_path()),
    ];
    let portal_arch = asset_server.load("carrot_defense/portal_arch.webp");
    let carrot_normal = asset_server.load("carrot_defense/carrot_normal.webp");
    let golden_medallion = asset_server.load("carrot_defense/golden_carrot_medallion.webp");
    let ui_coin = asset_server.load("carrot_defense/ui_coin.webp");
    let ui_heart = asset_server.load("carrot_defense/ui_heart.webp");
    let ui_crown = asset_server.load("carrot_defense/ui_crown.webp");
    let ui_pause = asset_server.load("carrot_defense/ui_pause.webp");
    let ui_play = asset_server.load("carrot_defense/ui_play.webp");
    let ui_menu = asset_server.load("carrot_defense/ui_menu.webp");
    let ui_sparkles = asset_server.load("carrot_defense/ui_sparkles.webp");

    let init_def = level_def(5);
    let mut terrain_buf = vec![0u8; CD_CW * CD_CH * 4];
    carrot_defense_canvas::render_terrain_layer(&mut terrain_buf, &init_def);
    let battle_canvas = images.add(make_image_from_rgba(CD_CW, CD_CH, terrain_buf.clone()));
    let vfx_top_canvas = images.add(make_image_from_rgba(CD_CW, CD_CH, vec![0u8; CD_CW * CD_CH * 4]));
    let minimap_canvas = images.add(make_image_from_rgba(
        MINI_W,
        MINI_H,
        carrot_defense_canvas::render_level_minimap(&init_def),
    ));
    let minimap_prev = images.add(make_image_from_rgba(
        MINI_W,
        MINI_H,
        carrot_defense_canvas::render_level_minimap(&level_def(4)),
    ));
    let minimap_next = images.add(make_image_from_rgba(
        MINI_W,
        MINI_H,
        carrot_defense_canvas::render_level_minimap(&level_def(6)),
    ));

    commands.insert_resource(CarrotDefenseAssets {
        bg_map,
        diorama_sky,
        bg_victory_bokeh,
        bg_themes,
        turrets,
        props,
        monsters,
        portal_arch,
        carrot_normal,
        golden_medallion,
        ui_coin,
        ui_heart,
        ui_crown,
        ui_pause,
        ui_play,
        ui_menu,
        ui_sparkles,
        battle_canvas,
        vfx_top_canvas,
        terrain_buf,
        terrain_level: usize::MAX,
        minimap_canvas,
        minimap_prev,
        minimap_next,
        minimap_level: 5,
    });
}

pub(super) fn update_carrot_defense_camera(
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

fn layout_scale(win_w: f32, win_h: f32) -> (f32, f32, f32) {
    let k = (win_w / DESIGN_W).min(win_h / DESIGN_H).max(0.42);
    let ox = (win_w - DESIGN_W * k) * 0.5;
    let oy = (win_h - DESIGN_H * k) * 0.5;
    (k, ox, oy)
}

fn build_popup_rect(g: &CarrotDefenseGame, col: u8, row: u8) -> (f32, f32, f32, f32) {
    let count = g.def.available_turrets.len().max(1);
    let slot_w = 66.0;
    let gap = 9.0;
    let pw = count as f32 * slot_w + (count - 1) as f32 * gap + 22.0;
    let ph = 88.0;
    let (cx, cy) = cell_center(col, row);
    let bx0 = (cx - pw * 0.5).clamp(24.0, DESIGN_W - pw - 24.0);
    let by0 = if row == 0 {
        cy + CELL_H * 0.5 + 8.0
    } else {
        (cy - CELL_H * 0.5 - ph - 8.0).max(66.0)
    };
    (bx0, by0, pw, ph)
}

fn upgrade_sell_rects(g: &CarrotDefenseGame, col: u8, row: u8) -> ((f32, f32, f32, f32), (f32, f32, f32, f32)) {
    let (cx, cy) = cell_center(col, row);
    let ry = g
        .turret_at(col, row)
        .map(|t| iso_range_radii(t.kind.range(t.level)).1)
        .unwrap_or(CELL_H * 1.4);
    let uw = 152.0;
    let uh = 46.0;
    let sw = 126.0;
    let sh = 42.0;
    let ux0 = (cx - uw * 0.5).clamp(20.0, DESIGN_W - uw - 20.0);
    let uy0 = (cy - ry - uh * 0.42).clamp(68.0, DESIGN_H - 180.0);
    let sx0 = (cx - sw * 0.5).clamp(20.0, DESIGN_W - sw - 20.0);
    let sy0 = (cy + ry - sh * 0.55).clamp(140.0, DESIGN_H - sh - 16.0);
    ((ux0, uy0, uw, uh), (sx0, sy0, sw, sh))
}

fn point_in_rect(px: f32, py: f32, r: (f32, f32, f32, f32)) -> bool {
    px >= r.0 && px <= r.0 + r.2 && py >= r.1 && py <= r.1 + r.3
}

pub(super) fn carrot_defense_input(
    mut s: ResMut<Session>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if s.mode != GameMode::CarrotDefense || s.library_open {
        return;
    }

    s.carrot_defense.tick(time.delta_secs());
    if s.carrot_defense.save_dirty {
        s.carrot_defense.save_dirty = false;
        s.persist_carrot_defense();
    }
    if s.carrot_defense.ui_dirty {
        s.carrot_defense.ui_dirty = false;
        s.ui_dirty = true;
    }

    if s.carrot_defense.screen == CdScreen::Battle {
        if keys.just_pressed(KeyCode::Space) {
            s.carrot_defense.toggle_pause();
            s.ui_dirty = true;
            return;
        }
        if keys.just_pressed(KeyCode::KeyR) {
            apply_carrot_defense_action(&mut s, CarrotDefenseAction::RestartLevel);
            return;
        }
        if keys.just_pressed(KeyCode::Escape) {
            if s.carrot_defense.menu_open {
                apply_carrot_defense_action(&mut s, CarrotDefenseAction::CloseMenu);
            } else {
                apply_carrot_defense_action(&mut s, CarrotDefenseAction::ToggleMenu);
            }
            return;
        }

        if s.carrot_defense.outcome != CdOutcome::Playing || s.carrot_defense.menu_open {
            return;
        }

        let mut tap_win: Option<Vec2> = None;
        if let Some(t) = touches.iter_just_pressed().next() {
            tap_win = Some(t.position());
        } else if mouse.just_pressed(MouseButton::Left) {
            if let Ok(win) = windows.single() {
                tap_win = win.cursor_position();
            }
        }

        if let (Some(pos), Ok(win)) = (tap_win, windows.single()) {
            let (k, ox, oy) = layout_scale(win.width(), win.height());
            let dx = (pos.x - ox) / k;
            let dy = (pos.y - oy) / k;

            // Ignore top HUD bar taps so Bevy Buttons handle them cleanly
            if dy < 68.0 {
                return;
            }
            // Ignore clicks inside active contextual build/upgrade/sell popups
            match s.carrot_defense.selection {
                SelectionState::EmptyTile(c, r) => {
                    if point_in_rect(dx, dy, build_popup_rect(&s.carrot_defense, c, r)) {
                        return;
                    }
                }
                SelectionState::TurretTile(c, r) => {
                    let (u_r, s_r) = upgrade_sell_rects(&s.carrot_defense, c, r);
                    if point_in_rect(dx, dy, u_r) || point_in_rect(dx, dy, s_r) {
                        return;
                    }
                }
                SelectionState::None => {}
            }

            if s.carrot_defense.tap_design_point(dx, dy) {
                s.carrot_defense.ui_dirty = false;
                s.ui_dirty = true;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync_carrot_defense_canvas(
    s: Res<Session>,
    assets: Option<ResMut<CarrotDefenseAssets>>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    mut q_gold: Query<&mut Text, (With<CdGoldText>, Without<CdWaveText>, Without<CdPropCountText>, Without<CdCarrotHpText>, Without<CdTurretTierText>, Without<CdPopupText>)>,
    mut q_wave: Query<&mut Text, (With<CdWaveText>, Without<CdGoldText>, Without<CdPropCountText>, Without<CdCarrotHpText>, Without<CdTurretTierText>, Without<CdPopupText>)>,
    mut q_prop_cnt: Query<&mut Text, (With<CdPropCountText>, Without<CdGoldText>, Without<CdWaveText>, Without<CdCarrotHpText>, Without<CdTurretTierText>, Without<CdPopupText>)>,
    mut q_hp: Query<&mut Text, (With<CdCarrotHpText>, Without<CdGoldText>, Without<CdWaveText>, Without<CdPropCountText>, Without<CdTurretTierText>, Without<CdPopupText>)>,
    mut q_props: Query<(&CdPropSprite, &mut Node, &mut ImageNode, &mut ZIndex), (Without<CdTurretSprite>, Without<CdMonsterSprite>, Without<CdCarrotSprite>, Without<CdTurretTierText>, Without<CdPopupText>)>,
    mut q_turrets: Query<(&CdTurretSprite, &mut Node, &mut ImageNode, &mut ZIndex), (Without<CdPropSprite>, Without<CdMonsterSprite>, Without<CdCarrotSprite>, Without<CdTurretTierText>, Without<CdPopupText>)>,
    mut q_tiers: Query<(&CdTurretTierText, &mut Node, &mut Text, &mut ZIndex), (Without<CdPropSprite>, Without<CdTurretSprite>, Without<CdMonsterSprite>, Without<CdCarrotSprite>, Without<CdGoldText>, Without<CdWaveText>, Without<CdPropCountText>, Without<CdCarrotHpText>, Without<CdPopupText>)>,
    mut q_monsters: Query<(&CdMonsterSprite, &mut Node, &mut ImageNode, &mut ZIndex), (Without<CdPropSprite>, Without<CdTurretSprite>, Without<CdCarrotSprite>, Without<CdTurretTierText>, Without<CdPopupText>)>,
    mut q_carrot: Query<(&mut Node, &mut ZIndex), (With<CdCarrotSprite>, Without<CdPropSprite>, Without<CdTurretSprite>, Without<CdMonsterSprite>, Without<CdTurretTierText>, Without<CdPopupText>)>,
    mut q_popups: Query<(&CdPopupText, &mut Node, &mut Text, &mut TextColor), (Without<CdPropSprite>, Without<CdTurretSprite>, Without<CdMonsterSprite>, Without<CdCarrotSprite>, Without<CdGoldText>, Without<CdWaveText>, Without<CdPropCountText>, Without<CdCarrotHpText>, Without<CdTurretTierText>)>,
) {
    if s.mode != GameMode::CarrotDefense || s.library_open {
        return;
    }
    let Some(mut assets) = assets else {
        return;
    };
    let g = &s.carrot_defense;

    // 1. Update minimap on level-select switch
    if g.screen == CdScreen::LevelSelect {
        let sel = g.save.selected_level;
        if assets.minimap_level != sel {
            assets.minimap_level = sel;
            for (handle, idx_opt) in [
                (assets.minimap_canvas.clone(), Some(sel)),
                (assets.minimap_prev.clone(), sel.checked_sub(1)),
                (assets.minimap_next.clone(), (sel + 1 < TOTAL_LEVELS).then_some(sel + 1)),
            ] {
                let Some(lidx) = idx_opt else { continue };
                let def = level_def(lidx);
                let data = carrot_defense_canvas::render_level_minimap(&def);
                if let Some(img) = images.get_mut(&handle) {
                    if img.data.as_ref().is_some_and(|d| d.len() == data.len()) {
                        img.data.as_mut().unwrap().copy_from_slice(&data);
                    } else {
                        *img = make_image_from_rgba(MINI_W, MINI_H, data);
                    }
                }
            }
        }
        return;
    }

    // 2. Refresh static terrain layer if level changed
    if assets.terrain_level != g.active_level {
        assets.terrain_level = g.active_level;
        carrot_defense_canvas::render_terrain_layer(&mut assets.terrain_buf, &g.def);
    }

    // 3. Render ground VFX (terrain + selection diamond + range ellipse + aura halos + contact shadows)
    //    into `battle_canvas`, and top VFX (projectiles + beams + HP bars + red crosshair) into `vfx_top_canvas`!
    if let Some(img) = images.get_mut(&assets.battle_canvas) {
        if let Some(data) = img.data.as_mut() {
            if data.len() == assets.terrain_buf.len() {
                carrot_defense_canvas::render_battle_ground_fx(data, &assets.terrain_buf, g);
            }
        }
    }
    if let Some(img) = images.get_mut(&assets.vfx_top_canvas) {
        if let Some(data) = img.data.as_mut() {
            if data.len() == CD_CW * CD_CH * 4 {
                carrot_defense_canvas::render_battle_top_fx(data, g);
            }
        }
    }

    let (win_w, win_h) = windows.single().map(|w| (w.width(), w.height())).unwrap_or((DESIGN_W, DESIGN_H));
    let sc = ui_scale.0.max(0.2);
    let (k, _, _) = layout_scale(win_w / sc, win_h / sc);

    // 4. Live HUD texts
    for mut t in &mut q_gold {
        t.0 = format!("{}", g.gold);
    }
    for mut t in &mut q_wave {
        t.0 = if g.paused {
            format!("暂停布阵 · {}", g.format_wave())
        } else {
            g.format_wave()
        };
    }
    for mut t in &mut q_prop_cnt {
        t.0 = format!("道具 {}/{}", g.props_cleared, g.props_total);
    }
    for mut t in &mut q_hp {
        t.0 = format!("{}", g.carrot_hp.max(0));
    }

    // 5. Carrot gentle idle breathe + 2.5D depth sort anchored at bottom ground foot
    let breath = (g.anim_time * 3.4).sin() * 2.8;
    let (ec, er) = g.def.carrot_cell();
    let (ex, ey) = cell_center(ec, er);
    for (mut node, mut z) in &mut q_carrot {
        let sz = 148.0 + breath;
        node.left = Val::Px((ex - sz * 0.5) * k);
        node.top = Val::Px((ey - sz * 0.80) * k);
        node.width = Val::Px(sz * k);
        node.height = Val::Px(sz * k);
        z.0 = 100 + ((ey + 4.0) * 2.0) as i32;
    }

    // 6. Pooled props anchored by bottom-center foot + 2.5D ZIndex
    for (tag, mut node, mut img, mut z) in &mut q_props {
        if let Some(p) = g.props.get(tag.0) {
            let (px, py) = cell_center(p.col, p.row);
            let shake = if p.hit_flash > 0.05 { (g.anim_time * 55.0).sin() * 4.5 * p.hit_flash } else { 0.0 };
            let (sz, foot_frac) = match p.kind {
                PropKind::Pine => (120.0, 0.84),
                PropKind::Lollipop => (116.0, 0.88),
                PropKind::Chest => (110.0, 0.82),
                PropKind::IceCream => (108.0, 0.84),
                PropKind::Mushroom => (104.0, 0.84),
                PropKind::Crystal => (110.0, 0.82),
            };
            node.display = Display::Flex;
            node.left = Val::Px((px + shake - sz * 0.5) * k);
            node.top = Val::Px((py - sz * foot_frac) * k);
            node.width = Val::Px(sz * k);
            node.height = Val::Px(sz * k);
            z.0 = 100 + (py * 2.0) as i32;
            img.image = assets.props[p.kind.index()].clone();
            img.color = if p.hit_flash > 0.15 {
                Color::srgb(1.0, 0.86, 0.78)
            } else {
                Color::WHITE
            };
        } else {
            node.display = Display::None;
        }
    }

    // 7. Pooled turrets anchored by bottom-center foot + tier badges + 2.5D ZIndex
    for (tag, mut node, mut img, mut z) in &mut q_turrets {
        if let Some(t) = g.turrets.get(tag.0) {
            let (tx, ty) = cell_center(t.col, t.row);
            let base_sz = match t.level {
                1 => 112.0,
                2 => 120.0,
                _ => 128.0,
            };
            let bounce = t.recoil * 10.0;
            let sz = base_sz + bounce;
            node.display = Display::Flex;
            node.left = Val::Px((tx - sz * 0.5) * k);
            node.top = Val::Px((ty - sz * 0.80) * k);
            node.width = Val::Px(sz * k);
            node.height = Val::Px(sz * k);
            z.0 = 100 + (ty * 2.0) as i32;
            img.image = assets.turrets[t.kind.index()].clone();
            img.color = Color::WHITE;
        } else {
            node.display = Display::None;
        }
    }
    for (tag, mut node, mut txt, mut z) in &mut q_tiers {
        if let Some(t) = g.turrets.get(tag.0) {
            let (tx, ty) = cell_center(t.col, t.row);
            node.display = Display::Flex;
            node.left = Val::Px((tx - 24.0) * k);
            node.top = Val::Px((ty + 8.0) * k);
            z.0 = 102 + (ty * 2.0) as i32;
            txt.0 = match t.level {
                1 => String::new(),
                2 => "LV2".into(),
                _ => "MAX".into(),
            };
        } else {
            node.display = Display::None;
        }
    }

    // 8. Pooled monsters with hop bounce, frost/poison tint & 2.5D ZIndex
    for (tag, mut node, mut img, mut z) in &mut q_monsters {
        if let Some(m) = g.monsters.get(tag.0) {
            let hop = m.bob_phase.sin().abs() * 7.0;
            let sz = if m.kind == MonsterKind::Boss { 134.0 } else { 86.0 };
            node.display = Display::Flex;
            node.left = Val::Px((m.x - sz * 0.5) * k);
            node.top = Val::Px((m.y - sz * 0.82 - hop) * k);
            node.width = Val::Px(sz * k);
            node.height = Val::Px(sz * k);
            z.0 = 100 + (m.y * 2.0) as i32;
            img.image = assets.monsters[m.kind.index()].clone();
            img.color = if m.hit_flash > 0.2 {
                Color::srgb(1.0, 0.72, 0.72)
            } else if m.slow_timer > 0.0 {
                Color::srgb(0.68, 0.90, 1.0)
            } else if m.poison_timer > 0.0 {
                Color::srgb(0.72, 1.0, 0.68)
            } else {
                Color::WHITE
            };
        } else {
            node.display = Display::None;
        }
    }

    // 9. Pooled floating coin popups
    for (tag, mut node, mut txt, mut col) in &mut q_popups {
        if let Some(p) = g.popups.get(tag.0) {
            let a = (p.timer / p.duration.max(0.01)).clamp(0.0, 1.0);
            node.display = Display::Flex;
            node.left = Val::Px((p.x - 44.0) * k);
            node.top = Val::Px((p.y - 16.0) * k);
            txt.0 = p.text.clone();
            col.0 = if p.is_bonus {
                Color::srgba(1.0, 0.90, 0.28, a)
            } else {
                Color::srgba(1.0, 0.98, 0.86, a)
            };
        } else {
            node.display = Display::None;
        }
    }
}

// ---------------------------------------------------------------------------
// UI Helpers
// ---------------------------------------------------------------------------
fn abs_node(x: f32, y: f32, w: f32, h: f32, k: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x * k),
        top: Val::Px(y * k),
        width: Val::Px(w * k),
        height: Val::Px(h * k),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn pill_btn(
    c: &mut ChildSpawnerCommands,
    art: &Art,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    bg: Color,
    lip: Color,
    border: Color,
    label: &str,
    font_sz: f32,
    text_col: Color,
    action: CarrotDefenseAction,
    k: f32,
) {
    c.spawn((
        Button,
        Action::CarrotDefense(action),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x * k),
            top: Val::Px(y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            border: UiRect {
                left: Val::Px(2.0 * k),
                right: Val::Px(2.0 * k),
                top: Val::Px(2.0 * k),
                bottom: Val::Px(5.0 * k),
            },
            overflow: Overflow::clip(),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderRadius::all(Val::Px(radius * k)),
        BackgroundColor(bg),
        BorderColor(border),
    ))
    .with_children(|b| {
        // Tactile glossy top-half candy sheen (cleanly inset inside rounded pill!)
        b.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px((radius * 0.48).max(8.0) * k),
                right: Val::Px((radius * 0.48).max(8.0) * k),
                top: Val::Px(2.0 * k),
                height: Val::Px((h * 0.36).max(8.0) * k),
                ..default()
            },
            BorderRadius::all(Val::Px((radius * 0.72).max(4.0) * k)),
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.24)),
        ));
        let _ = lip;
        b.spawn((
            Text::new(label),
            TextFont {
                font: art.font.clone(),
                font_size: font_sz * k,
                ..default()
            },
            TextColor(text_col),
        ));
    });
}

fn icon_pill_btn(
    c: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    bg: Color,
    lip: Color,
    border: Color,
    icon: Handle<Image>,
    icon_sz: f32,
    action: CarrotDefenseAction,
    k: f32,
) {
    c.spawn((
        Button,
        Action::CarrotDefense(action),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x * k),
            top: Val::Px(y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            border: UiRect {
                left: Val::Px(2.0 * k),
                right: Val::Px(2.0 * k),
                top: Val::Px(2.0 * k),
                bottom: Val::Px(5.0 * k),
            },
            overflow: Overflow::clip(),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderRadius::all(Val::Px(radius * k)),
        BackgroundColor(bg),
        BorderColor(border),
    ))
    .with_children(|b| {
        b.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px((radius * 0.48).max(8.0) * k),
                right: Val::Px((radius * 0.48).max(8.0) * k),
                top: Val::Px(2.0 * k),
                height: Val::Px((h * 0.36).max(8.0) * k),
                ..default()
            },
            BorderRadius::all(Val::Px((radius * 0.72).max(4.0) * k)),
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.24)),
        ));
        let _ = lip;
        b.spawn((
            Node { width: Val::Px(icon_sz * k), height: Val::Px(icon_sz * k), ..default() },
            ImageNode::new(icon),
        ));
    });
}

fn spawn_text(
    c: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    size: f32,
    color: Color,
    k: f32,
) -> Entity {
    c.spawn((
        Text::new(text),
        TextFont {
            font: art.font.clone(),
            font_size: size * k,
            ..default()
        },
        TextColor(color),
    ))
    .id()
}

pub(super) fn carrot_defense_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    assets: Option<&CarrotDefenseAssets>,
    win_w: f32,
    win_h: f32,
) {
    let (k, ox, oy) = layout_scale(win_w, win_h);
    let g = &s.carrot_defense;

    commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(SKY_BG),
        ))
        .with_children(|root| {
            // Centered 1568×720 design stage
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(ox),
                    top: Val::Px(oy),
                    width: Val::Px(DESIGN_W * k),
                    height: Val::Px(DESIGN_H * k),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|stage| match g.screen {
                CdScreen::LevelSelect => spawn_level_select(stage, art, assets, g, k),
                CdScreen::Battle => spawn_battle(stage, art, assets, g, k),
            });
        });
}

// ---------------------------------------------------------------------------
// Screen 1: Sky-Island Level Select (1:1 design_carrot_01_levels.png)
// ---------------------------------------------------------------------------
fn spawn_level_select(
    stage: &mut ChildSpawnerCommands,
    art: &Art,
    assets: Option<&CarrotDefenseAssets>,
    g: &CarrotDefenseGame,
    k: f32,
) {
    if let Some(a) = assets {
        stage.spawn((
            abs_node(0.0, 0.0, DESIGN_W, DESIGN_H, k),
            ImageNode::new(a.bg_map.clone()),
        ));
    }

    // Top bar: Back | 5 theme tabs | Gold Carrot & All-Clear counters
    pill_btn(
        stage, art, 22.0, 16.0, 146.0, 50.0, 25.0,
        CREAM_TOP, WOOD_RIM, Color::WHITE,
        "< 返回库", 20.0, INK_BROWN,
        CarrotDefenseAction::BackToLibrary, k,
    );

    for (ci, theme) in CdTheme::ALL.iter().enumerate() {
        let active = ci == g.save.selected_chapter;
        let x = 216.0 + ci as f32 * 166.0;
        pill_btn(
            stage, art, x, 16.0, 154.0, 50.0, 25.0,
            if active { GOLD_BTN } else { CREAM_TOP },
            if active { GOLD_LIP } else { WOOD_RIM },
            Color::WHITE,
            theme.name(),
            19.0,
            if active { Color::WHITE } else { MUTED_BROWN },
            CarrotDefenseAction::SelectChapter(ci),
            k,
        );
    }

    // Global progress pills
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(1108.0 * k),
            top: Val::Px(16.0 * k),
            width: Val::Px(212.0 * k),
            height: Val::Px(50.0 * k),
            border: UiRect { bottom: Val::Px(4.0 * k), ..UiRect::all(Val::Px(2.0 * k)) },
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(8.0 * k),
            ..default()
        },
        BorderRadius::all(Val::Px(25.0 * k)),
        BackgroundColor(CREAM_TOP),
        BorderColor(Color::WHITE),
    )).with_children(|p| {
        if let Some(a) = assets {
            p.spawn((
                Node { width: Val::Px(34.0 * k), height: Val::Px(34.0 * k), ..default() },
                ImageNode::new(a.golden_medallion.clone()),
            ));
        }
        spawn_text(p, art, format!("金萝卜 {}/60", g.save.gold_count()), 18.0, INK_BROWN, k);
    });

    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(1336.0 * k),
            top: Val::Px(16.0 * k),
            width: Val::Px(210.0 * k),
            height: Val::Px(50.0 * k),
            border: UiRect { bottom: Val::Px(4.0 * k), ..UiRect::all(Val::Px(2.0 * k)) },
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(8.0 * k),
            ..default()
        },
        BorderRadius::all(Val::Px(25.0 * k)),
        BackgroundColor(CREAM_TOP),
        BorderColor(Color::WHITE),
    )).with_children(|p| {
        if let Some(a) = assets {
            p.spawn((
                Node { width: Val::Px(32.0 * k), height: Val::Px(32.0 * k), ..default() },
                ImageNode::new(a.ui_crown.clone()),
            ));
        }
        spawn_text(p, art, format!("全清 {}/60", g.save.all_clear_count()), 18.0, INK_BROWN, k);
    });

    let sel = g.save.selected_level;
    let def = level_def(sel);

    // Side peeking cards (previous & next)
    if sel > 0 {
        let prev = level_def(sel - 1);
        spawn_side_card(stage, art, assets, g, &prev, 44.0, 154.0, k);
    }
    if sel + 1 < TOTAL_LEVELS {
        let next = level_def(sel + 1);
        spawn_side_card(stage, art, assets, g, &next, 1184.0, 154.0, k);
    }

    // Center Hero Card (434, 96, 700, 526)
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(434.0 * k),
            top: Val::Px(96.0 * k),
            width: Val::Px(700.0 * k),
            height: Val::Px(526.0 * k),
            border: UiRect { bottom: Val::Px(9.0 * k), ..UiRect::all(Val::Px(5.0 * k)) },
            ..default()
        },
        BorderRadius::all(Val::Px(32.0 * k)),
        BackgroundColor(CREAM_PANEL),
        BorderColor(WOOD_RIM),
    )).with_children(|card| {
        // Header row
        card.spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(26.0 * k),
            top: Val::Px(18.0 * k),
            width: Val::Px(640.0 * k),
            height: Val::Px(44.0 * k),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        }).with_children(|hdr| {
            hdr.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(12.0 * k), ..default() })
                .with_children(|left| {
                    spawn_text(left, art, format!("第 {:02} 关 · {}", sel + 1, def.title), 26.0, INK_BROWN, k);
                    left.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(12.0 * k), Val::Px(4.0 * k)),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(14.0 * k)),
                        BackgroundColor(if def.is_boss_level { CORAL } else { GOLD_BTN }),
                    )).with_children(|tag| {
                        spawn_text(tag, art, if def.is_boss_level { format!("BOSS · {} 波", def.total_waves) } else { format!("{} 波", def.total_waves) }, 15.0, Color::WHITE, k);
                    });
                });

            hdr.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0 * k), ..default() })
                .with_children(|badges| {
                    let has_gold = g.save.medals[sel] == CarrotMedal::Gold;
                    let has_clear = g.save.all_clear[sel];
                    badges.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(12.0 * k), Val::Px(5.0 * k)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0 * k),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(16.0 * k)),
                        BackgroundColor(if has_gold { Color::srgb(0.98, 0.78, 0.24) } else { Color::srgba(0.68, 0.60, 0.48, 0.32) }),
                    )).with_children(|b| {
                        if let Some(a) = assets {
                            b.spawn((Node { width: Val::Px(22.0 * k), height: Val::Px(22.0 * k), ..default() }, ImageNode::new(a.golden_medallion.clone())));
                        }
                        spawn_text(b, art, if has_gold { "金萝卜" } else { "待获金" }, 14.0, if has_gold { INK_BROWN } else { MUTED_BROWN }, k);
                    });
                    badges.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(12.0 * k), Val::Px(5.0 * k)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0 * k),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(16.0 * k)),
                        BackgroundColor(if has_clear { EMERALD } else { Color::srgba(0.68, 0.60, 0.48, 0.32) }),
                    )).with_children(|b| {
                        if let Some(a) = assets {
                            b.spawn((Node { width: Val::Px(22.0 * k), height: Val::Px(22.0 * k), ..default() }, ImageNode::new(a.ui_crown.clone())));
                        }
                        spawn_text(b, art, if has_clear { "全清" } else { "待全清" }, 14.0, if has_clear { Color::WHITE } else { MUTED_BROWN }, k);
                    });
                });
        });

        // Diorama thumbnail box with live route minimap overlay
        card.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(24.0 * k),
                top: Val::Px(70.0 * k),
                width: Val::Px(642.0 * k),
                height: Val::Px(258.0 * k),
                border: UiRect::all(Val::Px(3.0 * k)),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderRadius::all(Val::Px(20.0 * k)),
            BorderColor(WOOD_RIM),
        )).with_children(|thumb| {
            if let Some(a) = assets {
                let bg = if def.theme == CdTheme::Sky && sel == 5 {
                    a.diorama_sky.clone()
                } else {
                    a.bg_themes[def.chapter].clone()
                };
                thumb.spawn((abs_node(0.0, 0.0, 642.0, 258.0, k), ImageNode::new(bg)));
                if !(def.theme == CdTheme::Sky && sel == 5) {
                    thumb.spawn((abs_node(12.0, 8.0, 618.0, 240.0, k), ImageNode::new(a.minimap_canvas.clone())));
                }
            }
            thumb.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(12.0 * k),
                    bottom: Val::Px(12.0 * k),
                    padding: UiRect::axes(Val::Px(14.0 * k), Val::Px(6.0 * k)),
                    ..default()
                },
                BorderRadius::all(Val::Px(14.0 * k)),
                BackgroundColor(Color::srgba(0.17, 0.11, 0.06, 0.80)),
            )).with_children(|tag| {
                spawn_text(tag, art, def.shape_desc, 14.0, Color::srgb(1.0, 0.96, 0.86), k);
            });
        });

        // Available turrets strip
        card.spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(28.0 * k),
            top: Val::Px(342.0 * k),
            width: Val::Px(640.0 * k),
            height: Val::Px(82.0 * k),
            align_items: AlignItems::Center,
            column_gap: Val::Px(14.0 * k),
            ..default()
        }).with_children(|row| {
            spawn_text(row, art, "本关可用炮塔", 18.0, INK_BROWN, k);
            let show_count = def.available_turrets.len().min(6);
            for &tk in &def.available_turrets[..show_count] {
                row.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(3.0 * k),
                    ..default()
                }).with_children(|cell| {
                    cell.spawn((
                        Node {
                            width: Val::Px(54.0 * k),
                            height: Val::Px(54.0 * k),
                            border: UiRect::all(Val::Px(2.0 * k)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BorderRadius::all(Val::Px(12.0 * k)),
                        BackgroundColor(Color::srgb(0.95, 0.91, 0.82)),
                        BorderColor(WOOD_RIM),
                    )).with_children(|ibox| {
                        if let Some(a) = assets {
                            ibox.spawn((
                                Node { width: Val::Px(46.0 * k), height: Val::Px(46.0 * k), ..default() },
                                ImageNode::new(a.turrets[tk.index()].clone()),
                            ));
                        }
                    });
                    spawn_text(cell, art, tk.name(), 12.0, MUTED_BROWN, k);
                });
            }
        });

        // Start CTA button
        pill_btn(
            card, art, 156.0, 438.0, 380.0, 62.0, 31.0,
            EMERALD, EMERALD_LIP, Color::WHITE,
            "开始保卫萝卜", 27.0, Color::WHITE,
            CarrotDefenseAction::StartSelectedLevel, k,
        );
    });

    // Prev / Next round wooden buttons
    pill_btn(
        stage, art, 380.0, 330.0, 56.0, 56.0, 28.0,
        CREAM_TOP, WOOD_RIM, Color::WHITE,
        "<", 26.0, INK_BROWN,
        CarrotDefenseAction::StepLevel(-1), k,
    );
    pill_btn(
        stage, art, 1132.0, 330.0, 56.0, 56.0, 28.0,
        CREAM_TOP, WOOD_RIM, Color::WHITE,
        ">", 26.0, INK_BROWN,
        CarrotDefenseAction::StepLevel(1), k,
    );

    // Bottom 12-level quick-jump dot strip
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(356.0 * k),
            top: Val::Px(646.0 * k),
            width: Val::Px(856.0 * k),
            height: Val::Px(50.0 * k),
            border: UiRect { bottom: Val::Px(4.0 * k), ..UiRect::all(Val::Px(2.0 * k)) },
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceEvenly,
            padding: UiRect::axes(Val::Px(14.0 * k), Val::Px(0.0)),
            ..default()
        },
        BorderRadius::all(Val::Px(25.0 * k)),
        BackgroundColor(CREAM_TOP),
        BorderColor(Color::WHITE),
    )).with_children(|strip| {
        let ch = g.save.selected_chapter;
        for st in 0..LEVELS_PER_CHAPTER {
            let lidx = ch * LEVELS_PER_CHAPTER + st;
            let active = lidx == sel;
            let cleared = g.save.medals[lidx] != CarrotMedal::None;
            let is_boss = st == LEVELS_PER_CHAPTER - 1;
            let bw = if is_boss { 58.0 } else if active { 38.0 } else { 32.0 };
            let bh = if active { 38.0 } else { 32.0 };
            let bg = if is_boss {
                CORAL
            } else if active {
                GOLD_BTN
            } else if cleared {
                Color::srgb(0.98, 0.80, 0.28)
            } else {
                Color::srgb(0.95, 0.92, 0.86)
            };
            strip.spawn((
                Button,
                Action::CarrotDefense(CarrotDefenseAction::SelectLevel(lidx)),
                Node {
                    width: Val::Px(bw * k),
                    height: Val::Px(bh * k),
                    border: UiRect::all(Val::Px((if active { 3.0 } else { 1.5 }) * k)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderRadius::all(Val::Px(18.0 * k)),
                BackgroundColor(bg),
                BorderColor(if active || is_boss { Color::WHITE } else { WOOD_RIM }),
            )).with_children(|dot| {
                spawn_text(
                    dot, art,
                    if is_boss { "BOSS".into() } else { format!("{}", st + 1) },
                    if is_boss { 12.0 } else { 15.0 },
                    if is_boss || active { Color::WHITE } else { INK_BROWN },
                    k,
                );
            });
        }
    });
}

fn spawn_side_card(
    stage: &mut ChildSpawnerCommands,
    art: &Art,
    assets: Option<&CarrotDefenseAssets>,
    g: &CarrotDefenseGame,
    def: &crate::carrot_defense_levels::LevelDef,
    x: f32,
    y: f32,
    k: f32,
) {
    let cleared = g.save.medals[def.index] != CarrotMedal::None;
    stage.spawn((
        Button,
        Action::CarrotDefense(CarrotDefenseAction::SelectLevel(def.index)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x * k),
            top: Val::Px(y * k),
            width: Val::Px(340.0 * k),
            height: Val::Px(406.0 * k),
            border: UiRect { bottom: Val::Px(7.0 * k), ..UiRect::all(Val::Px(4.0 * k)) },
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(18.0 * k)),
            row_gap: Val::Px(14.0 * k),
            ..default()
        },
        BorderRadius::all(Val::Px(28.0 * k)),
        BackgroundColor(Color::srgba(0.99, 0.96, 0.90, 0.90)),
        BorderColor(WOOD_RIM),
    )).with_children(|c| {
        spawn_text(c, art, format!("第 {:02} 关 · {}", def.index + 1, def.title), 21.0, INK_BROWN, k);
        c.spawn((
            Node {
                width: Val::Px(300.0 * k),
                height: Val::Px(204.0 * k),
                border: UiRect::all(Val::Px(2.0 * k)),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderRadius::all(Val::Px(16.0 * k)),
            BorderColor(WOOD_RIM),
        )).with_children(|tbox| {
            if let Some(a) = assets {
                tbox.spawn((
                    abs_node(0.0, 0.0, 300.0, 204.0, k),
                    ImageNode::new(if def.theme == CdTheme::Sky && def.index == 5 {
                        a.diorama_sky.clone()
                    } else {
                        a.bg_themes[def.chapter].clone()
                    }),
                ));
                if !(def.theme == CdTheme::Sky && def.index == 5) {
                    let mini = if def.index + 1 == g.save.selected_level {
                        a.minimap_prev.clone()
                    } else {
                        a.minimap_next.clone()
                    };
                    tbox.spawn((abs_node(4.0, 4.0, 292.0, 196.0, k), ImageNode::new(mini)));
                }
            }
        });
        c.spawn((
            Node {
                padding: UiRect::axes(Val::Px(20.0 * k), Val::Px(8.0 * k)),
                ..default()
            },
            BorderRadius::all(Val::Px(18.0 * k)),
            BackgroundColor(if cleared { GOLD_BTN } else { Color::srgb(0.38, 0.54, 0.70) }),
        )).with_children(|b| {
            spawn_text(b, art, if cleared { "已通关 · 可重玩".into() } else { format!("待挑战 · {} 波", def.total_waves) }, 16.0, Color::WHITE, k);
        });
    });
}

// ---------------------------------------------------------------------------
// Screen 2: No-Bottom-Bar Pixar-3D Battle (1:1 design_carrot_02_battle.png)
// ---------------------------------------------------------------------------
fn spawn_battle(
    stage: &mut ChildSpawnerCommands,
    art: &Art,
    assets: Option<&CarrotDefenseAssets>,
    g: &CarrotDefenseGame,
    k: f32,
) {
    // 1. Full-bleed themed Pixar-3D meadow backdrop (ZIndex 0)
    if let Some(a) = assets {
        stage.spawn((
            abs_node(0.0, 0.0, DESIGN_W, DESIGN_H, k),
            ImageNode::new(a.bg_themes[g.def.chapter].clone()),
            ZIndex(0),
        ));
    }

    // 2. Ground terrain + selection diamond + range ellipse + aura halos + contact shadows (ZIndex 1)
    if let Some(a) = assets {
        stage.spawn((
            abs_node(0.0, 0.0, DESIGN_W, DESIGN_H, k),
            ImageNode::new(a.battle_canvas.clone()),
            ZIndex(1),
        ));
    }

    // 2b. Top VFX layer (projectiles + beams + HP bars + red focus crosshair) ON TOP of all 3D sprites (ZIndex 1800)
    if let Some(a) = assets {
        stage.spawn((
            abs_node(0.0, 0.0, DESIGN_W, DESIGN_H, k),
            ImageNode::new(a.vfx_top_canvas.clone()),
            ZIndex(1800),
        ));
    }

    // 3. Portal Arch anchored by ground foot at spawn + 2.5D ZIndex
    if let Some(a) = assets {
        let (sc, sr) = g.def.spawn_cell();
        let (sx, sy) = cell_center(sc, sr);
        let sz = 156.0;
        stage.spawn((
            abs_node(sx - sz * 0.5, sy - sz * 0.80, sz, sz, k),
            ImageNode::new(a.portal_arch.clone()),
            ZIndex(100 + (sy * 2.0) as i32),
        ));
    }

    // 4. Pooled props (explicitly foot-anchored with dynamic 2.5D ZIndex!)
    if let Some(a) = assets {
        for i in 0..MAX_PROPS {
            stage.spawn((
                CdPropSprite(i),
                Node {
                    position_type: PositionType::Absolute,
                    display: Display::None,
                    width: Val::Px(110.0 * k),
                    height: Val::Px(110.0 * k),
                    ..default()
                },
                ImageNode::new(a.props[0].clone()),
                ZIndex(200),
            ));
        }
    }

    // 5. Pooled turrets + tier badges
    if let Some(a) = assets {
        for i in 0..MAX_TURRETS {
            stage.spawn((
                CdTurretSprite(i),
                Node {
                    position_type: PositionType::Absolute,
                    display: Display::None,
                    width: Val::Px(112.0 * k),
                    height: Val::Px(112.0 * k),
                    ..default()
                },
                ImageNode::new(a.turrets[0].clone()),
                ZIndex(200),
            ));
            stage.spawn((
                CdTurretTierText(i),
                Node {
                    position_type: PositionType::Absolute,
                    display: Display::None,
                    width: Val::Px(48.0 * k),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Text::new(""),
                TextFont { font: art.font.clone(), font_size: 13.0 * k, ..default() },
                TextColor(Color::srgb(1.0, 0.90, 0.28)),
                ZIndex(220),
            ));
        }
    }

    // 6. Pooled monsters
    if let Some(a) = assets {
        for i in 0..MAX_MONSTERS {
            stage.spawn((
                CdMonsterSprite(i),
                Node {
                    position_type: PositionType::Absolute,
                    display: Display::None,
                    ..default()
                },
                ImageNode::new(a.monsters[0].clone()),
                ZIndex(200),
            ));
        }
    }

    // 7. Adorable Carrot Abo + Glossy 3D Crimson Heart HP Badge at upper-right shoulder!
    let (ec, er) = g.def.carrot_cell();
    let (ex, ey) = cell_center(ec, er);
    if let Some(a) = assets {
        let csz = 148.0;
        stage.spawn((
            CdCarrotSprite,
            abs_node(ex - csz * 0.5, ey - csz * 0.80, csz, csz, k),
            ImageNode::new(a.carrot_normal.clone()),
            ZIndex(100 + ((ey + 4.0) * 2.0) as i32),
        ));
    }
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((ex + 22.0).min(DESIGN_W - 60.0) * k),
            top: Val::Px((ey - 104.0).max(62.0) * k),
            width: Val::Px(54.0 * k),
            height: Val::Px(50.0 * k),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        ZIndex(1900),
    )).with_children(|hb| {
        if let Some(a) = assets {
            hb.spawn((
                abs_node(0.0, 0.0, 54.0, 50.0, k),
                ImageNode::new(a.ui_heart.clone()),
            ));
        }
        hb.spawn((
            CdCarrotHpText,
            Node {
                margin: UiRect::bottom(Val::Px(3.0 * k)),
                ..default()
            },
            Text::new(format!("{}", g.carrot_hp)),
            TextFont { font: art.font.clone(), font_size: 20.0 * k, ..default() },
            TextColor(Color::WHITE),
        ));
    });

    // 8. Pooled floating coin popups (above VFX overlay!)
    for i in 0..MAX_POPUPS {
        stage.spawn((
            CdPopupText(i),
            Node {
                position_type: PositionType::Absolute,
                display: Display::None,
                width: Val::Px(88.0 * k),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Text::new(""),
            TextFont { font: art.font.clone(), font_size: 22.0 * k, ..default() },
            TextColor(Color::srgb(1.0, 0.90, 0.28)),
            ZIndex(1920),
        ));
    }

    // 9. Slim Floating Top HUD (NO bottom toolbar!)
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Px(DESIGN_W * k),
            height: Val::Px(72.0 * k),
            ..default()
        },
        ZIndex(2000),
    )).with_children(|hud| {
        // Left Gold Coin Pill with embossed 3D coin icon
        hud.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(20.0 * k),
                top: Val::Px(12.0 * k),
                width: Val::Px(164.0 * k),
                height: Val::Px(46.0 * k),
                border: UiRect { bottom: Val::Px(4.0 * k), ..UiRect::all(Val::Px(2.0 * k)) },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(8.0 * k),
                ..default()
            },
            BorderRadius::all(Val::Px(23.0 * k)),
            BackgroundColor(CREAM_TOP),
            BorderColor(Color::WHITE),
        )).with_children(|gp| {
            if let Some(a) = assets {
                gp.spawn((
                    Node { width: Val::Px(32.0 * k), height: Val::Px(32.0 * k), ..default() },
                    ImageNode::new(a.ui_coin.clone()),
                ));
            }
            gp.spawn((
                CdGoldText,
                Text::new(format!("{}", g.gold)),
                TextFont { font: art.font.clone(), font_size: 25.0 * k, ..default() },
                TextColor(INK_BROWN),
            ));
        });

        // Center Wave + Props Pill
        hud.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(548.0 * k),
                top: Val::Px(12.0 * k),
                width: Val::Px(472.0 * k),
                height: Val::Px(46.0 * k),
                border: UiRect { bottom: Val::Px(4.0 * k), ..UiRect::all(Val::Px(2.0 * k)) },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceEvenly,
                ..default()
            },
            BorderRadius::all(Val::Px(23.0 * k)),
            BackgroundColor(if g.paused { Color::srgb(1.0, 0.94, 0.78) } else { CREAM_TOP }),
            BorderColor(if g.paused { GOLD_BTN } else { Color::WHITE }),
        )).with_children(|cp| {
            cp.spawn((
                CdWaveText,
                Text::new(g.format_wave()),
                TextFont { font: art.font.clone(), font_size: 21.0 * k, ..default() },
                TextColor(INK_BROWN),
            ));
            cp.spawn((
                Node { width: Val::Px(2.0 * k), height: Val::Px(22.0 * k), ..default() },
                BackgroundColor(Color::srgba(0.62, 0.46, 0.26, 0.55)),
            ));
            cp.spawn((
                CdPropCountText,
                Text::new(format!("道具 {}/{}", g.props_cleared, g.props_total)),
                TextFont { font: art.font.clone(), font_size: 21.0 * k, ..default() },
                TextColor(MUTED_BROWN),
            ));
        });

        // Right 3 compact tactile buttons: glossy 1x/2x | icon Pause/Play | icon Menu
        pill_btn(
            hud, art, 1300.0, 12.0, 74.0, 46.0, 23.0,
            if g.speed_2x { GOLD_BTN } else { CREAM_TOP },
            GOLD_LIP, Color::WHITE,
            if g.speed_2x { "2x" } else { "1x" }, 22.0,
            if g.speed_2x { Color::WHITE } else { INK_BROWN },
            CarrotDefenseAction::ToggleSpeed, k,
        );
        if let Some(a) = assets {
            icon_pill_btn(
                hud, 1388.0, 12.0, 68.0, 46.0, 23.0,
                if g.paused { GOLD_BTN } else { CREAM_TOP },
                WOOD_RIM, Color::WHITE,
                if g.paused { a.ui_play.clone() } else { a.ui_pause.clone() }, 24.0,
                CarrotDefenseAction::TogglePause, k,
            );
            icon_pill_btn(
                hud, 1470.0, 12.0, 68.0, 46.0, 23.0,
                CREAM_TOP, WOOD_RIM, Color::WHITE,
                a.ui_menu.clone(), 24.0,
                CarrotDefenseAction::ToggleMenu, k,
            );
        }
    });

    // 10. In-Place Contextual Popups (ZIndex 2500 — always crisp above sprites & range ellipse!)
    match g.selection {
        SelectionState::EmptyTile(col, row) => {
            let (bx0, by0, pw, ph) = build_popup_rect(g, col, row);
            let (tcx, _) = cell_center(col, row);
            let caret_below = row > 0;
            stage.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(bx0 * k),
                    top: Val::Px(by0 * k),
                    width: Val::Px(pw * k),
                    height: Val::Px(ph * k),
                    padding: UiRect::axes(Val::Px(10.0 * k), Val::Px(8.0 * k)),
                    column_gap: Val::Px(9.0 * k),
                    border: UiRect::all(Val::Px(2.5 * k)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderRadius::all(Val::Px(16.0 * k)),
                BackgroundColor(ESPRESSO_BAR),
                BorderColor(Color::srgb(1.0, 0.96, 0.85)),
                ZIndex(2500),
            )).with_children(|bar| {
                // Pointer caret directed cleanly at the selected isometric diamond
                bar.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px((tcx - bx0 - 8.0).clamp(18.0, pw - 34.0) * k),
                        top: Val::Px((if caret_below { ph - 10.0 } else { -8.0 }) * k),
                        width: Val::Px(16.0 * k),
                        height: Val::Px(16.0 * k),
                        ..default()
                    },
                    Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
                    BackgroundColor(ESPRESSO_BAR),
                ));
                for &tk in &g.def.available_turrets {
                    let cost = tk.build_cost();
                    let afford = g.gold >= cost;
                    bar.spawn((
                        Button,
                        Action::CarrotDefense(CarrotDefenseAction::BuildTurret(tk)),
                        Node {
                            width: Val::Px(66.0 * k),
                            height: Val::Px(68.0 * k),
                            border: UiRect::all(Val::Px(2.0 * k)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            padding: UiRect::all(Val::Px(2.0 * k)),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(12.0 * k)),
                        BackgroundColor(if afford { Color::srgb(0.96, 0.91, 0.80) } else { Color::srgba(0.55, 0.50, 0.45, 0.55) }),
                        BorderColor(if afford { Color::srgb(1.0, 0.86, 0.46) } else { Color::srgba(0.7, 0.7, 0.7, 0.35) }),
                    )).with_children(|slot| {
                        if let Some(a) = assets {
                            slot.spawn((
                                Node { width: Val::Px(46.0 * k), height: Val::Px(44.0 * k), ..default() },
                                ImageNode {
                                    image: a.turrets[tk.index()].clone(),
                                    color: if afford { Color::WHITE } else { Color::srgba(0.65, 0.65, 0.65, 0.7) },
                                    ..default()
                                },
                            ));
                        }
                        slot.spawn((
                            Node {
                                width: Val::Px(56.0 * k),
                                height: Val::Px(18.0 * k),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BorderRadius::all(Val::Px(8.0 * k)),
                            BackgroundColor(Color::srgba(0.15, 0.08, 0.04, 0.92)),
                        )).with_children(|pt| {
                            spawn_text(
                                pt, art, format!("{cost}"), 13.0,
                                if afford { Color::srgb(1.0, 0.89, 0.38) } else { Color::srgb(0.85, 0.52, 0.48) },
                                k,
                            );
                        });
                    });
                }
            });
        }
        SelectionState::TurretTile(col, row) => {
            if let Some(tur) = g.turret_at(col, row) {
                let (u_rect, s_rect) = upgrade_sell_rects(g, col, row);
                stage.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Px(DESIGN_W * k),
                        height: Val::Px(DESIGN_H * k),
                        ..default()
                    },
                    ZIndex(2500),
                )).with_children(|ov| {
                    if let Some(ucost) = tur.kind.upgrade_cost(tur.level) {
                        let can = g.gold >= ucost;
                        pill_btn(
                            ov, art, u_rect.0, u_rect.1, u_rect.2, u_rect.3, 23.0,
                            if can { EMERALD } else { Color::srgb(0.55, 0.54, 0.52) },
                            EMERALD_LIP, Color::WHITE,
                            &format!("▲ 升级 {ucost}"), 19.0, Color::WHITE,
                            CarrotDefenseAction::UpgradeSelected, k,
                        );
                    } else {
                        pill_btn(
                            ov, art, u_rect.0, u_rect.1, u_rect.2, u_rect.3, 23.0,
                            GOLD_BTN, GOLD_LIP, Color::WHITE,
                            "已满级", 18.0, Color::WHITE,
                            CarrotDefenseAction::UpgradeSelected, k,
                        );
                    }
                    let sell = tur.kind.sell_value(tur.level);
                    pill_btn(
                        ov, art, s_rect.0, s_rect.1, s_rect.2, s_rect.3, 21.0,
                        CORAL, CORAL_LIP, Color::WHITE,
                        &format!("卖 +{sell}"), 18.0, Color::WHITE,
                        CarrotDefenseAction::SellSelected, k,
                    );
                });
            }
        }
        SelectionState::None => {}
    }

    // 11. Menu popup modal
    if g.menu_open && g.outcome == CdOutcome::Playing {
        spawn_menu_modal(stage, art, k);
    }

    // 12. Victory / Defeat modal (1:1 design_carrot_03_victory.png!)
    if g.outcome != CdOutcome::Playing {
        spawn_outcome_modal(stage, art, assets, g, k);
    }
}

fn spawn_menu_modal(stage: &mut ChildSpawnerCommands, art: &Art, k: f32) {
    stage.spawn((
        abs_node(0.0, 0.0, DESIGN_W, DESIGN_H, k),
        BackgroundColor(Color::srgba(0.10, 0.07, 0.04, 0.58)),
        ZIndex(3000),
    )).with_children(|scrim| {
        scrim.spawn((
            Node {
                width: Val::Px(420.0 * k),
                height: Val::Px(360.0 * k),
                border: UiRect { bottom: Val::Px(9.0 * k), ..UiRect::all(Val::Px(6.0 * k)) },
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceEvenly,
                padding: UiRect::all(Val::Px(22.0 * k)),
                ..default()
            },
            BorderRadius::all(Val::Px(28.0 * k)),
            BackgroundColor(CREAM_PANEL),
            BorderColor(WOOD_DARK),
        )).with_children(|m| {
            spawn_text(m, art, "游戏菜单", 28.0, INK_BROWN, k);
            for (lbl, bg, act) in [
                ("继续游戏", EMERALD, CarrotDefenseAction::CloseMenu),
                ("重新开始", GOLD_BTN, CarrotDefenseAction::RestartLevel),
                ("返回选关", CREAM_TOP, CarrotDefenseAction::BackToLevels),
                ("返回游戏库", Color::srgb(0.84, 0.78, 0.68), CarrotDefenseAction::BackToLibrary),
            ] {
                m.spawn((
                    Button,
                    Action::CarrotDefense(act),
                    Node {
                        width: Val::Px(280.0 * k),
                        height: Val::Px(52.0 * k),
                        border: UiRect::all(Val::Px(2.0 * k)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderRadius::all(Val::Px(26.0 * k)),
                    BackgroundColor(bg),
                    BorderColor(Color::WHITE),
                )).with_children(|b| {
                    spawn_text(b, art, lbl, 21.0, if bg == CREAM_TOP || bg == Color::srgb(0.84, 0.78, 0.68) { INK_BROWN } else { Color::WHITE }, k);
                });
            }
        });
    });
}

fn spawn_outcome_modal(
    stage: &mut ChildSpawnerCommands,
    art: &Art,
    assets: Option<&CarrotDefenseAssets>,
    g: &CarrotDefenseGame,
    k: f32,
) {
    let won = g.outcome == CdOutcome::Victory;
    stage.spawn((
        abs_node(0.0, 0.0, DESIGN_W, DESIGN_H, k),
        BackgroundColor(Color::srgba(0.10, 0.07, 0.05, 0.52)),
        ZIndex(3000),
    )).with_children(|scrim| {
        // Dreamy blurred Pixar 3D diorama bokeh background (1:1 design_carrot_03_victory.png!)
        if let Some(a) = assets {
            scrim.spawn((
                abs_node(0.0, 0.0, DESIGN_W, DESIGN_H, k),
                ImageNode::new(a.bg_victory_bokeh.clone()),
            ));
        }
        // Storybook victory panel
        scrim.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(344.0 * k),
                top: Val::Px(112.0 * k),
                width: Val::Px(880.0 * k),
                height: Val::Px(542.0 * k),
                border: UiRect { bottom: Val::Px(12.0 * k), ..UiRect::all(Val::Px(7.0 * k)) },
                ..default()
            },
            BorderRadius::all(Val::Px(36.0 * k)),
            BackgroundColor(CREAM_PANEL),
            BorderColor(WOOD_DARK),
        )).with_children(|panel| {
            // Celebration sparkles framing the Golden Carrot Medallion
            if let Some(a) = assets {
                panel.spawn((
                    abs_node(254.0, 22.0, 360.0, 220.0, k),
                    ImageNode::new(a.ui_sparkles.clone()),
                ));
                panel.spawn((
                    abs_node(336.0, 32.0, 196.0, 196.0, k),
                    ImageNode::new(if won && g.earned_medal == CarrotMedal::Gold {
                        a.golden_medallion.clone()
                    } else {
                        a.carrot_normal.clone()
                    }),
                ));
            }

            // Dual achievement badges
            let medal_lbl = match g.earned_medal {
                CarrotMedal::Gold => format!("金萝卜达成 · 满血 {}/10", g.carrot_hp),
                CarrotMedal::Silver => format!("银萝卜达成 · 剩余 {}/10", g.carrot_hp),
                CarrotMedal::Red => format!("红萝卜通关 · 剩余 {}/10", g.carrot_hp),
                CarrotMedal::None => "再试一次一定行!".into(),
            };
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(58.0 * k),
                    top: Val::Px(242.0 * k),
                    width: Val::Px(356.0 * k),
                    height: Val::Px(64.0 * k),
                    border: UiRect { bottom: Val::Px(5.0 * k), ..UiRect::all(Val::Px(3.0 * k)) },
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(10.0 * k),
                    ..default()
                },
                BorderRadius::all(Val::Px(32.0 * k)),
                BackgroundColor(if won { Color::srgb(0.98, 0.76, 0.22) } else { CORAL }),
                BorderColor(Color::WHITE),
            )).with_children(|b| {
                if let Some(a) = assets {
                    if won {
                        b.spawn((Node { width: Val::Px(42.0 * k), height: Val::Px(42.0 * k), ..default() }, ImageNode::new(a.golden_medallion.clone())));
                    }
                }
                spawn_text(b, art, medal_lbl, 20.0, if won { INK_BROWN } else { Color::WHITE }, k);
            });

            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(452.0 * k),
                    top: Val::Px(242.0 * k),
                    width: Val::Px(356.0 * k),
                    height: Val::Px(64.0 * k),
                    border: UiRect { bottom: Val::Px(5.0 * k), ..UiRect::all(Val::Px(3.0 * k)) },
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(10.0 * k),
                    ..default()
                },
                BorderRadius::all(Val::Px(32.0 * k)),
                BackgroundColor(if g.earned_all_clear { EMERALD } else { Color::srgb(0.76, 0.72, 0.64) }),
                BorderColor(Color::WHITE),
            )).with_children(|b| {
                if let Some(a) = assets {
                    b.spawn((Node { width: Val::Px(36.0 * k), height: Val::Px(36.0 * k), ..default() }, ImageNode::new(a.ui_crown.clone())));
                }
                let clear_lbl = if g.earned_all_clear {
                    format!("道具全清 · {}/{} 拆完", g.props_cleared, g.props_total)
                } else {
                    format!("拆除道具 · {}/{}", g.props_cleared, g.props_total)
                };
                spawn_text(b, art, clear_lbl, 20.0, Color::WHITE, k);
            });

            // 3-column stats strip
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(58.0 * k),
                    top: Val::Px(332.0 * k),
                    width: Val::Px(750.0 * k),
                    height: Val::Px(66.0 * k),
                    border: UiRect::all(Val::Px(2.0 * k)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceEvenly,
                    ..default()
                },
                BorderRadius::all(Val::Px(18.0 * k)),
                BackgroundColor(Color::srgb(0.91, 0.83, 0.69)),
                BorderColor(WOOD_RIM),
            )).with_children(|st| {
                spawn_text(st, art, format!("击退怪物  {} 只", g.monsters_defeated), 19.0, INK_BROWN, k);
                spawn_text(st, art, format!("拆除道具  {} / {}", g.props_cleared, g.props_total), 19.0, INK_BROWN, k);
                spawn_text(st, art, format!("通关用时  {}", g.format_time()), 19.0, INK_BROWN, k);
            });

            // Bottom 3 tactile buttons (visible warm cream border on 选关!)
            pill_btn(
                panel, art, 58.0, 426.0, 174.0, 68.0, 34.0,
                Color::srgb(0.95, 0.88, 0.74), WOOD_RIM, WOOD_RIM,
                "选关", 25.0, INK_BROWN,
                CarrotDefenseAction::BackToLevels, k,
            );
            pill_btn(
                panel, art, 256.0, 426.0, 174.0, 68.0, 34.0,
                GOLD_BTN, GOLD_LIP, Color::WHITE,
                "重玩", 25.0, Color::WHITE,
                CarrotDefenseAction::RestartLevel, k,
            );
            let next_lbl = if g.active_level + 1 < TOTAL_LEVELS {
                format!("下一关 · 第 {:02} 关 >", g.active_level + 2)
            } else {
                "全部通关 >".into()
            };
            pill_btn(
                panel, art, 454.0, 426.0, 354.0, 68.0, 34.0,
                EMERALD, EMERALD_LIP, Color::WHITE,
                &next_lbl, 25.0, Color::WHITE,
                if won { CarrotDefenseAction::NextLevel } else { CarrotDefenseAction::RestartLevel },
                k,
            );
        });

        // Floating top ribbon banner (moved cleanly higher to reveal top HUD clearly)
        pill_btn(
            scrim, art, 520.0, 56.0, 528.0, 72.0, 36.0,
            if won { CORAL } else { Color::srgb(0.42, 0.40, 0.46) },
            CORAL_LIP, Color::srgb(1.0, 0.92, 0.60),
            &if won {
                format!("关卡胜利！第 {:02} 关", g.active_level + 1)
            } else {
                format!("萝卜被咬啦 · 第 {:02} 关", g.active_level + 1)
            },
            31.0, Color::WHITE,
            CarrotDefenseAction::CloseMenu, k,
        );
    });
}
