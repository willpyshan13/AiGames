use super::*;
use bevy::pbr::{CascadeShadowConfigBuilder, NotShadowCaster};
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use serde_json::Value;
use std::collections::HashSet;

const HOLM_OAK_TRUNK_GLB: &[u8] = include_bytes!("../assets/rabbit_3d/models/holm-oak-trunk.glb");
const HOLM_OAK_SPAWN_GLB: &[u8] = include_bytes!("../assets/rabbit_3d/models/holm-oak-spawn.glb");
const PLANE_TRUNK_GLB: &[u8] = include_bytes!("../assets/rabbit_3d/models/plane-trunk.glb");
const PLANE_SPAWN_GLB: &[u8] = include_bytes!("../assets/rabbit_3d/models/plane-spawn.glb");

const START_Z: f32 = -4.0;
const FINISH_Z: f32 = -160.0;
const COURSE_LEN: f32 = START_Z - FINISH_Z; // 156m scenic uphill course to Mushroom Treehouse
const BASE_FORWARD_SPEED: f32 = 9.2;
const ROLL_FORWARD_SPEED: f32 = 15.2;
const LATERAL_SPEED: f32 = 8.4;
const GRAVITY: f32 = 27.0;

pub(super) struct Rabbit3dArt {
    pub(super) sky_vista: Handle<Image>,
    pub(super) tex_bridge_planks: Handle<Image>,
    pub(super) tex_meadow_grass: Handle<Image>,
    pub(super) tex_fairytale_path: Handle<Image>,
    pub(super) tex_river_water: Handle<Image>,
    pub(super) tex_bark_oak: Handle<Image>,
    pub(super) bunny_frames: [Handle<Image>; 4],
    pub(super) leaf_cluster: Handle<Image>,
    pub(super) fx_fairy_glow: Handle<Image>,
    pub(super) fx_sunbeam: Handle<Image>,
    pub(super) fx_water_foam: Handle<Image>,
    pub(super) prop_wildflowers: Handle<Image>,
    pub(super) prop_flower_arch: Handle<Image>,
    pub(super) prop_treehouse: Handle<Image>,
    pub(super) prop_boulder_moss: Handle<Image>,
    pub(super) prop_mushroom: Handle<Image>,
    pub(super) prop_carrot: Handle<Image>,
    pub(super) prop_crate: Handle<Image>,
    pub(super) prop_acorn: Handle<Image>,
}

#[derive(Clone, Copy)]
struct ChapterTheme {
    name: &'static str,
    sky_top: Color,
    fog: Color,
    sprite_tint: Color,
    grass_tint: Color,
    river_tint: Color,
    path: Color,
}

const CHAPTERS: [ChapterTheme; 3] = [
    ChapterTheme {
        name: "阳光木桥",
        sky_top: Color::srgb(0.28, 0.68, 0.96),
        fog: Color::srgb(0.68, 0.87, 0.96),
        sprite_tint: Color::WHITE,
        grass_tint: Color::WHITE,
        river_tint: Color::WHITE,
        path: Color::srgb(0.88, 0.74, 0.50),
    },
    ChapterTheme {
        name: "阳光果园",
        sky_top: Color::srgb(0.62, 0.80, 0.92),
        fog: Color::srgb(0.96, 0.89, 0.76),
        sprite_tint: Color::srgb(1.0, 0.95, 0.86),
        grass_tint: Color::srgb(1.0, 0.92, 0.76),
        river_tint: Color::srgb(0.92, 0.98, 1.0),
        path: Color::srgb(0.88, 0.72, 0.46),
    },
    ChapterTheme {
        name: "暖冬雪山",
        sky_top: Color::srgb(0.58, 0.78, 0.95),
        fog: Color::srgb(0.88, 0.93, 0.98),
        sprite_tint: Color::srgb(0.90, 0.95, 1.0),
        grass_tint: Color::srgb(0.90, 0.96, 1.0),
        river_tint: Color::srgb(0.88, 0.96, 1.0),
        path: Color::srgb(0.79, 0.84, 0.91),
    },
];

#[derive(Clone, Copy)]
struct RabbitCarrot {
    x: f32,
    y: f32,
    z: f32,
    collected: bool,
}

#[derive(Clone, Copy)]
struct RabbitMushroom {
    x: f32,
    z: f32,
    pulse: f32,
}

#[derive(Clone, Copy)]
struct RabbitCrate {
    x: f32,
    z: f32,
    broken: bool,
}

#[derive(Clone, Copy)]
struct RabbitAcorn {
    x: f32,
    z: f32,
    z_min: f32,
    z_max: f32,
    speed: f32,
}

#[derive(Clone, Copy, Default)]
struct RabbitDebris {
    pos: Vec3,
    vel: Vec3,
    life: f32,
}

pub(super) fn ground_y(x: f32, z: f32) -> Option<f32> {
    if z > -2.0 && z <= 14.0 {
        (x.abs() <= 8.0).then_some(0.0)
    } else if z > -24.0 && z <= -2.0 {
        // Bridge 1
        (x.abs() <= 2.9).then_some(0.0)
    } else if z > -76.0 && z <= -24.0 {
        if x.abs() <= 7.8 {
            let u = (-24.0 - z) / 52.0;
            Some(u * 4.2)
        } else {
            None
        }
    } else if z > -96.0 && z <= -76.0 {
        // Bridge 2
        (x.abs() <= 2.8).then_some(4.2)
    } else if z > -146.0 && z <= -96.0 {
        if x.abs() <= 7.8 {
            let u = (-96.0 - z) / 50.0;
            Some(4.2 + u * 4.6)
        } else {
            None
        }
    } else if (-184.0..=-146.0).contains(&z) {
        (x.abs() <= 9.5).then(|| {
            let u = ((-146.0 - z) / 38.0).clamp(0.0, 1.0);
            8.8 + (u * std::f32::consts::FRAC_PI_2).sin() * 0.6
        })
    } else {
        None
    }
}

fn terrain_y_clamped(x: f32, z: f32) -> f32 {
    ground_y(x, z).unwrap_or_else(|| ground_y(0.0, z.clamp(-180.0, 12.0)).unwrap_or(0.0))
}

fn path_center_x(z: f32) -> f32 {
    let blend = if (-26.0..=2.0).contains(&z) || (-98.0..=-74.0).contains(&z) {
        0.0
    } else {
        1.0
    };
    (z * 0.065).sin() * 1.05 * blend
}

pub(super) struct RabbitHomeGame {
    level: usize,
    paused: bool,
    x: f32,
    y: f32,
    z: f32,
    cam_y: f32,
    vx: f32,
    vy: f32,
    yaw: f32,
    grounded: bool,
    jumps_left: u8,
    roll_timer: f32,
    landing_squash: f32,
    jump_stretch: f32,
    hearts: u8,
    invuln: f32,
    carrots_collected: u32,
    combo: u32,
    time: f32,
    hint_timer: f32,
    outcome: Option<bool>,
    needs_world_rebuild: bool,
    status_hint: String,
    carrots: Vec<RabbitCarrot>,
    mushrooms: Vec<RabbitMushroom>,
    crates: Vec<RabbitCrate>,
    acorns: Vec<RabbitAcorn>,
    debris: [RabbitDebris; 20],
}

impl RabbitHomeGame {
    pub(super) fn new() -> Self {
        let mut game = Self {
            level: 0,
            paused: false,
            x: 0.0,
            y: 0.0,
            z: START_Z,
            cam_y: 0.0,
            vx: 0.0,
            vy: 0.0,
            yaw: 0.0,
            grounded: true,
            jumps_left: 2,
            roll_timer: 0.0,
            landing_squash: 0.0,
            jump_stretch: 0.0,
            hearts: 3,
            invuln: 0.0,
            carrots_collected: 0,
            combo: 0,
            time: 0.0,
            hint_timer: 1.35,
            outcome: None,
            needs_world_rebuild: true,
            status_hint: String::new(),
            carrots: Vec::new(),
            mushrooms: Vec::new(),
            crates: Vec::new(),
            acorns: Vec::new(),
            debris: [RabbitDebris::default(); 20],
        };
        game.populate_course();
        game
    }

    fn set_hint(&mut self, msg: impl Into<String>, secs: f32) {
        self.status_hint = msg.into();
        self.hint_timer = secs;
    }

    fn populate_course(&mut self) {
        self.paused = false;
        self.x = 0.0;
        self.y = 0.0;
        self.z = START_Z;
        self.cam_y = 0.0;
        self.vx = 0.0;
        self.vy = 0.0;
        self.yaw = 0.0;
        self.grounded = true;
        self.jumps_left = 2;
        self.roll_timer = 0.0;
        self.landing_squash = 0.0;
        self.jump_stretch = 0.0;
        self.hearts = 3;
        self.invuln = 0.0;
        self.carrots_collected = 0;
        self.combo = 0;
        self.time = 0.0;
        self.outcome = None;
        self.needs_world_rebuild = true;
        self.debris = [RabbitDebris::default(); 20];
        self.set_hint(
            format!(
                "第 {} 章 · {} — 左右躲橡果，跳跃或翻滚撞木箱！",
                self.level + 1,
                self.map_name()
            ),
            1.35,
        );

        let lane_shift = match self.level % 3 {
            0 => 1.0,
            1 => -1.0,
            _ => 0.85,
        };
        let speed_mult = 1.0 + (self.level as f32) * 0.14;

        self.mushrooms = vec![
            RabbitMushroom { x: -3.0 * lane_shift, z: -34.0, pulse: 0.0 },
            RabbitMushroom { x: 3.1 * lane_shift, z: -50.0, pulse: 0.0 },
            RabbitMushroom { x: -2.4 * lane_shift, z: -66.0, pulse: 0.0 },
            RabbitMushroom { x: 2.9 * lane_shift, z: -108.0, pulse: 0.0 },
            RabbitMushroom { x: -2.9 * lane_shift, z: -130.0, pulse: 0.0 },
        ];

        self.crates = vec![
            RabbitCrate { x: 1.5 * lane_shift, z: -30.0, broken: false },
            RabbitCrate { x: -1.4 * lane_shift, z: -45.0, broken: false },
            RabbitCrate { x: 0.8 * lane_shift, z: -61.0, broken: false },
            RabbitCrate { x: -1.2 * lane_shift, z: -104.0, broken: false },
            RabbitCrate { x: 1.3 * lane_shift, z: -124.0, broken: false },
        ];

        self.acorns = vec![
            RabbitAcorn { x: -1.5 * lane_shift, z: -41.0, z_min: -73.0, z_max: -27.0, speed: 5.0 * speed_mult },
            RabbitAcorn { x: 1.8 * lane_shift, z: -56.0, z_min: -73.0, z_max: -27.0, speed: 5.8 * speed_mult },
            RabbitAcorn { x: 0.2, z: -69.0, z_min: -73.0, z_max: -27.0, speed: 5.4 * speed_mult },
            RabbitAcorn { x: 1.7 * lane_shift, z: -116.0, z_min: -143.0, z_max: -99.0, speed: 5.6 * speed_mult },
            RabbitAcorn { x: -1.7 * lane_shift, z: -136.0, z_min: -143.0, z_max: -99.0, speed: 6.2 * speed_mult },
        ];

        let mut carrots = Vec::new();
        for &(cx, cz) in &[
            (0.55_f32, -9.5_f32),
            (0.90, -13.0),
            (0.50, -16.5),
            (-0.15, -20.0),
            (0.0, -23.0),
        ] {
            carrots.push(RabbitCarrot { x: cx, y: 0.92, z: cz, collected: false });
        }
        for m in &self.mushrooms {
            let base_y = terrain_y_clamped(m.x, m.z);
            carrots.push(RabbitCarrot { x: m.x, y: base_y + 3.4, z: m.z - 2.0, collected: false });
            carrots.push(RabbitCarrot { x: m.x, y: base_y + 4.3, z: m.z - 4.4, collected: false });
            carrots.push(RabbitCarrot { x: m.x, y: base_y + 3.2, z: m.z - 6.8, collected: false });
        }
        for &(cx, cz) in &[
            (0.4_f32, -28.0_f32),
            (-0.9, -40.0),
            (0.9, -54.0),
            (0.0, -70.0),
            (0.0, -82.0),
            (0.0, -87.0),
            (0.0, -92.0),
            (0.8, -106.0),
            (-0.8, -120.0),
            (0.2, -138.0),
            (0.0, -148.0),
            (0.0, -153.0),
            (0.0, -157.0),
        ] {
            let x = cx * lane_shift;
            let by = terrain_y_clamped(x, cz);
            carrots.push(RabbitCarrot { x, y: by + 0.78, z: cz, collected: false });
        }
        self.carrots = carrots;
    }

    pub(super) fn reset(&mut self) {
        self.populate_course();
    }

    pub(super) fn next(&mut self) {
        if self.outcome == Some(true) {
            self.level = (self.level + 1) % CHAPTERS.len();
        }
        self.populate_course();
    }

    pub(super) fn toggle_pause(&mut self) {
        if self.outcome.is_none() {
            self.paused = !self.paused;
        }
    }

    pub(super) fn is_paused(&self) -> bool {
        self.paused
    }

    pub(super) fn jump(&mut self) {
        if self.paused || self.outcome.is_some() || self.jumps_left == 0 {
            return;
        }
        self.vy = if self.jumps_left >= 2 { 10.8 } else { 9.9 };
        self.grounded = false;
        self.jumps_left -= 1;
        self.jump_stretch = 1.0;
        let gx = self.x;
        let gy = self.y;
        let gz = self.z;
        self.spawn_burst(Vec3::new(gx, gy + 0.15, gz), true, 5);
    }

    pub(super) fn roll(&mut self) {
        if self.paused || self.outcome.is_some() || self.roll_timer > 0.0 {
            return;
        }
        self.roll_timer = 0.42;
        self.jump_stretch = 0.65;
        let gx = self.x;
        let gy = self.y;
        let gz = self.z;
        self.spawn_burst(Vec3::new(gx, gy + 0.20, gz), true, 6);
    }

    fn spawn_burst(&mut self, center: Vec3, gentle: bool, count: usize) {
        let mut spawned = 0;
        let cap = self.debris.len();
        for (i, d) in self.debris.iter_mut().enumerate() {
            if spawned >= count {
                break;
            }
            if d.life > 0.05 && count < cap {
                continue;
            }
            let ang = (i as f32 / count.max(1) as f32) * std::f32::consts::TAU + self.time * 1.7;
            let rad = if gentle { 1.4 } else { 2.6 } + (i % 3) as f32 * 1.1;
            d.pos = center + Vec3::new(0.0, 0.20, 0.0);
            d.vel = Vec3::new(ang.cos() * rad, if gentle { 1.8 } else { 3.6 } + (i % 3) as f32 * 1.1, ang.sin() * rad);
            d.life = if gentle { 0.38 } else { 0.65 };
            spawned += 1;
        }
    }

    fn hurt(&mut self, msg: &str) {
        if self.invuln > 0.0 || self.outcome.is_some() {
            return;
        }
        self.hearts = self.hearts.saturating_sub(1);
        self.invuln = 1.5;
        self.combo = 0;
        self.vy = 0.0;
        self.roll_timer = 0.0;
        self.x = 0.0;
        if self.z > -24.0 {
            self.z = (self.z + 4.0).clamp(-20.0, START_Z);
        } else if self.z > -76.0 {
            self.z = (self.z + 4.0).clamp(-72.0, -28.0);
        } else if self.z > -96.0 {
            self.z = (self.z + 4.0).clamp(-92.0, -78.0);
        } else if self.z > -146.0 {
            self.z = (self.z + 4.0).clamp(-142.0, -100.0);
        } else {
            self.z = (self.z + 4.0).clamp(-156.0, -148.0);
        }
        self.y = terrain_y_clamped(self.x, self.z);
        self.cam_y = self.y;
        self.grounded = true;
        self.jumps_left = 2;
        if self.hearts == 0 {
            self.outcome = Some(false);
            self.set_hint(format!("{msg} 爱心用完啦，再试一次吧！"), 6.0);
        } else {
            self.set_hint(format!("{msg} 还剩 {} 颗爱心", self.hearts), 2.4);
        }
    }

    fn step_world_effects(&mut self, dt: f32) {
        if self.hint_timer > 0.0 {
            self.hint_timer = (self.hint_timer - dt).max(0.0);
        }
        if self.landing_squash > 0.0 {
            self.landing_squash = (self.landing_squash - dt * 4.2).max(0.0);
        }
        if self.jump_stretch > 0.0 {
            self.jump_stretch = (self.jump_stretch - dt * 4.6).max(0.0);
        }
        for ac in &mut self.acorns {
            ac.z += ac.speed * dt;
            if ac.z > ac.z_max {
                ac.z = ac.z_min;
            }
        }
        for m in &mut self.mushrooms {
            if m.pulse > 0.0 {
                m.pulse = (m.pulse - dt * 2.8).max(0.0);
            }
        }
        for d in &mut self.debris {
            if d.life > 0.0 {
                d.pos += d.vel * dt;
                d.vel.y -= 14.5 * dt;
                d.life = (d.life - dt).max(0.0);
            }
        }
    }

    pub(super) fn advance(&mut self, dt: f32) {
        let dt = dt.min(0.05);
        self.time += dt;
        if self.paused || self.outcome.is_some() {
            self.step_world_effects(dt);
        }
    }

    pub(super) fn steer(&mut self, lateral: f32, dt: f32) -> bool {
        let dt = dt.min(0.05);
        if self.paused || self.outcome.is_some() {
            return false;
        }
        if self.invuln > 0.0 {
            self.invuln = (self.invuln - dt).max(0.0);
        }
        if self.roll_timer > 0.0 {
            self.roll_timer = (self.roll_timer - dt).max(0.0);
        }
        self.step_world_effects(dt);

        let lat = lateral.clamp(-1.0, 1.0);
        let fwd_speed = if self.roll_timer > 0.0 {
            ROLL_FORWARD_SPEED
        } else {
            BASE_FORWARD_SPEED
        };
        self.vx = lat * LATERAL_SPEED;
        self.x = (self.x + self.vx * dt).clamp(-7.2, 7.2);
        self.z = (self.z - fwd_speed * dt).max(FINISH_Z - 3.0);
        self.yaw = (-self.vx / LATERAL_SPEED) * 0.25;

        let was_grounded = self.grounded;
        self.vy -= GRAVITY * dt;
        self.y += self.vy * dt;

        if let Some(gy) = ground_y(self.x, self.z) {
            if self.y <= gy && self.vy <= 0.0 {
                self.y = gy;
                if !was_grounded && self.vy < -5.0 {
                    self.landing_squash = 1.0;
                    self.spawn_burst(Vec3::new(self.x, self.y + 0.08, self.z), true, 5);
                }
                self.vy = 0.0;
                self.grounded = true;
                self.jumps_left = 2;
            } else if self.y > gy + 0.14 {
                self.grounded = false;
            }
        } else if self.y < ground_y(0.0, self.z).unwrap_or(0.0) - 2.3 {
            self.spawn_burst(Vec3::new(self.x, self.y, self.z), false, 10);
            self.hurt("噗通掉进清凉小河啦！");
            return true;
        }

        let follow_rate = if self.grounded { 9.5 } else { 3.2 };
        let alpha = 1.0 - (-follow_rate * dt).exp();
        self.cam_y += (self.y - self.cam_y) * alpha;

        // Bouncy Giant Mushrooms
        for i in 0..self.mushrooms.len() {
            let mx = self.mushrooms[i].x;
            let mz = self.mushrooms[i].z;
            let my = terrain_y_clamped(mx, mz);
            if (self.x - mx).hypot(self.z - mz) < 1.55
                && self.y >= my - 0.15
                && self.y <= my + 1.55
                && self.vy <= 1.2
            {
                self.vy = 14.2;
                self.grounded = false;
                self.jumps_left = 1;
                self.jump_stretch = 1.0;
                self.mushrooms[i].pulse = 1.0;
                self.combo += 1;
                self.spawn_burst(Vec3::new(mx, my + 0.85, mz), false, 8);
                self.set_hint("踩到弹力红蘑菇，飞高高吃萝卜！", 2.0);
            }
        }

        // Breakable Wooden Crates
        for i in 0..self.crates.len() {
            if self.crates[i].broken {
                continue;
            }
            let cx = self.crates[i].x;
            let cz = self.crates[i].z;
            let cy = terrain_y_clamped(cx, cz);
            if (self.x - cx).hypot(self.z - cz) < 1.35 && (self.y - cy).abs() < 1.4 {
                if self.roll_timer > 0.0 || self.vy < -1.0 {
                    self.crates[i].broken = true;
                    self.carrots_collected += 3;
                    self.combo += 1;
                    self.spawn_burst(Vec3::new(cx, cy + 0.5, cz), false, 12);
                    self.set_hint("翻滚撞碎木箱！胡萝卜 +3！", 2.0);
                } else {
                    self.z += 1.4;
                    self.vy = 4.2;
                    self.set_hint("按「翻滚冲刺」或跳起就能撞碎木箱！", 2.0);
                }
            }
        }

        // Rolling Giant Acorns
        for ac in &self.acorns {
            let ay = terrain_y_clamped(ac.x, ac.z);
            if (self.x - ac.x).hypot(self.z - ac.z) < 0.92 && (self.y - ay).abs() < 0.95 {
                self.hurt("被滚落的大橡果碰到啦！");
                return true;
            }
        }

        // Collect Carrots with golden sparkle burst
        let mut collected_now = false;
        let mut burst_pos = Vec3::ZERO;
        for c in &mut self.carrots {
            if !c.collected
                && (self.x - c.x).hypot(self.z - c.z) < 1.28
                && (self.y + 0.65 - c.y).abs() < 1.45
            {
                c.collected = true;
                self.carrots_collected += 1;
                collected_now = true;
                burst_pos = Vec3::new(c.x, c.y, c.z);
            }
        }
        if collected_now {
            self.spawn_burst(burst_pos, true, 5);
        }

        // Victory at Mushroom Treehouse Summit
        if self.z <= FINISH_Z {
            self.z = FINISH_Z;
            self.y = terrain_y_clamped(0.0, FINISH_Z);
            self.cam_y = self.y;
            self.vy = 0.0;
            self.grounded = true;
            self.outcome = Some(true);
            let vy = self.y;
            self.spawn_burst(Vec3::new(0.0, vy + 1.5, FINISH_Z - 3.0), false, 16);
            self.set_hint(
                format!("冲到蘑菇树屋啦！收集 {} 根胡萝卜！", self.carrots_collected),
                8.0,
            );
        }
        true
    }

    pub(super) fn move_player(&mut self, direction: i8, dt: f32) -> bool {
        self.steer(direction as f32, dt)
    }

    pub(super) fn take_world_rebuild(&mut self) -> bool {
        std::mem::take(&mut self.needs_world_rebuild)
    }

    pub(super) fn sky_color(&self) -> Color {
        CHAPTERS[self.level % CHAPTERS.len()].sky_top
    }

    pub(super) fn fog_color(&self) -> Color {
        CHAPTERS[self.level % CHAPTERS.len()].fog
    }

    pub(super) fn camera_fov_rad(&self) -> f32 {
        let dash = (self.roll_timer / 0.42).clamp(0.0, 1.0);
        (54.0 + dash * 4.5).to_radians()
    }

    pub(super) fn camera_transform(&self) -> Transform {
        if self.outcome == Some(true) {
            let ang = self.time * 0.65;
            let summit_y = terrain_y_clamped(0.0, FINISH_Z);
            return Transform::from_xyz(ang.sin() * 12.5, summit_y + 5.8, FINISH_Z - 4.0 + ang.cos() * 12.5)
                .looking_at(Vec3::new(0.0, summit_y + 3.4, FINISH_Z - 7.0), Vec3::Y);
        }
        let dash_pull = (self.roll_timer / 0.42).clamp(0.0, 1.0) * 0.45;
        let eye = Vec3::new(self.x * 0.44, self.cam_y + 2.85, self.z + 5.75 + dash_pull);
        let look = Vec3::new(self.x * 0.20, self.cam_y + 1.65, self.z - 14.5);
        Transform::from_translation(eye).looking_at(look, Vec3::Y)
    }

    pub(super) fn outcome(&self) -> Option<bool> {
        self.outcome
    }

    pub(super) fn lives(&self) -> u8 {
        self.hearts
    }

    pub(super) fn collected_count(&self) -> u32 {
        self.carrots_collected
    }

    pub(super) fn combo(&self) -> u32 {
        self.combo
    }

    pub(super) fn progress(&self) -> f32 {
        ((START_Z - self.z) / COURSE_LEN).clamp(0.0, 1.0)
    }

    pub(super) fn remaining_meters(&self) -> u32 {
        (self.z - FINISH_Z).max(0.0).round() as u32
    }

    pub(super) fn map_name(&self) -> &'static str {
        CHAPTERS[self.level % CHAPTERS.len()].name
    }

    pub(super) fn level(&self) -> usize {
        self.level + 1
    }

    pub(super) fn qa_position(&self) -> f32 {
        (START_Z - self.z).max(0.0)
    }

    pub(super) fn qa_camera(&self) -> f32 {
        (START_Z - self.z).max(0.0)
    }

    pub(super) fn qa_teleport(&mut self, dist: f32) {
        self.z = (START_Z - dist).clamp(FINISH_Z, START_Z);
        self.x = 0.0;
        self.y = terrain_y_clamped(0.0, self.z);
        self.cam_y = self.y;
    }

    pub(super) fn qa_should_jump(&self) -> bool {
        let acorn_ahead = self.acorns.iter().any(|a| {
            (a.x - self.x).abs() < 1.35 && a.z < self.z && self.z - a.z < 5.0
        });
        let crate_ahead = self.crates.iter().any(|c| {
            !c.broken && (c.x - self.x).abs() < 1.5 && c.z < self.z && self.z - c.z < 3.6
        });
        self.grounded && (acorn_ahead || crate_ahead)
    }

    pub(super) fn qa_hazard_count(&self) -> u32 {
        (self.acorns.len() + self.crates.len()) as u32
    }
}

// ============================================================================
// CONTINUOUS 3D TERRAIN, FEATHERED DIRT PATH, SAGGING BRIDGE & RIVER MESHES
// ============================================================================
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn river_gorge_factor(z: f32) -> f32 {
    let r1 = smoothstep(-0.2, -3.4, z) * (1.0 - smoothstep(-22.4, -25.4, z));
    let r2 = smoothstep(-74.4, -77.6, z) * (1.0 - smoothstep(-94.4, -97.6, z));
    r1.max(r2)
}

fn terrain_mesh_sample(x: f32, z: f32, theme: &ChapterTheme) -> (f32, [f32; 4]) {
    let base_y = terrain_y_clamped(0.0, z);
    let gorge = river_gorge_factor(z);
    let ax = x.abs();

    // Gentle rolling meadow + soft distant forest mounds beyond +-22m (sky remains wide open)
    let hill_undulate = (z * 0.06 + x * 0.09).sin() * 0.45 + (z * 0.03 - x * 0.05).cos() * 0.55;
    let outer_hill = if ax > 7.8 {
        1.15 * smoothstep(7.8, 18.0, ax)
            + hill_undulate * smoothstep(7.8, 14.0, ax)
            + 1.65 * smoothstep(22.0, 40.0, ax)
    } else {
        0.0
    };

    let river_edge = 8.4 + (z * 0.15).sin() * 1.1;
    let cliff_wall = smoothstep(river_edge - 1.5, river_edge + 0.9, ax);
    let y = if gorge > 0.01 {
        let river_y = base_y - 2.45 + (z * 0.25 + x * 0.3).sin() * 0.08;
        let bank_y = base_y + 0.35 + outer_hill * 0.75;
        let gorge_y = river_y + (bank_y - river_y) * cliff_wall;
        let meadow_y = base_y + outer_hill;
        meadow_y + (gorge_y - meadow_y) * gorge
    } else {
        base_y + outer_hill
    };

    let gt = theme.grass_tint.to_srgba();
    let dapple = 0.86 + ((x * 0.22).sin() * (z * 0.18).cos() * 0.5 + 0.5) * 0.14;
    let mut r = gt.red * 0.88 * dapple;
    let mut g = gt.green * 0.92 * dapple;
    let mut b = gt.blue * 0.80 * dapple;

    // Warm sandstone riverbank cliffs & riverbed tint
    if gorge > 0.02 {
        let wall_band =
            smoothstep(river_edge - 2.0, river_edge - 0.6, ax) * (1.0 - smoothstep(river_edge + 0.6, river_edge + 1.6, ax)) * gorge;
        let cliff_col = [0.78_f32, 0.59, 0.38];
        r += (cliff_col[0] - r) * wall_band;
        g += (cliff_col[1] - g) * wall_band;
        b += (cliff_col[2] - b) * wall_band;

        let bed_band = (1.0 - smoothstep(river_edge - 2.2, river_edge - 0.5, ax)) * gorge;
        let bed_col = [0.26_f32, 0.45, 0.48];
        r += (bed_col[0] - r) * bed_band;
        g += (bed_col[1] - g) * bed_band;
        b += (bed_col[2] - b) * bed_band;
    }

    let lin = Color::srgb(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0)).to_linear();
    (y, lin.to_f32_array())
}

fn build_terrain_mesh(theme: &ChapterTheme) -> Mesh {
    let xs: [f32; 35] = [
        -48.0, -38.0, -30.0, -24.0, -19.0, -15.0, -12.0, -9.8, -8.4, -7.2, -6.2, -5.2, -4.2, -3.2,
        -2.2, -1.4, -0.7, 0.0, 0.7, 1.4, 2.2, 3.2, 4.2, 5.2, 6.2, 7.2, 8.4, 9.8, 12.0, 15.0, 19.0,
        24.0, 30.0, 38.0, 48.0,
    ];
    let nx = xs.len();
    let z_start = 14.0_f32;
    let z_end = -184.0_f32;
    let dz = 1.5_f32;
    let nz = ((z_start - z_end) / dz).round() as usize + 1;

    let mut positions = Vec::with_capacity(nx * nz);
    let mut normals = Vec::with_capacity(nx * nz);
    let mut uvs = Vec::with_capacity(nx * nz);
    let mut colors = Vec::with_capacity(nx * nz);

    for iz in 0..nz {
        let z = z_start - iz as f32 * dz;
        for &x in &xs {
            let (y, col) = terrain_mesh_sample(x, z, theme);
            let h_l = terrain_mesh_sample(x - 0.6, z, theme).0;
            let h_r = terrain_mesh_sample(x + 0.6, z, theme).0;
            let h_b = terrain_mesh_sample(x, z + 0.6, theme).0;
            let h_f = terrain_mesh_sample(x, z - 0.6, theme).0;
            let n = Vec3::new(h_l - h_r, 1.2, h_f - h_b).normalize();
            positions.push([x, y, z]);
            normals.push([n.x, n.y, n.z]);
            uvs.push([x * 0.14, z * 0.14]);
            colors.push(col);
        }
    }

    let mut indices = Vec::with_capacity((nx - 1) * (nz - 1) * 6);
    for iz in 0..(nz - 1) {
        for ix in 0..(nx - 1) {
            let a = (iz * nx + ix) as u32;
            let b = (iz * nx + ix + 1) as u32;
            let c = ((iz + 1) * nx + ix) as u32;
            let d = ((iz + 1) * nx + ix + 1) as u32;
            indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_dirt_path_ribbon_mesh(theme: &ChapterTheme) -> Mesh {
    let half_w = 2.35_f32;
    let offsets = [-half_w, -1.3, 0.0, 1.3, half_w];
    let alphas = [0.0_f32, 0.88, 0.96, 0.88, 0.0];
    let nx = offsets.len();
    let z_start = -23.0_f32;
    let z_end = -164.0_f32;
    let dz = 1.5_f32;
    let nz = ((z_start - z_end) / dz).round() as usize + 1;

    let pc = theme.path.to_linear();
    let mut positions = Vec::with_capacity(nx * nz);
    let mut normals = Vec::with_capacity(nx * nz);
    let mut uvs = Vec::with_capacity(nx * nz);
    let mut colors = Vec::with_capacity(nx * nz);

    for iz in 0..nz {
        let z = z_start - iz as f32 * dz;
        let cx = path_center_x(z);
        let bridge_fade = 1.0 - river_gorge_factor(z);
        for ix in 0..nx {
            let x = cx + offsets[ix];
            let y = terrain_mesh_sample(x, z, theme).0 + 0.03;
            positions.push([x, y, z]);
            normals.push([0.0, 1.0, 0.0]);
            uvs.push([ix as f32 / (nx - 1) as f32, z * 0.16]);
            colors.push([pc.red, pc.green, pc.blue, alphas[ix] * bridge_fade]);
        }
    }

    let mut indices = Vec::with_capacity((nx - 1) * (nz - 1) * 6);
    for iz in 0..(nz - 1) {
        for ix in 0..(nx - 1) {
            let a = (iz * nx + ix) as u32;
            let b = (iz * nx + ix + 1) as u32;
            let c = ((iz + 1) * nx + ix) as u32;
            let d = ((iz + 1) * nx + ix + 1) as u32;
            indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_bridge_deck_mesh(z0: f32, z1: f32, width: f32, by: f32) -> Mesh {
    let span = z0 - z1;
    let steps = 28usize;
    let half = width * 0.5;
    let mut positions = Vec::with_capacity((steps + 1) * 2);
    let mut normals = Vec::with_capacity((steps + 1) * 2);
    let mut uvs = Vec::with_capacity((steps + 1) * 2);

    for s in 0..=steps {
        let u_z = s as f32 / steps as f32;
        let z = z0 - u_z * span;
        let sag = -(u_z * std::f32::consts::PI).sin() * 0.04;
        let y = by + 0.02 + sag;
        let v = (u_z * span) / (width * 0.95);
        positions.push([-half, y, z]);
        positions.push([half, y, z]);
        normals.push([0.0, 1.0, 0.0]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([0.0, v]);
        uvs.push([1.0, v]);
    }

    let mut indices = Vec::with_capacity(steps * 6);
    for s in 0..steps {
        let a = (s * 2) as u32;
        let b = a + 1;
        let c = a + 2;
        let d = a + 3;
        indices.extend_from_slice(&[a, b, c, b, d, c]);
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_river_plane_mesh(width: f32, length: f32, u_tile: f32, v_tile: f32) -> Mesh {
    let hw = width * 0.5;
    let hl = length * 0.5;
    let positions = vec![
        [-hw, 0.0, hl],
        [hw, 0.0, hl],
        [-hw, 0.0, -hl],
        [hw, 0.0, -hl],
    ];
    let normals = vec![[0.0, 1.0, 0.0]; 4];
    let uvs = vec![[0.0, 0.0], [u_tile, 0.0], [0.0, v_tile], [u_tile, v_tile]];
    let indices = vec![0, 1, 2, 1, 3, 2];

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_soft_shadow_disc_mesh() -> Mesh {
    let segs = 20usize;
    let mut positions = Vec::with_capacity(segs + 2);
    let mut normals = Vec::with_capacity(segs + 2);
    let mut colors = Vec::with_capacity(segs + 2);
    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 1.0, 0.0]);
    colors.push([0.08, 0.10, 0.06, 0.34]);
    for i in 0..=segs {
        let ang = (i as f32 / segs as f32) * std::f32::consts::TAU;
        positions.push([ang.cos() * 0.5, 0.0, ang.sin() * 0.5]);
        normals.push([0.0, 1.0, 0.0]);
        colors.push([0.08, 0.10, 0.06, 0.0]);
    }
    let mut indices = Vec::with_capacity(segs * 3);
    for i in 0..segs {
        indices.extend_from_slice(&[0, (i + 2) as u32, (i + 1) as u32]);
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

// ============================================================================
// BEVY HD-2.5D ILLUSTRATED 3D SCENE SPAWNER & ANIMATION SYSTEM
// ============================================================================
#[derive(Component, Clone, Copy)]
pub(super) enum RabbitAnim {
    Hero,
    Shadow,
    SkyDome,
    WaterScroll(f32, f32, f32),
    AmbientMote(usize),
    BunnyTrail(usize),
    Sway(f32),
    Smoke(usize, f32, f32),
    Carrot(usize),
    Mushroom(usize),
    Crate(usize),
    Acorn(usize),
    Debris(usize),
}

#[derive(Component)]
pub(super) struct RabbitHeroFrames([Handle<StandardMaterial>; 4]);

#[derive(Component)]
pub(super) struct RabbitHudDist;

#[derive(Component)]
pub(super) struct RabbitHudProgress;

#[derive(Component)]
pub(super) struct RabbitHudRunner;

#[derive(Component)]
pub(super) struct RabbitHudHearts;

#[derive(Component)]
pub(super) struct RabbitHudCarrots;

#[derive(Component)]
pub(super) struct RabbitHudStatusBox;

#[derive(Component)]
pub(super) struct RabbitHudStatus;

fn spawn_cylinder_segment(
    commands: &mut Commands,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    a: Vec3,
    b: Vec3,
    radius: f32,
) {
    let diff = b - a;
    let len = diff.length().max(0.01);
    let mid = (a + b) * 0.5;
    let rot = Quat::from_rotation_arc(Vec3::Y, diff / len);
    commands.spawn((
        WorldPiece,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation(mid)
            .with_rotation(rot)
            .with_scale(Vec3::new(radius, len, radius)),
    ));
}

struct ParsedGlbMesh {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

fn read_glb_u32_le(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

fn read_glb_f32_le(bytes: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

fn parse_glb_raw(bytes: &[u8]) -> ParsedGlbMesh {
    assert!(bytes.len() >= 28 && &bytes[0..4] == b"glTF", "Invalid GLB header");
    let json_len = read_glb_u32_le(bytes, 12) as usize;
    let json_slice = &bytes[20..20 + json_len];
    let doc: Value = serde_json::from_slice(json_slice).expect("Valid GLTF JSON chunk");
    let bin_chunk_hdr = 20 + json_len;
    let bin_off = bin_chunk_hdr + 8;

    let prim = &doc["meshes"][0]["primitives"][0];
    let accessors = doc["accessors"].as_array().expect("GLTF accessors");
    let views = doc["bufferViews"].as_array().expect("GLTF bufferViews");

    let read_vec3 = |acc_idx: usize| -> Vec<[f32; 3]> {
        let acc = &accessors[acc_idx];
        let count = acc["count"].as_u64().unwrap() as usize;
        let view_idx = acc["bufferView"].as_u64().unwrap() as usize;
        let view = &views[view_idx];
        let stride = view["byteStride"].as_u64().unwrap_or(12) as usize;
        let start = bin_off
            + view["byteOffset"].as_u64().unwrap_or(0) as usize
            + acc["byteOffset"].as_u64().unwrap_or(0) as usize;
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let p = start + i * stride;
            out.push([
                read_glb_f32_le(bytes, p),
                read_glb_f32_le(bytes, p + 4),
                read_glb_f32_le(bytes, p + 8),
            ]);
        }
        out
    };

    let pos_idx = prim["attributes"]["POSITION"].as_u64().unwrap() as usize;
    let norm_idx = prim["attributes"]["NORMAL"].as_u64().unwrap() as usize;
    let positions = read_vec3(pos_idx);
    let normals = read_vec3(norm_idx);

    let idx_acc_i = prim["indices"].as_u64().unwrap() as usize;
    let idx_acc = &accessors[idx_acc_i];
    let idx_count = idx_acc["count"].as_u64().unwrap() as usize;
    let comp_type = idx_acc["componentType"].as_u64().unwrap();
    let idx_view = &views[idx_acc["bufferView"].as_u64().unwrap() as usize];
    let idx_start = bin_off
        + idx_view["byteOffset"].as_u64().unwrap_or(0) as usize
        + idx_acc["byteOffset"].as_u64().unwrap_or(0) as usize;

    let mut indices = Vec::with_capacity(idx_count);
    match comp_type {
        5123 => {
            for i in 0..idx_count {
                let p = idx_start + i * 2;
                indices.push(u16::from_le_bytes([bytes[p], bytes[p + 1]]) as u32);
            }
        }
        5125 => {
            for i in 0..idx_count {
                indices.push(read_glb_u32_le(bytes, idx_start + i * 4));
            }
        }
        other => panic!("Unsupported GLB index componentType: {other}"),
    }

    ParsedGlbMesh { positions, normals, indices }
}

fn push_crossed_leaf_tuft(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    colors: &mut Vec<[f32; 4]>,
    indices: &mut Vec<u32>,
    center: Vec3,
    n_lit: Vec3,
    sz: f32,
    roll_a: f32,
    col: [f32; 4],
) {
    let ref_up = if n_lit.y.abs() < 0.88 { Vec3::Y } else { Vec3::Z };
    let t1 = ref_up.cross(n_lit).normalize();
    let t2 = n_lit.cross(t1).normalize();
    let half = sz * 0.5;
    let nl = [n_lit.x, n_lit.y, n_lit.z];

    let mut emit_card = |u_axis: Vec3, v_axis: Vec3| {
        let base = positions.len() as u32;
        let corners = [
            center - u_axis * half - v_axis * half,
            center + u_axis * half - v_axis * half,
            center + u_axis * half + v_axis * half,
            center - u_axis * half + v_axis * half,
        ];
        let uv_c = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        for k in 0..4 {
            positions.push([corners[k].x, corners[k].y, corners[k].z]);
            normals.push(nl);
            uvs.push(uv_c[k]);
            colors.push(col);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    // Card A: tilted tangentially outward around spherical crown
    let ua = (t1 * roll_a.cos() + t2 * roll_a.sin()).normalize();
    let va_flat = n_lit.cross(ua).normalize();
    let va = (va_flat * 0.92 + n_lit * 0.39).normalize();
    emit_card(ua, va);

    // Card B: crossed nearly perpendicular around rotated axis so crown is lush from every angle
    let rb = roll_a + 1.15;
    let ub = (t1 * rb.cos() + t2 * rb.sin()).normalize();
    let vb_flat = n_lit.cross(ub).normalize();
    let vb = (vb_flat * 0.36 + n_lit * 0.93).normalize();
    emit_card(ub, vb);
}

fn foliage_sunlit_color(chapter: usize, sun_factor: f32) -> [f32; 4] {
    let t = sun_factor.clamp(0.0, 1.0);
    let lerp3 = |a: [f32; 3], b: [f32; 3], k: f32| -> [f32; 3] {
        [
            a[0] + (b[0] - a[0]) * k,
            a[1] + (b[1] - a[1]) * k,
            a[2] + (b[2] - a[2]) * k,
        ]
    };
    let (deep, mid, sun) = match chapter % 3 {
        1 => ([0.42, 0.20, 0.14], [0.84, 0.46, 0.16], [0.98, 0.82, 0.26]),
        2 => ([0.16, 0.34, 0.42], [0.44, 0.68, 0.74], [0.92, 0.96, 1.00]),
        _ => ([0.15, 0.40, 0.24], [0.28, 0.60, 0.24], [0.72, 0.88, 0.28]),
    };
    let rgb = if t < 0.5 {
        lerp3(deep, mid, t * 2.0)
    } else {
        lerp3(mid, sun, (t - 0.5) * 2.0)
    };
    Color::srgb(rgb[0], rgb[1], rgb[2]).to_linear().to_f32_array()
}

fn build_riverbank_cliff_mesh(z0: f32, z1: f32, by: f32, side: f32) -> Mesh {
    let start_z = z0 - 1.6;
    let end_z = z1 + 1.6;
    let step_z = 1.1_f32;
    let nz = ((start_z - end_z) / step_z).round() as usize + 1;
    let nx = 4usize; // 0=waterline, 1=lower rock bulge, 2=upper rock shelf, 3=tucked under grass lip

    let mut positions = Vec::with_capacity(nx * nz);
    let mut normals = Vec::with_capacity(nx * nz);
    let mut uvs = Vec::with_capacity(nx * nz);
    let mut colors = Vec::with_capacity(nx * nz);

    let outward_x = -side;
    let c_water = Color::srgb(0.38, 0.34, 0.30).to_linear().to_f32_array();
    let c_lower = Color::srgb(0.56, 0.44, 0.32).to_linear().to_f32_array();
    let c_upper = Color::srgb(0.66, 0.51, 0.36).to_linear().to_f32_array();
    let c_lip = Color::srgb(0.46, 0.36, 0.26).to_linear().to_f32_array();

    for iz in 0..nz {
        let z = start_z - iz as f32 * step_z;
        let taper = smoothstep(end_z, end_z + 2.2, z) * smoothstep(start_z, start_z - 2.2, z);
        let river_edge = 8.4 + (z * 0.15).sin() * 1.1;
        let facet = (z * 0.85).sin() * 0.34 + (z * 1.7).cos() * 0.14;
        let pts = [
            (side * (river_edge - 1.55), by - 2.20, Vec3::new(outward_x * 0.88, 0.42, facet * 0.22).normalize(), 0.0_f32, c_water),
            (side * (river_edge - 0.85 + facet * 0.8), by - 1.25, Vec3::new(outward_x * 0.92, 0.30, -facet * 0.35).normalize(), 0.45, c_lower),
            (side * (river_edge - 0.35 + facet * 0.5), by - 0.22, Vec3::new(outward_x * 0.86, 0.48, facet * 0.25).normalize(), 0.90, c_upper),
            (side * (river_edge + 0.25), by + 0.10 * taper - (1.0 - taper) * 0.55, Vec3::new(outward_x * 0.50, 0.85, 0.0).normalize(), 1.25, c_lip),
        ];
        for (px, py, n, u_prof, col) in pts {
            positions.push([px, py, z]);
            normals.push([n.x, n.y, n.z]);
            uvs.push([u_prof * 1.1, z * 0.38]);
            colors.push(col);
        }
    }

    let mut indices = Vec::with_capacity((nx - 1) * (nz - 1) * 6);
    for iz in 0..(nz - 1) {
        for ix in 0..(nx - 1) {
            let a = (iz * nx + ix) as u32;
            let b = (iz * nx + ix + 1) as u32;
            let c = ((iz + 1) * nx + ix) as u32;
            let d = ((iz + 1) * nx + ix + 1) as u32;
            indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_glb_tree_archetype(
    trunk_glb: &[u8],
    spawn_glb: &[u8],
    target_height: f32,
    chapter: usize,
) -> (Mesh, Mesh, Mesh) {
    let raw_trunk = parse_glb_raw(trunk_glb);
    let raw_spawn = parse_glb_raw(spawn_glb);

    let raw_max_y = raw_spawn
        .positions
        .iter()
        .map(|p| p[1])
        .fold(1.0_f32, f32::max);
    let scale = target_height / raw_max_y;

    let mut base_sum = Vec3::ZERO;
    let mut base_cnt = 0.0_f32;
    for p in &raw_trunk.positions {
        if p[1] < 0.35 {
            base_sum += Vec3::new(p[0], 0.0, p[2]);
            base_cnt += 1.0;
        }
    }
    let base_center = if base_cnt > 0.0 {
        base_sum / base_cnt
    } else {
        Vec3::ZERO
    };
    let normalize_pt = |p: [f32; 3]| -> Vec3 {
        Vec3::new(
            (p[0] - base_center.x) * scale,
            p[1] * scale - 0.22,
            (p[2] - base_center.z) * scale,
        )
    };

    // Normalize spawn geometry and compute crown center & Y span
    let spawn_pts: Vec<Vec3> = raw_spawn.positions.iter().map(|&p| normalize_pt(p)).collect();
    let spawn_norms: Vec<Vec3> = raw_spawn
        .normals
        .iter()
        .map(|&n| Vec3::new(n[0], n[1], n[2]).normalize_or(Vec3::Y))
        .collect();
    let crown_center = spawn_pts.iter().copied().sum::<Vec3>() / (spawn_pts.len().max(1) as f32);
    let crown_min_y = spawn_pts.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    let crown_max_y = spawn_pts.iter().map(|p| p.y).fold(f32::MIN, f32::max);
    let crown_span_y = (crown_max_y - crown_min_y).max(0.5);

    // 1. Sculpted MTree Trunk Mesh with Cylindrical Oak Bark UVs & Mossy Root / Canopy AO Vertex Colors
    let mut t_pos = Vec::with_capacity(raw_trunk.positions.len());
    let mut t_norm = Vec::with_capacity(raw_trunk.normals.len());
    let mut t_uv = Vec::with_capacity(raw_trunk.positions.len());
    let mut t_col = Vec::with_capacity(raw_trunk.positions.len());
    for (i, &rp) in raw_trunk.positions.iter().enumerate() {
        let p = normalize_pt(rp);
        let n = Vec3::new(raw_trunk.normals[i][0], raw_trunk.normals[i][1], raw_trunk.normals[i][2])
            .normalize_or(Vec3::Y);
        let u = (p.z.atan2(p.x) / std::f32::consts::TAU + 0.5) * 2.4;
        let v = p.y * 0.52;
        let moss = ((0.85 - p.y) / 1.0).clamp(0.0, 1.0) * 0.45;
        let ao = if p.y > crown_min_y * 0.92 {
            1.0 - ((p.y - crown_min_y * 0.92) / 2.0).clamp(0.0, 1.0) * 0.28
        } else {
            1.0
        };
        let r = (0.98 * (1.0 - moss) + 0.62 * moss) * ao;
        let g = (0.93 * (1.0 - moss) + 0.78 * moss) * ao;
        let b = (0.86 * (1.0 - moss) + 0.50 * moss) * ao;
        t_pos.push([p.x, p.y, p.z]);
        t_norm.push([n.x, n.y, n.z]);
        t_uv.push([u, v]);
        t_col.push(Color::srgb(r, g, b).to_linear().to_f32_array());
    }
    let mut trunk_mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    trunk_mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, t_pos);
    trunk_mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, t_norm);
    trunk_mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, t_uv);
    trunk_mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, t_col);
    trunk_mesh.insert_indices(Indices::U32(raw_trunk.indices));

    // 2. Inner Velvety Foliage AO Core (slightly recessed under leaf shell so zero gaps/twigs ever show)
    let mut c_pos = Vec::with_capacity(spawn_pts.len());
    let mut c_norm = Vec::with_capacity(spawn_pts.len());
    let mut c_col = Vec::with_capacity(spawn_pts.len());
    for (i, &p) in spawn_pts.iter().enumerate() {
        let shrunk = p - spawn_norms[i] * 0.16;
        let n_sph = ((shrunk - crown_center).normalize_or(Vec3::Y) * 0.72 + Vec3::Y * 0.28).normalize();
        let hf = ((shrunk.y - crown_min_y) / crown_span_y).clamp(0.0, 1.0);
        let rc = 0.16 + 0.20 * hf;
        let gc = 0.38 + 0.28 * hf;
        let bc = 0.20 + 0.06 * hf;
        c_pos.push([shrunk.x, shrunk.y, shrunk.z]);
        c_norm.push([n_sph.x, n_sph.y, n_sph.z]);
        c_col.push(Color::srgb(rc, gc, bc).to_linear().to_f32_array());
    }
    let mut core_mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    core_mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, c_pos);
    core_mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, c_norm);
    core_mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, c_col);
    core_mesh.insert_indices(Indices::U32(raw_spawn.indices.clone()));

    // 3. Fluffy Stylized 3D Leaf-Cluster Shell with Spherical Transferred Normals
    let mut l_pos = Vec::new();
    let mut l_norm = Vec::new();
    let mut l_uv = Vec::new();
    let mut l_col = Vec::new();
    let mut l_idx = Vec::new();

    let mut occupied: HashSet<(i32, i32, i32)> = HashSet::new();
    let cell_size = 0.66_f32;
    let sun_dir = Vec3::new(-0.62, 0.68, 0.38).normalize();

    for tri in raw_spawn.indices.chunks_exact(3) {
        let (ia, ib, ic) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let (pa, pb, pc) = (spawn_pts[ia], spawn_pts[ib], spawn_pts[ic]);
        let (na, nb, nc) = (spawn_norms[ia], spawn_norms[ib], spawn_norms[ic]);
        let samples = [
            ((pa + pb + pc) / 3.0, (na + nb + nc).normalize_or(Vec3::Y)),
            (pa, na),
            ((pa + pb) * 0.5, (na + nb).normalize_or(Vec3::Y)),
            ((pb + pc) * 0.5, (nb + nc).normalize_or(Vec3::Y)),
        ];
        for (idx_s, (pt, n_surf)) in samples.into_iter().enumerate() {
            let key = (
                (pt.x / cell_size).round() as i32,
                (pt.y / cell_size).round() as i32,
                (pt.z / cell_size).round() as i32,
            );
            if !occupied.insert(key) {
                continue;
            }
            let h_raw = ((pt.x * 12.9898 + pt.y * 78.233 + pt.z * 37.719 + idx_s as f32).sin() * 43758.547)
                .fract()
                .abs();
            let n_lit = ((pt - crown_center).normalize_or(Vec3::Y) * 0.68 + n_surf * 0.16 + Vec3::Y * 0.24)
                .normalize();
            let hf = ((pt.y - crown_min_y) / crown_span_y).clamp(0.0, 1.0);
            let sun_factor = (n_lit.dot(sun_dir) * 0.55 + hf * 0.45 + (h_raw - 0.5) * 0.12).clamp(0.0, 1.0);
            let col = foliage_sunlit_color(chapter, sun_factor);
            let sz = 1.48 + h_raw * 0.44;
            let roll = h_raw * std::f32::consts::TAU;
            push_crossed_leaf_tuft(
                &mut l_pos,
                &mut l_norm,
                &mut l_uv,
                &mut l_col,
                &mut l_idx,
                pt + n_surf * 0.12,
                n_lit,
                sz,
                roll,
                col,
            );
        }
    }

    let mut leaves_mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    leaves_mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, l_pos);
    leaves_mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, l_norm);
    leaves_mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, l_uv);
    leaves_mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, l_col);
    leaves_mesh.insert_indices(Indices::U32(l_idx));

    (trunk_mesh, core_mesh, leaves_mesh)
}

fn build_volumetric_bush_mesh(chapter: usize) -> Mesh {
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut uv = Vec::new();
    let mut col = Vec::new();
    let mut idx = Vec::new();
    let sun_dir = Vec3::new(-0.62, 0.68, 0.38).normalize();

    for i in 0..16usize {
        let u = i as f32 / 16.0;
        let phi = i as f32 * 2.399_963_2; // golden angle
        let r_ring = (u * 0.85 + 0.10).sqrt();
        let px = phi.cos() * r_ring * 1.15;
        let pz = phi.sin() * r_ring * 0.92;
        let py = (1.0 - r_ring * r_ring * 0.72) * 0.62 + 0.14;
        let pt = Vec3::new(px, py, pz);
        let n_lit = Vec3::new(px * 0.65, py + 0.65, pz * 0.65).normalize();
        let sf = (n_lit.dot(sun_dir) * 0.45 + (py / 0.85) * 0.45).clamp(0.0, 0.72);
        let c = foliage_sunlit_color(chapter, sf);
        push_crossed_leaf_tuft(
            &mut pos,
            &mut norm,
            &mut uv,
            &mut col,
            &mut idx,
            pt,
            n_lit,
            0.98 + (i % 3) as f32 * 0.14,
            phi,
            c,
        );
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    mesh.insert_indices(Indices::U32(idx));
    mesh
}

struct TreeArchetype {
    trunk: Handle<Mesh>,
    core: Handle<Mesh>,
    leaves: Handle<Mesh>,
}

#[allow(clippy::too_many_arguments)]
fn spawn_stylized_glb_tree(
    commands: &mut Commands,
    tree: &TreeArchetype,
    bush_mesh: &Handle<Mesh>,
    shadow_mesh: &Handle<Mesh>,
    bark_mat: &Handle<StandardMaterial>,
    core_mat: &Handle<StandardMaterial>,
    leaf_mat: &Handle<StandardMaterial>,
    shadow_mat: &Handle<StandardMaterial>,
    pos: Vec3,
    scale: f32,
    yaw_rad: f32,
    phase: f32,
    with_bush: bool,
) {
    // 1. Soft rounded ground canopy shadow
    commands.spawn((
        WorldPiece,
        Mesh3d(shadow_mesh.clone()),
        MeshMaterial3d(shadow_mat.clone()),
        Transform::from_xyz(pos.x + scale * 1.1, pos.y + 0.06, pos.z - scale * 0.6)
            .with_scale(Vec3::new(scale * 6.4, 1.0, scale * 4.4)),
    ));

    // 2. Real sculpted 3D MTree Blender trunk + branches (anchored cleanly into ground)
    commands.spawn((
        WorldPiece,
        NotShadowCaster,
        Mesh3d(tree.trunk.clone()),
        MeshMaterial3d(bark_mat.clone()),
        Transform::from_xyz(pos.x, pos.y, pos.z)
            .with_rotation(Quat::from_rotation_y(yaw_rad))
            .with_scale(Vec3::splat(scale)),
    ));

    // 3. Optional fluffy 3D root shrub hugging trunk base
    if with_bush {
        let b_dir = if pos.x < 0.0 { 1.0_f32 } else { -1.0 };
        commands.spawn((
            WorldPiece,
            NotShadowCaster,
            Mesh3d(bush_mesh.clone()),
            MeshMaterial3d(leaf_mat.clone()),
            Transform::from_xyz(pos.x + b_dir * 0.95 * scale, pos.y - 0.04, pos.z + 0.85 * scale)
                .with_rotation(Quat::from_rotation_y(yaw_rad + 0.7))
                .with_scale(Vec3::splat(scale * 0.95)),
        ));
    }

    // 4. Gently swaying 3D Volumetric Canopy (inner velvety AO core + spherical-normal leaf rosettes)
    commands
        .spawn((
            WorldPiece,
            RabbitAnim::Sway(phase),
            Transform::from_xyz(pos.x, pos.y, pos.z)
                .with_rotation(Quat::from_rotation_y(yaw_rad))
                .with_scale(Vec3::splat(scale)),
            Visibility::default(),
        ))
        .with_children(|crown| {
            crown.spawn((
                NotShadowCaster,
                Mesh3d(tree.core.clone()),
                MeshMaterial3d(core_mat.clone()),
            ));
            crown.spawn((
                NotShadowCaster,
                Mesh3d(tree.leaves.clone()),
                MeshMaterial3d(leaf_mat.clone()),
            ));
        });
}

pub(super) fn spawn_rabbit_home_3d_scene(
    commands: &mut Commands,
    game: &RabbitHomeGame,
    art: &Rabbit3dArt,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let chapter = game.level % CHAPTERS.len();
    let theme = CHAPTERS[chapter];
    let terrain_mesh = meshes.add(build_terrain_mesh(&theme));
    let dirt_path_mesh = meshes.add(build_dirt_path_ribbon_mesh(&theme));

    let (oak_trunk, oak_core, oak_leaves) = build_glb_tree_archetype(HOLM_OAK_TRUNK_GLB, HOLM_OAK_SPAWN_GLB, 8.8, chapter);
    let oak_arch = TreeArchetype {
        trunk: meshes.add(oak_trunk),
        core: meshes.add(oak_core),
        leaves: meshes.add(oak_leaves),
    };
    let (plane_trunk, plane_core, plane_leaves) = build_glb_tree_archetype(PLANE_TRUNK_GLB, PLANE_SPAWN_GLB, 9.6, chapter);
    let plane_arch = TreeArchetype {
        trunk: meshes.add(plane_trunk),
        core: meshes.add(plane_core),
        leaves: meshes.add(plane_leaves),
    };
    let bush_mesh = meshes.add(build_volumetric_bush_mesh(chapter));

    let unit_quad = meshes.add(Rectangle::new(1.0, 1.0));
    let shadow_disc_mesh = meshes.add(build_soft_shadow_disc_mesh());
    let unit_box = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let unit_sphere = meshes.add(Sphere::new(0.5));
    let unit_cyl = meshes.add(Cylinder::new(0.5, 1.0));

    let terrain_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.88, 0.78),
        base_color_texture: Some(art.tex_meadow_grass.clone()),
        perceptual_roughness: 0.96,
        reflectance: 0.08,
        ..default()
    });
    let dirt_path_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(art.tex_fairytale_path.clone()),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.94,
        reflectance: 0.08,
        ..default()
    });
    let cliff_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(art.tex_bark_oak.clone()),
        cull_mode: None,
        perceptual_roughness: 0.96,
        reflectance: 0.06,
        fog_enabled: true,
        ..default()
    });
    let bridge_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(art.tex_bridge_planks.clone()),
        perceptual_roughness: 0.92,
        reflectance: 0.12,
        ..default()
    });
    let bark_mat = materials.add(StandardMaterial {
        base_color: theme.sprite_tint,
        base_color_texture: Some(art.tex_bark_oak.clone()),
        perceptual_roughness: 0.94,
        reflectance: 0.08,
        fog_enabled: true,
        ..default()
    });
    let leaf_emissive = match chapter {
        1 => LinearRgba::new(0.08, 0.04, 0.015, 1.0),
        2 => LinearRgba::new(0.04, 0.07, 0.09, 1.0),
        _ => LinearRgba::new(0.035, 0.085, 0.035, 1.0),
    };
    let leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.98, 0.94),
        base_color_texture: Some(art.leaf_cluster.clone()),
        emissive: leaf_emissive,
        alpha_mode: AlphaMode::Mask(0.42),
        unlit: false,
        cull_mode: None,
        double_sided: false,
        perceptual_roughness: 0.92,
        reflectance: 0.03,
        fog_enabled: true,
        ..default()
    });
    let core_mat = materials.add(StandardMaterial {
        base_color: theme.sprite_tint,
        emissive: leaf_emissive,
        unlit: false,
        perceptual_roughness: 0.96,
        reflectance: 0.02,
        fog_enabled: true,
        ..default()
    });
    let post_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.84, 0.74),
        base_color_texture: Some(art.tex_bark_oak.clone()),
        perceptual_roughness: 0.94,
        reflectance: 0.10,
        ..default()
    });
    let rope_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.80, 0.65, 0.42),
        perceptual_roughness: 0.94,
        reflectance: 0.10,
        ..default()
    });
    let river_mat = materials.add(StandardMaterial {
        base_color: theme.river_tint,
        base_color_texture: Some(art.tex_river_water.clone()),
        emissive: LinearRgba::new(0.14, 0.36, 0.48, 1.0),
        perceptual_roughness: 0.20,
        reflectance: 0.55,
        ..default()
    });
    let river_scroll_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.92, 0.99, 1.0, 0.85),
        base_color_texture: Some(art.fx_water_foam.clone()),
        emissive: LinearRgba::new(0.65, 0.88, 1.0, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });

    let sky_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(art.sky_vista.clone()),
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    let mut sprite_mat = |tex: &Handle<Image>, cutoff: f32, fog: bool| {
        materials.add(StandardMaterial {
            base_color: theme.sprite_tint,
            base_color_texture: Some(tex.clone()),
            alpha_mode: AlphaMode::Mask(cutoff),
            unlit: true,
            cull_mode: None,
            fog_enabled: fog,
            ..default()
        })
    };
    let wildflower_mat = sprite_mat(&art.prop_wildflowers, 0.36, true);
    let arch_mat = sprite_mat(&art.prop_flower_arch, 0.42, true);
    let treehouse_mat = sprite_mat(&art.prop_treehouse, 0.38, false);
    let boulder_mat = sprite_mat(&art.prop_boulder_moss, 0.42, true);
    let mushroom_mat = sprite_mat(&art.prop_mushroom, 0.38, true);
    let carrot_mat = sprite_mat(&art.prop_carrot, 0.38, true);
    let crate_mat = sprite_mat(&art.prop_crate, 0.40, true);
    let acorn_mat = sprite_mat(&art.prop_acorn, 0.40, true);

    let bunny_mats: [Handle<StandardMaterial>; 4] = std::array::from_fn(|i| {
        materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(art.bunny_frames[i].clone()),
            alpha_mode: AlphaMode::Mask(0.32),
            unlit: true,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        })
    });

    let shadow_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let halo_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.90, 0.45, 0.82),
        base_color_texture: Some(art.fx_fairy_glow.clone()),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let sunbeam_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.94, 0.72, 0.34),
        base_color_texture: Some(art.fx_sunbeam.clone()),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    let beacon_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.96, 0.80, 0.56),
        base_color_texture: Some(art.fx_sunbeam.clone()),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    let lantern_core_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.94, 0.70),
        emissive: LinearRgba::new(1.0, 0.82, 0.35, 1.0),
        unlit: true,
        ..default()
    });
    let lantern_halo_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.86, 0.44, 0.82),
        base_color_texture: Some(art.fx_fairy_glow.clone()),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let firefly_mats: [Handle<StandardMaterial>; 3] = [
        materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.94, 0.52, 0.95),
            base_color_texture: Some(art.fx_fairy_glow.clone()),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgba(0.62, 0.95, 1.0, 0.95),
            base_color_texture: Some(art.fx_fairy_glow.clone()),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.74, 0.90, 0.95),
            base_color_texture: Some(art.fx_fairy_glow.clone()),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        }),
    ];
    let smoke_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.98, 0.94, 0.72),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        fog_enabled: false,
        ..default()
    });
    let gold_spark_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.92, 0.52, 0.92),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        ..default()
    });

    // Warm Golden-Hour Fairytale Sun shining from upper-left through woodland canopies
    commands.spawn((
        WorldPiece,
        DirectionalLight {
            color: Color::srgb(1.0, 0.92, 0.76),
            illuminance: 10800.0,
            shadows_enabled: true,
            shadow_depth_bias: 0.04,
            shadow_normal_bias: 1.2,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 2,
            first_cascade_far_bound: 28.0,
            maximum_distance: 78.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(-26.0, 22.0, 14.0).looking_at(Vec3::new(0.0, 1.0, -16.0), Vec3::Y),
    ));

    // Painted Fairytale Sky + Pastel Rainbow Panorama sitting clearly above open valley horizon
    let cam_pos = game.camera_transform().translation;
    commands.spawn((
        WorldPiece,
        RabbitAnim::SkyDome,
        Mesh3d(unit_quad.clone()),
        MeshMaterial3d(sky_mat),
        Transform::from_xyz(cam_pos.x * 0.35, cam_pos.y + 34.0, cam_pos.z - 195.0)
            .with_scale(Vec3::new(400.0, 134.0, 1.0)),
        Visibility::default(),
    ));

    // Continuous Painted Meadow Valley Terrain + Soft Feathered Dirt Path Ribbon
    commands.spawn((
        WorldPiece,
        Mesh3d(terrain_mesh),
        MeshMaterial3d(terrain_mat),
        Transform::IDENTITY,
    ));
    commands.spawn((
        WorldPiece,
        Mesh3d(dirt_path_mesh),
        MeshMaterial3d(dirt_path_mat),
        Transform::IDENTITY,
    ));

    // Dramatic Diagonal Volumetric Golden God-Rays slicing through foreground trees, bridge & arch
    for &(sx, sy, sz, w_beam, h_beam, roll) in &[
        (-10.5_f32, 10.5_f32, -13.0_f32, 9.5_f32, 28.0_f32, -0.44_f32),
        (-3.5, 11.2, -18.5, 11.0, 30.0, -0.42),
        (-6.0, 12.8, -32.0, 13.0, 34.0, -0.45),
        (-7.5, 17.5, -96.0, 14.5, 38.0, -0.42),
    ] {
        commands.spawn((
            WorldPiece,
            Mesh3d(unit_quad.clone()),
            MeshMaterial3d(sunbeam_mat.clone()),
            Transform::from_xyz(sx, sy, sz)
                .with_rotation(Quat::from_rotation_z(roll))
                .with_scale(Vec3::new(w_beam, h_beam, 1.0)),
        ));
    }

    // 2 Suspension Wooden Bridges over Textured Sparkling Turquoise Rivers
    for &(z0, z1, width, by) in &[(-2.0_f32, -24.0_f32, 5.6_f32, 0.0_f32), (-76.0, -96.0, 5.4, 4.2)] {
        let span = z0 - z1;
        let zc = (z0 + z1) * 0.5;

        // Textured continuous sagging plank ribbon + dark timber skirt
        let deck_mesh = meshes.add(build_bridge_deck_mesh(z0, z1, width, by));
        commands.spawn((
            WorldPiece,
            Mesh3d(deck_mesh),
            MeshMaterial3d(bridge_mat.clone()),
            Transform::IDENTITY,
        ));
        commands.spawn((
            WorldPiece,
            Mesh3d(unit_box.clone()),
            MeshMaterial3d(post_mat.clone()),
            Transform::from_xyz(0.0, by - 0.34, zc).with_scale(Vec3::new(width * 0.94, 0.16, span)),
        ));

        // Sparkling wide river water quads with clean tiling UVs
        let river_mesh = meshes.add(build_river_plane_mesh(38.0, span + 8.0, 4.8, span / 6.5));
        commands.spawn((
            WorldPiece,
            Mesh3d(river_mesh.clone()),
            MeshMaterial3d(river_mat.clone()),
            Transform::from_xyz(0.0, by - 1.82, zc),
        ));
        commands.spawn((
            WorldPiece,
            RabbitAnim::WaterScroll(0.0, by - 1.77, zc),
            Mesh3d(river_mesh),
            MeshMaterial3d(river_scroll_mat.clone()),
            Transform::from_xyz(0.0, by - 1.77, zc),
            Visibility::default(),
        ));

        // Sculpted Sandstone Riverbank Cliff Ribbons + Illustrated Mossy Boulders
        for side in [-1.0_f32, 1.0] {
            let cliff_mesh = meshes.add(build_riverbank_cliff_mesh(z0, z1, by, side));
            commands.spawn((
                WorldPiece,
                Mesh3d(cliff_mesh),
                MeshMaterial3d(cliff_mat.clone()),
                Transform::IDENTITY,
            ));
            for b in 0..3 {
                let bz = z1 + 3.5 + b as f32 * (span * 0.30);
                let bx = side * (8.1 + (b % 2) as f32 * 0.85);
                commands.spawn((
                    WorldPiece,
                    Mesh3d(unit_quad.clone()),
                    MeshMaterial3d(boulder_mat.clone()),
                    Transform::from_xyz(bx, by - 0.55, bz)
                        .with_scale(Vec3::new(if side < 0.0 { 3.8 } else { -3.8 }, 3.4, 1.0)),
                ));
            }
        }

        // Timber bridge posts + hemp collars + 4-segment sagging catenary ropes
        for side in [-1.0_f32, 1.0] {
            let rx = side * (width * 0.47);
            let mut posts_z = [0.0_f32; 5];
            let mut posts_y = [0.0_f32; 5];
            for p in 0..5 {
                let u = p as f32 / 4.0;
                let pz = z0 - u * span;
                let sag = -(u * std::f32::consts::PI).sin() * 0.14;
                posts_z[p] = pz;
                posts_y[p] = by + sag;
                commands.spawn((
                    WorldPiece,
                    Mesh3d(unit_cyl.clone()),
                    MeshMaterial3d(post_mat.clone()),
                    Transform::from_xyz(rx, by + sag + 0.62, pz).with_scale(Vec3::new(0.30, 1.44, 0.30)),
                ));
                commands.spawn((
                    WorldPiece,
                    Mesh3d(unit_cyl.clone()),
                    MeshMaterial3d(rope_mat.clone()),
                    Transform::from_xyz(rx, by + sag + 1.05, pz).with_scale(Vec3::new(0.36, 0.14, 0.36)),
                ));
                // Glowing golden fairytale lantern perched warmly atop every bridge post
                commands.spawn((
                    WorldPiece,
                    Mesh3d(unit_sphere.clone()),
                    MeshMaterial3d(lantern_core_mat.clone()),
                    Transform::from_xyz(rx, by + sag + 1.46, pz).with_scale(Vec3::splat(0.24)),
                ));
                commands.spawn((
                    WorldPiece,
                    Mesh3d(unit_quad.clone()),
                    MeshMaterial3d(lantern_halo_mat.clone()),
                    Transform::from_xyz(rx, by + sag + 1.46, pz).with_scale(Vec3::splat(1.45)),
                ));
            }
            for p in 0..4 {
                for &rail_h in &[1.05_f32, 0.52_f32] {
                    for seg in 0..4 {
                        let t0 = seg as f32 / 4.0;
                        let t1 = (seg + 1) as f32 / 4.0;
                        let z_a = posts_z[p] + (posts_z[p + 1] - posts_z[p]) * t0;
                        let z_b = posts_z[p] + (posts_z[p + 1] - posts_z[p]) * t1;
                        let y_a = posts_y[p] + (posts_y[p + 1] - posts_y[p]) * t0 + rail_h
                            - (t0 * std::f32::consts::PI).sin() * 0.14;
                        let y_b = posts_y[p] + (posts_y[p + 1] - posts_y[p]) * t1 + rail_h
                            - (t1 * std::f32::consts::PI).sin() * 0.14;
                        spawn_cylinder_segment(
                            commands,
                            &unit_cyl,
                            &rope_mat,
                            Vec3::new(rx, y_a, z_a),
                            Vec3::new(rx, y_b, z_b),
                            0.09,
                        );
                    }
                }
                spawn_cylinder_segment(
                    commands,
                    &unit_cyl,
                    &rope_mat,
                    Vec3::new(rx, posts_y[p] + 1.0, posts_z[p]),
                    Vec3::new(rx, posts_y[p + 1] + 0.52, posts_z[p + 1]),
                    0.05,
                );
            }
        }
    }

    // Hanging fairytale tree-bough lanterns framing the foreground oak canopies
    for &(lx, ly, lz) in &[(-7.2_f32, 4.4_f32, -10.0_f32), (7.4, 4.3, -11.0)] {
        spawn_cylinder_segment(
            commands,
            &unit_cyl,
            &rope_mat,
            Vec3::new(lx, ly + 1.2, lz),
            Vec3::new(lx, ly + 0.16, lz),
            0.025,
        );
        commands.spawn((
            WorldPiece,
            Mesh3d(unit_sphere.clone()),
            MeshMaterial3d(lantern_core_mat.clone()),
            Transform::from_xyz(lx, ly, lz).with_scale(Vec3::splat(0.32)),
        ));
        commands.spawn((
            WorldPiece,
            Mesh3d(unit_quad.clone()),
            MeshMaterial3d(lantern_halo_mat.clone()),
            Transform::from_xyz(lx, ly, lz).with_scale(Vec3::splat(1.75)),
        ));
    }

    // 2 Illustrated Curved Flower Arches adorned with Sparkling Fairy Lights
    for &az in &[-38.0_f32, -114.0] {
        let ay = terrain_y_clamped(0.0, az);
        commands.spawn((
            WorldPiece,
            Mesh3d(unit_quad.clone()),
            MeshMaterial3d(arch_mat.clone()),
            Transform::from_xyz(0.0, ay + 3.25, az).with_scale(Vec3::new(8.2, 6.8, 1.0)),
        ));
        for orb_i in 0..7usize {
            let frac = orb_i as f32 / 6.0;
            let ang = std::f32::consts::PI * (0.12 + frac * 0.76);
            let ox = -ang.cos() * 2.85;
            let oy = ay + 1.45 + ang.sin() * 3.95;
            let omat = &firefly_mats[orb_i % firefly_mats.len()];
            commands.spawn((
                WorldPiece,
                Mesh3d(unit_quad.clone()),
                MeshMaterial3d(omat.clone()),
                Transform::from_xyz(ox, oy, az + 0.25).with_scale(Vec3::splat(0.72)),
            ));
        }
    }

    // Layered 3D Stylized Holm Oak & Oriental Plane Woodland (balanced luminous foreground frame + dense misty horizons)
    let landmark_trees: [(f32, f32, f32, f32, bool, bool); 18] = [
        // Bridge 1 luminous foreground framing oaks
        (-10.8, -11.4, 1.15, 0.35, false, true),
        (11.0, -12.4, 1.14, -0.48, false, true),
        // Mid-valley & distant misty woodland flanking Bridge 1 & beyond
        (-16.5, -14.5, 1.08, 1.05, true, false),
        (17.0, -15.5, 1.06, -1.15, true, false),
        (-24.5, -21.5, 1.18, 2.05, false, false),
        (25.0, -22.5, 1.16, -2.10, false, false),
        (-33.0, -29.0, 1.32, 0.55, true, false),
        (33.5, -31.0, 1.30, -0.65, true, false),
        // Bridge 1 exit meadow hero trees
        (-10.0, -25.5, 1.04, 0.85, true, true),
        (10.4, -26.5, 1.02, -0.95, false, true),
        (-18.5, -31.0, 1.12, 1.45, false, false),
        (19.0, -32.0, 1.10, -1.55, true, false),
        // Bridge 2 framing hero trees + mid-valley depth
        (-10.6, -83.5, 1.08, 0.65, false, true),
        (10.8, -85.0, 1.06, -0.75, true, true),
        (-19.5, -87.0, 1.14, 1.85, true, false),
        (20.0, -89.0, 1.12, -1.65, false, false),
        (-29.0, -96.0, 1.28, 0.45, false, false),
        (29.5, -98.0, 1.26, -0.55, true, false),
    ];
    for (idx, &(tx, tz, sc, yaw, use_plane, with_bush)) in landmark_trees.iter().enumerate() {
        let ty = terrain_mesh_sample(tx, tz, &theme).0;
        let arch = if use_plane { &plane_arch } else { &oak_arch };
        spawn_stylized_glb_tree(
            commands,
            arch,
            &bush_mesh,
            &shadow_disc_mesh,
            &bark_mat,
            &core_mat,
            &leaf_mat,
            &shadow_mat,
            Vec3::new(tx, ty, tz),
            sc,
            yaw,
            tx * 0.4 + tz * 0.3 + idx as f32,
            with_bush,
        );
    }

    // Lush 3D volumetric shrubs lining cliff edges near bridge exit
    for &(bx, bz, yaw) in &[(-8.0_f32, -25.8_f32, 0.4_f32), (8.1, -26.2, -0.5)] {
        let by_h = terrain_mesh_sample(bx, bz, &theme).0;
        commands.spawn((
            WorldPiece,
            NotShadowCaster,
            Mesh3d(bush_mesh.clone()),
            MeshMaterial3d(leaf_mat.clone()),
            Transform::from_xyz(bx, by_h - 0.05, bz)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(0.95)),
        ));
    }

    // Colorful fairytale wildflower carpets along foreground banks, tree roots & meadow edges
    for (idx, &(fx, fz, sx, sy, yaw)) in [
        (-9.1_f32, -8.2_f32, 3.8_f32, 1.95_f32, 0.35_f32),
        (9.3, -8.8, 3.8, 1.95, -0.35),
        (-9.8, -14.8, 4.2, 2.15, 0.25),
        (10.0, -16.2, 4.2, 2.15, -0.25),
        (-8.6, -24.5, 4.0, 2.05, 0.20),
        (8.8, -25.0, 4.0, 2.05, -0.20),
        (-6.2, -31.5, 3.6, 1.85, 0.15),
        (6.4, -33.0, 3.6, 1.85, -0.15),
        (-6.8, -46.0, 3.8, 1.95, 0.20),
        (7.0, -49.0, 3.8, 1.95, -0.20),
        (-7.2, -62.0, 3.6, 1.85, 0.25),
        (7.2, -64.0, 3.6, 1.85, -0.25),
        (-9.2, -82.0, 3.9, 2.00, 0.30),
        (9.2, -83.5, 3.9, 2.00, -0.30),
    ]
    .iter()
    .enumerate()
    {
        let fy = terrain_mesh_sample(fx, fz, &theme).0;
        let flip = if idx % 2 == 1 { -1.0 } else { 1.0 };
        commands.spawn((
            WorldPiece,
            Mesh3d(unit_quad.clone()),
            MeshMaterial3d(wildflower_mat.clone()),
            Transform::from_xyz(fx, fy + sy * 0.30, fz)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::new(flip * sx, sy, 1.0)),
        ));
    }

    // Festive Colorful Fairytale Pennant Bunting Garlands at Bridge Exit & Summit Clearing
    let bunting_mats: [Handle<StandardMaterial>; 4] = [
        materials.add(StandardMaterial { base_color: Color::srgb(0.98, 0.38, 0.56), unlit: true, cull_mode: None, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(1.00, 0.80, 0.24), unlit: true, cull_mode: None, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(0.32, 0.78, 0.98), unlit: true, cull_mode: None, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(0.42, 0.86, 0.52), unlit: true, cull_mode: None, ..default() }),
    ];
    for &(bz, half_w, h_top) in &[(-24.8_f32, 4.6_f32, 4.35_f32), (-152.5, 4.8, 4.5)] {
        let by0 = terrain_y_clamped(0.0, bz);
        for sx in [-half_w, half_w] {
            commands.spawn((
                WorldPiece,
                Mesh3d(unit_cyl.clone()),
                MeshMaterial3d(post_mat.clone()),
                Transform::from_xyz(sx, by0 + (h_top + 0.3) * 0.5, bz).with_scale(Vec3::new(0.16, h_top + 0.4, 0.16)),
            ));
        }
        let segs = 10usize;
        for s in 0..segs {
            let t0 = s as f32 / segs as f32;
            let t1 = (s + 1) as f32 / segs as f32;
            let x0 = -half_w + t0 * (half_w * 2.0);
            let x1 = -half_w + t1 * (half_w * 2.0);
            let y0 = by0 + h_top - (t0 * std::f32::consts::PI).sin() * 0.55;
            let y1 = by0 + h_top - (t1 * std::f32::consts::PI).sin() * 0.55;
            spawn_cylinder_segment(commands, &unit_cyl, &rope_mat, Vec3::new(x0, y0, bz), Vec3::new(x1, y1, bz), 0.025);
            if s < 9 {
                let tf = (s as f32 + 0.5) / 9.0;
                let fx = -half_w + (tf * 0.86 + 0.07) * (half_w * 2.0);
                let fy = by0 + h_top - ((tf * 0.86 + 0.07) * std::f32::consts::PI).sin() * 0.55 - 0.18;
                commands.spawn((
                    WorldPiece,
                    Mesh3d(unit_quad.clone()),
                    MeshMaterial3d(bunting_mats[s % bunting_mats.len()].clone()),
                    Transform::from_xyz(fx, fy, bz)
                        .with_rotation(Quat::from_rotation_z((tf - 0.5) * 0.22 + std::f32::consts::FRAC_PI_4))
                        .with_scale(Vec3::new(0.24, 0.26, 1.0)),
                ));
            }
        }
    }

    // Purely scenic fairytale red-spotted toadstool clusters beside foreground banks & meadow edges
    for &(tx, tz, sz) in &[
        (-8.4_f32, -28.0_f32, 1.55_f32),
        (-9.2, -28.8, 0.95),
        (8.5, -28.6, 1.65),
        (9.4, -29.4, 1.05),
        (-6.8, -55.0, 1.45),
        (7.0, -58.0, 1.55),
    ] {
        let ty_m = terrain_mesh_sample(tx, tz, &theme).0;
        commands.spawn((
            WorldPiece,
            Mesh3d(unit_quad.clone()),
            MeshMaterial3d(mushroom_mat.clone()),
            Transform::from_xyz(tx, ty_m + sz * 0.46, tz).with_scale(Vec3::splat(sz)),
        ));
        commands.spawn((
            WorldPiece,
            Mesh3d(unit_quad.clone()),
            MeshMaterial3d(lantern_halo_mat.clone()),
            Transform::from_xyz(tx, ty_m + sz * 0.35, tz + 0.15).with_scale(Vec3::splat(sz * 1.15)),
        ));
    }

    // Staggered 3-depth woodland rings along climbing meadows
    let mut z_tree = -35.0_f32;
    let mut tree_i = 0usize;
    while z_tree >= -175.0 {
        if !(-98.0..=-76.0).contains(&z_tree) {
            for side in [-1.0_f32, 1.0] {
                let s_off = if side > 0.0 { -1.8 } else { 0.0 };
                let near_z = z_tree + s_off;
                let mid_z = z_tree - 5.2 + s_off;
                let far_z = z_tree - 9.8 + s_off;
                let near_x = side * (8.9 + ((near_z.abs() * 0.37).sin().abs()) * 1.6);
                let mid_x = side * (17.2 + (tree_i % 2) as f32 * 3.6);
                let far_x = side * (27.4 + ((tree_i + 1) % 2) as f32 * 4.8);
                for (sub, (px, pz, sc, is_plane, has_bush)) in [
                    (0, (near_x, near_z, 0.96_f32, tree_i % 2 == 1, true)),
                    (1, (mid_x, mid_z, 1.08, (tree_i + 1) % 2 == 1, false)),
                    (2, (far_x, far_z, 1.24, tree_i % 3 == 0, false)),
                ]
                .into_iter()
                {
                    let py = terrain_mesh_sample(px, pz, &theme).0;
                    let arch = if is_plane { &plane_arch } else { &oak_arch };
                    let yaw = (px * 0.7 + pz * 0.3 + sub as f32).sin() * 2.6;
                    spawn_stylized_glb_tree(
                        commands,
                        arch,
                        &bush_mesh,
                        &shadow_disc_mesh,
                        &bark_mat,
                        &core_mat,
                        &leaf_mat,
                        &shadow_mat,
                        Vec3::new(px, py, pz),
                        sc,
                        yaw,
                        px * 0.4 + pz * 0.2,
                        has_bush,
                    );
                }
            }
        }
        tree_i += 1;
        z_tree -= 15.0;
    }

    // Grand Illustrated Mushroom Treehouse Summit + Radiant Sky Beacon + Warm Window Glow + Chimney Smoke
    let cz = -160.0_f32;
    let cy = terrain_y_clamped(0.0, cz);
    commands.spawn((
        WorldPiece,
        Mesh3d(unit_quad.clone()),
        MeshMaterial3d(beacon_mat.clone()),
        Transform::from_xyz(0.0, cy + 28.0, cz - 1.2).with_scale(Vec3::new(14.0, 48.0, 1.0)),
    ));
    commands.spawn((
        WorldPiece,
        Mesh3d(unit_quad.clone()),
        MeshMaterial3d(beacon_mat),
        Transform::from_xyz(0.0, cy + 28.0, cz - 1.0).with_scale(Vec3::new(5.5, 48.0, 1.0)),
    ));
    commands.spawn((
        WorldPiece,
        Mesh3d(unit_quad.clone()),
        MeshMaterial3d(treehouse_mat),
        Transform::from_xyz(0.0, cy + 12.2, cz).with_scale(Vec3::new(28.0, 28.0, 1.0)),
    ));
    commands.spawn((
        WorldPiece,
        Mesh3d(unit_quad.clone()),
        MeshMaterial3d(lantern_halo_mat),
        Transform::from_xyz(0.0, cy + 6.5, cz + 1.2).with_scale(Vec3::splat(7.5)),
    ));
    for s in 0..5 {
        commands.spawn((
            WorldPiece,
            RabbitAnim::Smoke(s, cy + 18.2, cz),
            Mesh3d(unit_sphere.clone()),
            MeshMaterial3d(smoke_mat.clone()),
            Transform::from_xyz(5.2, cy + 18.2, cz).with_scale(Vec3::splat(0.85)),
            Visibility::default(),
        ));
    }

    // 48 Swirling Pastel-Gold / Sky-Cyan / Rose-Pink Fairy Fireflies + 12 Bunny Stardust Trail Sparkles
    for i in 0..48usize {
        let fmat = &firefly_mats[i % firefly_mats.len()];
        commands.spawn((
            WorldPiece,
            RabbitAnim::AmbientMote(i),
            Mesh3d(unit_quad.clone()),
            MeshMaterial3d(fmat.clone()),
            Transform::from_xyz(0.0, 2.0, -10.0).with_scale(Vec3::splat(0.48)),
            Visibility::default(),
        ));
    }
    for i in 0..12usize {
        let fmat = &firefly_mats[i % firefly_mats.len()];
        commands.spawn((
            WorldPiece,
            RabbitAnim::BunnyTrail(i),
            Mesh3d(unit_quad.clone()),
            MeshMaterial3d(fmat.clone()),
            Transform::from_xyz(game.x, game.y + 0.5, game.z + 0.8).with_scale(Vec3::splat(0.36)),
            Visibility::default(),
        ));
    }

    // Illustrated Glowing Carrots with Radiant Star Auras
    for (i, c) in game.carrots.iter().enumerate() {
        commands
            .spawn((
                WorldPiece,
                RabbitAnim::Carrot(i),
                Transform::from_xyz(c.x, c.y, c.z),
                Visibility::default(),
            ))
            .with_children(|root| {
                root.spawn((
                    Mesh3d(unit_quad.clone()),
                    MeshMaterial3d(carrot_mat.clone()),
                    Transform::from_scale(Vec3::splat(1.32)),
                ));
                root.spawn((
                    Mesh3d(unit_quad.clone()),
                    MeshMaterial3d(halo_mat.clone()),
                    Transform::from_xyz(0.0, -0.02, -0.06).with_scale(Vec3::splat(2.15)),
                ));
            });
    }

    // Illustrated Bouncy Red Mushrooms + Contact Shadow
    for (i, m) in game.mushrooms.iter().enumerate() {
        let my = terrain_y_clamped(m.x, m.z);
        commands.spawn((
            WorldPiece,
            Mesh3d(shadow_disc_mesh.clone()),
            MeshMaterial3d(shadow_mat.clone()),
            Transform::from_xyz(m.x, my + 0.03, m.z)
                .with_scale(Vec3::new(2.2, 1.0, 1.5)),
        ));
        commands
            .spawn((
                WorldPiece,
                RabbitAnim::Mushroom(i),
                Transform::from_xyz(m.x, my, m.z),
                Visibility::default(),
            ))
            .with_children(|root| {
                root.spawn((
                    Mesh3d(unit_quad.clone()),
                    MeshMaterial3d(mushroom_mat.clone()),
                    Transform::from_xyz(0.0, 1.15, 0.0).with_scale(Vec3::splat(2.45)),
                ));
            });
    }

    // Illustrated Breakable Wooden Crates
    for (i, cr) in game.crates.iter().enumerate() {
        let cy_c = terrain_y_clamped(cr.x, cr.z);
        commands
            .spawn((
                WorldPiece,
                RabbitAnim::Crate(i),
                Transform::from_xyz(cr.x, cy_c, cr.z),
                Visibility::default(),
            ))
            .with_children(|root| {
                root.spawn((
                    Mesh3d(unit_quad.clone()),
                    MeshMaterial3d(crate_mat.clone()),
                    Transform::from_xyz(0.0, 0.78, 0.0).with_scale(Vec3::splat(1.62)),
                ));
            });
    }

    // Illustrated Rolling Acorns
    for (i, ac) in game.acorns.iter().enumerate() {
        let ay = terrain_y_clamped(ac.x, ac.z);
        commands
            .spawn((
                WorldPiece,
                RabbitAnim::Acorn(i),
                Transform::from_xyz(ac.x, ay + 0.65, ac.z),
                Visibility::default(),
            ))
            .with_children(|root| {
                root.spawn((
                    Mesh3d(unit_quad.clone()),
                    MeshMaterial3d(acorn_mat.clone()),
                    Transform::from_scale(Vec3::splat(1.38)),
                ));
            });
    }

    // Pooled Sparkle Debris
    for i in 0..game.debris.len() {
        commands.spawn((
            WorldPiece,
            RabbitAnim::Debris(i),
            Mesh3d(unit_sphere.clone()),
            MeshMaterial3d(gold_spark_mat.clone()),
            Transform::from_xyz(0.0, -50.0, 0.0).with_scale(Vec3::splat(0.14)),
            Visibility::Hidden,
        ));
    }

    // Multi-Frame Illustrated Hero Bunny + Ground Shadow
    commands.spawn((
        WorldPiece,
        RabbitAnim::Shadow,
        Mesh3d(shadow_disc_mesh),
        MeshMaterial3d(shadow_mat),
        Transform::from_xyz(game.x, game.y + 0.03, game.z)
            .with_scale(Vec3::new(1.35, 1.0, 0.92)),
        Visibility::default(),
    ));

    commands
        .spawn((
            WorldPiece,
            RabbitAnim::Hero,
            Transform::from_xyz(game.x, game.y, game.z),
            Visibility::default(),
        ))
        .with_children(|bunny| {
            bunny.spawn((
                RabbitHeroFrames(bunny_mats.clone()),
                Mesh3d(unit_quad),
                MeshMaterial3d(bunny_mats[0].clone()),
                Transform::from_xyz(0.0, 1.05, 0.0).with_scale(Vec3::splat(2.15)),
            ));
        });
}

#[allow(clippy::type_complexity)]
pub(super) fn rabbit_home_animation(
    s: Res<Session>,
    mut anims: Query<(&RabbitAnim, &mut Transform, &mut Visibility)>,
    mut hero_frames: Query<(&RabbitHeroFrames, &mut MeshMaterial3d<StandardMaterial>)>,
    mut hud_text: ParamSet<(
        Query<&mut Text, With<RabbitHudDist>>,
        Query<&mut Text, With<RabbitHudHearts>>,
        Query<&mut Text, With<RabbitHudCarrots>>,
        Query<&mut Text, With<RabbitHudStatus>>,
    )>,
    mut hud_nodes: ParamSet<(
        Query<&mut Node, With<RabbitHudProgress>>,
        Query<&mut Node, With<RabbitHudRunner>>,
        Query<&mut Node, With<RabbitHudStatusBox>>,
    )>,
) {
    if s.mode != GameMode::RabbitHome {
        return;
    }
    let g = &s.rabbit_home;
    let cam_pos = g.camera_transform().translation;
    let running = g.outcome.is_none() && !g.paused;
    let stride = if running { g.time * 13.0 } else { 0.0 };

    // Swap illustrated bunny frame cleanly based on leap/stride state
    let frame_idx = if !g.grounded || g.roll_timer > 0.0 {
        3
    } else if !running {
        0
    } else {
        const CYCLE: [usize; 3] = [0, 1, 2];
        CYCLE[((g.time * 8.5) as usize) % 3]
    };
    for (frames, mut mat) in &mut hero_frames {
        mat.0 = frames.0[frame_idx].clone();
    }

    // Dynamic squash & stretch + stride hop + somersault roll dash
    let hop_bob = if g.grounded && running {
        stride.sin().abs() * 0.16
    } else {
        0.0
    };
    let mut sy = 1.0 - g.landing_squash * 0.24 + g.jump_stretch * 0.20;
    if !g.grounded && g.roll_timer <= 0.0 {
        sy += (g.vy * 0.012).clamp(-0.06, 0.12);
    } else if g.grounded && running {
        sy += (stride * 2.0).sin() * 0.035;
    }
    let sxz = 1.0 / sy.sqrt();
    let roll_pitch = if g.roll_timer > 0.0 {
        -(1.0 - g.roll_timer / 0.42) * std::f32::consts::TAU
    } else {
        0.0
    };
    let bank_roll = (-g.vx / LATERAL_SPEED) * 0.14;

    for (tag, mut tf, mut vis) in &mut anims {
        match *tag {
            RabbitAnim::Hero => {
                tf.translation = Vec3::new(g.x, g.y + hop_bob, g.z);
                tf.rotation = Quat::from_rotation_y(g.yaw)
                    * Quat::from_rotation_z(bank_roll)
                    * Quat::from_rotation_x(roll_pitch);
                tf.scale = Vec3::new(sxz, sy, 1.0);
                *vis = if g.invuln > 0.0 && ((g.time * 14.0) as i32) % 2 == 1 {
                    Visibility::Hidden
                } else {
                    Visibility::Visible
                };
            }
            RabbitAnim::Shadow => {
                if let Some(gy) = ground_y(g.x, g.z) {
                    tf.translation = Vec3::new(g.x, gy + 0.03, g.z);
                    let sc = (1.0 - (g.y - gy).max(0.0) * 0.11).max(0.32);
                    tf.scale = Vec3::new(1.35 * sc, 1.0, 0.92 * sc);
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            RabbitAnim::SkyDome => {
                tf.translation = Vec3::new(cam_pos.x * 0.35, cam_pos.y + 34.0, cam_pos.z - 195.0);
            }
            RabbitAnim::WaterScroll(x, y, z) => {
                let z_shift = (g.time * 2.2).rem_euclid(3.2) - 1.6;
                let x_shift = (g.time * 0.9).sin() * 0.35;
                tf.translation = Vec3::new(x + x_shift, y, z + z_shift);
            }
            RabbitAnim::AmbientMote(idx) => {
                let fi = idx as f32;
                let lane_spread = if idx % 3 == 0 { 3.2 } else { 9.5 };
                let mx = g.x * 0.35 + (fi * 1.7 + g.time * 0.65).sin() * lane_spread;
                let my = g.cam_y + 0.75 + (fi * 2.3 + g.time * 1.05).cos().abs() * 4.4;
                let mz = g.z - 1.5 - ((fi * 1.85 + g.time * 1.15).rem_euclid(32.0));
                let twinkle = 0.42 + (idx % 3) as f32 * 0.16;
                let pulse = 0.75 + 0.35 * (g.time * 3.2 + fi * 1.4).sin().abs();
                tf.translation = Vec3::new(mx, my, mz);
                tf.scale = Vec3::splat(twinkle * pulse);
            }
            RabbitAnim::BunnyTrail(idx) => {
                let phase = ((g.time * 3.4 + idx as f32 / 12.0).rem_euclid(1.0)).clamp(0.0, 1.0);
                let spread = (idx as f32 * 2.7 + g.time * 4.5).sin() * (0.14 + phase * 0.38);
                let boost = if g.roll_timer > 0.0 || !g.grounded { 1.6 } else { 1.0 };
                tf.translation = Vec3::new(
                    g.x + spread,
                    g.y + 0.48 + phase * 0.42 + (idx as f32 * 1.9).cos() * 0.12,
                    g.z + 0.45 + phase * 2.75,
                );
                tf.scale = Vec3::splat(((1.0 - phase) * 0.44 + 0.08) * boost);
                *vis = if running { Visibility::Visible } else { Visibility::Hidden };
            }
            RabbitAnim::Sway(phase) => {
                let sw_z = (g.time * 1.25 + phase).sin() * 0.025;
                tf.rotation = Quat::from_rotation_z(sw_z);
            }
            RabbitAnim::Smoke(idx, base_y, cz) => {
                let cyc = (g.time * 0.95 + idx as f32 * 0.85) % 3.6;
                tf.translation = Vec3::new(
                    4.0 + (g.time * 1.3 + idx as f32).sin() * 0.45 + cyc * 0.28,
                    base_y + cyc * 1.45,
                    cz + 0.4,
                );
                tf.scale = Vec3::splat(0.60 + cyc * 0.25);
            }
            RabbitAnim::Carrot(idx) => {
                if let Some(item) = g.carrots.get(idx) {
                    if item.collected {
                        *vis = Visibility::Hidden;
                    } else {
                        *vis = Visibility::Visible;
                        tf.translation.y = item.y + (g.time * 4.2 + item.z).sin() * 0.14;
                        tf.rotation = Quat::from_rotation_z((g.time * 2.8 + item.z).sin() * 0.10);
                    }
                }
            }
            RabbitAnim::Mushroom(idx) => {
                if let Some(item) = g.mushrooms.get(idx) {
                    let sq = 1.0 + (item.pulse * std::f32::consts::PI).sin() * 0.28;
                    let sy_m = 1.0 - (item.pulse * std::f32::consts::PI).sin() * 0.18;
                    tf.scale = Vec3::new(sq, sy_m, 1.0);
                }
            }
            RabbitAnim::Crate(idx) => {
                if let Some(item) = g.crates.get(idx) {
                    *vis = if item.broken { Visibility::Hidden } else { Visibility::Visible };
                }
            }
            RabbitAnim::Acorn(idx) => {
                if let Some(item) = g.acorns.get(idx) {
                    let ay = terrain_y_clamped(item.x, item.z);
                    let bounce = (g.time * 7.5 + item.z).sin().abs() * 0.14;
                    tf.translation = Vec3::new(item.x, ay + 0.65 + bounce, item.z);
                    tf.rotation = Quat::from_rotation_z((g.time * 5.2 + item.z).sin() * 0.24);
                }
            }
            RabbitAnim::Debris(idx) => {
                if let Some(item) = g.debris.get(idx) {
                    if item.life > 0.0 {
                        *vis = Visibility::Visible;
                        tf.translation = item.pos;
                        tf.scale = Vec3::splat((item.life * 0.26).clamp(0.05, 0.13));
                    } else {
                        *vis = Visibility::Hidden;
                    }
                }
            }
        }
    }

    // Live HUD updates
    for mut txt in &mut hud_text.p0() {
        txt.0 = format!("距离树屋 {}m", g.remaining_meters());
    }
    let hearts_str = match g.lives() {
        3 => "♥♥♥",
        2 => "♥♥♡",
        1 => "♥♡♡",
        _ => "♡♡♡",
    };
    for mut txt in &mut hud_text.p1() {
        txt.0 = hearts_str.to_owned();
    }
    for mut txt in &mut hud_text.p2() {
        txt.0 = format!("{}", g.collected_count());
    }
    for mut txt in &mut hud_text.p3() {
        txt.0 = g.status_hint.clone();
    }
    let pct = (g.progress() * 100.0).clamp(4.0, 100.0);
    for mut node in &mut hud_nodes.p0() {
        node.width = Val::Percent(pct);
    }
    for mut node in &mut hud_nodes.p1() {
        node.left = Val::Percent((g.progress() * 92.0).clamp(0.0, 92.0));
    }
    for mut node in &mut hud_nodes.p2() {
        node.display = if g.hint_timer > 0.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
}

// ============================================================================
// WARM STORYBOOK MOBILE LANDSCAPE HUD
// ============================================================================
fn pill(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    bg: Color,
    border: Color,
    text_color: Color,
    content: impl Into<String>,
    font_size: f32,
) {
    parent
        .spawn((
            Node {
                height: Val::Px(32.),
                padding: UiRect::horizontal(Val::Px(12.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect {
                    left: Val::Px(2.),
                    right: Val::Px(2.),
                    top: Val::Px(2.),
                    bottom: Val::Px(4.),
                },
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(border),
            BorderRadius::all(Val::Px(14.)),
        ))
        .with_children(|p| {
            label(p, art, content.into(), font_size, text_color);
        });
}

pub(super) fn rabbit_home_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let g = &s.rabbit_home;
    let compact = height < 430.0 || width < 820.0;
    let fs = if compact { 12.5 } else { 15.0 };
    let cream = Color::srgba(1.0, 0.99, 0.95, 0.94);
    let cream_b = Color::srgb(0.84, 0.72, 0.56);
    let ink = Color::srgb(0.28, 0.19, 0.12);
    let hearts_init = match g.lives() {
        3 => "♥♥♥",
        2 => "♥♥♡",
        1 => "♥♡♡",
        _ => "♡♡♡",
    };

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::axes(Val::Px(14.), Val::Px(10.)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Percent(100.),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.),
                ..default()
            })
            .with_children(|header| {
                header
                    .spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.),
                        ..default()
                    })
                    .with_children(|top| {
                        top.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn((
                                Button,
                                Action::Library,
                                ButtonTone(cream),
                                Node {
                                    height: Val::Px(34.),
                                    padding: UiRect::horizontal(Val::Px(12.)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border: UiRect {
                                        left: Val::Px(2.),
                                        right: Val::Px(2.),
                                        top: Val::Px(2.),
                                        bottom: Val::Px(4.),
                                    },
                                    ..default()
                                },
                                BackgroundColor(cream),
                                BorderColor(Color::srgb(0.82, 0.60, 0.45)),
                                BorderRadius::all(Val::Px(14.)),
                            ))
                            .with_children(|b| label(b, art, "← 游戏库", fs, ink));

                            left.spawn((
                                Button,
                                Action::RabbitTogglePause,
                                ButtonTone(cream),
                                Node {
                                    height: Val::Px(34.),
                                    padding: UiRect::horizontal(Val::Px(11.)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border: UiRect {
                                        left: Val::Px(2.),
                                        right: Val::Px(2.),
                                        top: Val::Px(2.),
                                        bottom: Val::Px(4.),
                                    },
                                    ..default()
                                },
                                BackgroundColor(cream),
                                BorderColor(cream_b),
                                BorderRadius::all(Val::Px(14.)),
                            ))
                            .with_children(|b| {
                                label(b, art, if g.is_paused() { "继续" } else { "暂停" }, fs, ink);
                            });

                            pill(
                                left,
                                art,
                                cream,
                                cream_b,
                                ink,
                                format!("第 {} 关 · {}", g.level(), g.map_name()),
                                fs,
                            );
                        });

                        // Center Progress Pill
                        top.spawn((
                            Node {
                                width: Val::Px(if compact { 172. } else { 230. }),
                                padding: UiRect::axes(Val::Px(10.), Val::Px(4.)),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(3.),
                                border: UiRect::all(Val::Px(2.)),
                                ..default()
                            },
                            BackgroundColor(cream),
                            BorderColor(cream_b),
                            BorderRadius::all(Val::Px(14.)),
                        ))
                        .with_children(|prog| {
                            prog.spawn(Node {
                                width: Val::Percent(100.),
                                height: Val::Px(20.),
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|track_wrap| {
                                track_wrap
                                    .spawn((
                                        Node {
                                            width: Val::Percent(100.),
                                            height: Val::Px(10.),
                                            overflow: Overflow::clip(),
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(0.91, 0.84, 0.72)),
                                        BorderRadius::MAX,
                                    ))
                                    .with_children(|track| {
                                        track.spawn((
                                            RabbitHudProgress,
                                            Node {
                                                width: Val::Percent((g.progress() * 100.0).clamp(4.0, 100.0)),
                                                height: Val::Percent(100.),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb(0.95, 0.56, 0.22)),
                                            BorderRadius::MAX,
                                        ));
                                    });
                                track_wrap
                                    .spawn((
                                        RabbitHudRunner,
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Percent((g.progress() * 90.0).clamp(0.0, 90.0)),
                                            top: Val::Px(0.),
                                            width: Val::Px(20.),
                                            height: Val::Px(20.),
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            border: UiRect::all(Val::Px(1.5)),
                                            ..default()
                                        },
                                        BackgroundColor(cream),
                                        BorderColor(Color::srgb(0.92, 0.44, 0.20)),
                                        BorderRadius::MAX,
                                    ))
                                    .with_children(|runner| {
                                        runner.spawn((
                                            Node {
                                                width: Val::Px(15.),
                                                height: Val::Px(15.),
                                                ..default()
                                            },
                                            ImageNode::new(art.rabbit_3d.bunny_frames[0].clone()),
                                        ));
                                    });
                            });
                            prog.spawn((
                                RabbitHudDist,
                                Text::new(format!("距离树屋 {}m", g.remaining_meters())),
                                TextFont {
                                    font: art.font.clone(),
                                    font_size: 11.5,
                                    ..default()
                                },
                                TextColor(ink),
                            ));
                        });

                        // Right Stats
                        top.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.),
                            ..default()
                        })
                        .with_children(|right| {
                            right
                                .spawn((
                                    Node {
                                        height: Val::Px(32.),
                                        padding: UiRect::horizontal(Val::Px(10.)),
                                        align_items: AlignItems::Center,
                                        border: UiRect {
                                            left: Val::Px(2.),
                                            right: Val::Px(2.),
                                            top: Val::Px(2.),
                                            bottom: Val::Px(4.),
                                        },
                                        ..default()
                                    },
                                    BackgroundColor(cream),
                                    BorderColor(cream_b),
                                    BorderRadius::all(Val::Px(14.)),
                                ))
                                .with_children(|h| {
                                    h.spawn((
                                        RabbitHudHearts,
                                        Text::new(hearts_init),
                                        TextFont {
                                            font: art.font.clone(),
                                            font_size: fs + 1.0,
                                            ..default()
                                        },
                                        TextColor(Color::srgb(0.88, 0.24, 0.22)),
                                    ));
                                });
                            right
                                .spawn((
                                    Node {
                                        height: Val::Px(32.),
                                        padding: UiRect::horizontal(Val::Px(11.)),
                                        align_items: AlignItems::Center,
                                        border: UiRect {
                                            left: Val::Px(2.),
                                            right: Val::Px(2.),
                                            top: Val::Px(2.),
                                            bottom: Val::Px(4.),
                                        },
                                        ..default()
                                    },
                                    BackgroundColor(cream),
                                    BorderColor(cream_b),
                                    BorderRadius::all(Val::Px(14.)),
                                ))
                                .with_children(|c| {
                                    c.spawn((
                                        Node {
                                            width: Val::Px(18.),
                                            height: Val::Px(18.),
                                            margin: UiRect::right(Val::Px(4.)),
                                            ..default()
                                        },
                                        ImageNode::new(art.rabbit_3d.prop_carrot.clone()),
                                    ));
                                    c.spawn((
                                        RabbitHudCarrots,
                                        Text::new(format!("{}", g.collected_count())),
                                        TextFont {
                                            font: art.font.clone(),
                                            font_size: fs,
                                            ..default()
                                        },
                                        TextColor(Color::srgb(0.85, 0.42, 0.12)),
                                    ));
                                });
                        });
                    });

                header
                    .spawn((
                        RabbitHudStatusBox,
                        Node {
                            padding: UiRect::axes(Val::Px(14.), Val::Px(4.)),
                            display: if g.hint_timer > 0.0 {
                                Display::Flex
                            } else {
                                Display::None
                            },
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 0.98, 0.92, 0.86)),
                        BorderColor(cream_b),
                        BorderRadius::MAX,
                    ))
                    .with_children(|h| {
                        h.spawn((
                            RabbitHudStatus,
                            Text::new(g.status_hint.clone()),
                            TextFont {
                                font: art.font.clone(),
                                font_size: if compact { 11. } else { 12.5 },
                                ..default()
                            },
                            TextColor(ink),
                        ));
                    });
            });

            // Bottom Controls Row
            root.spawn(Node {
                width: Val::Percent(100.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|bot| {
                let steer_sz = if compact { 60. } else { 72. };
                bot.spawn((
                    Node {
                        padding: UiRect::all(Val::Px(6.)),
                        column_gap: Val::Px(10.),
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(2.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 0.98, 0.93, 0.34)),
                    BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.78)),
                    BorderRadius::MAX,
                ))
                .with_children(|pad| {
                    for (sym, dir) in [("◀", -1_i8), ("▶", 1)] {
                        pad.spawn((
                            Button,
                            Action::RabbitMove(dir),
                            ButtonTone(Color::srgba(1.0, 0.97, 0.91, 0.92)),
                            Node {
                                width: Val::Px(steer_sz),
                                height: Val::Px(steer_sz),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect {
                                    left: Val::Px(2.),
                                    right: Val::Px(2.),
                                    top: Val::Px(2.),
                                    bottom: Val::Px(4.),
                                },
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 0.97, 0.91, 0.92)),
                            BorderColor(cream_b),
                            BorderRadius::MAX,
                        ))
                        .with_children(|b| label(b, art, sym, 22., ink));
                    }
                });

                let jump_sz = if compact { 74. } else { 88. };
                let roll_sz = if compact { 68. } else { 80. };
                bot.spawn(Node {
                    align_items: AlignItems::FlexEnd,
                    column_gap: Val::Px(12.),
                    ..default()
                })
                .with_children(|acts| {
                    // Glossy Fairytale Jewel-Emerald Jump Button
                    acts.spawn((
                        Button,
                        Action::RabbitJump,
                        ButtonTone(Color::srgb(0.22, 0.77, 0.36)),
                        Node {
                            width: Val::Px(jump_sz),
                            height: Val::Px(jump_sz),
                            overflow: Overflow::clip(),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect {
                                left: Val::Px(2.5),
                                right: Val::Px(2.5),
                                top: Val::Px(2.5),
                                bottom: Val::Px(6.),
                            },
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.22, 0.77, 0.36)),
                        BorderColor(Color::srgb(0.99, 0.97, 0.88)),
                        BorderRadius::MAX,
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(20.),
                                top: Val::Px(3.),
                                width: Val::Percent(60.),
                                height: Val::Percent(22.),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.20)),
                            BorderRadius::MAX,
                        ));
                        label(b, art, "↑", if compact { 17. } else { 19. }, Color::WHITE);
                        label(b, art, "跳跃", if compact { 14.5 } else { 16.5 }, Color::WHITE);
                    });

                    // Glossy Fairytale Honey-Gold Roll Dash Button
                    acts.spawn((
                        Button,
                        Action::RabbitRoll,
                        ButtonTone(Color::srgb(0.98, 0.60, 0.14)),
                        Node {
                            width: Val::Px(roll_sz),
                            height: Val::Px(roll_sz),
                            overflow: Overflow::clip(),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect {
                                left: Val::Px(2.5),
                                right: Val::Px(2.5),
                                top: Val::Px(2.5),
                                bottom: Val::Px(6.),
                            },
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.98, 0.60, 0.14)),
                        BorderColor(Color::srgb(0.99, 0.97, 0.88)),
                        BorderRadius::MAX,
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(20.),
                                top: Val::Px(3.),
                                width: Val::Percent(60.),
                                height: Val::Percent(22.),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.20)),
                            BorderRadius::MAX,
                        ));
                        label(b, art, "»", if compact { 16. } else { 18. }, Color::WHITE);
                        label(b, art, "翻滚冲刺", if compact { 11.5 } else { 13. }, Color::WHITE);
                    });
                });
            });

            if g.is_paused() && g.outcome().is_none() {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(34.),
                        top: Val::Percent(32.),
                        width: Val::Percent(32.),
                        padding: UiRect::all(Val::Px(18.)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.),
                        border: UiRect::all(Val::Px(3.)),
                        ..default()
                    },
                    BackgroundColor(cream),
                    BorderColor(cream_b),
                    BorderRadius::all(Val::Px(22.)),
                ))
                .with_children(|modal| {
                    label(modal, art, "游戏暂停中", 20., ink);
                    modal
                        .spawn((
                            Button,
                            Action::RabbitTogglePause,
                            ButtonTone(Color::srgb(0.32, 0.72, 0.46)),
                            Node {
                                width: Val::Px(160.),
                                height: Val::Px(42.),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.32, 0.72, 0.46)),
                            BorderRadius::all(Val::Px(14.)),
                        ))
                        .with_children(|b| label(b, art, "继续奔跑", 15., Color::WHITE));
                    modal
                        .spawn((
                            Button,
                            Action::Library,
                            ButtonTone(cream),
                            Node {
                                width: Val::Px(160.),
                                height: Val::Px(40.),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(Val::Px(2.)),
                                ..default()
                            },
                            BackgroundColor(cream),
                            BorderColor(cream_b),
                            BorderRadius::all(Val::Px(14.)),
                        ))
                        .with_children(|b| label(b, art, "← 返回游戏库", 14., ink));
                });
            } else if let Some(won) = g.outcome() {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(29.),
                        top: Val::Percent(26.),
                        width: Val::Percent(42.),
                        padding: UiRect::all(Val::Px(20.)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.),
                        border: UiRect::all(Val::Px(3.)),
                        ..default()
                    },
                    BackgroundColor(cream),
                    BorderColor(cream_b),
                    BorderRadius::all(Val::Px(24.)),
                ))
                .with_children(|panel| {
                    label(
                        panel,
                        art,
                        if won { "冲到蘑菇树屋啦！" } else { "再试一次吧！" },
                        22.,
                        if won { Color::srgb(0.22, 0.50, 0.28) } else { Color::srgb(0.76, 0.24, 0.20) },
                    );
                    let stars = if !won {
                        ""
                    } else if g.lives() == 3 {
                        "三星通关 ★★★"
                    } else {
                        "通关成功 ★★"
                    };
                    label(
                        panel,
                        art,
                        format!(
                            "第 {} 关 · {} · 胡萝卜 {} {}",
                            g.level(),
                            g.map_name(),
                            g.collected_count(),
                            stars
                        ),
                        14.,
                        ink,
                    );
                    panel
                        .spawn((
                            Button,
                            Action::RabbitNext,
                            ButtonTone(Color::srgb(0.32, 0.72, 0.46)),
                            Node {
                                width: Val::Px(180.),
                                height: Val::Px(46.),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.32, 0.72, 0.46)),
                            BorderRadius::all(Val::Px(16.)),
                        ))
                        .with_children(|button| {
                            label(
                                button,
                                art,
                                if won { "下一关 →" } else { "重新冲刺" },
                                16.,
                                Color::WHITE,
                            );
                        });
                    panel
                        .spawn((
                            Button,
                            Action::Library,
                            ButtonTone(cream),
                            Node {
                                width: Val::Px(180.),
                                height: Val::Px(42.),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(Val::Px(2.)),
                                ..default()
                            },
                            BackgroundColor(cream),
                            BorderColor(cream_b),
                            BorderRadius::all(Val::Px(14.)),
                        ))
                        .with_children(|b| label(b, art, "← 返回游戏库", 15., ink));
                });
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_3d_course_is_playable_and_wins_across_all_chapters() {
        let mut g = RabbitHomeGame::new();
        for chap in 0..3 {
            assert_eq!(g.level(), chap + 1);
            let mut steps = 0;
            while g.outcome().is_none() && steps < 4000 {
                if g.qa_should_jump() {
                    g.jump();
                }
                g.steer(0.0, 1.0 / 60.0);
                steps += 1;
            }
            assert_eq!(g.outcome(), Some(true), "chapter {chap} failed to reach treehouse");
            assert!(g.progress() >= 0.99);
            assert!(g.collected_count() > 0);
            g.next();
        }
        assert_eq!(g.level(), 1);
    }

    #[test]
    fn mushrooms_bounce_high_and_river_respawns_safely() {
        let mut g = RabbitHomeGame::new();
        let m0 = g.mushrooms[0];
        g.x = m0.x;
        g.z = m0.z;
        g.y = terrain_y_clamped(m0.x, m0.z);
        g.vy = -1.0;
        g.steer(0.0, 1.0 / 60.0);
        assert!(g.vy > 10.0, "mushroom should launch bunny upward");
        assert!(g.jump_stretch > 0.5);

        let mut g2 = RabbitHomeGame::new();
        g2.x = 6.0;
        g2.z = -14.0;
        g2.y = -3.0;
        g2.steer(0.0, 1.0 / 60.0);
        assert_eq!(g2.lives(), 2);
        assert!(ground_y(g2.x, g2.z).is_some());
    }
}
