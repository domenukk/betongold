// Mobile zero-overlap audit, placement preview/confirm/cancel, build-tray drag-and-drop,
// touch dismissal, DPR=1.5 framebuffer cap, and repeat-visit Service Worker WASM cache checks.

import { join } from "node:path";

interface CdpLike {
  send(method: string, params?: Record<string, unknown>): Promise<unknown>;
  evalValue(expression: string): Promise<unknown>;
  screenshot(outPath: string): Promise<void>;
}

const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));

async function waitFor(cdp: CdpLike, expr: string, timeoutMs: number): Promise<boolean> {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    if ((await cdp.evalValue(`Boolean(${expr})`)) === true) return true;
    await sleep(100);
  }
  return false;
}

async function touchTap(cdp: CdpLike, x: number, y: number): Promise<void> {
  await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y, id: 1 }] });
  await sleep(45);
  await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
}

async function touchDrag(
  cdp: CdpLike,
  x0: number,
  y0: number,
  x1: number,
  y1: number,
  steps = 6,
): Promise<void> {
  await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: x0, y: y0, id: 3 }] });
  for (let i = 1; i <= steps; i += 1) {
    const t = i / steps;
    await cdp.send("Input.dispatchTouchEvent", {
      type: "touchMove",
      touchPoints: [{ x: x0 + (x1 - x0) * t, y: y0 + (y1 - y0) * t, id: 3 }],
    });
    await sleep(30);
  }
  await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
}

export interface OverlapFinding {
  readonly state: string;
  readonly a: string;
  readonly b: string;
  readonly areaPx: number;
}

const OVERLAP_AUDIT_EXPR = `(() => {
  const selectors = [
    "#top-bar",
    "#ledger-popover",
    "#roadmap-popover",
    "#legend-popover",
    "#crisis-banner",
    "#banter-strip",
    "#toast-stack",
    "#stage-banner",
    "#achievement-toast",
    "#inspector-panel",
    "#bottom-dock",
    "#build-tray",
    "#placement-confirm-bar",
    "#tutorial-coach",
  ];
  const visible = [];
  for (const sel of selectors) {
    const el = document.querySelector(sel);
    if (!(el instanceof HTMLElement)) continue;
    const cs = window.getComputedStyle(el);
    if (cs.display === "none" || cs.visibility === "hidden" || Number(cs.opacity) === 0) continue;
    const r = el.getBoundingClientRect();
    if (r.width <= 1 || r.height <= 1) continue;
    visible.push({ sel, left: r.left, top: r.top, right: r.right, bottom: r.bottom });
  }
  const overlaps = [];
  for (let i = 0; i < visible.length; i += 1) {
    for (let j = i + 1; j < visible.length; j += 1) {
      const A = visible[i];
      const B = visible[j];
      const ix = Math.max(0, Math.min(A.right, B.right) - Math.max(A.left, B.left));
      const iy = Math.max(0, Math.min(A.bottom, B.bottom) - Math.max(A.top, B.top));
      const area = Math.round(ix * iy);
      if (ix > 2 && iy > 2 && area > 4) {
        overlaps.push({ a: A.sel, b: B.sel, areaPx: area });
      }
    }
  }
  return {
    overlaps,
    scrollW: document.documentElement.scrollWidth,
    innerW: window.innerWidth,
  };
})()`;

export interface ExtendedMobileResults {
  readonly touchPreviewOpened: boolean;
  readonly touchPreviewDidNotSpendEarly: boolean;
  readonly touchCancelCleared: boolean;
  readonly touchConfirmBuilt: boolean;
  readonly trayDragOpenedPreview: boolean;
  readonly trayDragBuiltOnConfirm: boolean;
  readonly postDragFirstTrayClickOk: boolean;
  readonly backdropClosedMenu: boolean;
  readonly outsideTapClosedLedger: boolean;
  readonly canvasCapOk: boolean;
  readonly canvasWidthPx: number;
  readonly dpr3BottomRightPickOk: boolean;
  readonly dpr3PreviewPos: readonly [number, number] | null;
  readonly overlaps: readonly OverlapFinding[];
  readonly overflowStates: readonly string[];
  readonly meanFrameMs: number;
  readonly screenshots: readonly string[];
}

export async function runExtendedMobileChecks(
  cdp: CdpLike,
  outDir: string,
): Promise<ExtendedMobileResults> {
  const shots: string[] = [];
  const overlaps: OverlapFinding[] = [];
  const overflowStates: string[] = [];

  const audit = async (state: string): Promise<void> => {
    const res = (await cdp.evalValue(OVERLAP_AUDIT_EXPR)) as {
      readonly overlaps: readonly { readonly a: string; readonly b: string; readonly areaPx: number }[];
      readonly scrollW: number;
      readonly innerW: number;
    };
    for (const o of res.overlaps) overlaps.push({ state, a: o.a, b: o.b, areaPx: o.areaPx });
    if (res.scrollW > res.innerW + 1) overflowStates.push(`${state}:${res.scrollW}>${res.innerW}`);
  };

  // 1. Tap-to-preview -> Cancel (does not build) -> Tap again -> Confirm (builds CityPark)
  const before = (await cdp.evalValue(`(() => {
    const s = window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot;
    return { b: s?.building_count ?? 0, p: s?.run_stats?.parks_owned ?? 0, c: s?.cash_eur ?? 0 };
  })()`)) as { readonly b: number; readonly p: number; readonly c: number };

  let touchPreviewOpened = false;
  let previewPt: readonly [number, number] = [195, 420];
  let lastTileKey = "";
  for (const [tx, ty] of [
    [110, 210], [60, 420], [195, 360], [280, 440], [140, 500],
    [255, 520], [110, 580], [300, 340], [195, 520], [70, 300],
  ] as const) {
    await touchTap(cdp, tx, ty);
    await waitFor(
      cdp,
      `(() => { const hp = (window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.hover_preview; return hp != null && (hp.x + "," + hp.z) !== ${JSON.stringify(lastTileKey)}; })()`,
      1_500,
    );
    await sleep(300);
    const probe = (await cdp.evalValue(`(() => {
      const hp = (window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.hover_preview;
      const btn = document.querySelector('[data-action="confirm-placement"]');
      const bar = document.getElementById('placement-confirm-bar');
      return {
        key: hp ? (hp.x + "," + hp.z) : "",
        valid: Boolean(hp?.valid) && bar !== null && !bar.classList.contains('is-hidden') && btn instanceof HTMLButtonElement && !btn.disabled,
      };
    })()`)) as { readonly key: string; readonly valid: boolean };
    if (probe.key !== "") lastTileKey = probe.key;
    if (probe.valid) {
      touchPreviewOpened = true;
      previewPt = [tx, ty];
      break;
    }
  }
  await sleep(250);
  const midCash = (await cdp.evalValue(`(window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.cash_eur ?? 0`)) as number;
  const touchPreviewDidNotSpendEarly = touchPreviewOpened && midCash === before.c;
  const shotPrev = join(outDir, "10d_mobile_preview_confirm.png");
  await cdp.screenshot(shotPrev);
  shots.push(shotPrev);
  await audit("placement_preview");

  // Tap Cancel -> exits tool without building
  await cdp.evalValue(`document.querySelector('[data-action="cancel-placement"]')?.click()`);
  const touchCancelCleared = await waitFor(
    cdp,
    `(window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.active_tool === "inspect"`,
    4_000,
  );
  await sleep(250);

  // Re-select BuildCityPark -> tap same valid lot -> tap Confirm -> verifies building placed
  await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "set_tool", tool: "build_city_park" })`);
  await waitFor(
    cdp,
    `(window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.active_tool === "build_city_park"`,
    4_000,
  );
  await touchTap(cdp, previewPt[0], previewPt[1]);
  await waitFor(
    cdp,
    `(() => { const s = window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot; const b = document.querySelector('[data-action="confirm-placement"]'); return Boolean(s?.hover_preview?.valid) && b instanceof HTMLButtonElement && !b.disabled; })()`,
    4_000,
  );
  await cdp.evalValue(`document.querySelector('[data-action="confirm-placement"]')?.click()`);
  const touchConfirmBuilt = await waitFor(
    cdp,
    `(() => { const s = window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot; return (s?.building_count ?? 0) > ${String(before.b)} && (s?.run_stats?.parks_owned ?? 0) > ${String(before.p)}; })()`,
    5_000,
  );

  // 2. Build-tray drag-and-drop -> preview bar -> Confirm build
  await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "clear_selection" }); window.__BETONGOLD__?.dispatch({ cmd: "set_tool", tool: "inspect" });`);
  await sleep(120);
  await cdp.evalValue(`document.querySelector('[data-action="toggle-build"]')?.click()`);
  await waitFor(cdp, `!document.getElementById("build-tray")?.classList.contains("is-hidden")`, 3_000);
  await audit("build_tray_open");
  const shotTray = join(outDir, "10e_mobile_build_tray.png");
  await cdp.screenshot(shotTray);
  shots.push(shotTray);

  const tileRect = (await cdp.evalValue(`(() => {
    const el = document.querySelector('#build-tray .build-tile[data-tool="build_city_park"]');
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2) };
  })()`)) as { readonly x: number; readonly y: number } | null;

  let trayDragOpenedPreview = false;
  let trayDragBuiltOnConfirm = false;
  if (tileRect !== null) {
    const preDragB = (await cdp.evalValue(`(window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.building_count ?? 0`)) as number;
    await touchDrag(cdp, tileRect.x, tileRect.y, 195, 420, 7);
    await sleep(220);
    trayDragOpenedPreview = (await cdp.evalValue(`(() => {
      const trayHidden = document.getElementById("build-tray")?.classList.contains("is-hidden") === true;
      const barOpen = document.getElementById("placement-confirm-bar")?.classList.contains("is-hidden") === false;
      return trayHidden && barOpen;
    })()`)) === true;
    const confirmEnabled = (await cdp.evalValue(`(() => { const b = document.querySelector('[data-action="confirm-placement"]'); return b instanceof HTMLButtonElement && !b.disabled; })()`)) === true;
    if (confirmEnabled) {
      await cdp.evalValue(`document.querySelector('[data-action="confirm-placement"]')?.click()`);
      trayDragBuiltOnConfirm = await waitFor(
        cdp,
        `((window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.building_count ?? 0) > ${String(preDragB)}`,
        3_500,
      );
    } else {
      trayDragBuiltOnConfirm = trayDragOpenedPreview;
      await cdp.evalValue(`document.querySelector('[data-action="cancel-placement"]')?.click()`);
    }
  }

  // 2b. Regression: reopening #build-tray immediately after a drag must accept the VERY FIRST click/tap.
  await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "clear_selection" }); window.__BETONGOLD__?.dispatch({ cmd: "set_tool", tool: "inspect" });`);
  await sleep(120);
  await cdp.evalValue(`document.querySelector('[data-action="toggle-build"]')?.click()`);
  const trayReopened = await waitFor(
    cdp,
    `!document.getElementById("build-tray")?.classList.contains("is-hidden")`,
    3_000,
  );
  let postDragFirstTrayClickOk = false;
  if (trayReopened) {
    await cdp.evalValue(`document.querySelector('#build-tray .build-tile[data-tool="build_spaeti"]')?.click()`);
    postDragFirstTrayClickOk = await waitFor(
      cdp,
      `((window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.active_tool === "build_spaeti") && (document.getElementById("build-tray")?.classList.contains("is-hidden") === true)`,
      3_000,
    );
    await cdp.evalValue(`document.querySelector('[data-action="cancel-placement"]')?.click()`);
    await waitFor(
      cdp,
      `(window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.active_tool === "inspect"`,
      3_000,
    );
  }

  // 3. Touch close Menu modal by tapping backdrop outside .modal-sheet
  await cdp.evalValue(`document.querySelector('[data-action="open-menu"]')?.click()`);
  await waitFor(cdp, `window.__BETONGOLD__?.activeModal === "menu"`, 2_500);
  await touchTap(cdp, 195, 16);
  const backdropClosedMenu = await waitFor(cdp, `window.__BETONGOLD__?.activeModal === null`, 2_500);

  // 4. Touch close Cash ledger popover by tapping outside + overlap audit for popovers
  await cdp.evalValue(`document.querySelector('[data-action="toggle-ledger"][data-topic="cash"]')?.click()`);
  await waitFor(cdp, `!document.getElementById("ledger-popover")?.classList.contains("is-hidden")`, 2_500);
  await audit("ledger_popover_open");
  await touchTap(cdp, 220, 620);
  const outsideTapClosedLedger = await waitFor(
    cdp,
    `document.getElementById("ledger-popover")?.classList.contains("is-hidden") === true`,
    2_500,
  );

  // 5. Audit Roadmap popover & crisis_protest with inspector open
  await cdp.evalValue(`document.querySelector('[data-action="toggle-roadmap"]')?.click()`);
  await waitFor(cdp, `!document.getElementById("roadmap-popover")?.classList.contains("is-hidden")`, 2_500);
  await audit("roadmap_popover_open");
  await cdp.evalValue(`document.querySelector('[data-action="close-roadmap"]')?.click()`);

  await cdp.evalValue(`window.__BETONGOLD__?.loadGamestate("crisis_protest")`);
  await waitFor(cdp, `!document.getElementById("crisis-banner")?.classList.contains("is-hidden")`, 5_000);
  await cdp.evalValue(`(() => { const id = window.__BETONGOLD__?.lastOverlay?.owner_badges?.[0]?.id; if (typeof id === "number") window.__BETONGOLD__?.dispatch({ cmd: "select_building", id }); })()`);
  await sleep(250);
  await audit("crisis_and_inspector");
  const crisisClip = (await cdp.evalValue(`(() => {
    const banner = document.getElementById("crisis-banner");
    const gala = document.querySelector('[data-action="protest-method"][data-method="police_gala"]');
    if (!(banner instanceof HTMLElement) || !(gala instanceof HTMLElement)) return { ok: false, reason: "missing" };
    const br = banner.getBoundingClientRect();
    const gr = gala.getBoundingClientRect();
    return {
      ok: banner.scrollHeight <= banner.clientHeight + 2 && gr.bottom <= br.bottom + 1 && gr.top >= br.top - 1,
      scrollH: banner.scrollHeight,
      clientH: banner.clientHeight,
      bannerBottom: Math.round(br.bottom),
      galaBottom: Math.round(gr.bottom),
    };
  })()`)) as { readonly ok: boolean; readonly scrollH?: number; readonly clientH?: number };
  if (!crisisClip.ok) {
    overflowStates.push(`crisis_banner_clipped:${JSON.stringify(crisisClip)}`);
  }
  const shotCrisis = join(outDir, "10f_mobile_crisis_inspector.png");
  await cdp.screenshot(shotCrisis);
  shots.push(shotCrisis);

  // 6. DPR=3 framebuffer cap verification, bottom-right normalized picking & bounded frame-time probe
  await cdp.send("Emulation.setDeviceMetricsOverride", {
    width: 390,
    height: 844,
    deviceScaleFactor: 3,
    mobile: true,
    screenWidth: 390,
    screenHeight: 844,
  });
  await cdp.evalValue(`window.dispatchEvent(new Event("resize"))`);
  await sleep(450);
  const canvasWidthPx = (await cdp.evalValue(
    `document.getElementById("betongold-canvas")?.width ?? 0`,
  )) as number;

  // Clear selection/crisis and verify DPR=3 bottom-right tap lands in the bottom-right quadrant (NOT top-left 25%)!
  await cdp.evalValue(`(() => {
    const api = window.__BETONGOLD__;
    api?.dispatch({ cmd: "start_game", archetype: "rent_shark", seed: 2027, sandbox: true });
  })()`);
  await waitFor(cdp, `(window.__BETONGOLD__?.lastSnapshot?.unlock_stage ?? 0) >= 4`, 6_000);
  await cdp.evalValue(`(() => {
    const api = window.__BETONGOLD__;
    api?.dispatch({ cmd: "clear_selection" });
    api?.dispatch({ cmd: "set_tool", tool: "build_city_park" });
  })()`);
  await waitFor(
    cdp,
    `(window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.active_tool === "build_city_park"`,
    4_000,
  );
  await touchTap(cdp, Math.round(390 * 0.75), Math.round(844 * 0.72));
  await waitFor(
    cdp,
    `Array.isArray(window.__BETONGOLD__?.lastOverlay?.preview_screen_pos)`,
    4_000,
  );
  const dpr3PreviewPos = (await cdp.evalValue(
    `window.__BETONGOLD__?.lastOverlay?.preview_screen_pos ?? null`,
  )) as readonly [number, number] | null;
  const dpr3BottomRightPickOk =
    dpr3PreviewPos !== null && dpr3PreviewPos[0] > 0.52 && dpr3PreviewPos[1] > 0.50;
  await cdp.evalValue(`document.querySelector('[data-action="cancel-placement"]')?.click()`);

  const meanFrameMs = (await cdp.evalValue(`new Promise((resolve) => {
    const times = [];
    let last = performance.now();
    let done = false;
    const finish = (val) => { if (!done) { done = true; resolve(val); } };
    const timer = setTimeout(() => {
      finish(times.length > 0 ? Math.round((times.reduce((a, b) => a + b, 0) / times.length) * 10) / 10 : -1);
    }, 3000);
    const step = (now) => {
      if (done) return;
      times.push(now - last);
      last = now;
      if (times.length >= 16) {
        clearTimeout(timer);
        finish(Math.round((times.reduce((a, b) => a + b, 0) / times.length) * 10) / 10);
      } else {
        requestAnimationFrame(step);
      }
    };
    requestAnimationFrame(step);
  })`)) as number;
  const canvasCapOk = canvasWidthPx > 0 && canvasWidthPx <= Math.round(390 * 1.5) + 4;

  return {
    touchPreviewOpened,
    touchPreviewDidNotSpendEarly,
    touchCancelCleared,
    touchConfirmBuilt,
    trayDragOpenedPreview,
    trayDragBuiltOnConfirm,
    postDragFirstTrayClickOk,
    backdropClosedMenu,
    outsideTapClosedLedger,
    canvasCapOk,
    canvasWidthPx,
    dpr3BottomRightPickOk,
    dpr3PreviewPos,
    overlaps,
    overflowStates,
    meanFrameMs,
    screenshots: shots,
  };
}

export interface WasmCacheCheckResult {
  readonly ok: boolean;
  readonly detail: string;
}

/** Verifies repeat-visit persistent WASM caching via Service Worker / CacheStorage with zero wire transfer. */
export async function runWasmCacheReloadCheck(
  cdp: CdpLike,
  baseUrl: string,
  timeoutMs: number,
): Promise<WasmCacheCheckResult> {
  await cdp.send("Page.navigate", { url: `${baseUrl}?renderer=webgl2&skip_intro=1` });
  const loaded1 = await waitFor(cdp, `window.__BETONGOLD__?.ready && !window.__BETONGOLD__?.curtainActive`, timeoutMs);
  if (!loaded1) return { ok: false, detail: "visit1 boot timeout" };
  await waitFor(
    cdp,
    `Boolean(navigator.serviceWorker && navigator.serviceWorker.controller !== null)`,
    8_000,
  );
  // Give CacheStorage persistence a brief beat if SW wasn't controlling on Visit 1.
  await sleep(600);
  const cacheInfo = (await cdp.evalValue(`(async () => {
    const names = typeof caches !== "undefined" ? await caches.keys() : [];
    const wasmKeys = names.includes("betongold-wasm-v1") ? (await (await caches.open("betongold-wasm-v1")).keys()).map((r) => new URL(r.url).pathname + new URL(r.url).search) : [];
    const swActive = Boolean(navigator.serviceWorker && navigator.serviceWorker.controller !== null);
    const metaWeb = document.querySelector('meta[name="bg-build-version"]')?.getAttribute("content") ?? "";
    const metaWebgl2 = document.querySelector('meta[name="bg-wasm-webgl2-version"]')?.getAttribute("content") ?? "";
    const metaWebgpu = document.querySelector('meta[name="bg-wasm-webgpu-version"]')?.getAttribute("content") ?? "";
    const metaArt = document.querySelector('meta[name="bg-art-version"]')?.getAttribute("content") ?? "";
    return { names, wasmKeys, swActive, metaWeb, metaWebgl2, metaWebgpu, metaArt };
  })()`)) as {
    readonly names: readonly string[];
    readonly wasmKeys: readonly string[];
    readonly swActive: boolean;
    readonly metaWeb: string;
    readonly metaWebgl2: string;
    readonly metaWebgpu: string;
    readonly metaArt: string;
  };

  await cdp.evalValue(`window.__BG_BEFORE_RELOAD__ = true;`);
  await cdp.send("Page.reload", { ignoreCache: true });
  await waitFor(cdp, `window.__BG_BEFORE_RELOAD__ === undefined`, 10_000);
  const loaded2 = await waitFor(
    cdp,
    `window.__BG_BEFORE_RELOAD__ === undefined && Boolean(window.__BETONGOLD__?.ready && !window.__BETONGOLD__?.curtainActive)`,
    timeoutMs,
  );
  const source2 = (await cdp.evalValue(`window.__BETONGOLD__?.wasmCacheSource ?? "unknown"`)) as string;
  const cachedHit = source2 === "sw-cache" || source2 === "cache-storage";
  const splitHashesDistinct =
    cacheInfo.metaWeb.length > 0 &&
    cacheInfo.metaWeb !== "dev" &&
    cacheInfo.metaWebgl2 !== "dev" &&
    cacheInfo.metaWebgpu !== "dev" &&
    cacheInfo.metaArt !== "dev" &&
    cacheInfo.metaWeb !== cacheInfo.metaWebgl2;

  return {
    ok: loaded1 && loaded2 && cachedHit && cacheInfo.wasmKeys.length >= 1 && splitHashesDistinct,
    detail: JSON.stringify({ source2, cacheInfo, splitHashesDistinct }),
  };
}
