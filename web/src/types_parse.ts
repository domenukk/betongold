// Runtime JSON parsers and additive-default normalizers for `HudSnapshot` and `OverlayFramePayload`.
// Re-exported from `./types.js` so callers keep a single import surface.

import {
  EXPECTED_SCHEMA_VERSION,
  kiezForTile,
  type AuctionSnapshot,
  type BeaconOverlay,
  type FloatingPopupSnapshot,
  type HoverTagOverlay,
  type HudSnapshot,
  type KiezId,
  type MergeHintOverlay,
  type OverlayFramePayload,
  type OwnerBadgeOverlay,
  type RunStatsSnapshot,
  type SynergyLinkOverlay,
  type WorldPinSnapshot,
} from "./types.js";

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value);
}

export function parseHudSnapshot(raw: string): HudSnapshot | null {
  if (raw.length === 0) {
    return null;
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch (err: unknown) {
    console.warn("BETONGOLD: failed to parse HudSnapshot JSON:", err);
    return null;
  }
  if (!isRecord(parsed)) {
    return null;
  }
  if (
    !isFiniteNumber(parsed["schema_version"]) ||
    !isFiniteNumber(parsed["tick"]) ||
    !isFiniteNumber(parsed["revision"]) ||
    typeof parsed["phase"] !== "string" ||
    typeof parsed["active_tool"] !== "string" ||
    !Array.isArray(parsed["factions"]) ||
    !Array.isArray(parsed["unlocked_tools"])
  ) {
    console.warn("BETONGOLD: HudSnapshot missing required fields");
    return null;
  }
  if (parsed["schema_version"] !== EXPECTED_SCHEMA_VERSION) {
    console.warn(
      `BETONGOLD: unexpected HudSnapshot schema_version ${String(parsed["schema_version"])}`,
    );
  }
  // Fill safe v2 defaults if a v1 snapshot arrives during transition.
  const maint = isFiniteNumber(parsed["maintenance_pct"]) ? parsed["maintenance_pct"] : 100;
  if (!isFiniteNumber(parsed["act"])) parsed["act"] = 1;
  if (typeof parsed["difficulty"] !== "string") parsed["difficulty"] = "standard";
  if (!isFiniteNumber(parsed["offshore_eur"])) parsed["offshore_eur"] = 0;
  if (!isFiniteNumber(parsed["offshore_target_eur"])) parsed["offshore_target_eur"] = 250_000;
  if (!isFiniteNumber(parsed["offshore_cooldown_months"])) parsed["offshore_cooldown_months"] = 0;
  if (!isFiniteNumber(parsed["offshore_audit_risk_pct"])) {
    const sc = isFiniteNumber(parsed["scandal_pct"]) ? parsed["scandal_pct"] : 0;
    parsed["offshore_audit_risk_pct"] = Math.min(75, Math.round(18 + sc * 0.45));
  }
  if (!isFiniteNumber(parsed["budget_heating"])) parsed["budget_heating"] = maint;
  if (!isFiniteNumber(parsed["budget_transit"])) parsed["budget_transit"] = maint;
  if (!isFiniteNumber(parsed["budget_waste"])) parsed["budget_waste"] = maint;
  if (!isFiniteNumber(parsed["rival_buildings"])) parsed["rival_buildings"] = 0;
  if (!isFiniteNumber(parsed["rival_net_worth_eur"])) parsed["rival_net_worth_eur"] = 0;
  if (parsed["active_dilemma"] === undefined) parsed["active_dilemma"] = null;
  if (parsed["active_banter"] === undefined) parsed["active_banter"] = null;
  if (parsed["active_demand"] === undefined) parsed["active_demand"] = null;
  if (!Array.isArray(parsed["kieze"])) parsed["kieze"] = [];
  if (!Array.isArray(parsed["history"])) parsed["history"] = [];
  if (!Array.isArray(parsed["minimap_codes"])) parsed["minimap_codes"] = [];
  if (!Array.isArray(parsed["minimap_heat"])) parsed["minimap_heat"] = [];
  if (!isFiniteNumber(parsed["camera_yaw_rad"])) parsed["camera_yaw_rad"] = 0;
  if (!isFiniteNumber(parsed["camera_target_x"])) parsed["camera_target_x"] = 32;
  if (!isFiniteNumber(parsed["camera_target_z"])) parsed["camera_target_z"] = 32;
  if (!Array.isArray(parsed["floating_popups"])) parsed["floating_popups"] = [];
  if (typeof parsed["can_undo"] !== "boolean") parsed["can_undo"] = false;
  if (!isFiniteNumber(parsed["tutorial_step"])) parsed["tutorial_step"] = 3;
  if (!isFiniteNumber(parsed["score_points"])) parsed["score_points"] = 0;
  if (typeof parsed["grade"] !== "string") parsed["grade"] = "B";
  if (!isFiniteNumber(parsed["dilemmas_resolved"])) parsed["dilemmas_resolved"] = 0;
  if (!isFiniteNumber(parsed["courts_won"])) parsed["courts_won"] = 0;
  if (!isFiniteNumber(parsed["courts_lost"])) parsed["courts_lost"] = 0;
  if (!isFiniteNumber(parsed["raids_suffered"])) parsed["raids_suffered"] = 0;
  if (!isFiniteNumber(parsed["rivals_bought"])) parsed["rivals_bought"] = 0;
  // v3 safe defaults
  if (!isFiniteNumber(parsed["unlock_stage"])) parsed["unlock_stage"] = 1;
  if (typeof parsed["goal_key"] !== "string" || parsed["goal_key"].length === 0) {
    parsed["goal_key"] = "goal_raise_rent";
  }
  if (!isFiniteNumber(parsed["goal_current"])) parsed["goal_current"] = 0;
  if (!isFiniteNumber(parsed["goal_target"])) parsed["goal_target"] = 1;
  if (!isFiniteNumber(parsed["player_building_count"])) {
    parsed["player_building_count"] = isFiniteNumber(parsed["building_count"])
      ? parsed["building_count"]
      : 0;
  }
  if (!isFiniteNumber(parsed["starter_focus_x"])) parsed["starter_focus_x"] = 26.0;
  if (!isFiniteNumber(parsed["starter_focus_z"])) parsed["starter_focus_z"] = 26.0;
  if (!isFiniteNumber(parsed["beacon_building_id"])) parsed["beacon_building_id"] = null;
  // v5 safe defaults
  if (
    parsed["scenario"] !== "kreuz_kiez" &&
    parsed["scenario"] !== "mitte_spitze" &&
    parsed["scenario"] !== "ost_platte"
  ) {
    parsed["scenario"] = "kreuz_kiez";
  }
  if (
    parsed["market_phase"] !== "boom" &&
    parsed["market_phase"] !== "bubble" &&
    parsed["market_phase"] !== "rate_hike" &&
    parsed["market_phase"] !== "recession"
  ) {
    parsed["market_phase"] = "boom";
  }
  if (!isFiniteNumber(parsed["market_months_left"])) parsed["market_months_left"] = 14;
  if (!isFiniteNumber(parsed["loan_balance_eur"])) parsed["loan_balance_eur"] = 0;
  if (!isFiniteNumber(parsed["loan_limit_eur"])) parsed["loan_limit_eur"] = 0;
  if (!isFiniteNumber(parsed["loan_apr_pct"])) parsed["loan_apr_pct"] = 5;
  if (!isFiniteNumber(parsed["monthly_interest_eur"])) parsed["monthly_interest_eur"] = 0;
  if (!isFiniteNumber(parsed["monthly_debt_service_eur"])) parsed["monthly_debt_service_eur"] = 0;
  if (typeof parsed["margin_call_active"] !== "boolean") parsed["margin_call_active"] = false;
  if (!isFiniteNumber(parsed["power_used"])) parsed["power_used"] = 0;
  if (!isFiniteNumber(parsed["power_capacity"])) parsed["power_capacity"] = 0;
  if (!isFiniteNumber(parsed["referendum_countdown_months"])) {
    parsed["referendum_countdown_months"] = null;
  }
  if (!isFiniteNumber(parsed["avg_occupancy_pct"])) parsed["avg_occupancy_pct"] = 100;
  parsed["polizeiwache_count"] = isFiniteNumber(parsed["polizeiwache_count"])
    ? Math.max(0, Math.round(parsed["polizeiwache_count"]))
    : 0;
  parsed["active_auction"] = parseAuctionSnapshot(parsed["active_auction"]);
  // v6 / Wave 13 safe defaults
  parsed["achievements_mask"] = isFiniteNumber(parsed["achievements_mask"])
    ? parsed["achievements_mask"] >>> 0
    : 0;
  parsed["run_stats"] = parseRunStatsSnapshot(parsed["run_stats"]);
  if (isRecord(parsed["reserve"])) {
    const r = parsed["reserve"];
    parsed["reserve"] = {
      annexed: r["annexed"] === true,
      cost_eur: isFiniteNumber(r["cost_eur"]) ? Math.round(r["cost_eur"]) : 18_000,
      min_senate_pct: isFiniteNumber(r["min_senate_pct"]) ? r["min_senate_pct"] : 70,
      east_bridge_built: r["east_bridge_built"] === true,
      east_bridge_cost_eur: isFiniteNumber(r["east_bridge_cost_eur"])
        ? Math.round(r["east_bridge_cost_eur"])
        : 24_000,
      city_charter_active: r["city_charter_active"] === true,
      city_charter_cost_eur: isFiniteNumber(r["city_charter_cost_eur"])
        ? Math.round(r["city_charter_cost_eur"])
        : 45_000,
      mutator:
        r["mutator"] === "mietendeckel" ||
        r["mutator"] === "zinsschock" ||
        r["mutator"] === "rival_blitz"
          ? r["mutator"]
          : "none",
      boroughs_conquered_mask: isFiniteNumber(r["boroughs_conquered_mask"])
        ? Math.max(0, Math.round(r["boroughs_conquered_mask"]))
        : 0,
      empire_tier: isFiniteNumber(r["empire_tier"]) ? Math.max(0, Math.round(r["empire_tier"])) : 0,
      pivots_mask: isFiniteNumber(r["pivots_mask"]) ? Math.max(0, Math.round(r["pivots_mask"])) : 0,
      pending_pivots: Array.isArray(r["pending_pivots"])
        ? r["pending_pivots"].map((p: unknown) =>
            p === "jersey_briefkasten" ||
            p === "esg_greenwashing" ||
            p === "eigenbedarf_kanzlei" ||
            p === "airbnb_schattenflotte" ||
            p === "kiez_maezen" ||
            p === "beton_syndikat"
              ? p
              : null,
          )
        : [null, null, null],
      sandbox: r["mode"] === "sandbox" || r["sandbox"] === true,
    };
  } else {
    parsed["reserve"] = {
      annexed: false,
      cost_eur: 18_000,
      min_senate_pct: 70,
      east_bridge_built: false,
      east_bridge_cost_eur: 24_000,
      city_charter_active: false,
      city_charter_cost_eur: 45_000,
      mutator: "none",
      boroughs_conquered_mask: 0,
      empire_tier: 0,
      pivots_mask: 0,
      pending_pivots: [null, null, null],
      sandbox: false,
    };
  }

  if (isRecord(parsed["selected"])) {
    const sel = parsed["selected"];
    if (typeof sel["owner"] !== "string") sel["owner"] = "player";
    if (typeof sel["vacation_rental"] !== "boolean") sel["vacation_rental"] = false;
    if (typeof sel["heat_throttled"] !== "boolean") sel["heat_throttled"] = false;
    if (!isFiniteNumber(sel["buyout_cost_eur"])) sel["buyout_cost_eur"] = 0;
    if (!isFiniteNumber(sel["applicants"])) sel["applicants"] = 0;
    if (!isFiniteNumber(sel["listing_seed"])) sel["listing_seed"] = 0;
    if (typeof sel["kiez"] !== "string") sel["kiez"] = "kreuz_kern";
    if (!isFiniteNumber(sel["age_months"])) sel["age_months"] = 0;
    if (typeof sel["has_oma_erna"] !== "boolean") sel["has_oma_erna"] = false;
    if (!isFiniteNumber(sel["buy_price_eur"])) sel["buy_price_eur"] = 0;
    if (!isFiniteNumber(sel["sell_refund_eur"])) sel["sell_refund_eur"] = 0;
    if (!isFiniteNumber(sel["rent_preview_fair"])) sel["rent_preview_fair"] = 0;
    if (!isFiniteNumber(sel["rent_preview_greedy"])) sel["rent_preview_greedy"] = 0;
    if (!isFiniteNumber(sel["rent_preview_shark"])) sel["rent_preview_shark"] = 0;
    if (!isFiniteNumber(sel["rent_preview_ultra"])) sel["rent_preview_ultra"] = 0;
    if (
      sel["tenant_group"] !== "locals" &&
      sel["tenant_group"] !== "creatives" &&
      sel["tenant_group"] !== "expats"
    ) {
      sel["tenant_group"] = "locals";
    }
    if (
      sel["courtyard_spec"] !== "standard" &&
      sel["courtyard_spec"] !== "garden" &&
      sel["courtyard_spec"] !== "concierge" &&
      sel["courtyard_spec"] !== "microlofts"
    ) {
      sel["courtyard_spec"] = "standard";
    }
    if (!isFiniteNumber(sel["occupancy_pct"])) sel["occupancy_pct"] = 100;
    if (!isFiniteNumber(sel["condition_pct"])) sel["condition_pct"] = 100;
    if (!isFiniteNumber(sel["willingness_eur_sqm"])) sel["willingness_eur_sqm"] = 0;
    if (typeof sel["spec_chosen"] !== "boolean") sel["spec_chosen"] = false;
    if (
      sel["lage"] !== "simple" &&
      sel["lage"] !== "medium" &&
      sel["lage"] !== "good" &&
      sel["lage"] !== "prime"
    ) {
      sel["lage"] = "medium";
    }
    if (!isFiniteNumber(sel["lage_flags"])) sel["lage_flags"] = 0;
    if (typeof sel["cash_front"] !== "boolean") sel["cash_front"] = false;
  }

  if (Array.isArray(parsed["factions"])) {
    for (const item of parsed["factions"]) {
      if (isRecord(item)) {
        if (!isFiniteNumber(item["lobby_cooldown_months"])) item["lobby_cooldown_months"] = 0;
        if (!isFiniteNumber(item["lobby_cost_eur"])) item["lobby_cost_eur"] = 4_500;
      }
    }
  }

  if (isRecord(parsed["active_court"])) {
    const ct = parsed["active_court"];
    if (!isFiniteNumber(ct["round"])) ct["round"] = 1;
    if (ct["rebuttal_key"] === undefined) ct["rebuttal_key"] = null;
    if (ct["last_claim_id"] === undefined) ct["last_claim_id"] = null;
    if (!isFiniteNumber(ct["appeal_bribe_cost"])) ct["appeal_bribe_cost"] = 0;
    if (!isFiniteNumber(ct["appeal_win_pct"])) ct["appeal_win_pct"] = 0;
    if (!isFiniteNumber(ct["settle_cost"])) ct["settle_cost"] = 0;
    if (
      ct["judge_quirk"] !== "charlottenburg_landlord" &&
      ct["judge_quirk"] !== "fire_code_stickler" &&
      ct["judge_quirk"] !== "symposium_fan" &&
      ct["judge_quirk"] !== "cargo_bike_activist"
    ) {
      ct["judge_quirk"] = "charlottenburg_landlord";
    }
    if (!isFiniteNumber(ct["cousin_claims_used"])) ct["cousin_claims_used"] = 0;
    if (typeof ct["hazard_bonus_active"] !== "boolean") ct["hazard_bonus_active"] = false;
  }

  return parsed as unknown as HudSnapshot;
}

function parseRunStatsSnapshot(raw: unknown): RunStatsSnapshot {
  const rec = isRecord(raw) ? raw : {};
  const num = (key: string): number => {
    const v = rec[key];
    return isFiniteNumber(v) && v >= 0 ? v : 0;
  };
  return {
    loans_taken: Math.floor(num("loans_taken")),
    decrees_enacted: Math.floor(num("decrees_enacted")),
    merges_completed: Math.floor(num("merges_completed")),
    subsidies_claimed: Math.floor(num("subsidies_claimed")),
    parks_owned: Math.floor(num("parks_owned")),
    neubau_owned: Math.floor(num("neubau_owned")),
    max_rent_eur_sqm: num("max_rent_eur_sqm"),
    total_rent_collected_eur: Math.floor(num("total_rent_collected_eur")),
  };
}

function parseAuctionSnapshot(raw: unknown): AuctionSnapshot | null {
  if (!isRecord(raw)) return null;
  if (!isFiniteNumber(raw["building_id"]) || !isFiniteNumber(raw["current_bid_eur"])) return null;
  const bid = Math.round(raw["current_bid_eur"]);
  const inc = isFiniteNumber(raw["min_increment_eur"]) ? Math.round(raw["min_increment_eur"]) : 2_000;
  const nextBid = isFiniteNumber(raw["next_bid_eur"]) ? Math.round(raw["next_bid_eur"]) : bid + inc;
  const x = isFiniteNumber(raw["x"]) ? Math.round(raw["x"]) : 6;
  const z = isFiniteNumber(raw["z"]) ? Math.round(raw["z"]) : 6;
  const rawKiez = raw["kiez"];
  const kiez: KiezId =
    rawKiez === "ufer_west" ||
    rawKiez === "kreuz_kern" ||
    rawKiez === "ost_platte" ||
    rawKiez === "industrie_spitze" ||
    rawKiez === "spree_sued" ||
    rawKiez === "sued_kiez"
      ? rawKiez
      : kiezForTile(x, z);
  const rawLage = raw["lage"];
  const lage =
    rawLage === "simple" || rawLage === "medium" || rawLage === "good" || rawLage === "prime"
      ? rawLage
      : "medium";
  return {
    id: Math.round(raw["building_id"]),
    building_id: Math.round(raw["building_id"]),
    building_label: typeof raw["building_label"] === "string" ? raw["building_label"] : "Altbau",
    kiez,
    x,
    z,
    current_bid_eur: bid,
    next_bid_eur: nextBid,
    min_increment_eur: inc,
    player_leading: raw["player_leading"] === true,
    rounds_left: isFiniteNumber(raw["rounds_left"]) ? Math.max(0, Math.round(raw["rounds_left"])) : 1,
    months_left: isFiniteNumber(raw["months_left"]) ? Math.max(0, Math.round(raw["months_left"])) : 1,
    building_kind: typeof raw["building_kind"] === "string" ? (raw["building_kind"] as AuctionSnapshot["building_kind"]) : "altbau",
    luxury: raw["luxury"] === true,
    units: isFiniteNumber(raw["units"]) ? Math.max(0, Math.round(raw["units"])) : 8,
    market_value_eur: isFiniteNumber(raw["market_value_eur"]) ? Math.round(raw["market_value_eur"]) : 0,
    est_monthly_rent_eur: isFiniteNumber(raw["est_monthly_rent_eur"]) ? Math.round(raw["est_monthly_rent_eur"]) : 0,
    willingness_eur_sqm: isFiniteNumber(raw["willingness_eur_sqm"]) ? raw["willingness_eur_sqm"] : 16,
    lage,
    lage_flags: isFiniteNumber(raw["lage_flags"]) ? Math.max(0, Math.round(raw["lage_flags"])) : 0,
  };
}

function parseBeaconOverlay(raw: unknown): BeaconOverlay | null {
  if (!isRecord(raw)) return null;
  const kind = raw["kind"];
  if (kind !== "your_house" && kind !== "buy_neighbor" && kind !== "merge_target") return null;
  if (!isFiniteNumber(raw["sx"]) || !isFiniteNumber(raw["sy"]) || !isFiniteNumber(raw["building_id"])) {
    return null;
  }
  return {
    sx: raw["sx"],
    sy: raw["sy"],
    visible: typeof raw["visible"] === "boolean" ? raw["visible"] : false,
    building_id: raw["building_id"],
    kind,
  };
}

function parseOwnerBadgeOverlay(raw: unknown): OwnerBadgeOverlay | null {
  if (!isRecord(raw)) return null;
  const owner = raw["owner"];
  const tier = raw["rent_tier"];
  if (owner !== "player" && owner !== "rival") return null;
  if (tier !== "fair" && tier !== "greedy" && tier !== "shark" && tier !== "ultra") return null;
  if (!isFiniteNumber(raw["id"]) || !isFiniteNumber(raw["sx"]) || !isFiniteNumber(raw["sy"])) {
    return null;
  }
  return {
    id: raw["id"],
    sx: raw["sx"],
    sy: raw["sy"],
    owner,
    rent_tier: tier,
    rent_eur_sqm: isFiniteNumber(raw["rent_eur_sqm"]) ? Math.round(raw["rent_eur_sqm"]) : 0,
    selected: typeof raw["selected"] === "boolean" ? raw["selected"] : false,
    hovered: typeof raw["hovered"] === "boolean" ? raw["hovered"] : false,
    upgrading: typeof raw["upgrading"] === "boolean" ? raw["upgrading"] : false,
    upgrade_pct: isFiniteNumber(raw["upgrade_pct"])
      ? Math.max(0, Math.min(100, raw["upgrade_pct"]))
      : 0,
    occupancy_pct: isFiniteNumber(raw["occupancy_pct"])
      ? Math.max(0, Math.min(100, Math.round(raw["occupancy_pct"])))
      : 100,
  };
}

function parseSynergyLinkOverlay(raw: unknown): SynergyLinkOverlay | null {
  if (!isRecord(raw)) return null;
  const kind = raw["kind"];
  if (
    kind !== "hype" &&
    kind !== "value" &&
    kind !== "power" &&
    kind !== "smog" &&
    kind !== "noise" &&
    kind !== "calm"
  ) {
    return null;
  }
  if (
    !isFiniteNumber(raw["from_sx"]) ||
    !isFiniteNumber(raw["from_sy"]) ||
    !isFiniteNumber(raw["to_sx"]) ||
    !isFiniteNumber(raw["to_sy"]) ||
    !isFiniteNumber(raw["delta_pct"])
  ) {
    return null;
  }
  return {
    from_sx: raw["from_sx"],
    from_sy: raw["from_sy"],
    to_sx: raw["to_sx"],
    to_sy: raw["to_sy"],
    delta_pct: Math.round(raw["delta_pct"]),
    kind,
  };
}

function parseHoverTagOverlay(raw: unknown): HoverTagOverlay | null {
  if (!isRecord(raw)) return null;
  const kind = raw["kind"];
  if (
    kind !== "buy" &&
    kind !== "buy_locked" &&
    kind !== "player" &&
    kind !== "rival" &&
    kind !== "merge" &&
    kind !== "demolish"
  ) {
    return null;
  }
  if (!isFiniteNumber(raw["sx"]) || !isFiniteNumber(raw["sy"]) || !isFiniteNumber(raw["building_id"])) {
    return null;
  }
  return {
    sx: raw["sx"],
    sy: raw["sy"],
    visible: typeof raw["visible"] === "boolean" ? raw["visible"] : false,
    kind,
    amount_eur: isFiniteNumber(raw["amount_eur"]) ? raw["amount_eur"] : 0,
    building_id: raw["building_id"],
  };
}

function parseMergeHintOverlay(raw: unknown): MergeHintOverlay | null {
  if (!isRecord(raw)) return null;
  if (
    !isFiniteNumber(raw["x"]) ||
    !isFiniteNumber(raw["z"]) ||
    !isFiniteNumber(raw["w"]) ||
    !isFiniteNumber(raw["h"]) ||
    !isFiniteNumber(raw["sx"]) ||
    !isFiniteNumber(raw["sy"])
  ) {
    return null;
  }
  return {
    x: raw["x"],
    z: raw["z"],
    w: raw["w"],
    h: raw["h"],
    sx: raw["sx"],
    sy: raw["sy"],
    cost_eur: isFiniteNumber(raw["cost_eur"]) ? raw["cost_eur"] : 0,
    rent_delta_eur: isFiniteNumber(raw["rent_delta_eur"]) ? raw["rent_delta_eur"] : 0,
  };
}

export function parseOverlayFramePayload(raw: string): OverlayFramePayload | null {
  if (raw.length === 0) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch (err: unknown) {
    console.warn("BETONGOLD: failed to parse overlay frame JSON:", err);
    return null;
  }
  if (!isRecord(parsed)) return null;

  const ownerBadges: OwnerBadgeOverlay[] = [];
  if (Array.isArray(parsed["owner_badges"])) {
    for (const item of parsed["owner_badges"]) {
      const badge = parseOwnerBadgeOverlay(item);
      if (badge !== null) ownerBadges.push(badge);
    }
  }

  const mergeHints: MergeHintOverlay[] = [];
  if (Array.isArray(parsed["merge_hints"])) {
    for (const item of parsed["merge_hints"]) {
      const hint = parseMergeHintOverlay(item);
      if (hint !== null) mergeHints.push(hint);
    }
  }

  const synergyLinks: SynergyLinkOverlay[] = [];
  if (Array.isArray(parsed["synergy_links"])) {
    for (const item of parsed["synergy_links"]) {
      const link = parseSynergyLinkOverlay(item);
      if (link !== null) synergyLinks.push(link);
    }
  }

  return {
    camera_distance: isFiniteNumber(parsed["camera_distance"]) ? parsed["camera_distance"] : 28,
    camera_yaw_rad: isFiniteNumber(parsed["camera_yaw_rad"]) ? parsed["camera_yaw_rad"] : 0,
    camera_target_x: isFiniteNumber(parsed["camera_target_x"]) ? parsed["camera_target_x"] : 26,
    camera_target_z: isFiniteNumber(parsed["camera_target_z"]) ? parsed["camera_target_z"] : 26,
    unlock_stage: isFiniteNumber(parsed["unlock_stage"]) ? parsed["unlock_stage"] : 1,
    clean_hud: typeof parsed["clean_hud"] === "boolean" ? parsed["clean_hud"] : false,
    world_pins: Array.isArray(parsed["world_pins"])
      ? (parsed["world_pins"] as readonly WorldPinSnapshot[])
      : [],
    floating_popups: Array.isArray(parsed["floating_popups"])
      ? (parsed["floating_popups"] as readonly FloatingPopupSnapshot[])
      : [],
    hovering_interactive:
      typeof parsed["hovering_interactive"] === "boolean" ? parsed["hovering_interactive"] : false,
    beacon_pin: parseBeaconOverlay(parsed["beacon_pin"]),
    owner_badges: ownerBadges,
    hover_tag: parseHoverTagOverlay(parsed["hover_tag"]),
    merge_hints: mergeHints,
    synergy_links: synergyLinks,
    preview_screen_pos:
      Array.isArray(parsed["preview_screen_pos"]) &&
      parsed["preview_screen_pos"].length === 2 &&
      isFiniteNumber(parsed["preview_screen_pos"][0]) &&
      isFiniteNumber(parsed["preview_screen_pos"][1])
        ? ([parsed["preview_screen_pos"][0], parsed["preview_screen_pos"][1]] as const)
        : null,
  };
}
