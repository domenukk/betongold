//! Synchronizes autonomous `bg_kernel` [`AgentRenderSample`]s (`Commuter`, `Protester`,
//! `PoliceVan`, `Tram`, `Barge`) with pooled Bevy entities, bobbing animation, flashing police
//! blue beacon `PointLight`, and trailing Spree barge foam wakes.

use std::collections::{HashMap, HashSet};

use bevy::{light::NotShadowCaster, prelude::*};
use bg_forge::AssetMeshId;
use bg_kernel::{AgentKind, AgentRenderSample, GROUND_Y_M, WATER_Y_M};

use crate::{
    config::BetongoldRenderConfig,
    lighting::LocalMoodLight,
    materials::{
        BerlinMaterialPalette, ForgeMeshCatalog, SpawnMeshStyle, spawn_contact_ao_quad,
        spawn_forge_mesh_children, spawn_light_pool_quad,
    },
};

/// Marker component on every spawned agent root entity.
#[derive(Component, Debug, Clone, Copy)]
pub struct CrowdAgentEntity {
    /// Stable monotonic agent ID from `bg_kernel`.
    pub id: u64,
    /// Visual archetype.
    pub kind: AgentKind,
}

/// Marker on the trailing translucent wake quad child of a [`AgentKind::Barge`].
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct BargeWakeQuad;

/// Entry stored per active agent in [`CrowdVisualRegistry`].
#[derive(Debug, Clone, Copy)]
pub struct CrowdAgentRecord {
    /// Spawned root Bevy entity.
    pub entity: Entity,
    /// Archetype used to detect reuse/kind mismatch.
    pub kind: AgentKind,
}

/// Tracks active autonomous agent entities and shared barge wake quad mesh.
#[derive(Resource, Debug, Default)]
pub struct CrowdVisualRegistry {
    /// Active agents indexed by `AgentRenderSample::id`.
    pub records: HashMap<u64, CrowdAgentRecord>,
    /// Shared wake quad mesh for `SpreeBarge` agents.
    pub wake_mesh: Option<Handle<Mesh>>,
    /// Number of active police-van beacon point lights (capped to protect WebGL2 budget).
    pub beacon_light_count: usize,
    /// Scratch seen-ID set reused across frames (zero steady-state allocation).
    seen_ids: HashSet<u64>,
}

/// Startup helper creating the shared trailing wake mesh for Spree barges.
pub fn setup_crowds_system(
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut registry: ResMut<'_, CrowdVisualRegistry>,
) {
    // Soft Kelvin V-chevron translucent foam wake mesh (2.6 m wide × 5.2 m aft, fits compact barge).
    let wake = meshes.add(Plane3d::default().mesh().size(2.6, 5.2).build());
    registry.wake_mesh = Some(wake);
}

const fn asset_for_agent(kind: AgentKind) -> AssetMeshId {
    match kind {
        AgentKind::Commuter => AssetMeshId::Citizen,
        AgentKind::Protester => AssetMeshId::Protester,
        AgentKind::PoliceVan => AssetMeshId::PoliceVan,
        AgentKind::Tram => AssetMeshId::TramCar,
        AgentKind::Barge => AssetMeshId::SpreeBarge,
        AgentKind::TrafficCar => AssetMeshId::ParkedCar,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "Flat spawn helper covering all 6 AgentKind mesh, AO, wake, headlight, and beacon setups"
)]
fn spawn_agent_entity(
    commands: &mut Commands<'_, '_>,
    sample: &AgentRenderSample,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
    wake_mesh: Option<&Handle<Mesh>>,
    attach_beacon_light: bool,
) -> Option<Entity> {
    let mesh_id = asset_for_agent(sample.kind);
    let cached = catalog.get(mesh_id)?;
    let coat = if matches!(
        sample.kind,
        AgentKind::Commuter | AgentKind::Protester | AgentKind::TrafficCar
    ) {
        Some(usize::from(sample.color_variant))
    } else {
        None
    };
    let no_shadows = matches!(sample.kind, AgentKind::Commuter | AgentKind::Protester);
    let scale = match sample.kind {
        AgentKind::Commuter | AgentKind::Protester => Vec3::splat(1.04),
        AgentKind::PoliceVan | AgentKind::Tram | AgentKind::Barge | AgentKind::TrafficCar => {
            Vec3::ONE
        }
    };

    let mut root = commands.spawn((
        CrowdAgentEntity {
            id: sample.id,
            kind: sample.kind,
        },
        Transform::from_xyz(sample.x, sample.y, sample.z)
            .with_rotation(Quat::from_rotation_y(sample.yaw + core::f32::consts::PI))
            .with_scale(scale),
        Visibility::default(),
    ));
    let entity = root.id();

    root.with_children(|parent| {
        spawn_forge_mesh_children(
            parent,
            cached,
            palette,
            SpawnMeshStyle {
                coat_variant: coat,
                no_shadows,
                ..SpawnMeshStyle::default()
            },
        );

        // Soft radial contact-AO grounding disc (replaces hard chess-peg bases!).
        match sample.kind {
            AgentKind::Commuter | AgentKind::Protester => {
                spawn_contact_ao_quad(parent, palette, 0.92, 0.92, 0.02);
            }
            AgentKind::PoliceVan => {
                spawn_contact_ao_quad(parent, palette, 1.95, 2.85, 0.02);
                spawn_light_pool_quad(
                    parent,
                    palette,
                    palette.light_pool_blue.clone(),
                    Vec3::new(0.0, 0.06, -0.15),
                    5.8,
                );
            }
            AgentKind::Tram => {
                spawn_contact_ao_quad(parent, palette, 2.1, 4.4, 0.02);
                spawn_light_pool_quad(
                    parent,
                    palette,
                    palette.light_pool_warm.clone(),
                    Vec3::new(0.0, 0.06, -2.2),
                    5.2,
                );
            }
            AgentKind::TrafficCar => {
                spawn_contact_ao_quad(parent, palette, 1.45, 2.25, 0.02);
                // Subtle warm dual-headlight cone glow ahead of the moving car at night/rain.
                spawn_light_pool_quad(
                    parent,
                    palette,
                    palette.light_pool_warm.clone(),
                    Vec3::new(0.0, 0.05, -1.65),
                    3.0,
                );
            }
            AgentKind::Barge => {}
        }

        if sample.kind == AgentKind::Barge
            && let Some(w_mesh) = wake_mesh
        {
            // Barge bow faces -Z, so trailing V-chevron foam wake extends aft toward +Z.
            parent.spawn((
                BargeWakeQuad,
                Mesh3d(w_mesh.clone()),
                MeshMaterial3d(palette.barge_wake.clone()),
                Transform::from_xyz(0.0, 0.16, 4.2),
                NotShadowCaster,
            ));
        }

        if sample.kind == AgentKind::PoliceVan && attach_beacon_light {
            parent.spawn((
                PointLight {
                    color: Color::srgb(0.16, 0.54, 1.0),
                    intensity: 48_000.0,
                    range: 8.5,
                    shadow_maps_enabled: false,
                    ..PointLight::default()
                },
                LocalMoodLight {
                    base_intensity_lm: 78_000.0,
                    is_beacon: true,
                    is_club: false,
                    phase_rad: f32::from(sample.color_variant) * 1.1,
                },
                Transform::from_xyz(0.0, 1.55, -0.15),
            ));
        }
    });

    Some(entity)
}

/// Synchronizes all autonomous crowd/vehicle entities from the latest `AgentRenderSample` slice.
#[expect(
    clippy::too_many_arguments,
    reason = "Bundled inside plugin Update dispatcher; zero public API exposure"
)]
pub fn sync_crowd_agents(
    commands: &mut Commands<'_, '_>,
    samples: &[AgentRenderSample],
    time_secs: f32,
    config: &BetongoldRenderConfig,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
    registry: &mut CrowdVisualRegistry,
    transforms: &mut Query<
        '_,
        '_,
        &mut Transform,
        (With<CrowdAgentEntity>, Without<BargeWakeQuad>),
    >,
) {
    registry.seen_ids.clear();
    let max_beacons = if config.backend == crate::config::RenderBackend::WebGl2 {
        1_usize
    } else {
        3_usize
    };

    for sample in samples {
        registry.seen_ids.insert(sample.id);
        let existing = registry.records.get(&sample.id).copied();
        let entity = if let Some(rec) = existing
            && rec.kind == sample.kind
        {
            rec.entity
        } else {
            if let Some(rec) = existing {
                if rec.kind == AgentKind::PoliceVan {
                    registry.beacon_light_count = registry.beacon_light_count.saturating_sub(1);
                }
                commands.entity(rec.entity).despawn();
            }
            let attach_beacon =
                sample.kind == AgentKind::PoliceVan && registry.beacon_light_count < max_beacons;
            let wake_handle = registry.wake_mesh.as_ref();
            let Some(spawned) = spawn_agent_entity(
                commands,
                sample,
                palette,
                catalog,
                wake_handle,
                attach_beacon,
            ) else {
                continue;
            };
            if attach_beacon {
                registry.beacon_light_count += 1;
            }
            registry.records.insert(
                sample.id,
                CrowdAgentRecord {
                    entity: spawned,
                    kind: sample.kind,
                },
            );
            spawned
        };

        if let Ok(mut tf) = transforms.get_mut(entity) {
            let (base_y, bob_y, tilt_z) = match sample.kind {
                AgentKind::Commuter => (
                    GROUND_Y_M + 0.08,
                    (sample.phase * 2.0).sin().abs() * 0.05,
                    sample.phase.sin() * 0.04,
                ),
                AgentKind::Protester => (
                    GROUND_Y_M + 0.08,
                    (sample.phase * 2.8 + time_secs * 1.5).sin().abs() * 0.11,
                    (sample.phase * 1.4).sin() * 0.09,
                ),
                AgentKind::Barge => (
                    WATER_Y_M - 0.12,
                    (time_secs * 1.6 + sample.phase).sin() * 0.04,
                    (time_secs * 1.1 + sample.phase).cos() * 0.025,
                ),
                AgentKind::Tram | AgentKind::PoliceVan | AgentKind::TrafficCar => {
                    (GROUND_Y_M + 0.05, 0.0, 0.0)
                }
            };
            tf.translation = Vec3::new(sample.x, base_y + bob_y, sample.z);
            tf.rotation = Quat::from_rotation_y(sample.yaw + core::f32::consts::PI)
                * Quat::from_rotation_z(tilt_z);
        }
    }

    let mut stale = Vec::new();
    for (&id, &rec) in &registry.records {
        if !registry.seen_ids.contains(&id) {
            stale.push(StaleAgent { id, rec });
        }
    }
    for s in stale {
        if s.rec.kind == AgentKind::PoliceVan {
            registry.beacon_light_count = registry.beacon_light_count.saturating_sub(1);
        }
        registry.records.remove(&s.id);
        commands.entity(s.rec.entity).despawn();
    }
}

struct StaleAgent {
    id: u64,
    rec: CrowdAgentRecord,
}

/// Animates subtle expanding/fading scale pulse on barge trailing wakes.
pub fn animate_barge_wakes(
    time_secs: f32,
    wakes: &mut Query<'_, '_, &mut Transform, (With<BargeWakeQuad>, Without<CrowdAgentEntity>)>,
) {
    let pulse = (time_secs * 2.6).sin().mul_add(0.10, 1.0);
    for mut tf in wakes {
        tf.scale = Vec3::new(pulse, 1.0, 1.0 + (pulse - 1.0) * 1.5);
    }
}

/// Despawns all spawned crowd agent entities (used when reloading a gamestate preset).
pub fn clear_crowd_agents(commands: &mut Commands<'_, '_>, registry: &mut CrowdVisualRegistry) {
    for (_, rec) in registry.records.drain() {
        commands.entity(rec.entity).despawn();
    }
    registry.beacon_light_count = 0;
}
