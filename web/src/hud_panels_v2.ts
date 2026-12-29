import { lagePerksList, renderLageBadgeHtml } from "./empire_ui.js";
import {
  escapeHtml,
  formatBuildingAddress,
  formatCompactEur,
  formatCourtAddress,
  formatEur,
  formatPct,
  formatSignedEur,
  getCopy,
  humanizeCode,
  lookupClaim,
} from "./i18n.js";
import {
  formatBanterText,
  getDilemma,
  getSatire,
  renderPortraitHtml,
} from "./i18n_v2.js";
import { factionIcon } from "./icons.js";
import { svgClose, svgCoin, svgGavel, svgScale, svgWrench } from "./icons_v2.js";
import type {
  ActiveDilemmaSnapshot,
  AdvisorBanterSnapshot,
  AuctionSnapshot,
  CourtCaseSnapshot,
  CourtRound2Action,
  FactionDemandSnapshot,
  HistoryPointSnapshot,
  JudgeQuirk,
  Locale,
} from "./types.js";

export function renderDilemmaModalHtml(
  dilemma: ActiveDilemmaSnapshot,
  cashEur: number,
  locale: Locale,
  locationAddress = "",
): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const adv = sat.advisors[dilemma.advisor];
  const copy = getDilemma(dilemma.id, locale);
  const title = copy?.title ?? humanizeCode(dilemma.id);
  const body = copy?.body ?? "";

  const choices = dilemma.choices
    .slice(0, 3)
    .map((ch, idx) => {
      const choiceCopy = copy?.choices[idx];
      const label = choiceCopy?.label ?? humanizeCode(ch.id);
      const hint = choiceCopy?.hint ?? "";
      const disabled = ch.cost_eur > 0 && cashEur < ch.cost_eur;
      const costPill =
        ch.cost_eur > 0
          ? `<span class="chip-num is-danger tabular">−${escapeHtml(formatCompactEur(ch.cost_eur, locale))}</span>`
          : ch.cost_eur < 0
            ? `<span class="chip-num is-good tabular">+${escapeHtml(formatCompactEur(-ch.cost_eur, locale))}</span>`
            : "";
      const offshorePill =
        ch.offshore_delta !== 0
          ? `<span class="chip-num is-gold tabular">${ch.offshore_delta > 0 ? "+" : "−"}${escapeHtml(formatCompactEur(Math.abs(ch.offshore_delta), locale))} ${escapeHtml(sat.ui.statOffshore)}</span>`
          : "";

      return `
        <button type="button" class="dilemma-choice${disabled ? " is-dim" : ""}" data-action="dilemma-choice" data-index="${ch.index}" ${disabled ? "disabled" : ""}>
          <div class="dilemma-choice-top">
            <span class="dilemma-choice-label">${escapeHtml(label)}</span>
            <div class="dilemma-pills">
              ${costPill}
              ${offshorePill}
            </div>
          </div>
          ${hint.length > 0 ? `<div class="dilemma-choice-hint">${escapeHtml(hint)}</div>` : ""}
        </button>`;
    })
    .join("");

  return `
    <div class="modal-sheet modal-dilemma ui-interactive">
      <div class="dilemma-hero">
        ${renderPortraitHtml(dilemma.advisor, locale, "md")}
        <div class="dilemma-hero-text">
          <div class="dilemma-kicker">${escapeHtml(adv.name)}${locationAddress.length > 0 ? ` · ${escapeHtml(locationAddress)}` : ""} · <span class="modal-cash-pill tabular">${svgCoin()}<strong>${escapeHtml(formatEur(cashEur, locale))}</strong></span></div>
          <h2 class="dilemma-title">${escapeHtml(title)}</h2>
          ${body.length > 0 ? `<p class="dilemma-body">${escapeHtml(body)}</p>` : ""}
        </div>
        <button type="button" class="btn-close-ico" data-action="close-modal" aria-label="${escapeHtml(c.close)}" title="${escapeHtml(c.close)}">${svgClose()}</button>
      </div>
      <div class="modal-body">
        <div class="dilemma-choices">${choices}</div>
      </div>
    </div>`;
}

function courtClaimRole(
  id: string,
  idx: number,
  locale: Locale,
): { readonly icon: string; readonly label: string; readonly cls: string } {
  const de = locale === "de";
  if (id === "eigenbedarf_cousin" || id === "appeal_loophole") {
    return { icon: svgScale(), label: de ? "Recht" : "Legal", cls: "is-legal" };
  }
  if (id === "brandschutz_gutachten") {
    return { icon: svgWrench(), label: de ? "Prüfung" : "Inspect", cls: "is-inspect" };
  }
  if (id === "gutachter_honorar" || id === "appeal_bribe") {
    return { icon: svgCoin(), label: de ? "Bestechung" : "Bribe", cls: "is-bribe" };
  }
  if (id === "settle") {
    return { icon: svgWrench(), label: de ? "Einigung" : "Settle", cls: "is-inspect" };
  }
  if (idx === 0) return { icon: svgScale(), label: de ? "Recht" : "Legal", cls: "is-legal" };
  if (idx === 1) return { icon: svgWrench(), label: de ? "Prüfung" : "Inspect", cls: "is-inspect" };
  return { icon: svgCoin(), label: de ? "Bestechung" : "Bribe", cls: "is-bribe" };
}

function courtOddsTone(winPct: number): string {
  if (winPct >= 85) return "is-sage";
  if (winPct >= 70) return "is-gold";
  return "is-amber";
}

function renderCourtOddsBarHtml(winPct: number): string {
  const clamped = Math.max(0, Math.min(100, Math.round(winPct)));
  return `<div class="court-odds-track" aria-hidden="true"><span class="court-odds-fill ${courtOddsTone(clamped)}" style="width:${clamped}%"></span></div>`;
}

function renderJudgeQuirkHtml(quirk: JudgeQuirk | undefined, locale: Locale): string {
  const q: JudgeQuirk = quirk ?? "charlottenburg_landlord";
  const de = locale === "de";
  let icon: string;
  let text: string;
  let tone: string;
  switch (q) {
    case "charlottenburg_landlord":
      icon = svgScale();
      text = de
        ? "Besitzt 3 Wohnungen in Charlottenburg · +10% Recht"
        : "Owns 3 flats in Charlottenburg · +10% Legal";
      tone = "is-legal";
      break;
    case "fire_code_stickler":
      icon = svgWrench();
      text = de
        ? "Brandschutz-Fanatikerin · +10% Prüfung"
        : "Fire-code stickler · +10% Inspect";
      tone = "is-inspect";
      break;
    case "symposium_fan":
      icon = svgCoin();
      text = de
        ? "Liebt Architektur-Symposien · +6% Bestechung"
        : "Loves architectural symposia · +6% Bribe";
      tone = "is-bribe";
      break;
    case "cargo_bike_activist":
      icon = svgGavel(false);
      text = de
        ? "Lastenrad-Aktivistin · Strenge Richterin"
        : "Cargo-bike activist · Tougher court";
      tone = "is-tough";
      break;
  }
  return `<div class="court-quirk-tag ${tone}" data-judge-quirk="${q}">${icon}<span>${escapeHtml(text)}</span></div>`;
}

export function renderCourtModalV2Html(
  court: CourtCaseSnapshot,
  cashEur: number,
  locale: Locale,
): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const de = locale === "de";
  const isRound2 = court.round >= 2;

  const address = formatCourtAddress(court.building_id, court.building_label);
  const quirkTagHtml = renderJudgeQuirkHtml(court.judge_quirk, locale);

  if (!isRound2) {
    const cousinUsed = Math.max(0, Math.round(court.cousin_claims_used ?? 0));
    const choices = court.claims
      .slice(0, 3)
      .map((claim, idx) => {
        const copy = lookupClaim(claim.id, locale);
        const disabled = cashEur < claim.cost_eur;
        const winPct = Math.max(0, Math.min(100, Math.round(claim.win_pct)));
        const role = courtClaimRole(claim.id, idx, locale);
        const modChip =
          claim.id === "eigenbedarf_cousin" && cousinUsed > 0
            ? `<span class="court-mod-chip is-danger tabular">${escapeHtml(`Cousin #${cousinUsed + 1} · −${cousinUsed * 12}%`)}</span>`
            : claim.id === "brandschutz_gutachten" && court.hazard_bonus_active === true
              ? `<span class="court-mod-chip is-good tabular">${escapeHtml(de ? "Marode · +10%" : "Neglected · +10%")}</span>`
              : "";
        return `
          <button type="button" class="court-choice${disabled ? " is-dim" : ""}" data-action="court-choice" data-index="${idx}" ${disabled ? "disabled" : ""}>
            <div class="court-choice-head">
              <div class="court-choice-title-wrap">
                <span class="court-role-chip ${role.cls}">${role.icon}<span>${escapeHtml(role.label)}</span></span>
                <span class="court-choice-title">${escapeHtml(copy.title)}</span>
                ${modChip}
              </div>
              <span class="court-choice-cost tabular">${escapeHtml(formatEur(claim.cost_eur, locale))}</span>
            </div>
            ${copy.pitch.length > 0 ? `<p class="court-choice-pitch">${escapeHtml(copy.pitch)}</p>` : ""}
            ${renderCourtOddsBarHtml(winPct)}
            <div class="court-choice-meta tabular">
              <span class="court-odds-lbl ${courtOddsTone(winPct)}">${escapeHtml(c.court.winChance)} ${winPct}%</span>
              <span class="${claim.scandal_delta > 0 ? "meta-danger" : "meta-muted"}">${escapeHtml(c.court.scandalImpact)} ${claim.scandal_delta >= 0 ? "+" : ""}${Math.round(claim.scandal_delta)}%</span>
            </div>
          </button>`;
      })
      .join("");

    return `
      <div class="modal-sheet modal-court ui-interactive">
        <div class="court-hero">
          ${renderPortraitHtml("streng", locale, "md")}
          <div class="court-hero-text">
            <div class="court-kicker">${escapeHtml(c.court.title)} · ${escapeHtml(sat.ui.round1)} · <span class="modal-cash-pill tabular">${svgCoin()}<strong>${escapeHtml(formatEur(cashEur, locale))}</strong></span></div>
            <h2 class="modal-title">${svgGavel(true)} ${escapeHtml(address)}</h2>
            <p class="court-stakes">${escapeHtml(sat.ui.courtStakes)}</p>
            ${quirkTagHtml}
          </div>
          <button type="button" class="btn-close-ico" data-action="close-modal" aria-label="${escapeHtml(c.close)}" title="${escapeHtml(c.close)}">${svgClose()}</button>
        </div>
        <div class="modal-body">
          <div class="court-list">${choices}</div>
        </div>
      </div>`;
  }

  const rebKey = court.rebuttal_key ?? "rebuttal_cousin_dog";
  const rebuttalText =
    sat.rebuttals[rebKey] ??
    sat.rebuttals["rebuttal_cousin_dog"] ??
    humanizeCode(rebKey);

  const loopholeCost = Math.round((court.appeal_bribe_cost * 4_500) / 10_000);
  const loopholeWin = court.appeal_win_pct > 25 ? court.appeal_win_pct - 18 : 20;
  const actions: readonly {
    readonly id: CourtRound2Action;
    readonly cost: number;
    readonly winPct: number;
    readonly scandalText: string;
    readonly scandalTone: string;
  }[] = [
    {
      id: "appeal_bribe",
      cost: court.appeal_bribe_cost,
      winPct: Math.max(0, Math.min(100, Math.round(court.appeal_win_pct))),
      scandalText: `${c.court.scandalImpact} +9%`,
      scandalTone: "meta-danger",
    },
    {
      id: "appeal_loophole",
      cost: loopholeCost,
      winPct: Math.max(0, Math.min(100, Math.round(loopholeWin))),
      scandalText: `${c.court.scandalImpact} +2%`,
      scandalTone: "meta-muted",
    },
    {
      id: "settle",
      cost: court.settle_cost,
      winPct: 100,
      scandalText: `${c.court.scandalImpact} −2%`,
      scandalTone: "meta-good",
    },
  ];

  return `
    <div class="modal-sheet modal-court is-round2 ui-interactive">
      <div class="court-hero">
        ${renderPortraitHtml("baerbel", locale, "md")}
        <div class="court-hero-text">
          <div class="court-kicker">${escapeHtml(sat.ui.round2)} · ${escapeHtml(sat.ui.rebuttalBy)}</div>
          <h2 class="modal-title">${svgGavel(true)} ${escapeHtml(address)}</h2>
          <p class="court-stakes">${escapeHtml(sat.ui.courtStakes)}</p>
          ${quirkTagHtml}
          <blockquote class="court-rebuttal">${escapeHtml(rebuttalText)}</blockquote>
        </div>
        <button type="button" class="btn-close-ico" data-action="close-modal" aria-label="${escapeHtml(c.close)}" title="${escapeHtml(c.close)}">${svgClose()}</button>
      </div>
      <div class="modal-body">
        <div class="court-list">
          ${actions
            .map((a, idx) => {
              const copy = sat.courtRound2[a.id];
              const disabled = a.cost > 0 && cashEur < a.cost;
              const role = courtClaimRole(a.id, idx, locale);
              return `
                <button type="button" class="court-choice${disabled ? " is-dim" : ""}" data-action="court-round2" data-r2="${a.id}" ${disabled ? "disabled" : ""}>
                  <div class="court-choice-head">
                    <div class="court-choice-title-wrap">
                      <span class="court-role-chip ${role.cls}">${role.icon}<span>${escapeHtml(role.label)}</span></span>
                      <span class="court-choice-title">${escapeHtml(copy.title)}</span>
                    </div>
                    <span class="court-choice-cost tabular">${escapeHtml(formatEur(a.cost, locale))}</span>
                  </div>
                  <p class="court-choice-pitch">${escapeHtml(copy.pitch)}</p>
                  ${renderCourtOddsBarHtml(a.winPct)}
                  <div class="court-choice-meta tabular">
                    <span class="court-odds-lbl ${courtOddsTone(a.winPct)}">${escapeHtml(c.court.winChance)} ${a.winPct}%</span>
                    <span class="${a.scandalTone}">${escapeHtml(a.scandalText)}</span>
                  </div>
                </button>`;
            })
            .join("")}
        </div>
      </div>
    </div>`;
}

export function renderDemandCardHtml(
  demand: FactionDemandSnapshot,
  locale: Locale,
): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const f = c.factions[demand.faction];
  const pct = Math.max(0, Math.min(100, demand.progress_pct));
  const targetText =
    sat.demandTargets[demand.target_label] ??
    sat.demandTargets[demand.id] ??
    (demand.target_label.includes(" ") ? demand.target_label : humanizeCode(demand.target_label));
  return `
    <div class="empire-card demand-card">
      <div class="empire-card-head">
        <span class="demand-kicker">${factionIcon(demand.faction)} ${escapeHtml(f.name)}</span>
        <span class="chip-num is-good tabular">+${escapeHtml(formatCompactEur(demand.reward_eur, locale))}</span>
        <span class="tabular empire-cost">${escapeHtml(sat.ui.dilemmaExpires(demand.months_left))}</span>
      </div>
      <div class="demand-target">${escapeHtml(targetText)}</div>
      <div class="meter-track"><div class="meter-fill is-warn" style="width:${pct.toFixed(1)}%"></div></div>
      <span class="sr-only">${escapeHtml(formatPct(pct))}</span>
    </div>`;
}

function buildPolyline(values: readonly number[], width: number, height: number): string {
  if (values.length === 0) return "";
  if (values.length === 1) {
    return `0,${(height / 2).toFixed(1)} ${width.toFixed(1)},${(height / 2).toFixed(1)}`;
  }
  let min = values[0] ?? 0;
  let max = values[0] ?? 0;
  for (const v of values) {
    if (v < min) min = v;
    if (v > max) max = v;
  }
  const span = Math.max(1e-3, max - min);
  const padY = 4;
  const innerH = height - padY * 2;
  return values
    .map((v, i) => {
      const x = (i / (values.length - 1)) * width;
      const y = padY + innerH * (1 - (v - min) / span);
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(" ");
}

export function renderSingleSparklineHtml(
  history: readonly HistoryPointSnapshot[],
  locale: Locale,
  liveNetEur?: number,
): string {
  if (history.length < 2) return "";
  const sat = getSatire(locale);
  const netVals = history.map((h) => h.net_eur);
  const last = history[history.length - 1]!;
  const displayNet = liveNetEur !== undefined ? liveNetEur : last.net_eur;
  const stroke = displayNet >= 0 ? "#4d7c5d" : "#c23b2b";
  const pts = buildPolyline(netVals, 320, 44);
  return `
    <div class="empire-card spark-single">
      <div class="empire-card-head">
        <strong>${escapeHtml(sat.ui.sparkNet)}</strong>
        <span class="spark-caption">${escapeHtml(sat.ui.sparkRange)}</span>
        <strong class="tabular empire-cost ${displayNet >= 0 ? "meta-good" : "meta-danger"}">${escapeHtml(formatSignedEur(displayNet, locale))}</strong>
      </div>
      <svg class="spark-svg" viewBox="0 0 320 44" preserveAspectRatio="none" aria-hidden="true">
        <polyline fill="none" stroke="${stroke}" stroke-width="2.4" stroke-linejoin="round" stroke-linecap="round" points="${pts}" />
      </svg>
    </div>`;
}

export { renderBankCreditCardHtml, renderMarketCycleStripHtml } from "./hud_depth.js";

/** Crisp, tactile Zwangsversteigerung (Live Auction) mini-modal (#86). */
export function renderAuctionModalHtml(
  auction: AuctionSnapshot,
  cashEur: number,
  locale: Locale,
): string {
  const c = getCopy(locale);
  const de = locale === "de";
  const kicker = de ? "Zwangsversteigerung" : "Foreclosure Auction";
  const addr =
    auction.building_label.includes("(")
      ? formatCourtAddress(auction.building_id, auction.building_label)
      : formatBuildingAddress(auction.building_id, auction.x, auction.z, auction.building_label);
  const step = Math.max(500, auction.min_increment_eur);
  const nextBid = auction.next_bid_eur > 0 ? auction.next_bid_eur : auction.current_bid_eur + step;
  const canBid = !auction.player_leading && cashEur >= nextBid;
  const pct = Math.max(10, Math.min(100, (auction.rounds_left / 6) * 100));
  const bidLabel = auction.player_leading
    ? de
      ? "Du führst"
      : "Leading"
    : de
      ? `Bieten +${formatCompactEur(step, locale)}`
      : `Bid +${formatCompactEur(step, locale)}`;
  const passLabel = de ? "Passen" : "Pass";
  const leaderText = auction.player_leading
    ? de
      ? "Höchstgebot: Du"
      : "High bid: You"
    : de
      ? "Höchstgebot: ImmoRex AG"
      : "High bid: ImmoRex AG";
  const timeText = de ? `${auction.months_left} Mo` : `${auction.months_left} mo`;

  return `
    <div class="modal-sheet modal-auction ui-interactive">
      <div class="modal-header auction-header">
        <div class="modal-title-line">
          <span class="auction-kicker">${svgGavel(true)} ${escapeHtml(kicker)}</span>
          <span class="modal-cash-pill tabular" title="${escapeHtml(de ? "Dein Bargeld" : "Your cash")}">${svgCoin()}<strong>${escapeHtml(formatEur(cashEur, locale))}</strong></span>
        </div>
        <button type="button" class="btn-close-ico" data-action="close-modal" aria-label="${escapeHtml(c.close)}" title="${escapeHtml(c.close)}">${svgClose()}</button>
      </div>
      <div class="modal-body auction-body">
        <div class="auction-addr-row">
          <h2 class="auction-addr">${escapeHtml(addr)}</h2>
          <button type="button" class="btn-secondary auction-map-btn" data-action="focus-auction" data-x="${auction.x}" data-z="${auction.z}" title="${escapeHtml(de ? "Haus auf der Karte zeigen" : "Show house on the 3D map")}">${escapeHtml(de ? "Auf Karte" : "Show on Map")}</button>
        </div>
        ${(() => {
          const kindInfo = c.buildings[auction.building_kind ?? "altbau"] ?? c.buildings.altbau;
          const units = auction.units ?? 8;
          const unitsTxt = de ? `${units} Whg.` : `${units} flats`;
          const mktVal = auction.market_value_eur ?? 0;
          const estRent = auction.est_monthly_rent_eur ?? 0;
          const maxSqm = Math.round(auction.willingness_eur_sqm ?? 16);
          const perks = lagePerksList(auction.lage_flags ?? 0, locale);
          const dealPct = mktVal > 0 ? Math.round(((mktVal - nextBid) / mktVal) * 100) : 0;
          const dealBadge =
            mktVal > 0
              ? dealPct > 3
                ? `<span class="auction-deal is-good tabular">−${dealPct}%</span>`
                : dealPct < -3
                  ? `<span class="auction-deal is-danger tabular">+${Math.abs(dealPct)}%</span>`
                  : ""
              : "";
          return `
            <div class="auction-dossier">
              <div class="auction-dossier-top">
                <strong>${escapeHtml(kindInfo.name)} · ${escapeHtml(unitsTxt)}</strong>
                ${auction.luxury === true ? `<span class="chip-num is-gold">${escapeHtml(c.inspector.renovated)}</span>` : ""}
                ${renderLageBadgeHtml(auction.lage, auction.lage_flags, locale)}
              </div>
              ${perks.length > 0 ? `<div class="auction-perks">${perks.map((p) => `<span class="lage-perk-tag">${escapeHtml(p)}</span>`).join("")}</div>` : ""}
              <div class="auction-val-strip tabular">
                <div><span>${escapeHtml(de ? "Marktwert" : "Market Value")}</span><strong>${escapeHtml(mktVal > 0 ? formatCompactEur(mktVal, locale) : "—")} ${dealBadge}</strong></div>
                <div><span>${escapeHtml(de ? "Miete (ca.)" : "Est. Rent")}</span><strong class="meta-good">${escapeHtml(estRent > 0 ? `${formatCompactEur(estRent, locale)}/m` : "—")}</strong></div>
                <div><span>${escapeHtml(de ? "Max. Miete" : "Max Rent")}</span><strong>€${maxSqm}/m²</strong></div>
              </div>
            </div>`;
        })()}
        <div class="auction-duel">
          <div class="auction-side${!auction.player_leading ? " is-leading" : ""}">
            ${renderPortraitHtml("quadratmeter", locale, "sm")}
            <span>ImmoRex</span>
          </div>
          <span class="auction-vs">VS</span>
          <div class="auction-side${auction.player_leading ? " is-leading" : ""}">
            ${renderPortraitHtml("hebel", locale, "sm")}
            <span>${escapeHtml(de ? "Du" : "You")}</span>
          </div>
        </div>
        <div class="auction-price-box tabular">
          <strong class="auction-bid">${escapeHtml(formatEur(auction.current_bid_eur, locale))}</strong>
          <span class="auction-leader">${escapeHtml(leaderText)}</span>
        </div>
        <div class="auction-timer-row">
          <div class="meter-track"><div class="meter-fill is-warn" style="width:${pct.toFixed(1)}%"></div></div>
          <span class="tabular auction-time">${escapeHtml(timeText)}</span>
        </div>
        <div class="auction-actions">
          <button type="button" class="btn-primary auction-bid-btn" data-action="auction-bid" ${canBid ? "" : "disabled"}>${svgGavel(false)}<span>${escapeHtml(bidLabel)}</span></button>
          <button type="button" class="btn-secondary auction-pass-btn" data-action="auction-pass">${escapeHtml(passLabel)}</button>
        </div>
      </div>
    </div>`;
}

export function renderBanterHtml(banter: AdvisorBanterSnapshot, locale: Locale): string {
  const c = getCopy(locale);
  const sat = getSatire(locale);
  const adv = sat.advisors[banter.advisor];
  const text = formatBanterText(banter.key, banter.param_i64, banter.param_str, locale);
  return `
    <div class="banter-card ui-interactive">
      ${renderPortraitHtml(banter.advisor, locale, "sm")}
      <div class="banter-body">
        <div class="banter-name">${escapeHtml(adv.name)}</div>
        <p class="banter-text">${escapeHtml(text)}</p>
      </div>
      <button type="button" class="btn-close-ico banter-close" data-action="dismiss-banter" aria-label="${escapeHtml(c.close)}" title="${escapeHtml(c.close)}">${svgClose()}</button>
    </div>`;
}
