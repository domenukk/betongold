//! Pooled lightweight 3D diorama VFX particles (`DustBurst`, `GoldBurst`, `MergeBurst`,
//! `DemolishRubble`, `SteamPlume`, `CourtConfetti`, `FloatingMoney`), continuous steam plumes on
//! active `PipeBurst` blocks, soft expanding protest ground rings, and diagonal Berlin rain streaks.

use bevy::{light::NotShadowCaster, prelude::*};
use bg_kernel::{
    BuildingCondition, BuildingKind, DisasterKind, GROUND_Y_M, RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z,
    SimState, SimVfxEvent, tile_center_world,
};

use crate::{
    camera::DioramaCamera,
    config::{FNV1A_OFFSET_BASIS, fnv1a_mix_u64, u32_to_f32_clamped},
    materials::BerlinMaterialPalette,
};

/// Maximum concurrent transient 3D diorama particles (WebGL2 budget friendly).
const MAX_PARTICLES: usize = 96;

/// Maximum concurrent smooth translucent rising smoke/steam icosphere wisps.
const MAX_SMOKE_WISPS: usize = 42;

/// Number of pooled multi-layer delicate diagonal rain streaks active during `Rain`.
const RAIN_STREAK_COUNT: usize = 140;

/// Number of pooled expanding circular protest ground rings.
const PROTEST_RING_COUNT: usize = 3;

/// Visual family for a pooled transient particle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParticleKind {
    Dust,
    Gold,
    Steam,
}

/// Slot inside the fixed-capacity particle pool.
#[derive(Debug, Clone, Copy)]
struct ParticleSlot {
    entity: Entity,
    active: bool,
    kind: ParticleKind,
    pos: Vec3,
    vel: Vec3,
    age: f32,
    lifetime: f32,
    base_scale: f32,
    spin: Vec3,
}

/// Slot inside the diagonal falling rain streak pool.
#[derive(Debug, Clone, Copy)]
struct RainStreakSlot {
    entity: Entity,
    offset: Vec3,
    speed: f32,
    phase: f32,
}

/// Slot inside the expanding circular protest ground ring pool.
#[derive(Debug, Clone, Copy)]
struct ProtestRingSlot {
    entity: Entity,
    phase: f32,
}

/// Fixed-capacity pooled VFX resource.
#[derive(Resource, Debug, Default)]
pub struct DioramaVfxPool {
    particles: Vec<ParticleSlot>,
    smoke_wisps: Vec<ParticleSlot>,
    rain: Vec<RainStreakSlot>,
    rings: Vec<ProtestRingSlot>,
    rng_state: u64,
    steam_accum: f32,
    steam_seeded: bool,
    rain_visible: bool,
    /// When `true`, hides all active pooled particles on the next VFX update (set on preset reload).
    pub pending_clear: bool,
}

impl DioramaVfxPool {
    fn next_u32(&mut self) -> u32 {
        if self.rng_state == 0 {
            self.rng_state = FNV1A_OFFSET_BASIS;
        }
        self.rng_state = fnv1a_mix_u64(self.rng_state, 0x9e37_79b9_7f4a_7c15);
        u32::try_from((self.rng_state >> 16) & 0xffff_ffff).unwrap_or(1)
    }

    fn next_unit(&mut self) -> f32 {
        let low = u16::try_from(self.next_u32() & 0xffff).unwrap_or(0);
        f32::from(low) / f32::from(u16::MAX)
    }

    fn next_signed(&mut self) -> f32 {
        self.next_unit().mul_add(2.0, -1.0)
    }
}

/// Startup system pre-allocating pooled particles, smooth smoke wisps, rain streaks, splashes,
/// and glowing circular protest rings.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
pub fn setup_vfx_pool_system(
    mut commands: Commands<'_, '_>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    palette: Res<'_, BerlinMaterialPalette>,
    mut pool: ResMut<'_, DioramaVfxPool>,
) {
    pool.rng_state = 0xbe70_901d_cafe_0001;
    let cube_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let wisp_mesh = meshes.add(Sphere::new(0.55).mesh().uv(10, 8));
    // Ultra-thin, delicate atmospheric rain streak (0.012 m wide x 1.1 m long).
    let rain_mesh = meshes.add(Cuboid::new(0.012, 1.1, 0.012));
    let quad_mesh = palette.unit_quad.clone();

    pool.particles = spawn_particle_slots(
        &mut commands,
        &cube_mesh,
        &palette.vfx_dust,
        MAX_PARTICLES,
        ParticleKind::Dust,
    );
    pool.smoke_wisps = spawn_particle_slots(
        &mut commands,
        &wisp_mesh,
        &palette.vfx_smoke_tiers[0],
        MAX_SMOKE_WISPS,
        ParticleKind::Steam,
    );

    pool.rain.clear();
    pool.rain.reserve(RAIN_STREAK_COUNT);
    for i in 0..RAIN_STREAK_COUNT {
        let near_layer = i < RAIN_STREAK_COUNT / 2;
        let spread = if near_layer { 28.0 } else { 46.0 };
        let ox = pool.next_signed() * spread;
        let oy = pool.next_unit() * 32.0 + 1.0;
        let oz = pool.next_signed() * spread;
        let speed = if near_layer {
            pool.next_unit().mul_add(8.0, 22.0)
        } else {
            pool.next_unit().mul_add(6.0, 16.0)
        };
        let phase = u32_to_f32_clamped(u32::try_from(i).unwrap_or(0)) * 0.37;
        let scale = if near_layer {
            Vec3::new(0.95, 1.0, 0.95)
        } else {
            Vec3::new(1.05, 1.15, 1.05)
        };
        let entity = commands
            .spawn((
                Mesh3d(rain_mesh.clone()),
                MeshMaterial3d(palette.vfx_rain.clone()),
                Transform::from_xyz(ox, oy, oz)
                    .with_rotation(Quat::from_rotation_z(0.21) * Quat::from_rotation_x(0.05))
                    .with_scale(scale),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id();
        pool.rain.push(RainStreakSlot {
            entity,
            offset: Vec3::new(ox, oy, oz),
            speed,
            phase,
        });
    }

    pool.rings.clear();
    for i in 0..PROTEST_RING_COUNT {
        let phase = u32_to_f32_clamped(u32::try_from(i).unwrap_or(0))
            / u32_to_f32_clamped(u32::try_from(PROTEST_RING_COUNT).unwrap_or(3));
        let entity = commands
            .spawn((
                Mesh3d(quad_mesh.clone()),
                MeshMaterial3d(palette.vfx_protest_ring.clone()),
                Transform::from_xyz(0.0, -100.0, 0.0),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id();
        pool.rings.push(ProtestRingSlot { entity, phase });
    }
}

fn spawn_particle_slots(
    commands: &mut Commands<'_, '_>,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    count: usize,
    kind: ParticleKind,
) -> Vec<ParticleSlot> {
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let entity = commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, -100.0, 0.0).with_scale(Vec3::splat(0.01)),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id();
        out.push(ParticleSlot {
            entity,
            active: false,
            kind,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            age: 0.0,
            lifetime: 1.0,
            base_scale: 0.3,
            spin: Vec3::ZERO,
        });
    }
    out
}

struct SpawnBurstSpec {
    kind: ParticleKind,
    origin: Vec3,
    count: usize,
    speed_min: f32,
    speed_max: f32,
    up_bias: f32,
    scale_min: f32,
    scale_max: f32,
    life_min: f32,
    life_max: f32,
    spread_xz: f32,
}

fn spawn_burst(
    pool: &mut DioramaVfxPool,
    spec: &SpawnBurstSpec,
    palette: &BerlinMaterialPalette,
    visuals: &mut Query<
        '_,
        '_,
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
    >,
) {
    let mat = match spec.kind {
        ParticleKind::Dust => palette.vfx_dust.clone(),
        ParticleKind::Gold => palette.vfx_gold.clone(),
        ParticleKind::Steam => palette.vfx_smoke_tiers[0].clone(),
    };
    let use_wisp_pool = spec.kind == ParticleKind::Steam;
    let mut spawned: usize = 0;
    let len = if use_wisp_pool {
        pool.smoke_wisps.len()
    } else {
        pool.particles.len()
    };
    for idx in 0..len {
        if spawned >= spec.count {
            break;
        }
        let is_active = if use_wisp_pool {
            pool.smoke_wisps.get(idx).is_some_and(|s| s.active)
        } else {
            pool.particles.get(idx).is_some_and(|s| s.active)
        };
        if is_active {
            continue;
        }
        let angle = pool.next_unit() * core::f32::consts::TAU;
        let spd = pool
            .next_unit()
            .mul_add(spec.speed_max - spec.speed_min, spec.speed_min);
        let sx = pool.next_signed() * spec.spread_xz;
        let sz = pool.next_signed() * spec.spread_xz;
        let life = pool
            .next_unit()
            .mul_add(spec.life_max - spec.life_min, spec.life_min);
        let scale = pool
            .next_unit()
            .mul_add(spec.scale_max - spec.scale_min, spec.scale_min);
        let spin = Vec3::new(pool.next_signed(), pool.next_signed(), pool.next_signed()) * 4.5;
        let pos = spec.origin + Vec3::new(sx, pool.next_unit() * 0.45, sz);
        let vel = Vec3::new(
            angle.cos() * spd,
            spec.up_bias + pool.next_unit() * 2.0,
            angle.sin() * spd,
        );

        let slot_opt = if use_wisp_pool {
            pool.smoke_wisps.get_mut(idx)
        } else {
            pool.particles.get_mut(idx)
        };
        if let Some(slot) = slot_opt {
            slot.active = true;
            slot.kind = spec.kind;
            slot.pos = pos;
            slot.vel = vel;
            slot.age = 0.0;
            slot.lifetime = life.max(0.18);
            slot.base_scale = scale;
            slot.spin = spin;
            if let Ok((mut tf, mut vis, mut mat_c)) = visuals.get_mut(slot.entity) {
                tf.translation = pos;
                tf.scale = Vec3::splat(scale);
                *vis = Visibility::Visible;
                mat_c.0 = mat.clone();
            }
            spawned += 1;
        }
    }
}

/// Drains `SimVfxEvent`s, emits ambient pipe-burst steam, and animates all pooled VFX entities.
///
/// Returns cumulative camera shake amplitude (`m`) triggered by merge/demolish bursts this frame.
pub fn step_vfx_pool(
    dt: f32,
    rain_intensity: f32,
    sim: &mut SimState,
    camera: &DioramaCamera,
    palette: &BerlinMaterialPalette,
    pool: &mut DioramaVfxPool,
    visuals: &mut Query<
        '_,
        '_,
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
    >,
) -> f32 {
    if pool.pending_clear {
        pool.pending_clear = false;
        clear_vfx_pool(pool, visuals);
    }
    let shake_add = drain_and_emit_events(sim, palette, pool, visuals);
    emit_ambient_steam(dt, sim, palette, pool, visuals);
    integrate_particles(dt, pool, palette, visuals);
    update_rain_streaks(dt, rain_intensity, camera.target, pool, visuals);
    update_protest_rings(dt, sim, pool, visuals);
    shake_add
}

#[expect(
    clippy::too_many_lines,
    reason = "Flat exhaustive match over all 7 SimVfxEvent variants with explicit tuning specs"
)]
fn drain_and_emit_events(
    sim: &mut SimState,
    palette: &BerlinMaterialPalette,
    pool: &mut DioramaVfxPool,
    visuals: &mut Query<
        '_,
        '_,
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
    >,
) -> f32 {
    let events = sim.drain_vfx();
    let mut shake_add = 0.0_f32;
    for ev in events {
        match ev {
            SimVfxEvent::DustBurst { x, y, z, scale } => {
                spawn_burst(
                    pool,
                    &SpawnBurstSpec {
                        kind: ParticleKind::Dust,
                        origin: Vec3::new(x, y + 0.4, z),
                        count: 10,
                        speed_min: 1.4,
                        speed_max: 3.6,
                        up_bias: 1.6,
                        scale_min: 0.34 * scale,
                        scale_max: 0.68 * scale,
                        life_min: 0.45,
                        life_max: 0.85,
                        spread_xz: 1.4 * scale,
                    },
                    palette,
                    visuals,
                );
            }
            SimVfxEvent::GoldBurst { x, y, z, scale } => {
                spawn_burst(
                    pool,
                    &SpawnBurstSpec {
                        kind: ParticleKind::Gold,
                        origin: Vec3::new(x, y + 2.6, z),
                        count: 12,
                        speed_min: 1.6,
                        speed_max: 4.2,
                        up_bias: 3.6,
                        scale_min: 0.22 * scale,
                        scale_max: 0.42 * scale,
                        life_min: 0.65,
                        life_max: 1.15,
                        spread_xz: 1.2 * scale,
                    },
                    palette,
                    visuals,
                );
            }
            SimVfxEvent::MergeBurst { x, y, z, w, h } => {
                let spread = (w.max(h) * 0.42).clamp(1.2, 4.0);
                spawn_burst(
                    pool,
                    &SpawnBurstSpec {
                        kind: ParticleKind::Dust,
                        origin: Vec3::new(x, y + 0.6, z),
                        count: 18,
                        speed_min: 2.2,
                        speed_max: 5.4,
                        up_bias: 2.2,
                        scale_min: 0.55,
                        scale_max: 1.05,
                        life_min: 0.65,
                        life_max: 1.15,
                        spread_xz: spread,
                    },
                    palette,
                    visuals,
                );
                spawn_burst(
                    pool,
                    &SpawnBurstSpec {
                        kind: ParticleKind::Gold,
                        origin: Vec3::new(x, y + 3.2, z),
                        count: 18,
                        speed_min: 2.4,
                        speed_max: 6.2,
                        up_bias: 4.8,
                        scale_min: 0.28,
                        scale_max: 0.52,
                        life_min: 0.85,
                        life_max: 1.45,
                        spread_xz: spread,
                    },
                    palette,
                    visuals,
                );
                shake_add = (shake_add + 0.24).min(0.45);
            }
            SimVfxEvent::DemolishRubble { x, y, z, scale } => {
                spawn_burst(
                    pool,
                    &SpawnBurstSpec {
                        kind: ParticleKind::Dust,
                        origin: Vec3::new(x, y + 1.0, z),
                        count: 14,
                        speed_min: 1.8,
                        speed_max: 4.8,
                        up_bias: 2.8,
                        scale_min: 0.42 * scale,
                        scale_max: 0.82 * scale,
                        life_min: 0.55,
                        life_max: 1.05,
                        spread_xz: 1.6 * scale,
                    },
                    palette,
                    visuals,
                );
                shake_add = (shake_add + 0.16).min(0.45);
            }
            SimVfxEvent::SteamPlume { x, y, z } => {
                spawn_burst(
                    pool,
                    &SpawnBurstSpec {
                        kind: ParticleKind::Steam,
                        origin: Vec3::new(x, y + 1.2, z),
                        count: 6,
                        speed_min: 0.25,
                        speed_max: 0.85,
                        up_bias: 2.2,
                        scale_min: 0.48,
                        scale_max: 0.92,
                        life_min: 1.1,
                        life_max: 1.9,
                        spread_xz: 0.65,
                    },
                    palette,
                    visuals,
                );
            }
            SimVfxEvent::CourtConfetti { x, y, z, won } => {
                spawn_burst(
                    pool,
                    &SpawnBurstSpec {
                        kind: if won {
                            ParticleKind::Gold
                        } else {
                            ParticleKind::Dust
                        },
                        origin: Vec3::new(x, y + 4.8, z),
                        count: 14,
                        speed_min: 1.5,
                        speed_max: 4.4,
                        up_bias: 4.0,
                        scale_min: 0.24,
                        scale_max: 0.46,
                        life_min: 0.75,
                        life_max: 1.35,
                        spread_xz: 1.1,
                    },
                    palette,
                    visuals,
                );
            }
            SimVfxEvent::FloatingMoney {
                x,
                y,
                z,
                amount_eur,
            } => {
                if amount_eur > 0 {
                    spawn_burst(
                        pool,
                        &SpawnBurstSpec {
                            kind: ParticleKind::Gold,
                            origin: Vec3::new(x, y + 3.0, z),
                            count: 4,
                            speed_min: 0.6,
                            speed_max: 1.8,
                            up_bias: 2.8,
                            scale_min: 0.18,
                            scale_max: 0.30,
                            life_min: 0.55,
                            life_max: 0.9,
                            spread_xz: 0.55,
                        },
                        palette,
                        visuals,
                    );
                }
            }
        }
    }
    shake_add
}

fn emit_ambient_steam(
    dt: f32,
    sim: &SimState,
    palette: &BerlinMaterialPalette,
    pool: &mut DioramaVfxPool,
    visuals: &mut Query<
        '_,
        '_,
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
    >,
) {
    // Continuous rising soft smooth steam/smoke wisps on PipeBurst blocks and Heizwerk chimneys.
    let first_seed = !pool.steam_seeded;
    pool.steam_accum += dt;
    if first_seed || pool.steam_accum >= 0.24 {
        pool.steam_seeded = true;
        pool.steam_accum = 0.0;
        let mut steam_origins = Vec::new();
        for bldg in &sim.grid.buildings {
            if bldg.condition == BuildingCondition::PipeBurst {
                let c = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
                steam_origins.push(Vec3::new(c.x, GROUND_Y_M + 1.8, c.z));
            } else if bldg.kind == BuildingKind::Heizwerk {
                let c = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
                steam_origins.push(Vec3::new(c.x - 0.55, GROUND_Y_M + 9.2, c.z));
                steam_origins.push(Vec3::new(c.x + 0.55, GROUND_Y_M + 9.2, c.z));
            }
        }
        let burst_n = if first_seed { 4 } else { 2 };
        for origin in steam_origins.into_iter().take(6) {
            spawn_burst(
                pool,
                &SpawnBurstSpec {
                    kind: ParticleKind::Steam,
                    origin,
                    count: burst_n,
                    speed_min: 0.16,
                    speed_max: 0.58,
                    up_bias: 1.45,
                    scale_min: 0.28,
                    scale_max: 0.52,
                    life_min: 1.5,
                    life_max: 2.4,
                    spread_xz: 0.22,
                },
                palette,
                visuals,
            );
        }
        if first_seed {
            // Stagger newly seeded wisps upward so even early capture frames show rising plumes.
            for (idx, slot) in pool.smoke_wisps.iter_mut().enumerate() {
                if !slot.active {
                    continue;
                }
                let frac = f32::from(u8::try_from(idx % 5).unwrap_or(0)) * 0.18;
                let step = slot.lifetime * frac;
                slot.age = step;
                slot.pos.x += step * 0.75;
                slot.pos.y += step * 1.65;
            }
        }
    }
}

fn integrate_particles(
    dt: f32,
    pool: &mut DioramaVfxPool,
    palette: &BerlinMaterialPalette,
    visuals: &mut Query<
        '_,
        '_,
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
    >,
) {
    for slot in &mut pool.particles {
        if !slot.active {
            continue;
        }
        slot.age += dt;
        if slot.age >= slot.lifetime {
            slot.active = false;
            if let Ok((_, mut vis, _)) = visuals.get_mut(slot.entity) {
                *vis = Visibility::Hidden;
            }
            continue;
        }
        let t = slot.age / slot.lifetime;
        match slot.kind {
            ParticleKind::Dust => {
                slot.vel.y -= 4.2 * dt;
                slot.vel *= (1.0 - 2.2 * dt).max(0.2);
            }
            ParticleKind::Gold | ParticleKind::Steam => {
                slot.vel.y -= 7.8 * dt;
            }
        }
        slot.pos += slot.vel * dt;
        if slot.pos.y < GROUND_Y_M + 0.15 {
            slot.pos.y = GROUND_Y_M + 0.15;
            slot.vel.y = slot.vel.y.abs() * 0.25;
        }
        let scale = slot.base_scale * (1.0 - t * t).max(0.05);
        if let Ok((mut tf, _, _)) = visuals.get_mut(slot.entity) {
            tf.translation = slot.pos;
            tf.scale = Vec3::splat(scale);
            tf.rotation = Quat::from_euler(
                EulerRot::XYZ,
                slot.spin.x * slot.age,
                slot.spin.y * slot.age,
                slot.spin.z * slot.age,
            );
        }
    }

    // Smoothly expand, drift, and fade soft translucent smoke/steam icosphere wisps.
    for slot in &mut pool.smoke_wisps {
        if !slot.active {
            continue;
        }
        slot.age += dt;
        if slot.age >= slot.lifetime {
            slot.active = false;
            if let Ok((_, mut vis, _)) = visuals.get_mut(slot.entity) {
                *vis = Visibility::Hidden;
            }
            continue;
        }
        let t = (slot.age / slot.lifetime).clamp(0.0, 1.0);
        slot.vel.x = (slot.vel.x + 0.45 * dt).min(1.65);
        slot.vel.y = (slot.vel.y + 0.25 * dt).min(2.6);
        slot.pos += slot.vel * dt;
        let expand = t.mul_add(1.65, 0.55);
        let taper = if t > 0.80 {
            1.0 - (t - 0.80) / 0.20 * 0.45
        } else {
            1.0
        };
        let scale = slot.base_scale * expand * taper;
        let tier = if t < 0.34 {
            0
        } else if t < 0.68 {
            1
        } else {
            2
        };
        if let Ok((mut tf, _, mut mat_c)) = visuals.get_mut(slot.entity) {
            tf.translation = slot.pos;
            tf.scale = Vec3::new(scale * 1.12, scale * 0.86, scale * 1.12);
            mat_c.0 = palette.vfx_smoke_tiers[tier].clone();
        }
    }
}

fn update_rain_streaks(
    dt: f32,
    rain_intensity: f32,
    camera_target: Vec3,
    pool: &mut DioramaVfxPool,
    visuals: &mut Query<
        '_,
        '_,
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
    >,
) {
    // Update diagonal falling rain streaks around camera target when mood == Rain.
    let show_rain = rain_intensity > 0.12;
    if show_rain || pool.rain_visible {
        pool.rain_visible = show_rain;
        let anchor = Vec3::new(camera_target.x, GROUND_Y_M, camera_target.z);
        for streak in &mut pool.rain {
            if let Ok((mut tf, mut vis, _)) = visuals.get_mut(streak.entity) {
                if !show_rain {
                    *vis = Visibility::Hidden;
                    continue;
                }
                *vis = Visibility::Visible;
                streak.offset.y -= streak.speed * dt;
                streak.offset.x -= streak.speed * 0.22 * dt;
                streak.offset.z -= streak.speed * 0.09 * dt;
                if streak.offset.y < 0.2 {
                    streak.offset.y = 28.0 + (streak.phase.sin().abs()) * 8.0;
                    streak.offset.x = ((streak.phase * 13.7).sin()) * 38.0;
                    streak.offset.z = ((streak.phase * 19.3).cos()) * 38.0;
                }
                tf.translation = anchor + streak.offset;
            }
        }
    }
}

fn update_protest_rings(
    dt: f32,
    sim: &SimState,
    pool: &mut DioramaVfxPool,
    visuals: &mut Query<
        '_,
        '_,
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
    >,
) {
    // Soft expanding coral ground rings during active protests / expropriation rally.
    let protest_active = sim.active_protest_count > 0
        || sim
            .active_disaster
            .as_ref()
            .is_some_and(|d| d.kind == DisasterKind::ExpropriationRally);
    let ring_center = sim
        .active_disaster
        .as_ref()
        .filter(|d| d.kind == DisasterKind::ExpropriationRally)
        .map_or_else(
            || {
                let c = tile_center_world(RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z + 2, 2, 1);
                Vec3::new(c.x, GROUND_Y_M + 0.18, c.z)
            },
            |d| {
                let c = tile_center_world(d.target_x, d.target_z, 1, 1);
                Vec3::new(c.x, GROUND_Y_M + 0.18, c.z)
            },
        );
    for ring in &mut pool.rings {
        if let Ok((mut tf, mut vis, _)) = visuals.get_mut(ring.entity) {
            if !protest_active {
                *vis = Visibility::Hidden;
                continue;
            }
            *vis = Visibility::Visible;
            ring.phase = (ring.phase + dt * 0.45) % 1.0;
            let size = 2.8 + ring.phase * 7.8;
            tf.translation = ring_center;
            tf.scale = Vec3::new(size, 1.0, size);
        }
    }
}

/// Immediately hides all active VFX particles (e.g. on preset reload).
pub fn clear_vfx_pool(
    pool: &mut DioramaVfxPool,
    visuals: &mut Query<
        '_,
        '_,
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
    >,
) {
    for slot in &mut pool.particles {
        slot.active = false;
        if let Ok((_, mut vis, _)) = visuals.get_mut(slot.entity) {
            *vis = Visibility::Hidden;
        }
    }
    for slot in &mut pool.smoke_wisps {
        slot.active = false;
        if let Ok((_, mut vis, _)) = visuals.get_mut(slot.entity) {
            *vis = Visibility::Hidden;
        }
    }
    pool.steam_seeded = false;
}
