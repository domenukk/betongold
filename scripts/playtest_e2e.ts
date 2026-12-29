import type { ChildProcess } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  attachErrorCollectors,
  CdpClient,
  clickSelector,
  fetchJson,
  getSummary,
  parseArgs,
  runMobileViewportCheck,
  sleep,
  startChrome,
  startServer,
  terminateChild,
  TICKS_PER_MONTH,
  verifyPolizeiwacheProtestBanner,
  waitForCondition,
  type CheckResult,
} from "./playtest_helpers.js";

async function main(): Promise<void> {
  const opts = parseArgs(process.argv.slice(2));
  if (!existsSync(opts.chromeBin)) {
    throw new Error(`Chrome binary not found at ${opts.chromeBin}`);
  }
  if (!existsSync(join(opts.dir, "index.html"))) {
    throw new Error(`Built bundle not found at ${opts.dir}`);
  }
  mkdirSync(opts.outDir, { recursive: true });
  const profileDir = mkdtempSync(join(tmpdir(), "betongold-playtest-"));

  const server = await startServer(opts.dir);
  let chrome: { readonly proc: ChildProcess; readonly debugPort: number } | null = null;
  const checks: CheckResult[] = [];
  const screenshots: string[] = [];
  const consoleErrors: string[] = [];
  const pageErrors: string[] = [];
  const httpErrors: string[] = [];

  const record = (name: string, ok: boolean, detail: string): void => {
    checks.push({ name, ok, detail });
  };

  try {
    chrome = await startChrome(opts.chromeBin, profileDir);
    const targetRes = (await fetchJson(
      `http://127.0.0.1:${chrome.debugPort}/json/new?about:blank`,
      "PUT",
    )) as { readonly id?: string; readonly webSocketDebuggerUrl?: string };
    if (typeof targetRes.webSocketDebuggerUrl !== "string") {
      throw new Error("Could not open Chrome target");
    }

    const cdp = await CdpClient.connect(targetRes.webSocketDebuggerUrl);
    try {
      await cdp.send("Page.enable");
      await cdp.send("Runtime.enable");
      await cdp.send("Network.enable");
      await cdp.send("Emulation.setDeviceMetricsOverride", {
        width: 1280,
        height: 720,
        deviceScaleFactor: 1,
        mobile: false,
      });

      attachErrorCollectors(cdp, consoleErrors, pageErrors, httpErrors);

      const baseUrl = `http://127.0.0.1:${server.port}/`;
      await cdp.send("Page.navigate", { url: `${baseUrl}?renderer=webgl2` });

      const ready = await waitForCondition(
        cdp,
        `window.__BETONGOLD__?.ready && !window.__BETONGOLD__?.curtainActive`,
        opts.timeoutMs,
      );
      record("boot_ready", ready, ready ? "webgl2 ready" : "timed out waiting for ready");
      if (!ready) throw new Error("App failed to boot");

      await sleep(300);
      const snapShot = async (name: string): Promise<void> => {
        const p = join(opts.outDir, name);
        await cdp.screenshot(p);
        screenshots.push(p);
      };

      const foundTextClose: string[] = [];
      const checkNoTextClose = async (label: string): Promise<void> => {
        const n = await cdp.evalValue(`document.querySelectorAll(".btn-close-text").length`);
        if (typeof n === "number" && n > 0) foundTextClose.push(`${label}:${n}`);
      };

      // 0. Title screen (verify clean hero portrait, 4 playstyles, and Customize Run drawer with persona studio)
      await waitForCondition(
        cdp,
        `document.querySelector(".title-overlay .title-hero .persona-svg") instanceof SVGSVGElement`,
        6_000,
      );
      await clickSelector(cdp, '[data-action="toggle-title-options"]');
      await sleep(80);
      const dupArchInOptions = (await cdp.evalValue(
        `document.querySelectorAll(".title-options-drawer .arch-card").length`,
      )) as number;
      const presetPillCount = (await cdp.evalValue(
        `document.querySelectorAll(".persona-preset-pill").length`,
      )) as number;
      await clickSelector(cdp, '[data-action="select-persona-preset"][data-preset="mila"]');
      await sleep(60);
      const personaAfterClick = await cdp.evalValue(`document.querySelector(".title-character-name")?.textContent?.trim() ?? ""`);
      await clickSelector(cdp, '[data-action="toggle-persona-editor"]');
      await sleep(60);
      const hasPersonaInput = await cdp.evalValue(`document.getElementById("persona-name-input") instanceof HTMLInputElement`);
      await clickSelector(cdp, '[data-action="toggle-persona-editor"]');
      await clickSelector(cdp, '[data-action="select-persona-preset"][data-preset="justus"]');
      await sleep(60);
      await clickSelector(cdp, '[data-action="toggle-title-options"]');
      await sleep(80);
      const titleSum = await getSummary(cdp);
      const titleAccents = (await cdp.evalValue(`(() => {
        const svg = document.querySelector(".title-overlay .title-hero .persona-svg");
        return {
          hasLoopStrip: document.querySelector(".title-loop-strip") !== null,
          hasTrophyBtn: document.querySelector(".title-trophy-btn") !== null,
          personaCount: document.querySelectorAll(".title-persona-strip .title-persona-chip").length,
          hasPersonaPerk: ((document.querySelector(".title-persona-perk")?.textContent ?? "").trim().length > 0),
          portraitLoaded: svg instanceof SVGSVGElement,
        };
      })()`)) as {
        readonly hasLoopStrip: boolean; readonly hasTrophyBtn: boolean; readonly personaCount: number;
        readonly hasPersonaPerk: boolean; readonly portraitLoaded: boolean;
      };
      await checkNoTextClose("title");
      record(
        "title_clean",
        titleSum !== null && titleSum.phase === "title" && titleSum.unlabeledButtons.length === 0 &&
          titleSum.maxDilemmaWords <= 16 && !titleSum.tickerVisible && titleAccents.hasLoopStrip &&
          titleAccents.hasTrophyBtn && titleAccents.personaCount === 4 && presetPillCount === 6 &&
          titleAccents.hasPersonaPerk && dupArchInOptions === 0 && titleAccents.portraitLoaded &&
          personaAfterClick === "DJ Kaution" && hasPersonaInput === true,
        JSON.stringify({ ...titleSum, ...titleAccents, presetPillCount, dupArchInOptions, personaAfterClick, hasPersonaInput }),
      );
      await snapShot("01_title.png");

      // 1. Click PLAY & verify 12-month idle safety (zero commands)
      const clickedPlay = await clickSelector(cdp, '[data-action="start-game"]');
      const enteredPlay =
        clickedPlay &&
        (await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.phase === "playing"`,
          10_000,
        ));
      record("play_started", enteredPlay, clickedPlay ? "clicked PLAY" : "PLAY button missing");

      if (enteredPlay) {
        // Verify 3-beat intro overlay appears on first run, steps forward/back (incl. Arrow keys & step 3), and finishes cleanly
        const introShown = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.isIntroOpen?.() === true && document.querySelector('#intro-overlay:not(.is-hidden) [data-intro-step="0"]') !== null`,
          6_000,
        );
        await sleep(180);
        const introUnlabeled = (await getSummary(cdp))?.unlabeledButtons ?? [];
        const nestedDialogs = (await cdp.evalValue(`document.querySelectorAll('[role="dialog"] [role="dialog"]').length`)) as number;
        if (introShown) await snapShot("01b_intro.png");
        const clickedNext = introShown && (await clickSelector(cdp, '[data-action="intro-next"]'));
        const step1Shown =
          clickedNext &&
          (await waitForCondition(
            cdp,
            `document.querySelector('#intro-overlay [data-intro-step="1"]') !== null`,
            4_000,
          ));
        await sleep(160);
        if (step1Shown) await snapShot("01c_intro_step2.png");
        // Click explicit ← Back icon button -> step 0, then Next -> step 1
        const clickedPrev = step1Shown && (await clickSelector(cdp, '[data-action="intro-prev"]'));
        const backTo0 =
          clickedPrev &&
          (await waitForCondition(
            cdp,
            `document.querySelector('#intro-overlay [data-intro-step="0"]') !== null`,
            4_000,
          ));
        if (backTo0) {
          await clickSelector(cdp, '[data-action="intro-next"]');
          await waitForCondition(cdp, `document.querySelector('#intro-overlay [data-intro-step="1"]') !== null`, 4_000);
        }
        // ArrowRight -> step 2 (Slide 3: Crush Protests. Own Berlin.)
        await cdp.pressKey("ArrowRight", "ArrowRight", 39);
        const step2Shown = await waitForCondition(
          cdp,
          `document.querySelector('#intro-overlay [data-intro-step="2"]') !== null`,
          4_000,
        );
        await sleep(160);
        if (step2Shown) await snapShot("01d_intro_step3.png");
        // ArrowLeft -> back to step 1, ArrowRight -> step 2, then finish via Start Playing button
        await cdp.pressKey("ArrowLeft", "ArrowLeft", 37);
        const backTo1 = await waitForCondition(
          cdp,
          `document.querySelector('#intro-overlay [data-intro-step="1"]') !== null`,
          4_000,
        );
        await cdp.pressKey("ArrowRight", "ArrowRight", 39);
        await waitForCondition(cdp, `document.querySelector('#intro-overlay [data-intro-step="2"]') !== null`, 4_000);
        const clickedFinish = await clickSelector(cdp, '[data-action="intro-next"]');
        const introClosed =
          clickedFinish &&
          (await waitForCondition(
            cdp,
            `window.__BETONGOLD__?.isIntroOpen?.() === false && window.__BETONGOLD__?.lastSnapshot?.speed === 1`,
            6_000,
          ));
        record(
          "intro_overlay_shown_and_steps",
          introShown && step1Shown && backTo0 && step2Shown && backTo1 && introClosed && nestedDialogs === 0 && introUnlabeled.length === 0,
          JSON.stringify({ introShown, step1Shown, backTo0, step2Shown, backTo1, introClosed, nestedDialogs, introUnlabeled }),
        );

        await waitForCondition(
          cdp,
          `(window.__BETONGOLD__?.lastOverlay?.owner_badges?.length ?? 0) >= 1 && Boolean(window.__BETONGOLD__?.lastOverlay?.beacon_pin?.visible)`,
          8_000,
        );
        await sleep(300);
        const startSum = await getSummary(cdp);
        const s1Overlays = (await cdp.evalValue(`(() => {
          const ov = window.__BETONGOLD__?.lastOverlay;
          const beaconEl = document.querySelector(".beacon-pin");
          const badgeEls = document.querySelectorAll(".owner-badge");
          const vignette = document.getElementById("stage1-vignette")?.classList.contains("is-active") ?? false;
          return {
            beaconVisible: Boolean(ov?.beacon_pin?.visible) && beaconEl !== null,
            beaconKind: ov?.beacon_pin?.kind ?? null,
            ownerCount: ov?.owner_badges?.length ?? 0,
            ownerDomCount: badgeEls.length,
            vignette,
          };
        })()`)) as {
          readonly beaconVisible: boolean;
          readonly beaconKind: string | null;
          readonly ownerCount: number;
          readonly ownerDomCount: number;
          readonly vignette: boolean;
        };
        const tutState = (await cdp.evalValue(`(() => ({
          step: window.__BETONGOLD__?.getTutorialStep?.() ?? null,
          visible: document.querySelector('#tutorial-coach:not(.is-hidden) [data-tutorial-step="tap_house"]') !== null,
        }))()`)) as { readonly step: string | null; readonly visible: boolean };
        record(
          "tutorial_coach_visible",
          tutState.step === "tap_house" && tutState.visible,
          JSON.stringify(tutState),
        );
        await checkNoTextClose("stage1");
        record(
          "stage1_initial",
          startSum !== null &&
            startSum.stage === 1 &&
            startSum.visibleDockButtons.length === 0 &&
            !startSum.minimapVisible &&
            !startSum.tickerVisible &&
            startSum.playerBuildings === 1 &&
            startSum.unlabeledButtons.length === 0,
          JSON.stringify(startSum),
        );
        record(
          "stage1_overlays_beacon_and_badge",
          s1Overlays.beaconVisible &&
            s1Overlays.beaconKind === "your_house" &&
            s1Overlays.ownerCount === 1 &&
            s1Overlays.ownerDomCount === 1 &&
            s1Overlays.vignette,
          JSON.stringify(s1Overlays),
        );
        await snapShot("02_stage1_start.png");

        // Open Icon Guide legend popover -> screenshot -> close
        const clickedLegend = await clickSelector(cdp, '[data-action="toggle-legend"]');
        await sleep(140);
        const legendState = (await cdp.evalValue(`(() => {
          const el = document.getElementById("legend-popover");
          return {
            visible: el !== null && !el.classList.contains("is-hidden"),
            items: el ? el.querySelectorAll(".legend-item").length : 0,
            unlabeled: window.__BETONGOLD__?.getUiSummary()?.unlabeledButtons ?? [],
          };
        })()`)) as { readonly visible: boolean; readonly items: number; readonly unlabeled: readonly string[] };
        await checkNoTextClose("legend");
        if (legendState.visible) await snapShot("02c_legend.png");
        await clickSelector(cdp, '[data-action="close-legend"]');
        await sleep(100);
        const legendClosed = await cdp.evalValue(
          `document.getElementById("legend-popover")?.classList.contains("is-hidden") ?? false`,
        );
        record(
          "legend_popover_opens",
          clickedLegend && legendState.visible && legendState.items >= 8 && legendState.unlabeled.length === 0 && legendClosed === true,
          JSON.stringify({ clickedLegend, ...legendState, legendClosed }),
        );

        // Click the 1/6 roadmap badge -> assert 6-step popover opens -> Esc closes it
        const clickedRoadmap = await clickSelector(cdp, '[data-action="toggle-roadmap"]');
        await sleep(120);
        const rmOpenState = (await cdp.evalValue(`(() => {
          const el = document.getElementById("roadmap-popover");
          const visible = el !== null && !el.classList.contains("is-hidden");
          const steps = el ? el.querySelectorAll(".roadmap-step").length : 0;
          return { visible, steps };
        })()`)) as { readonly visible: boolean; readonly steps: number };
        if (rmOpenState.visible) {
          await checkNoTextClose("roadmap");
          await snapShot("02b_roadmap.png");
        }
        await cdp.pressKey("Escape", "Escape", 27);
        await sleep(120);
        const rmClosed = await cdp.evalValue(
          `document.getElementById("roadmap-popover")?.classList.contains("is-hidden") ?? false`,
        );
        record(
          "stage1_roadmap_popover",
          clickedRoadmap && rmOpenState.visible && rmOpenState.steps === 6 && rmClosed === true,
          JSON.stringify({ clickedRoadmap, ...rmOpenState, rmClosed }),
        );

        // Step 12 full months doing ZERO commands, waiting for Bevy to drain all ticks
        const startTickRaw = await cdp.evalValue(`window.__BETONGOLD__?.lastSnapshot?.tick ?? 0`);
        const startTick = typeof startTickRaw === "number" ? startTickRaw : 0;
        const targetTick = startTick + 12 * TICKS_PER_MONTH;
        await cdp.evalValue(`window.__BETONGOLD__?.stepTicks(${12 * TICKS_PER_MONTH})`);
        await waitForCondition(
          cdp,
          `(window.__BETONGOLD__?.lastSnapshot?.tick ?? 0) >= ${targetTick}`,
          opts.timeoutMs,
        );
        await sleep(250);
        const idleSum = await getSummary(cdp);
        record(
          "idle_12_months_safe",
          idleSum !== null &&
            idleSum.phase === "playing" &&
            idleSum.cash >= 48_000 &&
            idleSum.playerBuildings === 1 &&
            idleSum.modal === null &&
            idleSum.unlabeledButtons.length === 0,
          JSON.stringify(idleSum),
        );

        // 2. Fresh Stage 1 -> 4+ walkthrough (wait until reset tick lands!)
        await cdp.evalValue(
          `window.__BETONGOLD__?.dispatch({ cmd: "start_game", archetype: "rent_shark", seed: 2027, sandbox: false })`,
        );
        await waitForCondition(
          cdp,
          `(window.__BETONGOLD__?.lastSnapshot?.tick ?? 999999) < 1000 && window.__BETONGOLD__?.lastSnapshot?.unlock_stage === 1 && window.__BETONGOLD__?.lastSnapshot?.player_building_count === 1`,
          15_000,
        );
        await sleep(250);

        // Inspect starter house via REAL CDP click squarely on the roof (sy + 0.035 below owner badge!)
        await waitForCondition(
          cdp,
          `(window.__BETONGOLD__?.lastOverlay?.owner_badges?.length ?? 0) === 1`,
          8_000,
        );
        await sleep(200);
        const starterBadge = (await cdp.evalValue(`(() => {
          const b = window.__BETONGOLD__?.lastOverlay?.owner_badges?.[0];
          return b ? { id: b.id, sx: b.sx, sy: b.sy } : null;
        })()`)) as { readonly id: number; readonly sx: number; readonly sy: number } | null;

        let roofPickOk = false;
        let roofPickDetail = "missing owner_badges[0]";
        if (starterBadge !== null) {
          const clickX = Math.round(starterBadge.sx * 1280);
          const clickY = Math.round((starterBadge.sy + 0.035) * 720);
          const hitElTag = await cdp.evalValue(`(() => {
            const el = document.elementFromPoint(${clickX}, ${clickY});
            return el ? el.tagName + (el.id ? "#" + el.id : "") + (el.className && typeof el.className === "string" ? "." + el.className.split(" ").join(".") : "") : "null";
          })()`);
          await cdp.clickMouse(clickX, clickY);
          const picked = await waitForCondition(
            cdp,
            `window.__BETONGOLD__?.lastSnapshot?.selected?.id === ${starterBadge.id}`,
            5_000,
          );
          const actualSel = await cdp.evalValue(
            `window.__BETONGOLD__?.lastSnapshot?.selected?.id ?? null`,
          );
          roofPickOk = picked && actualSel === starterBadge.id;
          roofPickDetail = JSON.stringify({
            starterId: starterBadge.id,
            clickX,
            clickY,
            hitElTag,
            actualSel,
          });
        }
        record("roof_click_picking", roofPickOk, roofPickDetail);

        // Fallback selection only if roof click failed so subsequent checks still execute
        if (!roofPickOk) {
          await cdp.evalValue(`(() => {
            const api = window.__BETONGOLD__;
            const bid = api?.lastSnapshot?.beacon_building_id;
            if (typeof bid === "number") api.dispatch({ cmd: "select_building", id: bid });
            else api?.dispatch({ cmd: "tile_action", x: 6, z: 6 });
          })()`);
        }
        const selOk = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.selected !== null`,
          5_000,
        );
        await sleep(180);
        const inspCheck = await cdp.evalValue(`(() => {
          const sum = window.__BETONGOLD__?.getUiSummary();
          const hasRentBtn = document.querySelectorAll('[data-action="rent-tier"]').length >= 3;
          return { unlabeled: sum?.unlabeledButtons?.length ?? -1, hasRentBtn };
        })()`) as { readonly unlabeled: number; readonly hasRentBtn: boolean };
        record(
          "stage1_inspect",
          selOk && inspCheck.hasRentBtn && inspCheck.unlabeled === 0,
          JSON.stringify({ selOk, ...inspCheck }),
        );
        await checkNoTextClose("inspector");
        await snapShot("03_stage1_inspect.png");

        // Raise rent -> Stage 2
        await clickSelector(cdp, '[data-action="rent-tier"][data-tier="greedy"]');
        const reachedS2 = await waitForCondition(
          cdp,
          `(window.__BETONGOLD__?.lastSnapshot?.unlock_stage ?? 0) >= 2`,
          6_000,
        );
        const firstAchOk = await waitForCondition(
          cdp,
          `(((window.__BETONGOLD__?.getAchievementsMask?.() ?? 0) & 1) === 1)`,
          4_000,
        );
        const achToastVis = await cdp.evalValue(
          `document.querySelector("#achievement-toast:not(.is-hidden) .ach-toast-ribbon") !== null`,
        );
        if (achToastVis === true) {
          await sleep(160);
          await snapShot("03b_achievement.png");
        }
        const achMaskNow = await cdp.evalValue(`window.__BETONGOLD__?.getAchievementsMask?.() ?? 0`);
        record(
          "first_achievement_unlocked",
          firstAchOk,
          JSON.stringify({ firstAchOk, achMaskNow, achToastVis }),
        );
        await sleep(220);
        // Verify hover_tag appears when moving mouse onto the neighbor house roof in Stage 2
        await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "clear_selection" })`);
        await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastOverlay?.beacon_pin?.kind === "buy_neighbor" && Boolean(window.__BETONGOLD__?.lastOverlay?.beacon_pin?.visible)`,
          6_000,
        );
        const s2Beacon = (await cdp.evalValue(`(() => {
          const b = window.__BETONGOLD__?.lastOverlay?.beacon_pin;
          return b && b.visible ? { id: b.building_id, sx: b.sx, sy: b.sy, kind: b.kind } : null;
        })()`)) as { readonly id: number; readonly sx: number; readonly sy: number; readonly kind: string } | null;
        let hoverTagOk = false;
        let hoverTagDetail = "missing stage2 buy_neighbor beacon";
        if (s2Beacon !== null) {
          const hx = Math.round(s2Beacon.sx * 1280);
          const hy = Math.round((s2Beacon.sy + 0.045) * 720);
          await cdp.moveMouse(hx, hy);
          const gotTag = await waitForCondition(
            cdp,
            `Boolean(window.__BETONGOLD__?.lastOverlay?.hover_tag?.visible) && document.querySelector(".hover-tag") !== null`,
            5_000,
          );
          const tagState = await cdp.evalValue(`(() => ({
            tag: window.__BETONGOLD__?.lastOverlay?.hover_tag ?? null,
            cursorInteractive: document.getElementById("betongold-canvas")?.classList.contains("is-interactive") ?? false,
          }))()`);
          hoverTagOk = gotTag;
          hoverTagDetail = JSON.stringify({ hx, hy, tagState });
        }
        record("stage2_hover_tag", hoverTagOk, hoverTagDetail);

        await clickSelector(cdp, '[data-action="toggle-build"]');
        await sleep(180);
        const buildTrayCheck = (await cdp.evalValue(`(() => ({
          hasNeubau: document.querySelector('[data-action="tool"][data-tool="build_neubau"]') !== null,
          hasAltbau: document.querySelector('[data-action="tool"][data-tool="build_altbau"]') !== null,
          hasRoad: document.querySelector('[data-action="tool"][data-tool="build_road"]') !== null,
          hasPark: document.querySelector('[data-action="tool"][data-tool="build_city_park"]') !== null,
          coachHidden: document.getElementById("tutorial-coach")?.classList.contains("is-hidden") === true,
        }))()`)) as { readonly hasNeubau: boolean; readonly hasAltbau: boolean; readonly hasRoad: boolean; readonly hasPark: boolean; readonly coachHidden: boolean };
        const s2Sum = await getSummary(cdp);
        record(
          "stage2_build_unlocked",
          reachedS2 &&
            s2Sum !== null &&
            s2Sum.stage >= 2 &&
            s2Sum.unlabeledButtons.length === 0 &&
            !s2Sum.minimapVisible &&
            buildTrayCheck.hasNeubau &&
            !buildTrayCheck.hasAltbau &&
            !buildTrayCheck.hasRoad &&
            buildTrayCheck.hasPark &&
            buildTrayCheck.coachHidden,
          JSON.stringify({ ...s2Sum, buildTrayCheck }),
        );
        await snapShot("04_stage2_build.png");

        // Verify occupied tile (6,6) emits 0 synergy arcs AND valid empty adjacent grass tile emits >= 1 green +18% synergy arc
        await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "set_tool", tool: "build_city_park" })`);
        await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.active_tool === "build_city_park"`,
          4_000,
        );
        const s2Starter = (await cdp.evalValue(`(() => {
          const b = window.__BETONGOLD__?.lastOverlay?.owner_badges?.[0];
          return b ? { sx: b.sx, sy: b.sy } : null;
        })()`)) as { readonly sx: number; readonly sy: number } | null;
        let occupiedSuppressedOk = false;
        let occupiedDetail: unknown = null;
        let validHoverOk = false;
        let synergyCount = 0;
        let synergyDomCount = 0;
        const moveAndWaitFrame = async (mx: number, my: number): Promise<void> => {
          const f0Raw = await cdp.evalValue(`window.__BETONGOLD__?.lastSnapshot?.frame_count ?? 0`);
          const f0 = typeof f0Raw === "number" ? f0Raw : 0;
          await cdp.moveMouse(mx, my);
          await waitForCondition(
            cdp,
            `(window.__BETONGOLD__?.lastSnapshot?.frame_count ?? 0) >= ${f0 + 2}`,
            3_000,
          );
        };
        if (s2Starter !== null) {
          const roofX = Math.round(s2Starter.sx * 1280);
          const roofY = Math.round((s2Starter.sy + 0.10) * 720);
          // (a) Hover occupied starter house (6,6) squarely on its terracotta roof (below owner badge)
          await moveAndWaitFrame(roofX, roofY);
          const occ = (await cdp.evalValue(`(() => {
            const api = window.__BETONGOLD__;
            const hp = api?.pollForce()?.hover_preview ?? api?.lastSnapshot?.hover_preview ?? null;
            return {
              valid: hp?.valid ?? null,
              x: hp?.x ?? null,
              z: hp?.z ?? null,
              n: api?.lastOverlay?.synergy_links?.length ?? 0,
              dom: document.querySelectorAll("#synergy-svg .syn-arc").length,
            };
          })()`)) as { readonly valid: boolean | null; readonly x: number | null; readonly z: number | null; readonly n: number; readonly dom: number };
          occupiedDetail = occ;
          occupiedSuppressedOk = occ.valid === false && occ.n === 0 && occ.dom === 0;

          // (b) Probe empty nearby grass tiles within CityPark r=3 around starter house for valid placement + >= 1 synergy arc
          const grassProbes: readonly (readonly [number, number])[] = [
            [360, 470], [410, 440], [310, 490], [470, 155], [520, 175],
            [270, 360], [330, 380], [240, 460], [440, 500], [580, 150],
          ];
          for (const [gx, gy] of grassProbes) {
            await moveAndWaitFrame(gx, gy);
            const st = (await cdp.evalValue(`(() => {
              const api = window.__BETONGOLD__;
              const hp = api?.pollForce()?.hover_preview ?? api?.lastSnapshot?.hover_preview ?? null;
              return {
                valid: hp?.valid === true,
                n: api?.lastOverlay?.synergy_links?.length ?? 0,
                dom: document.querySelectorAll("#synergy-svg .syn-arc").length,
              };
            })()`)) as { readonly valid: boolean; readonly n: number; readonly dom: number };
            if (st.valid && st.n > 0 && st.dom > 0) {
              validHoverOk = true;
              synergyCount = st.n;
              synergyDomCount = st.dom;
              break;
            }
          }
        }
        await snapShot("04c_synergy_arcs.png");
        record(
          "stage2_park_synergy_arcs",
          occupiedSuppressedOk && validHoverOk && synergyCount > 0 && synergyDomCount > 0,
          JSON.stringify({ occupiedSuppressedOk, occupiedDetail, validHoverOk, links: synergyCount, dom: synergyDomCount }),
        );
        await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "set_tool", tool: "inspect" })`);
        await sleep(80);

        // Buy neutral Altbau (7,6) (€15k) and build Neubau at (6,5) (€13k) -> Stage 3 with ZERO dead wait!
        await cdp.evalValue(`(() => {
          const api = window.__BETONGOLD__;
          if (!api) return;
          api.dispatch({ cmd: "set_tool", tool: "inspect" });
          api.dispatch({ cmd: "tile_action", x: 7, z: 6 });
        })()`);
        const selNeutral = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.selected?.owner === "neutral"`,
          5_000,
        );
        if (selNeutral) {
          await sleep(120);
          await clickSelector(cdp, '[data-action="buy-neutral"]');
          await waitForCondition(
            cdp,
            `(window.__BETONGOLD__?.lastSnapshot?.player_building_count ?? 0) >= 2`,
            5_000,
          );
          await waitForCondition(
            cdp,
            `(window.__BETONGOLD__?.lastOverlay?.owner_badges?.length ?? 0) === 2`,
            5_000,
          );
        }
        const afterBuyBadges = await cdp.evalValue(
          `window.__BETONGOLD__?.lastOverlay?.owner_badges?.length ?? 0`,
        );
        record("stage2_owner_badges_two", afterBuyBadges === 2, `count=${String(afterBuyBadges)}`);
        await cdp.evalValue(`(() => {
          const api = window.__BETONGOLD__;
          if (!api) return;
          api.dispatch({ cmd: "set_tool", tool: "build_neubau" });
          api.dispatch({ cmd: "tile_action", x: 6, z: 5 });
        })()`);
        const reachedS3 = await waitForCondition(
          cdp,
          `(window.__BETONGOLD__?.lastSnapshot?.unlock_stage ?? 0) >= 3`,
          6_000,
        );
        await sleep(180);
        const preMergeCashRaw = await cdp.evalValue(`window.__BETONGOLD__?.lastSnapshot?.cash_eur ?? 0`);
        const preMergeCash = typeof preMergeCashRaw === "number" ? preMergeCashRaw : 0;
        record(
          "zero_dead_wait_merge_cash",
          preMergeCash >= 12_000,
          `cash=${preMergeCash} (required >= 12000)`,
        );

        // Enter Merge, verify X Cancel exits cleanly back to inspect, then re-enter Merge
        await clickSelector(cdp, '[data-action="tool"][data-tool="merge_block"]');
        await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.active_tool === "merge_block" && document.querySelector('[data-action="cancel-tool"]') !== null`,
          6_000,
        );
        await clickSelector(cdp, '[data-action="cancel-tool"]');
        const exitedMerge = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.active_tool === "inspect"`,
          5_000,
        );
        record("merge_cancel_x_exits", exitedMerge, `exited=${String(exitedMerge)}`);

        await clickSelector(cdp, '[data-action="tool"][data-tool="merge_block"]');
        await waitForCondition(
          cdp,
          `(window.__BETONGOLD__?.lastOverlay?.merge_hints?.length ?? 0) >= 1 && document.querySelectorAll(".merge-hint").length >= 1`,
          6_000,
        );
        await sleep(220);
        const mergeHintCount = await cdp.evalValue(
          `window.__BETONGOLD__?.lastOverlay?.merge_hints?.length ?? 0`,
        );
        const s3Sum = await getSummary(cdp);
        record(
          "stage3_merge_unlocked",
          reachedS3 && s3Sum !== null && s3Sum.stage >= 3 && s3Sum.unlabeledButtons.length === 0,
          JSON.stringify({ mergeHintCount, ...s3Sum }),
        );
        await snapShot("04b_merge_hints.png");

        // Immediately click merge_hint to merge WITHOUT stepping extra months!
        const clickedHint = await clickSelector(cdp, '[data-action="merge-hint"]');
        const reachedS4 =
          clickedHint &&
          (await waitForCondition(
            cdp,
            `(window.__BETONGOLD__?.lastSnapshot?.unlock_stage ?? 0) >= 4 && (window.__BETONGOLD__?.lastSnapshot?.superblock_count ?? 0) >= 1`,
            8_000,
          ));
        const autoExitedMerge = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.active_tool === "inspect"`,
          4_000,
        );
        record(
          "zero_dead_wait_merge_exec",
          reachedS4,
          `clickedHint=${String(clickedHint)} reachedS4=${String(reachedS4)} autoExited=${String(autoExitedMerge)}`,
        );
        // Assert Stage-4 base city grid (no instant blackout!) & auto-selected superblock
        const s4Grid = (await cdp.evalValue(`(() => {
          const api = window.__BETONGOLD__;
          const s = api?.pollForce() ?? api?.lastSnapshot;
          if (!s) return null;
          return {
            stage: s.unlock_stage,
            powerUsed: s.power_used,
            powerCap: s.power_capacity,
            selectedId: s.selected?.id ?? null,
            selectedKind: s.selected?.kind ?? null,
            bannerVisible: !(document.getElementById("stage-banner")?.classList.contains("is-hidden") ?? true),
            bannerText: (document.getElementById("stage-banner")?.textContent ?? "").trim(),
          };
        })()`)) as {
          readonly stage: number;
          readonly powerUsed: number;
          readonly powerCap: number;
          readonly selectedId: number | null;
          readonly selectedKind: string | null;
          readonly bannerVisible: boolean;
          readonly bannerText: string;
        } | null;
        record(
          "stage4_grid_and_autoselect",
          s4Grid !== null &&
            s4Grid.powerCap >= 60 &&
            s4Grid.powerCap >= s4Grid.powerUsed &&
            s4Grid.selectedId !== null,
          JSON.stringify(s4Grid),
        );
        await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "set_tool", tool: "inspect" })`);
        await sleep(220);

        // Select merged superblock, verify courtyard_spec & tenant_group, capture 05_stage3_merged.png
        await cdp.evalValue(`(() => {
          const api = window.__BETONGOLD__;
          if (!api) return;
          const badges = api.lastOverlay?.owner_badges ?? [];
          api.dispatch({ cmd: "tile_action", x: 6, z: 6 });
          if (badges.length > 0 && api.lastSnapshot?.selected?.kind !== "superblock_2x1") {
            api.dispatch({ cmd: "tile_action", x: 6, z: 5 });
          }
        })()`);
        await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.selected?.kind === "superblock_2x1" || window.__BETONGOLD__?.lastSnapshot?.selected?.kind === "superblock_2x2"`,
          5_000,
        );
        await sleep(160);
        await clickSelector(cdp, '[data-action="inspector-tab"][data-tab="upgrades"]');
        await sleep(80);
        await clickSelector(cdp, '[data-action="set-courtyard-spec"][data-spec="garden"]');
        const specOk = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.selected?.courtyard_spec === "garden"`,
          4_000,
        );
        await clickSelector(cdp, '[data-action="set-tenant-group"][data-group="creatives"]');
        const tenantOk = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.selected?.tenant_group === "creatives"`,
          4_000,
        );
        record(
          "v5_courtyard_and_tenant",
          specOk && tenantOk,
          `courtyard_spec=${String(specOk)} tenant_group=${String(tenantOk)}`,
        );
        await clickSelector(cdp, '[data-action="inspector-tab"][data-tab="rent"]');
        await sleep(180);
        await snapShot("05_stage3_merged.png");
        await snapShot("05_stage3_merge.png");

        // Step 2 months gently in Stage 4 so Empire sparkline has history points
        const s4TickRaw = await cdp.evalValue(`window.__BETONGOLD__?.lastSnapshot?.tick ?? 0`);
        const s4Tick = typeof s4TickRaw === "number" ? s4TickRaw : 0;
        await cdp.evalValue(`window.__BETONGOLD__?.stepTicks(${2 * TICKS_PER_MONTH})`);
        await waitForCondition(
          cdp,
          `(window.__BETONGOLD__?.lastSnapshot?.tick ?? 0) >= ${s4Tick + 2 * TICKS_PER_MONTH}`,
          15_000,
        );
        const s4Sum = await getSummary(cdp);
        record(
          "stage4_senate_unlocked",
          reachedS4 &&
            s4Sum !== null &&
            s4Sum.stage >= 4 &&
            s4Sum.minimapVisible &&
            s4Sum.unlabeledButtons.length === 0,
          JSON.stringify(s4Sum),
        );

        // Verify live minimap heatmap strip toggles rent overlay on & off cleanly
        const mmStripCount = (await cdp.evalValue(
          `document.querySelectorAll('#minimap-heat-strip [data-action="set-heatmap"]').length`,
        )) as number;
        await clickSelector(cdp, '#minimap-heat-strip [data-action="set-heatmap"][data-heatmap="rent"]');
        const hmOn = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.heatmap === "rent"`,
          4_000,
        );
        await clickSelector(cdp, '#minimap-heat-strip [data-action="set-heatmap"].is-active');
        const hmOff = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.lastSnapshot?.heatmap === "none"`,
          4_000,
        );
        record(
          "minimap_heatmap_strip",
          mmStripCount === 4 && hmOn && hmOff,
          JSON.stringify({ mmStripCount, hmOn, hmOff }),
        );

        // Set speed 2, open Senat -> verify auto-pause & always-visible Scandal pill
        await clickSelector(cdp, '[data-action="set-speed"][data-speed="2"]');
        await waitForCondition(cdp, `window.__BETONGOLD__?.lastSnapshot?.speed === 2`, 8_000);
        await clickSelector(cdp, '[data-action="toggle-senate"]');
        const senatePaused = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.activeModal === "senate" && window.__BETONGOLD__?.lastSnapshot?.speed === 0`,
          8_000,
        );
        await sleep(180);
        const hasScandalPill =
          (await cdp.evalValue(`document.querySelector(".senate-scandal-pill") !== null`)) === true;
        await checkNoTextClose("senate");
        await snapShot("06_stage4_senate.png");

        // Switch to Cabinet tab, verify 4 advisor portraits + 1-click lobby_faction + bank loan & market strip
        await clickSelector(cdp, '[data-action="senate-tab"][data-tab="empire"]');
        await waitForCondition(
          cdp,
          `(() => {
            const imgs = Array.from(document.querySelectorAll(".cabinet-card .portrait-img"));
            return imgs.length === 4 && imgs.every((i) => i instanceof HTMLImageElement && i.complete && i.naturalWidth > 0);
          })()`,
          6_000,
        );
        await sleep(160);
        const empireUi = (await cdp.evalValue(`(() => ({
          hasBank: document.querySelector(".bank-card") !== null,
          hasMarket: document.querySelector(".market-strip") !== null,
          cabinetCards: document.querySelectorAll(".cabinet-card").length,
          lobbyButtons: document.querySelectorAll('[data-action="lobby-faction"]').length,
          limit: window.__BETONGOLD__?.lastSnapshot?.loan_limit_eur ?? 0,
        }))()`)) as {
          readonly hasBank: boolean;
          readonly hasMarket: boolean;
          readonly cabinetCards: number;
          readonly lobbyButtons: number;
          readonly limit: number;
        };
        const clickedLobby = await clickSelector(cdp, '[data-action="lobby-faction"][data-faction="senate"]:not(:disabled)');
        const lobbyCooldownSet =
          clickedLobby &&
          (await waitForCondition(
            cdp,
            `(window.__BETONGOLD__?.lastSnapshot?.factions?.find((f) => f.id === "senate")?.lobby_cooldown_months ?? 0) > 0`,
            4_000,
          ));
        record(
          "senate_cabinet_portraits_and_lobby",
          hasScandalPill &&
            empireUi.cabinetCards === 4 &&
            empireUi.lobbyButtons === 4 &&
            lobbyCooldownSet,
          JSON.stringify({ hasScandalPill, ...empireUi, clickedLobby, lobbyCooldownSet }),
        );
        let loanTaken = false;
        let loanRepaid = false;
        if (empireUi.limit > 0) {
          const beforeBorrowLabel = (await cdp.evalValue(
            `(document.querySelector('[data-action="take-loan"]')?.textContent ?? "").trim()`,
          )) as string;
          await clickSelector(cdp, '[data-action="take-loan"]:not(:disabled)');
          loanTaken = await waitForCondition(
            cdp,
            `(window.__BETONGOLD__?.lastSnapshot?.loan_balance_eur ?? 0) > 0`,
            4_000,
          );
          await sleep(120);
          const afterBorrowBtn = (await cdp.evalValue(`(() => {
            const btn = document.querySelector('[data-action="take-loan"]');
            const s = window.__BETONGOLD__?.lastSnapshot;
            return {
              text: (btn?.textContent ?? "").trim(),
              disabled: btn instanceof HTMLButtonElement ? btn.disabled : false,
              bal: s?.loan_balance_eur ?? 0,
              lim: s?.loan_limit_eur ?? 0,
            };
          })()`)) as { readonly text: string; readonly disabled: boolean; readonly bal: number; readonly lim: number };
          const maxedOk =
            afterBorrowBtn.bal >= afterBorrowBtn.lim
              ? afterBorrowBtn.disabled &&
                /limit maxed/i.test(afterBorrowBtn.text) &&
                !/50k/i.test(afterBorrowBtn.text)
              : true;
          record(
            "v5_bank_limit_maxed_label",
            loanTaken && maxedOk,
            JSON.stringify({ beforeBorrowLabel, afterBorrowBtn }),
          );
          await snapShot("07_stage4_empire.png");
          await clickSelector(cdp, '[data-action="repay-loan"]:not(:disabled)');
          loanRepaid = await waitForCondition(
            cdp,
            `(window.__BETONGOLD__?.lastSnapshot?.loan_balance_eur ?? -1) === 0`,
            4_000,
          );
        } else {
          await snapShot("07_stage4_empire.png");
        }
        record(
          "v5_bank_loan_and_market",
          empireUi.hasBank && empireUi.hasMarket && loanTaken && loanRepaid,
          JSON.stringify({ ...empireUi, loanTaken, loanRepaid }),
        );

        // Claim first available grant on Grants tab -> Stage 5
        await clickSelector(cdp, '[data-action="senate-tab"][data-tab="grants"]');
        await sleep(120);
        await clickSelector(cdp, '[data-action="claim-subsidy"]:not(:disabled)');
        const reachedS5 = await waitForCondition(
          cdp,
          `(window.__BETONGOLD__?.lastSnapshot?.unlock_stage ?? 0) >= 5`,
          6_000,
        );
        record("stage5_grant_claimed", reachedS5, `stage5=${String(reachedS5)}`);

        // Close Senat -> verify speed restored to 2
        await clickSelector(cdp, '[data-action="close-modal"]');
        const senateResumed = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.activeModal === null && window.__BETONGOLD__?.lastSnapshot?.speed === 2`,
          8_000,
        );
        record(
          "senate_autopause_resume",
          senatePaused && senateResumed,
          `paused=${String(senatePaused)} resumed=${String(senateResumed)}`,
        );

        // Open Trophies modal -> verify >= 1 unlocked -> capture 07b_trophies.png -> close
        await clickSelector(cdp, '[data-action="open-trophies"]');
        const trophiesOpened = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.activeModal === "trophies" && document.querySelector(".modal-trophies") !== null`,
          6_000,
        );
        await sleep(180);
        const trophyState = (await cdp.evalValue(`(() => ({
          unlocked: document.querySelectorAll(".trophy-card.is-unlocked").length,
          total: document.querySelectorAll(".trophy-card").length,
          mask: window.__BETONGOLD__?.getAchievementsMask?.() ?? 0,
          unlabeled: window.__BETONGOLD__?.getUiSummary()?.unlabeledButtons ?? [],
        }))()`)) as {
          readonly unlocked: number;
          readonly total: number;
          readonly mask: number;
          readonly unlabeled: readonly string[];
        };
        await checkNoTextClose("trophies");
        if (trophiesOpened) await snapShot("07b_trophies.png");
        await clickSelector(cdp, '[data-action="close-modal"]');
        const trophiesClosed = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.activeModal === null`,
          4_000,
        );
        record(
          "trophies_modal_unlocked",
          trophiesOpened && trophyState.unlocked >= 1 && trophyState.total === 16 && trophyState.unlabeled.length === 0 && trophiesClosed,
          JSON.stringify({ trophiesOpened, ...trophyState, trophiesClosed }),
        );

        // Open Menu -> verify auto-pause, screenshot, close -> resume
        await clickSelector(cdp, '[data-action="open-menu"]');
        const menuPaused = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.activeModal === "menu" && window.__BETONGOLD__?.lastSnapshot?.speed === 0`,
          8_000,
        );
        await sleep(180);
        await checkNoTextClose("menu");
        await snapShot("08_menu.png");
        await clickSelector(cdp, '[data-action="close-modal"]');
        const menuResumed = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.activeModal === null && window.__BETONGOLD__?.lastSnapshot?.speed === 2`,
          8_000,
        );
        record(
          "menu_autopause_resume",
          menuPaused && menuResumed,
          `paused=${String(menuPaused)} resumed=${String(menuResumed)}`,
        );

        // Save -> Page.reload() -> assert Continue on Title -> click Continue -> assert state restored (#88)
        const preSave = (await cdp.evalValue(`(() => {
          const s = window.__BETONGOLD__?.lastSnapshot;
          return s ? { cash: s.cash_eur, houses: s.player_building_count, stage: s.unlock_stage } : null;
        })()`)) as { readonly cash: number; readonly houses: number; readonly stage: number } | null;
        await clickSelector(cdp, '[data-action="open-menu"]');
        await waitForCondition(cdp, `window.__BETONGOLD__?.activeModal === "menu"`, 6_000);
        await sleep(100);
        await clickSelector(cdp, '[data-action="save-slot"][data-slot="1"]');
        await sleep(160);
        const loadFired = new Promise<void>((resolveFn) => {
          const timer = setTimeout(resolveFn, 10_000);
          cdp.on("Page.loadEventFired", () => {
            clearTimeout(timer);
            resolveFn();
          });
        });
        await cdp.evalValue(`window.__BG_PRE_RELOAD__ = true`);
        await cdp.send("Page.reload", {});
        await loadFired;
        await sleep(250);
        const reloaded = await waitForCondition(
          cdp,
          `!window.__BG_PRE_RELOAD__ && window.__BETONGOLD__?.ready && !window.__BETONGOLD__?.curtainActive`,
          opts.timeoutMs,
        );
        await sleep(250);
        const hasContinue = reloaded
          ? await cdp.evalValue(`document.querySelector('[data-action="continue-game"]') !== null`)
          : false;
        let resumedOk = false;
        let postLoad: unknown = null;
        if (hasContinue === true) {
          await clickSelector(cdp, '[data-action="continue-game"]');
          const inPlay = await waitForCondition(
            cdp,
            `window.__BETONGOLD__?.lastSnapshot?.phase === "playing"`,
            10_000,
          );
          await sleep(250);
          postLoad = await cdp.evalValue(`(() => {
            const s = window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot;
            return s ? { cash: s.cash_eur, houses: s.player_building_count, stage: s.unlock_stage } : null;
          })()`);
          const pl = postLoad as { readonly cash: number; readonly houses: number } | null;
          resumedOk =
            inPlay &&
            preSave !== null &&
            pl !== null &&
            pl.houses === preSave.houses &&
            Math.abs(pl.cash - preSave.cash) <= 500;
        }
        record(
          "save_and_resume_reload",
          reloaded && hasContinue === true && resumedOk,
          JSON.stringify({ reloaded, hasContinue, preSave, postLoad }),
        );

        // Zoom-lockstep check (#63) + Courtroom screenshot on crisis_protest
        await cdp.evalValue(`window.__BETONGOLD__?.loadGamestate("crisis_protest")`);
        await waitForCondition(
          cdp,
          `(window.__BETONGOLD__?.lastSnapshot?.world_pins?.length ?? 0) > 0 || (window.__BETONGOLD__?.lastSnapshot?.squatted_count ?? 0) > 0`,
          8_000,
        );
        await sleep(350);

        const wheelDeltas = [-180, -180, -180, 180, 180];
        let lockstepOk = true;
        const lockstepNotes: string[] = [];
        for (const dy of wheelDeltas) {
          await cdp.wheel(640, 360, dy);
          await sleep(140);
          const check = (await cdp.evalValue(`(() => {
            const pins = Array.from(document.querySelectorAll(".world-pin, .owner-badge"));
            const bad = [];
            for (const el of pins) {
              if (!(el instanceof HTMLElement)) continue;
              const cs = window.getComputedStyle(el);
              const t = el.style.transform || "";
              const r = el.getBoundingClientRect();
              const has3d = t.includes("translate3d(") && t.includes("scale(");
              const zeroTrans = cs.transitionDuration === "0s" || cs.transitionProperty === "none";
              const finite = Number.isFinite(r.left) && Number.isFinite(r.top) && Number.isFinite(r.width);
              if (!has3d || !zeroTrans || !finite) {
                bad.push({ t, dur: cs.transitionDuration, prop: cs.transitionProperty, finite });
              }
            }
            return { count: pins.length, bad };
          })()`)) as { readonly count: number; readonly bad: readonly unknown[] };
          if (check.bad.length > 0) {
            lockstepOk = false;
            lockstepNotes.push(`dy=${dy}: ${JSON.stringify(check.bad)}`);
          } else {
            lockstepNotes.push(`dy=${dy}: pins=${check.count}`);
          }
        }
        record("zoom_lockstep_pins", lockstepOk, lockstepNotes.join("; "));

        // Verify corner edge-scrolling moves the camera even at the outer corner rim over HUD bars
        const readCam = () =>
          cdp.evalValue(`(() => { const ov = window.__BETONGOLD__?.lastOverlay; return ov ? { x: ov.camera_target_x, z: ov.camera_target_z } : null; })()`) as Promise<{ readonly x: number; readonly z: number } | null>;
        const camBeforeCorner = await readCam();
        await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 640, y: 360, button: "none" });
        await sleep(80);
        await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 8, y: 8, button: "none" });
        await sleep(450);
        const camAfterCorner = await readCam();
        await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 640, y: 360, button: "none" });
        const cornerDelta = camBeforeCorner && camAfterCorner ? Math.hypot(camAfterCorner.x - camBeforeCorner.x, camAfterCorner.z - camBeforeCorner.z) : 0;
        record("corner_edge_scroll_moves_camera", cornerDelta > 0.4, JSON.stringify({ before: camBeforeCorner, after: camAfterCorner, delta: Number(cornerDelta.toFixed(2)) }));

        // Open court case on crisis_protest
        await cdp.evalValue(`(() => {
          const api = window.__BETONGOLD__;
          const snap = api?.lastSnapshot;
          if (!api || !snap) return;
          if (snap.active_court) { api.openModal("court"); return; }
          const pin = snap.world_pins.find((p) => p.kind.toLowerCase().includes("squat"));
          if (pin && pin.building_id > 0) {
            api.dispatch({ cmd: "open_court_case", building_id: pin.building_id });
          } else if (snap.world_pins.length > 0 && snap.world_pins[0].building_id > 0) {
            api.dispatch({ cmd: "open_court_case", building_id: snap.world_pins[0].building_id });
          }
        })()`);
        const courtOpened = await waitForCondition(
          cdp,
          `window.__BETONGOLD__?.activeModal === "court"`,
          5_000,
        );
        await sleep(180);
        if (courtOpened) {
          await checkNoTextClose("court");
          await snapShot("09_court.png");
        }
        const courtQuirk = (await cdp.evalValue(`(() => {
          const el = document.querySelector(".court-quirk-tag");
          const q = window.__BETONGOLD__?.lastSnapshot?.active_court?.judge_quirk ?? null;
          return { quirk: q, tagText: (el?.textContent ?? "").trim() };
        })()`)) as { readonly quirk: string | null; readonly tagText: string };
        record(
          "court_modal_opened",
          courtOpened && courtQuirk.quirk !== null && courtQuirk.tagText.length > 0,
          JSON.stringify({ opened: courtOpened, ...courtQuirk }),
        );
        record("zero_text_close_buttons", foundTextClose.length === 0, JSON.stringify(foundTextClose));
        checks.push(await verifyPolizeiwacheProtestBanner(cdp));
      }
    } finally {
      cdp.close();
      if (typeof targetRes.id === "string") {
        try {
          await fetchJson(`http://127.0.0.1:${chrome.debugPort}/json/close/${targetRes.id}`);
        } catch (err: unknown) {
          console.warn("[playtest_e2e] Target close warning:", err);
        }
      }
    }

    // Mobile viewport verification (390x844, isMobile + touch, Stage 1 + Stage 4+ zero horizontal overflow)
    const mobileRes = await runMobileViewportCheck(
      chrome.debugPort,
      `http://127.0.0.1:${server.port}/`,
      opts.outDir,
      opts.timeoutMs,
    );
    checks.push(mobileRes.check);
    for (const s of mobileRes.screenshots) screenshots.push(s);
  } finally {
    if (chrome !== null) await terminateChild(chrome.proc);
    await terminateChild(server.proc);
    try {
      rmSync(profileDir, { recursive: true, force: true });
    } catch (err: unknown) {
      console.warn("[playtest_e2e] Profile cleanup warning:", err);
    }
  }

  record("zero_console_errors", consoleErrors.length === 0, JSON.stringify(consoleErrors));
  record("zero_page_errors", pageErrors.length === 0, JSON.stringify(pageErrors));
  record("zero_http_errors", httpErrors.length === 0, JSON.stringify(httpErrors));

  const ok = checks.every((c) => c.ok);
  const report = {
    ok,
    dir: opts.dir,
    outDir: opts.outDir,
    checks,
    screenshots,
    consoleErrors,
    pageErrors,
    httpErrors,
  };
  const json = JSON.stringify(report, null, 2);
  writeFileSync(join(opts.outDir, "playtest_report.json"), json);
  console.log(json);
  if (!ok) {
    process.exitCode = 1;
  }
}

void main().catch((err: unknown) => {
  console.error("[playtest_e2e] ERROR:", err instanceof Error ? err.message : String(err));
  process.exit(1);
});
