//! Per-frame change detection for [`OverlayFramePayload`](crate::bridge::OverlayFramePayload).

use bevy::ecs::resource::Resource;
use bg_kernel::{FloatingPopupSnapshot, SimState, WorldPinSnapshot};
use bg_render::{
    BeaconOverlay, HoverTagOverlay, MergeHintOverlay, OwnerBadgeOverlay, RenderViewState,
    SynergyLinkOverlay,
};

use crate::{OVERLAY_CHANGE_EPSILON, bridge::OverlayFramePayload};

/// Tracks the last published per-frame overlay pose and projections to detect changes `> 1e-4`.
#[derive(Resource, Debug, Default)]
pub(crate) struct OverlayMirrorState {
    published_once: bool,
    last_camera_distance: f32,
    last_camera_yaw_rad: f32,
    last_camera_target_x: f32,
    last_camera_target_z: f32,
    last_unlock_stage: u8,
    last_clean_hud: bool,
    last_hovering_interactive: bool,
    last_pins: Vec<WorldPinSnapshot>,
    last_popups: Vec<FloatingPopupSnapshot>,
    last_beacon_pin: Option<BeaconOverlay>,
    last_owner_badges: Vec<OwnerBadgeOverlay>,
    last_hover_tag: Option<HoverTagOverlay>,
    last_merge_hints: Vec<MergeHintOverlay>,
    last_synergy_links: Vec<SynergyLinkOverlay>,
    last_preview_screen_pos: Option<[f32; 2]>,
}

impl OverlayMirrorState {
    /// Returns `true` if the overlay payload has not been published yet or any tracked field moved.
    pub(crate) fn has_changed(&self, sim: &SimState, view: &RenderViewState) -> bool {
        if !self.published_once
            || sim.unlock_stage != self.last_unlock_stage
            || view.clean_hud != self.last_clean_hud
            || view.hovering_interactive != self.last_hovering_interactive
            || f32_changed(view.camera_distance, self.last_camera_distance)
            || f32_changed(view.camera_yaw_rad, self.last_camera_yaw_rad)
            || f32_changed(view.camera_target_x, self.last_camera_target_x)
            || f32_changed(view.camera_target_z, self.last_camera_target_z)
        {
            return true;
        }
        pins_changed(&view.world_pins, &self.last_pins)
            || popups_changed(&view.floating_popups, &self.last_popups)
            || option_changed(
                view.beacon_pin.as_ref(),
                self.last_beacon_pin.as_ref(),
                beacon_changed,
            )
            || owner_badges_changed(&view.owner_badges, &self.last_owner_badges)
            || option_changed(
                view.hover_tag.as_ref(),
                self.last_hover_tag.as_ref(),
                hover_tag_changed,
            )
            || merge_hints_changed(&view.merge_hints, &self.last_merge_hints)
            || synergy_links_changed(&view.synergy_links, &self.last_synergy_links)
            || option_changed(
                view.preview_screen_pos.as_ref(),
                self.last_preview_screen_pos.as_ref(),
                |a, b| preview_pos_changed(*a, *b),
            )
    }

    /// Captures the currently published simulation and view state for subsequent comparisons.
    pub(crate) fn record(&mut self, sim: &SimState, view: &RenderViewState) {
        self.published_once = true;
        self.last_camera_distance = view.camera_distance;
        self.last_camera_yaw_rad = view.camera_yaw_rad;
        self.last_camera_target_x = view.camera_target_x;
        self.last_camera_target_z = view.camera_target_z;
        self.last_unlock_stage = sim.unlock_stage;
        self.last_clean_hud = view.clean_hud;
        self.last_hovering_interactive = view.hovering_interactive;
        self.last_pins.clone_from(&view.world_pins);
        self.last_popups.clone_from(&view.floating_popups);
        self.last_beacon_pin.clone_from(&view.beacon_pin);
        self.last_owner_badges.clone_from(&view.owner_badges);
        self.last_hover_tag.clone_from(&view.hover_tag);
        self.last_merge_hints.clone_from(&view.merge_hints);
        self.last_synergy_links.clone_from(&view.synergy_links);
        self.last_preview_screen_pos = view.preview_screen_pos;
    }

    /// Builds a serializable [`OverlayFramePayload`] snapshot from the current frame state.
    pub(crate) fn build_payload(sim: &SimState, view: &RenderViewState) -> OverlayFramePayload {
        OverlayFramePayload {
            camera_distance: sanitize_f32(view.camera_distance, 28.0),
            camera_yaw_rad: sanitize_f32(view.camera_yaw_rad, 0.0),
            camera_target_x: sanitize_f32(view.camera_target_x, 0.0),
            camera_target_z: sanitize_f32(view.camera_target_z, 0.0),
            unlock_stage: sim.unlock_stage,
            clean_hud: view.clean_hud,
            world_pins: view.world_pins.clone(),
            floating_popups: view.floating_popups.clone(),
            hovering_interactive: view.hovering_interactive,
            beacon_pin: view.beacon_pin.clone(),
            owner_badges: view.owner_badges.clone(),
            hover_tag: view.hover_tag.clone(),
            merge_hints: view.merge_hints.clone(),
            synergy_links: view.synergy_links.clone(),
            preview_screen_pos: view.preview_screen_pos,
        }
    }
}

fn preview_pos_changed(a: [f32; 2], b: [f32; 2]) -> bool {
    f32_changed(a[0], b[0]) || f32_changed(a[1], b[1])
}

#[inline]
const fn sanitize_f32(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

#[inline]
fn f32_changed(a: f32, b: f32) -> bool {
    if !a.is_finite() || !b.is_finite() {
        return a.to_bits() != b.to_bits();
    }
    (a - b).abs() > OVERLAY_CHANGE_EPSILON
}

fn option_changed<T>(
    current: Option<&T>,
    previous: Option<&T>,
    item_changed: fn(&T, &T) -> bool,
) -> bool {
    match (current, previous) {
        (None, None) => false,
        (Some(a), Some(b)) => item_changed(a, b),
        (Some(_), None) | (None, Some(_)) => true,
    }
}

fn pins_changed(current: &[WorldPinSnapshot], previous: &[WorldPinSnapshot]) -> bool {
    if current.len() != previous.len() {
        return true;
    }
    current.iter().zip(previous.iter()).any(|(a, b)| {
        a.visible != b.visible
            || a.kind != b.kind
            || a.building_id != b.building_id
            || a.label != b.label
            || f32_changed(a.sx, b.sx)
            || f32_changed(a.sy, b.sy)
            || f32_changed(a.world_x, b.world_x)
            || f32_changed(a.world_z, b.world_z)
    })
}

fn popups_changed(current: &[FloatingPopupSnapshot], previous: &[FloatingPopupSnapshot]) -> bool {
    if current.len() != previous.len() {
        return true;
    }
    current.iter().zip(previous.iter()).any(|(a, b)| {
        a.id != b.id
            || a.text != b.text
            || a.kind != b.kind
            || f32_changed(a.sx, b.sx)
            || f32_changed(a.sy, b.sy)
            || f32_changed(a.age_frac, b.age_frac)
    })
}

fn beacon_changed(a: &BeaconOverlay, b: &BeaconOverlay) -> bool {
    a.visible != b.visible
        || a.building_id != b.building_id
        || a.kind != b.kind
        || f32_changed(a.sx, b.sx)
        || f32_changed(a.sy, b.sy)
}

fn owner_badges_changed(current: &[OwnerBadgeOverlay], previous: &[OwnerBadgeOverlay]) -> bool {
    if current.len() != previous.len() {
        return true;
    }
    current.iter().zip(previous.iter()).any(|(a, b)| {
        a.id != b.id
            || a.owner != b.owner
            || a.rent_tier != b.rent_tier
            || a.rent_eur_sqm != b.rent_eur_sqm
            || a.selected != b.selected
            || a.hovered != b.hovered
            || a.upgrading != b.upgrading
            || a.upgrade_pct != b.upgrade_pct
            || a.occupancy_pct != b.occupancy_pct
            || f32_changed(a.sx, b.sx)
            || f32_changed(a.sy, b.sy)
    })
}

fn hover_tag_changed(a: &HoverTagOverlay, b: &HoverTagOverlay) -> bool {
    a.visible != b.visible
        || a.kind != b.kind
        || a.amount_eur != b.amount_eur
        || a.building_id != b.building_id
        || f32_changed(a.sx, b.sx)
        || f32_changed(a.sy, b.sy)
}

fn merge_hints_changed(current: &[MergeHintOverlay], previous: &[MergeHintOverlay]) -> bool {
    if current.len() != previous.len() {
        return true;
    }
    current.iter().zip(previous.iter()).any(|(a, b)| {
        a.x != b.x
            || a.z != b.z
            || a.w != b.w
            || a.h != b.h
            || a.cost_eur != b.cost_eur
            || a.rent_delta_eur != b.rent_delta_eur
            || f32_changed(a.sx, b.sx)
            || f32_changed(a.sy, b.sy)
    })
}

fn synergy_links_changed(current: &[SynergyLinkOverlay], previous: &[SynergyLinkOverlay]) -> bool {
    if current.len() != previous.len() {
        return true;
    }
    current.iter().zip(previous.iter()).any(|(a, b)| {
        a.delta_pct != b.delta_pct
            || a.kind != b.kind
            || f32_changed(a.from_sx, b.from_sx)
            || f32_changed(a.from_sy, b.from_sy)
            || f32_changed(a.to_sx, b.to_sx)
            || f32_changed(a.to_sy, b.to_sy)
    })
}

#[cfg(test)]
mod tests {
    use bevy::{app::App, time::Time};
    use bg_kernel::Archetype;
    use bg_render::{DioramaCamera, SimWorldResource};

    use super::*;
    use crate::{
        BetongoldAppPlugin,
        bridge::{self, TEST_BRIDGE_LOCK},
    };

    fn sample_beacon() -> BeaconOverlay {
        BeaconOverlay {
            sx: 0.42,
            sy: 0.31,
            visible: true,
            building_id: 12,
            kind: String::from("your_house"),
        }
    }

    fn sample_badge() -> OwnerBadgeOverlay {
        OwnerBadgeOverlay {
            id: 12,
            sx: 0.42,
            sy: 0.36,
            owner: String::from("player"),
            rent_tier: String::from("fair"),
            rent_eur_sqm: 14,
            selected: false,
            hovered: false,
            upgrading: false,
            upgrade_pct: 0,
            occupancy_pct: 100,
        }
    }

    fn sample_hover_tag() -> HoverTagOverlay {
        HoverTagOverlay {
            sx: 0.55,
            sy: 0.44,
            visible: true,
            kind: String::from("buy"),
            amount_eur: 16_000,
            building_id: 19,
        }
    }

    fn sample_merge_hint() -> MergeHintOverlay {
        MergeHintOverlay {
            x: 6,
            z: 6,
            w: 2,
            h: 1,
            sx: 0.48,
            sy: 0.49,
            cost_eur: 8_500,
            rent_delta_eur: 620,
        }
    }

    fn sample_synergy_link() -> SynergyLinkOverlay {
        SynergyLinkOverlay {
            from_sx: 0.40,
            from_sy: 0.52,
            to_sx: 0.56,
            to_sy: 0.38,
            delta_pct: 18,
            kind: String::from("value"),
        }
    }

    fn build_test_app() -> App {
        let mut app = App::new();
        app.init_resource::<Time<()>>()
            .insert_resource(SimWorldResource::new(SimState::new_game(
                Archetype::RentShark,
                21,
            )))
            .insert_resource(RenderViewState::for_backend("webgpu"))
            .insert_resource(DioramaCamera::default())
            .add_plugins(BetongoldAppPlugin);
        app.world_mut().resource_mut::<SimWorldResource>().sim.speed = 0;
        app.update();
        assert_ne!(bridge::poll_overlays_json(), "");
        assert_eq!(bridge::poll_overlays_json(), "");
        app
    }

    fn step_and_expect_publish(app: &mut App, label: &str) -> OverlayFramePayload {
        app.update();
        let json = bridge::poll_overlays_json();
        assert_ne!(json, "", "expected overlay publish on: {label}");
        serde_json::from_str(&json).expect("published overlay JSON must deserialize")
    }

    fn step_and_expect_silent(app: &mut App, label: &str) {
        app.update();
        assert_eq!(
            bridge::poll_overlays_json(),
            "",
            "expected overlay to remain silent on: {label}"
        );
    }

    #[test]
    fn overlay_frame_v4_serializes_cleanly_and_defaults_missing_fields() {
        let payload = OverlayFramePayload {
            camera_distance: 24.5,
            camera_yaw_rad: 0.78,
            camera_target_x: 26.0,
            camera_target_z: 26.0,
            unlock_stage: 2,
            clean_hud: false,
            world_pins: Vec::new(),
            floating_popups: Vec::new(),
            hovering_interactive: true,
            beacon_pin: Some(sample_beacon()),
            owner_badges: vec![sample_badge()],
            hover_tag: Some(sample_hover_tag()),
            merge_hints: vec![sample_merge_hint()],
            synergy_links: vec![sample_synergy_link()],
            preview_screen_pos: None,
        };

        let json = serde_json::to_string(&payload).expect("v4 OverlayFramePayload serializes");
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid JSON value");
        assert_eq!(value["hovering_interactive"], true);
        assert_eq!(value["beacon_pin"]["kind"], "your_house");
        assert_eq!(value["beacon_pin"]["building_id"], 12);
        assert_eq!(value["owner_badges"][0]["rent_eur_sqm"], 14);
        assert_eq!(value["owner_badges"][0]["rent_tier"], "fair");
        assert_eq!(value["owner_badges"][0]["occupancy_pct"], 100);
        assert_eq!(value["hover_tag"]["kind"], "buy");
        assert_eq!(value["hover_tag"]["amount_eur"], 16_000);
        assert_eq!(value["merge_hints"][0]["w"], 2);
        assert_eq!(value["merge_hints"][0]["rent_delta_eur"], 620);
        assert_eq!(value["synergy_links"][0]["delta_pct"], 18);
        assert_eq!(value["synergy_links"][0]["kind"], "value");

        let round_trip: OverlayFramePayload =
            serde_json::from_str(&json).expect("v4 OverlayFramePayload round-trips");
        assert_eq!(round_trip, payload);

        let legacy_json = r#"{"camera_distance":28.0,"camera_yaw_rad":0.0,"camera_target_x":0.0,"camera_target_z":0.0,"unlock_stage":1,"clean_hud":false,"world_pins":[],"floating_popups":[]}"#;
        let legacy: OverlayFramePayload =
            serde_json::from_str(legacy_json).expect("legacy v3 payload deserializes via defaults");
        assert!(!legacy.hovering_interactive);
        assert_eq!(legacy.beacon_pin, None);
        assert_eq!(legacy.owner_badges, Vec::new());
        assert_eq!(legacy.hover_tag, None);
        assert_eq!(legacy.merge_hints, Vec::new());
        assert_eq!(legacy.synergy_links, Vec::new());
    }

    #[test]
    fn overlay_mirror_detects_hovering_beacon_and_hover_tag_changes() {
        let _guard = TEST_BRIDGE_LOCK.lock().expect("lock bridge test");
        drop(bridge::drain_inbound());
        drop(bridge::poll_overlays_json());
        let mut app = build_test_app();

        // hovering_interactive toggle
        app.world_mut()
            .resource_mut::<RenderViewState>()
            .hovering_interactive = true;
        assert!(step_and_expect_publish(&mut app, "hovering on").hovering_interactive);
        step_and_expect_silent(&mut app, "hovering unchanged");

        // beacon_pin presence, epsilon, and fields
        app.world_mut().resource_mut::<RenderViewState>().beacon_pin = Some(sample_beacon());
        let with_beacon = step_and_expect_publish(&mut app, "beacon added");
        assert_eq!(with_beacon.beacon_pin, Some(sample_beacon()));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .beacon_pin
            .as_mut()
            .expect("beacon")
            .sx += 1.0e-5;
        step_and_expect_silent(&mut app, "beacon sub-epsilon sx");

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .beacon_pin
            .as_mut()
            .expect("beacon")
            .sy += 5.0e-4;
        drop(step_and_expect_publish(&mut app, "beacon sy > 1e-4"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .beacon_pin
            .as_mut()
            .expect("beacon")
            .kind = String::from("buy_neighbor");
        drop(step_and_expect_publish(&mut app, "beacon kind"));

        app.world_mut().resource_mut::<RenderViewState>().beacon_pin = None;
        assert_eq!(
            step_and_expect_publish(&mut app, "beacon cleared").beacon_pin,
            None
        );

        // hover_tag presence, epsilon, kind, and amount
        app.world_mut().resource_mut::<RenderViewState>().hover_tag = Some(sample_hover_tag());
        drop(step_and_expect_publish(&mut app, "hover_tag added"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .hover_tag
            .as_mut()
            .expect("hover_tag")
            .sy += 1.0e-5;
        step_and_expect_silent(&mut app, "hover_tag sub-epsilon sy");

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .hover_tag
            .as_mut()
            .expect("hover_tag")
            .sx += 2.0e-4;
        drop(step_and_expect_publish(&mut app, "hover_tag sx > 1e-4"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .hover_tag
            .as_mut()
            .expect("hover_tag")
            .kind = String::from("merge");
        drop(step_and_expect_publish(&mut app, "hover_tag kind"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .hover_tag
            .as_mut()
            .expect("hover_tag")
            .amount_eur = 9_200;
        let updated_tag = step_and_expect_publish(&mut app, "hover_tag amount");
        assert_eq!(
            updated_tag.hover_tag.as_ref().map(|t| t.amount_eur),
            Some(9_200)
        );
    }

    #[test]
    fn overlay_mirror_detects_owner_badges_and_merge_hints_changes() {
        let _guard = TEST_BRIDGE_LOCK.lock().expect("lock bridge test");
        drop(bridge::drain_inbound());
        drop(bridge::poll_overlays_json());
        let mut app = build_test_app();

        // owner_badges count, epsilon, selection, hover, upgrade, and removal
        app.world_mut()
            .resource_mut::<RenderViewState>()
            .owner_badges
            .push(sample_badge());
        drop(step_and_expect_publish(&mut app, "badge added"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .owner_badges[0]
            .sx += 1.0e-5;
        step_and_expect_silent(&mut app, "badge sub-epsilon sx");

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .owner_badges[0]
            .sy += 3.0e-4;
        drop(step_and_expect_publish(&mut app, "badge sy > 1e-4"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .owner_badges[0]
            .selected = true;
        drop(step_and_expect_publish(&mut app, "badge selected"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .owner_badges[0]
            .hovered = true;
        drop(step_and_expect_publish(&mut app, "badge hovered"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .owner_badges[0]
            .upgrade_pct = 45;
        drop(step_and_expect_publish(&mut app, "badge upgrade_pct"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .owner_badges[0]
            .occupancy_pct = 58;
        let updated_badge = step_and_expect_publish(&mut app, "badge occupancy_pct");
        assert_eq!(updated_badge.owner_badges[0].occupancy_pct, 58);

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .owner_badges
            .clear();
        assert_eq!(
            step_and_expect_publish(&mut app, "badges cleared").owner_badges,
            Vec::new()
        );

        // merge_hints count, epsilon, geometry, cost, and removal
        app.world_mut()
            .resource_mut::<RenderViewState>()
            .merge_hints
            .push(sample_merge_hint());
        drop(step_and_expect_publish(&mut app, "merge_hint added"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .merge_hints[0]
            .sx += 1.0e-5;
        step_and_expect_silent(&mut app, "merge_hint sub-epsilon sx");

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .merge_hints[0]
            .sx += 4.0e-4;
        drop(step_and_expect_publish(&mut app, "merge_hint sx > 1e-4"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .merge_hints[0]
            .h = 2;
        drop(step_and_expect_publish(&mut app, "merge_hint size"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .merge_hints[0]
            .cost_eur = 14_000;
        let updated = step_and_expect_publish(&mut app, "merge_hint cost");
        assert_eq!(updated.merge_hints[0].cost_eur, 14_000);

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .merge_hints
            .clear();
        assert_eq!(
            step_and_expect_publish(&mut app, "merge_hints cleared").merge_hints,
            Vec::new()
        );
    }

    #[test]
    fn overlay_mirror_detects_synergy_links_changes() {
        let _guard = TEST_BRIDGE_LOCK.lock().expect("lock bridge test");
        drop(bridge::drain_inbound());
        drop(bridge::poll_overlays_json());
        let mut app = build_test_app();

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .synergy_links
            .push(sample_synergy_link());
        let added = step_and_expect_publish(&mut app, "synergy_link added");
        assert_eq!(added.synergy_links, vec![sample_synergy_link()]);

        // Sub-epsilon drift on all four coordinates stays silent.
        {
            let link = &mut app
                .world_mut()
                .resource_mut::<RenderViewState>()
                .synergy_links[0];
            link.from_sx += 1.0e-5;
            link.from_sy -= 1.0e-5;
            link.to_sx += 1.0e-5;
            link.to_sy -= 1.0e-5;
        }
        step_and_expect_silent(&mut app, "synergy_link sub-epsilon coords");

        // > 1e-4 delta on each coordinate triggers publish immediately.
        app.world_mut()
            .resource_mut::<RenderViewState>()
            .synergy_links[0]
            .from_sx += 2.0e-4;
        drop(step_and_expect_publish(&mut app, "synergy_link from_sx"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .synergy_links[0]
            .from_sy += 2.0e-4;
        drop(step_and_expect_publish(&mut app, "synergy_link from_sy"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .synergy_links[0]
            .to_sx += 2.0e-4;
        drop(step_and_expect_publish(&mut app, "synergy_link to_sx"));

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .synergy_links[0]
            .to_sy += 2.0e-4;
        drop(step_and_expect_publish(&mut app, "synergy_link to_sy"));

        // Delta percentage, kind, and count changes trigger publish.
        app.world_mut()
            .resource_mut::<RenderViewState>()
            .synergy_links[0]
            .delta_pct = -15;
        let on_delta = step_and_expect_publish(&mut app, "synergy_link delta_pct");
        assert_eq!(on_delta.synergy_links[0].delta_pct, -15);

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .synergy_links[0]
            .kind = String::from("smog");
        let on_kind = step_and_expect_publish(&mut app, "synergy_link kind");
        assert_eq!(on_kind.synergy_links[0].kind, "smog");

        app.world_mut()
            .resource_mut::<RenderViewState>()
            .synergy_links
            .clear();
        assert_eq!(
            step_and_expect_publish(&mut app, "synergy_links cleared").synergy_links,
            Vec::new()
        );
    }
}
