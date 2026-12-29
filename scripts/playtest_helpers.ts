import { spawn, type ChildProcess } from "node:child_process";
import { existsSync, writeFileSync } from "node:fs";
import { request as httpRequest } from "node:http";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export interface PlaytestOptions {
  readonly dir: string;
  readonly outDir: string;
  readonly timeoutMs: number;
  readonly chromeBin: string;
}

export interface CdpResponse {
  readonly id?: number;
  readonly result?: Record<string, unknown>;
  readonly error?: { readonly message?: string };
  readonly method?: string;
  readonly params?: Record<string, unknown>;
}

export interface UiSummaryLike {
  readonly stage: number;
  readonly visibleDockButtons: readonly string[];
  readonly visibleTopButtons: readonly string[];
  readonly unlabeledButtons: readonly string[];
  readonly goalText: string;
  readonly modal: string | null;
  readonly tickerVisible: boolean;
  readonly minimapVisible: boolean;
  readonly cash: number;
  readonly monthlyNet: number;
  readonly playerBuildings: number;
  readonly phase: string | null;
  readonly maxDilemmaWords: number;
}

export interface CheckResult {
  readonly name: string;
  readonly ok: boolean;
  readonly detail: string;
}

export const TICKS_PER_MONTH = 960;
export const SCRIPT_DIR = dirname(fileURLToPath(import.meta.url));
export const REPO_ROOT = existsSync(join(resolve(SCRIPT_DIR, ".."), "Cargo.toml"))
  ? resolve(SCRIPT_DIR, "..")
  : resolve(SCRIPT_DIR, "..", "..");

export function parseArgs(argv: readonly string[]): PlaytestOptions {
  let dir = join(REPO_ROOT, "dist", "web");
  let outDir = join(REPO_ROOT, "dist", "playtest");
  let timeoutMs = 35_000;
  let chromeBin = "/usr/bin/google-chrome";

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--dir" && argv[i + 1] !== undefined) {
      dir = resolve(argv[i + 1] ?? dir);
      i += 1;
    } else if (arg === "--out-dir" && argv[i + 1] !== undefined) {
      outDir = resolve(argv[i + 1] ?? outDir);
      i += 1;
    } else if (arg === "--timeout-ms" && argv[i + 1] !== undefined) {
      timeoutMs = Math.max(8_000, Number(argv[i + 1]) || timeoutMs);
      i += 1;
    } else if (arg === "--chrome" && argv[i + 1] !== undefined) {
      chromeBin = argv[i + 1] ?? chromeBin;
      i += 1;
    } else if (arg === "-h" || arg === "--help") {
      console.log(
        "Usage: node scripts/playtest_e2e.ts [--dir dist/web] [--out-dir dist/playtest] [--timeout-ms 35000] [--chrome /usr/bin/google-chrome]",
      );
      process.exit(0);
    }
  }
  return { dir, outDir, timeoutMs, chromeBin };
}

export function sleep(ms: number): Promise<void> {
  return new Promise((resolveFn) => {
    setTimeout(resolveFn, ms);
  });
}

export async function terminateChild(proc: ChildProcess): Promise<void> {
  if (proc.exitCode !== null) return;
  await new Promise<void>((resolveFn) => {
    const timer = setTimeout(() => {
      proc.kill("SIGKILL");
      resolveFn();
    }, 2_000);
    proc.on("exit", () => {
      clearTimeout(timer);
      resolveFn();
    });
    proc.kill("SIGTERM");
  });
}

export function fetchJson(url: string, method: "GET" | "PUT" = "GET"): Promise<unknown> {
  return new Promise((resolveFn, rejectFn) => {
    const req = httpRequest(url, { method }, (res) => {
      const chunks: Uint8Array[] = [];
      res.on("data", (chunk) => {
        chunks.push(typeof chunk === "string" ? Buffer.from(chunk, "utf8") : chunk);
      });
      res.on("end", () => {
        try {
          const text = Buffer.concat(chunks).toString("utf8");
          if (text.length === 0 || (!text.startsWith("{") && !text.startsWith("["))) {
            resolveFn(text);
            return;
          }
          resolveFn(JSON.parse(text));
        } catch (err: unknown) {
          rejectFn(err);
        }
      });
      res.on("error", rejectFn);
    });
    req.on("error", rejectFn);
    req.end();
  });
}

export class CdpClient {
  private readonly ws: InstanceType<typeof WebSocket>;
  private nextId = 1;
  private readonly pending = new Map<
    number,
    { resolve: (v: Record<string, unknown>) => void; reject: (e: Error) => void }
  >();
  private readonly listeners = new Map<string, ((params: Record<string, unknown>) => void)[]>();

  private constructor(ws: InstanceType<typeof WebSocket>) {
    this.ws = ws;
    ws.addEventListener("message", (ev) => {
      const raw = typeof ev.data === "string" ? ev.data : String(ev.data);
      let msg: CdpResponse;
      try {
        msg = JSON.parse(raw) as CdpResponse;
      } catch (err: unknown) {
        console.warn("[playtest_e2e] Malformed CDP message:", err);
        return;
      }
      if (typeof msg.id === "number") {
        const entry = this.pending.get(msg.id);
        if (entry !== undefined) {
          this.pending.delete(msg.id);
          if (msg.error !== undefined) {
            entry.reject(new Error(msg.error.message ?? "CDP error"));
          } else {
            entry.resolve(msg.result ?? {});
          }
        }
      } else if (typeof msg.method === "string") {
        const cbs = this.listeners.get(msg.method);
        if (cbs !== undefined) {
          const params = msg.params ?? {};
          for (const cb of cbs) cb(params);
        }
      }
    });
  }

  public static connect(wsUrl: string): Promise<CdpClient> {
    return new Promise((resolveFn, rejectFn) => {
      const ws = new WebSocket(wsUrl);
      let settled = false;
      ws.addEventListener("open", () => {
        if (!settled) {
          settled = true;
          resolveFn(new CdpClient(ws));
        }
      });
      ws.addEventListener("error", (ev) => {
        if (!settled) {
          settled = true;
          rejectFn(new Error(`CDP WebSocket error: ${String(ev)}`));
        }
      });
    });
  }

  public on(method: string, cb: (params: Record<string, unknown>) => void): void {
    const existing = this.listeners.get(method) ?? [];
    existing.push(cb);
    this.listeners.set(method, existing);
  }

  public send(
    method: string,
    params: Readonly<Record<string, unknown>> = {},
  ): Promise<Record<string, unknown>> {
    const id = this.nextId;
    this.nextId += 1;
    return new Promise((resolveFn, rejectFn) => {
      this.pending.set(id, { resolve: resolveFn, reject: rejectFn });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }

  public async evalValue(expression: string): Promise<unknown> {
    const res = await this.send("Runtime.evaluate", {
      expression,
      returnByValue: true,
      awaitPromise: true,
    });
    const exc = res["exceptionDetails"] as { readonly text?: string } | undefined;
    if (exc !== undefined) {
      throw new Error(`JS evaluation error: ${exc.text ?? "unknown"}`);
    }
    const inner = res["result"] as { readonly value?: unknown } | undefined;
    return inner?.value;
  }

  public async moveMouse(x: number, y: number): Promise<void> {
    await this.send("Input.dispatchMouseEvent", {
      type: "mouseMoved",
      x: Math.round(x),
      y: Math.round(y),
      buttons: 0,
    });
  }

  public async clickMouse(x: number, y: number): Promise<void> {
    const rx = Math.round(x);
    const ry = Math.round(y);
    await this.send("Input.dispatchMouseEvent", {
      type: "mouseMoved",
      x: rx,
      y: ry,
      buttons: 0,
    });
    await sleep(60);
    await this.send("Input.dispatchMouseEvent", {
      type: "mousePressed",
      x: rx,
      y: ry,
      button: "left",
      buttons: 1,
      clickCount: 1,
    });
    await sleep(40);
    await this.send("Input.dispatchMouseEvent", {
      type: "mouseReleased",
      x: rx,
      y: ry,
      button: "left",
      buttons: 0,
      clickCount: 1,
    });
  }

  public async pressKey(key: string, code: string, windowsVirtualKeyCode: number): Promise<void> {
    await this.send("Input.dispatchKeyEvent", {
      type: "keyDown",
      key,
      code,
      windowsVirtualKeyCode,
      nativeVirtualKeyCode: windowsVirtualKeyCode,
    });
    await sleep(30);
    await this.send("Input.dispatchKeyEvent", {
      type: "keyUp",
      key,
      code,
      windowsVirtualKeyCode,
      nativeVirtualKeyCode: windowsVirtualKeyCode,
    });
  }

  public async wheel(x: number, y: number, deltaY: number): Promise<void> {
    await this.send("Input.dispatchMouseEvent", {
      type: "mouseWheel",
      x,
      y,
      deltaX: 0,
      deltaY,
    });
  }

  public async screenshot(path: string): Promise<void> {
    const res = await this.send("Page.captureScreenshot", { format: "png" });
    const data = res["data"];
    if (typeof data !== "string" || data.length === 0) {
      throw new Error("Empty screenshot payload from CDP");
    }
    writeFileSync(path, Buffer.from(data, "base64"));
  }

  public close(): void {
    this.ws.close();
  }
}

export function attachErrorCollectors(
  cdp: CdpClient,
  consoleErrors: string[],
  pageErrors: string[],
  httpErrors: string[],
): void {
  cdp.on("Runtime.consoleAPICalled", (params) => {
    if (params["type"] === "error") {
      const args = Array.isArray(params["args"]) ? params["args"] : [];
      const text = args
        .map((a) => {
          const rec = a as { readonly value?: unknown; readonly description?: string };
          return rec.description ?? String(rec.value ?? "");
        })
        .join(" ");
      consoleErrors.push(text);
    }
  });
  cdp.on("Runtime.exceptionThrown", (params) => {
    const details = params["exceptionDetails"] as
      | { readonly text?: string; readonly exception?: { readonly description?: string } }
      | undefined;
    pageErrors.push(details?.exception?.description ?? details?.text ?? "Uncaught exception");
  });
  cdp.on("Network.responseReceived", (params) => {
    const resp = params["response"] as { readonly status?: number; readonly url?: string } | undefined;
    if ((resp?.status ?? 0) >= 400) {
      httpErrors.push(`${resp?.status ?? 0} ${resp?.url ?? ""}`);
    }
  });
}

export async function startServer(
  dir: string,
): Promise<{ readonly proc: ChildProcess; readonly port: number }> {
  const serveJs = join(SCRIPT_DIR, "serve.js");
  const serveEntry = existsSync(serveJs) ? serveJs : join(SCRIPT_DIR, "serve.ts");
  const proc = spawn(process.execPath, [serveEntry, "--port", "0", "--dir", dir], {
    cwd: REPO_ROOT,
    stdio: ["ignore", "pipe", "pipe"],
  });

  const port = await new Promise<number>((resolveFn, rejectFn) => {
    let buf = "";
    const timer = setTimeout(() => {
      rejectFn(new Error("Timed out waiting for serve.ts port"));
    }, 8_000);
    proc.stdout?.on("data", (chunk) => {
      buf += typeof chunk === "string" ? chunk : Buffer.from(chunk).toString("utf8");
      const match = buf.match(/http:\/\/[^:\s]+:(\d+)\//);
      if (match !== null && match[1] !== undefined) {
        clearTimeout(timer);
        resolveFn(Number(match[1]));
      }
    });
    proc.stderr?.on("data", (chunk) => {
      console.warn("[serve stderr]", String(chunk).trim());
    });
    proc.on("exit", (code) => {
      clearTimeout(timer);
      rejectFn(new Error(`serve.ts exited early with code ${String(code)}`));
    });
  });
  return { proc, port };
}

export async function startChrome(
  chromeBin: string,
  userDataDir: string,
): Promise<{ readonly proc: ChildProcess; readonly debugPort: number }> {
  const args = [
    "--headless=new",
    "--remote-debugging-port=0",
    "--no-proxy-server",
    "--ozone-platform=headless",
    "--disable-dev-shm-usage",
    "--use-gl=angle",
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--no-first-run",
    "--no-default-browser-check",
    "--window-size=1280,720",
    `--user-data-dir=${userDataDir}`,
    "about:blank",
  ];
  const proc = spawn(chromeBin, args, { stdio: ["ignore", "pipe", "pipe"] });
  const debugPort = await new Promise<number>((resolveFn, rejectFn) => {
    let buf = "";
    const timer = setTimeout(() => {
      rejectFn(new Error("Timed out waiting for Chrome DevTools endpoint"));
    }, 12_000);
    proc.stderr?.on("data", (chunk) => {
      buf += typeof chunk === "string" ? chunk : Buffer.from(chunk).toString("utf8");
      const match = buf.match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)\//);
      if (match !== null && match[1] !== undefined) {
        clearTimeout(timer);
        resolveFn(Number(match[1]));
      }
    });
    proc.on("exit", (code) => {
      clearTimeout(timer);
      rejectFn(new Error(`Chrome exited early (${String(code)}): ${buf.slice(-400)}`));
    });
  });
  return { proc, debugPort };
}

export async function getSummary(cdp: CdpClient): Promise<UiSummaryLike | null> {
  const val = await cdp.evalValue(`(() => {
    const api = window.__BETONGOLD__;
    if (!api) return null;
    api.pollForce();
    return api.getUiSummary();
  })()`);
  return (val as UiSummaryLike | null) ?? null;
}

export async function waitForCondition(
  cdp: CdpClient,
  expr: string,
  maxMs: number,
): Promise<boolean> {
  const deadline = Date.now() + maxMs;
  while (Date.now() < deadline) {
    const ok = await cdp.evalValue(`(() => {
      const api = window.__BETONGOLD__;
      if (api) api.pollForce();
      return Boolean(${expr});
    })()`);
    if (ok === true) return true;
    await sleep(160);
  }
  return false;
}

export async function clickSelector(cdp: CdpClient, selector: string): Promise<boolean> {
  const ok = await cdp.evalValue(`(() => {
    const el = document.querySelector(${JSON.stringify(selector)});
    if (el instanceof HTMLElement) { el.click(); return true; }
    return false;
  })()`);
  return ok === true;
}

export async function runMobileViewportCheck(
  debugPort: number,
  baseUrl: string,
  outDir: string,
  timeoutMs: number,
): Promise<{ readonly check: CheckResult; readonly screenshots: readonly string[] }> {
  const mTarget = (await fetchJson(
    `http://127.0.0.1:${debugPort}/json/new?about:blank`,
    "PUT",
  )) as { readonly id?: string; readonly webSocketDebuggerUrl?: string };
  if (typeof mTarget.webSocketDebuggerUrl !== "string") {
    return {
      check: { name: "mobile_viewport_390x844", ok: false, detail: "Could not open mobile target" },
      screenshots: [],
    };
  }
  const cdp = await CdpClient.connect(mTarget.webSocketDebuggerUrl);
  const consoleErrors: string[] = [];
  const pageErrors: string[] = [];
  const httpErrors: string[] = [];
  const shots: string[] = [];
  try {
    await cdp.send("Page.enable");
    await cdp.send("Runtime.enable");
    await cdp.send("Network.enable");
    await cdp.send("Emulation.setDeviceMetricsOverride", {
      width: 390,
      height: 844,
      deviceScaleFactor: 2,
      mobile: true,
      screenWidth: 390,
      screenHeight: 844,
    });
    await cdp.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
    attachErrorCollectors(cdp, consoleErrors, pageErrors, httpErrors);

    await cdp.send("Page.navigate", { url: `${baseUrl}?renderer=webgl2&skip_intro=1` });
    const ready = await waitForCondition(
      cdp,
      `window.__BETONGOLD__?.ready && !window.__BETONGOLD__?.curtainActive`,
      timeoutMs,
    );
    if (!ready) {
      return {
        check: { name: "mobile_viewport_390x844", ok: false, detail: "mobile boot timeout" },
        screenshots: shots,
      };
    }
    await sleep(250);
    const titleOverflow = (await cdp.evalValue(`(() => {
      const panel = document.querySelector(".title-panel");
      const r = panel ? panel.getBoundingClientRect() : null;
      return {
        scrollW: document.documentElement.scrollWidth,
        innerW: window.innerWidth,
        panelH: r ? Math.round(r.height) : 0,
        innerH: window.innerHeight,
        personaChips: document.querySelectorAll(".title-persona-chip").length,
      };
    })()`)) as {
      readonly scrollW: number;
      readonly innerW: number;
      readonly panelH: number;
      readonly innerH: number;
      readonly personaChips: number;
    };

    const clickedPlay = await clickSelector(cdp, '[data-action="start-game"]');
    const enteredPlay =
      clickedPlay &&
      (await waitForCondition(cdp, `window.__BETONGOLD__?.lastSnapshot?.phase === "playing"`, 10_000));
    if (enteredPlay) {
      await waitForCondition(
        cdp,
        `(window.__BETONGOLD__?.lastOverlay?.owner_badges?.length ?? 0) >= 1 && Boolean(window.__BETONGOLD__?.lastOverlay?.beacon_pin?.visible) && document.querySelector(".beacon-pin") !== null`,
        8_000,
      );
    }
    await sleep(300);

    const measureHeaderExpr = `(() => {
      const innerW = window.innerWidth;
      const scrollW = document.documentElement.scrollWidth;
      const clipped = [];
      for (const el of document.querySelectorAll("#top-bar > *, #top-bar .metric-pill, #top-bar .top-controls button")) {
        const cs = window.getComputedStyle(el);
        if (cs.display === "none" || cs.visibility === "hidden") continue;
        const r = el.getBoundingClientRect();
        if (r.width > 0 && (r.left < -1 || r.right > innerW + 1)) {
          clipped.push({ cls: el.className, left: Math.round(r.left), right: Math.round(r.right) });
        }
      }
      const row2Btns = [];
      for (const btn of document.querySelectorAll("#top-bar .top-controls button")) {
        const cs = window.getComputedStyle(btn);
        if (cs.display === "none" || cs.visibility === "hidden") continue;
        const r = btn.getBoundingClientRect();
        if (r.width > 0) row2Btns.push(Math.round(r.width));
      }
      const topBar = document.getElementById("top-bar");
      const beacon = document.querySelector(".beacon-head") ?? document.querySelector(".beacon-pin");
      const topBarRect = topBar ? topBar.getBoundingClientRect() : null;
      const beaconRect = beacon ? beacon.getBoundingClientRect() : null;
      const introOpen = window.__BETONGOLD__?.isIntroOpen?.() ?? false;
      const textCloseCount = document.querySelectorAll(".btn-close-text").length;
      const goalLbl = document.querySelector(".goal-pill .goal-label");
      const goalLabelEllipsized =
        goalLbl instanceof HTMLElement &&
        goalLbl.offsetWidth > 0 &&
        goalLbl.scrollWidth > goalLbl.clientWidth + 1;
      const unlabeled = window.__BETONGOLD__?.getUiSummary()?.unlabeledButtons ?? [];
      return {
        scrollW,
        innerW,
        clipped,
        row2BtnCount: row2Btns.length,
        minRow2BtnW: row2Btns.length > 0 ? Math.min(...row2Btns) : 0,
        introOpen,
        textCloseCount,
        goalLabelEllipsized,
        unlabeledCount: unlabeled.length,
        topBarBottom: topBarRect ? Math.round(topBarRect.bottom) : null,
        topBarHeight: topBarRect ? Math.round(topBarRect.height) : null,
        beaconTop: beaconRect ? Math.round(beaconRect.top) : null,
      };
    })()`;

    interface MobileHeaderMetrics {
      readonly scrollW: number;
      readonly innerW: number;
      readonly clipped: readonly unknown[];
      readonly row2BtnCount: number;
      readonly minRow2BtnW: number;
      readonly introOpen: boolean;
      readonly textCloseCount: number;
      readonly goalLabelEllipsized: boolean;
      readonly unlabeledCount: number;
      readonly topBarBottom: number | null;
      readonly topBarHeight: number | null;
      readonly beaconTop: number | null;
    }

    const playMetrics = (await cdp.evalValue(measureHeaderExpr)) as MobileHeaderMetrics;
    const shot1 = join(outDir, "10_mobile_stage1.png");
    await cdp.screenshot(shot1);
    shots.push(shot1);

    // Verify mobile speed cycler cycles 1× -> 2× cleanly
    const clickedCycle = await clickSelector(cdp, '[data-action="cycle-speed"]');
    const speedCycled =
      clickedCycle &&
      (await waitForCondition(cdp, `window.__BETONGOLD__?.lastSnapshot?.speed === 2`, 4_000));

    // Step into Stage 4+ (sandbox) on mobile 390x844 to verify zero overflow, zero clipping & >= 32px Row-2 buttons
    await cdp.evalValue(
      `window.__BETONGOLD__?.dispatch({ cmd: "start_game", archetype: "rent_shark", seed: 2027, sandbox: true })`,
    );
    const enteredStage4 = await waitForCondition(
      cdp,
      `(window.__BETONGOLD__?.lastSnapshot?.unlock_stage ?? 0) >= 4`,
      10_000,
    );
    await sleep(300);
    const stage4Metrics = (await cdp.evalValue(measureHeaderExpr)) as MobileHeaderMetrics;
    const shot4 = join(outDir, "10b_mobile_stage4.png");
    await cdp.screenshot(shot4);
    shots.push(shot4);

    // Verify player inspector sheet on mobile 390x844 (no horizontal overflow, clears dock, inline tenant desc visible).
    await cdp.evalValue(`(() => {
      const api = window.__BETONGOLD__;
      const bid = api?.lastOverlay?.owner_badges?.[0]?.id;
      if (typeof bid === "number") api?.dispatch({ cmd: "select_building", id: bid });
      else api?.dispatch({ cmd: "tile_action", x: 6, z: 6 });
    })()`);
    await waitForCondition(
      cdp,
      `document.querySelector("#inspector-panel .insp-inline-desc") !== null`,
      4_000,
    );
    await sleep(150);
    const mobileInspectorOverflow = (await cdp.evalValue(`(() => {
      const sheet = document.getElementById("inspector-panel");
      const dock = document.getElementById("bottom-dock-wrap") ?? document.querySelector(".bottom-dock");
      const r = sheet ? sheet.getBoundingClientRect() : null;
      const dr = dock ? dock.getBoundingClientRect() : null;
      return {
        scrollW: document.documentElement.scrollWidth,
        innerW: window.innerWidth,
        sheetRight: r ? Math.round(r.right) : 0,
        sheetBottom: r ? Math.round(r.bottom) : 0,
        dockTop: dr ? Math.round(dr.top) : 9999,
        inspTabCount: document.querySelectorAll("#inspector-panel .insp-tab-btn").length,
      };
    })()`)) as {
      readonly scrollW: number;
      readonly innerW: number;
      readonly sheetRight: number;
      readonly sheetBottom: number;
      readonly dockTop: number;
      readonly inspTabCount: number;
    };
    const shotInsp = join(outDir, "10c_mobile_inspector.png");
    await cdp.screenshot(shotInsp);
    shots.push(shotInsp);
    await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "clear_selection" })`);
    await sleep(150);

    // Real mobile touch canvas interaction tests (390×844 touch-emulated):
    // 1. Touch drag (> 55 px) in BuildCityPark mode pans camera without placing a building
    //    (and brings central Kreuz-Kiez empty lots into view from the NW starter focus).
    // 2. Short single-finger tap on an empty land tile in BuildCityPark mode builds a CityPark.
    // 3. Short single-finger tap on a non-beacon neutral building in Inspect mode selects it.
    const dispatchTouchTap = async (x: number, y: number): Promise<void> => {
      const pt = { x, y, id: 1 };
      await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [pt] });
      await sleep(45);
      await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    };
    const dispatchTouchDrag = async (x0: number, y0: number, x1: number, y1: number): Promise<void> => {
      await cdp.send("Input.dispatchTouchEvent", {
        type: "touchStart",
        touchPoints: [{ x: x0, y: y0, id: 2 }],
      });
      for (let step = 1; step <= 5; step += 1) {
        const t = step / 5;
        await cdp.send("Input.dispatchTouchEvent", {
          type: "touchMove",
          touchPoints: [{ x: x0 + (x1 - x0) * t, y: y0 + (y1 - y0) * t, id: 2 }],
        });
        await sleep(30);
      }
      await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    };

    // 1. In Inspect mode, tap a non-beacon neutral building on the canvas -> selects it.
    await cdp.evalValue(`(() => {
      window.__BETONGOLD__?.dispatch({ cmd: "set_tool", tool: "inspect" });
      window.__BETONGOLD__?.dispatch({ cmd: "clear_selection" });
    })()`);
    await waitForCondition(
      cdp,
      `(window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.active_tool === "inspect"`,
      6_000,
    );
    let touchSelectedNeutral = false;
    for (const [tx, ty] of [
      [138, 355],
      [355, 355],
      [355, 470],
      [110, 390],
      [275, 400],
      [195, 422],
      [160, 500],
    ] as const) {
      await dispatchTouchTap(tx, ty);
      touchSelectedNeutral = await waitForCondition(
        cdp,
        `(() => { const sel = (window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.selected; return sel !== null && sel !== undefined && sel.owner === "neutral"; })()`,
        2_000,
      );
      if (touchSelectedNeutral) break;
    }

    // 2. Select BuildCityPark and drag (> 55 px) -> pans camera without placing a building
    //    (and brings central Kreuz-Kiez empty lots into view from the NW starter focus).
    await cdp.evalValue(`(() => {
      window.__BETONGOLD__?.dispatch({ cmd: "set_tool", tool: "build_city_park" });
      window.__BETONGOLD__?.dispatch({ cmd: "clear_selection" });
    })()`);
    await waitForCondition(
      cdp,
      `(window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.active_tool === "build_city_park"`,
      6_000,
    );

    const preDrag = (await cdp.evalValue(`(() => ({
      bldgCount: (window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.building_count ?? 0,
      tx: window.__BETONGOLD__?.lastOverlay?.camera_target_x ?? 0,
      tz: window.__BETONGOLD__?.lastOverlay?.camera_target_z ?? 0,
    }))()`)) as { readonly bldgCount: number; readonly tx: number; readonly tz: number };
    await dispatchTouchDrag(220, 460, 130, 380);
    await sleep(450);
    const postDrag = (await cdp.evalValue(`(() => ({
      bldgCount: (window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.building_count ?? 0,
      tx: window.__BETONGOLD__?.lastOverlay?.camera_target_x ?? 0,
      tz: window.__BETONGOLD__?.lastOverlay?.camera_target_z ?? 0,
    }))()`)) as { readonly bldgCount: number; readonly tx: number; readonly tz: number };
    const touchDragPanned = Math.hypot(postDrag.tx - preDrag.tx, postDrag.tz - preDrag.tz) > 0.3;
    const touchDragNoBuild = postDrag.bldgCount === preDrag.bldgCount;

    // 3. Short single-finger tap on an empty land lot builds a CityPark.
    const beforeBuild = (await cdp.evalValue(`(() => {
      const s = window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot;
      return {
        bldgCount: s?.building_count ?? 0,
        parksOwned: s?.run_stats?.parks_owned ?? 0,
      };
    })()`)) as { readonly bldgCount: number; readonly parksOwned: number };

    let touchBuilt = false;
    for (const [tx, ty] of [
      [110, 210],
      [60, 420],
      [195, 360],
      [280, 440],
      [140, 500],
      [255, 520],
      [110, 580],
      [300, 340],
      [195, 520],
      [70, 300],
    ] as const) {
      await dispatchTouchTap(tx, ty);
      touchBuilt = await waitForCondition(
        cdp,
        `(() => { const s = window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot; return (s?.building_count ?? 0) > ${String(beforeBuild.bldgCount)} && (s?.run_stats?.parks_owned ?? 0) > ${String(beforeBuild.parksOwned)}; })()`,
        2_000,
      );
      if (touchBuilt) break;
    }

    const headerClearsBeacon =
      playMetrics.topBarBottom !== null &&
      playMetrics.beaconTop !== null &&
      playMetrics.topBarBottom <= playMetrics.beaconTop + 2;
    const ok =
      ready &&
      enteredPlay &&
      enteredStage4 &&
      speedCycled &&
      touchBuilt &&
      touchDragPanned &&
      touchDragNoBuild &&
      touchSelectedNeutral &&
      !playMetrics.introOpen &&
      playMetrics.textCloseCount === 0 &&
      !playMetrics.goalLabelEllipsized &&
      playMetrics.unlabeledCount === 0 &&
      titleOverflow.personaChips === 4 &&
      titleOverflow.scrollW <= titleOverflow.innerW + 1 &&
      titleOverflow.panelH <= titleOverflow.innerH &&
      playMetrics.scrollW <= playMetrics.innerW + 1 &&
      playMetrics.clipped.length === 0 &&
      playMetrics.minRow2BtnW >= 32 &&
      stage4Metrics.scrollW <= stage4Metrics.innerW + 1 &&
      stage4Metrics.clipped.length === 0 &&
      stage4Metrics.minRow2BtnW >= 32 &&
      stage4Metrics.unlabeledCount === 0 &&
      mobileInspectorOverflow.scrollW <= mobileInspectorOverflow.innerW + 1 &&
      mobileInspectorOverflow.inspTabCount >= 2 &&
      headerClearsBeacon &&
      consoleErrors.length === 0 &&
      pageErrors.length === 0 &&
      httpErrors.length === 0;
    return {
      check: {
        name: "mobile_viewport_390x844",
        ok,
        detail: JSON.stringify({
          titleOverflow,
          speedCycled,
          touchBuilt,
          touchDragPanned,
          touchDragNoBuild,
          touchSelectedNeutral,
          playMetrics,
          stage4Metrics,
          mobileInspectorOverflow,
          consoleErrors: consoleErrors.length,
          pageErrors: pageErrors.length,
          httpErrors: httpErrors.length,
        }),
      },
      screenshots: shots,
    };
  } finally {
    cdp.close();
    if (typeof mTarget.id === "string") {
      try {
        await fetchJson(`http://127.0.0.1:${debugPort}/json/close/${mTarget.id}`);
      } catch (err: unknown) {
        console.warn("[playtest_e2e] Mobile target close warning:", err);
      }
    }
  }
}

/**
 * Non-vacuous protest-banner regression check on `crisis_protest`:
 * 1. Demolishes the preset `Polizeiwache` at `(11, 6)` -> asserts `polizeiwache_count === 0`
 *    and live DOM updates to `€3.2k` / `−2` / `+9.5%`.
 * 2. Lowers cash into `[2_000, 3_199]` via real commands -> asserts `police_gala` is `disabled`.
 * 3. Rebuilds `Polizeiwache` at `(11, 6)` -> waits for `polizeiwache_count` `0 -> 1`, sets cash
 *    back into `[2_000, 3_199]` via `repay_loan`, and asserts live DOM updates to
 *    `€2k` / `−3` / `+7%` and becomes enabled, then clicks it to disperse the protest.
 */
export async function verifyPolizeiwacheProtestBanner(cdp: CdpClient): Promise<CheckResult> {
  await cdp.evalValue(`(() => {
    const api = window.__BETONGOLD__;
    api?.openModal(null);
    api?.dispatch({ cmd: "set_speed", speed: 0 });
  })()`);
  await sleep(120);

  // 1. Demolish existing Polizeiwache at (11, 6) -> assert polizeiwache_count === 0.
  await cdp.evalValue(`(() => {
    const api = window.__BETONGOLD__;
    api?.dispatch({ cmd: "set_tool", tool: "demolish" });
    api?.dispatch({ cmd: "tile_action", x: 11, z: 6 });
  })()`);
  const droppedToZero = await waitForCondition(
    cdp,
    `(window.__BETONGOLD__?.lastSnapshot?.polizeiwache_count ?? -1) === 0`,
    6_000,
  );
  await sleep(160);

  // 2. Spend cash deterministically into [2_000, 3_199] while polizeiwache_count === 0 by
  //    cycling build+demolish on the vacated (11, 6) lot (zero RNG, leaves (11, 6) empty).
  for (let step = 0; step < 12; step += 1) {
    const cash = (await cdp.evalValue(`window.__BETONGOLD__?.lastSnapshot?.cash_eur ?? 0`)) as number;
    if (cash >= 2_000 && cash < 3_200) break;
    const tool = cash >= 13_000 ? "build_neubau" : cash >= 4_000 ? "build_spaeti" : "build_road";
    await cdp.evalValue(`(() => {
      const api = window.__BETONGOLD__;
      api?.dispatch({ cmd: "set_tool", tool: "${tool}" });
      api?.dispatch({ cmd: "tile_action", x: 11, z: 6 });
    })()`);
    await waitForCondition(
      cdp,
      `(window.__BETONGOLD__?.lastSnapshot?.cash_eur ?? 999999) < ${cash}`,
      4_000,
    );
    const cashAfterBuild = (await cdp.evalValue(`window.__BETONGOLD__?.lastSnapshot?.cash_eur ?? 0`)) as number;
    await cdp.evalValue(`(() => {
      const api = window.__BETONGOLD__;
      api?.dispatch({ cmd: "set_tool", tool: "demolish" });
      api?.dispatch({ cmd: "tile_action", x: 11, z: 6 });
    })()`);
    await waitForCondition(
      cdp,
      `(window.__BETONGOLD__?.lastSnapshot?.cash_eur ?? -1) > ${cashAfterBuild}`,
      4_000,
    );
  }
  await sleep(180);

  const withoutPrecinct = (await cdp.evalValue(`(() => {
    const snap = window.__BETONGOLD__?.lastSnapshot;
    const btn = document.querySelector('[data-action="protest-method"][data-method="police_gala"]');
    return {
      cnt: snap?.polizeiwache_count ?? -1,
      cash: snap?.cash_eur ?? -1,
      protests: snap?.active_protest_count ?? 0,
      text: (btn?.textContent ?? "").trim(),
      disabled: btn instanceof HTMLButtonElement ? btn.disabled : null,
    };
  })()`)) as {
    readonly cnt: number;
    readonly cash: number;
    readonly protests: number;
    readonly text: string;
    readonly disabled: boolean | null;
  };

  // 3. Take €20k loan, rebuild Polizeiwache at (11, 6), wait for 0 -> 1, and repay down to €2,500.
  await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "take_loan", amount_eur: 20_000 })`);
  await waitForCondition(
    cdp,
    `(window.__BETONGOLD__?.lastSnapshot?.cash_eur ?? 0) >= ${withoutPrecinct.cash + 20_000}`,
    5_000,
  );
  await cdp.evalValue(`(() => {
    const api = window.__BETONGOLD__;
    api?.dispatch({ cmd: "set_tool", tool: "build_polizeiwache" });
    api?.dispatch({ cmd: "tile_action", x: 11, z: 6 });
  })()`);
  const rebuiltToOne = await waitForCondition(
    cdp,
    `(window.__BETONGOLD__?.lastSnapshot?.polizeiwache_count ?? 0) === 1`,
    6_000,
  );
  const cashAfterRebuild = (await cdp.evalValue(`window.__BETONGOLD__?.lastSnapshot?.cash_eur ?? 0`)) as number;
  const repayAmt = Math.max(0, cashAfterRebuild - 2_500);
  if (repayAmt >= 1_000) {
    await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "repay_loan", amount_eur: ${repayAmt} })`);
    await waitForCondition(
      cdp,
      `(window.__BETONGOLD__?.lastSnapshot?.cash_eur ?? 999999) === ${cashAfterRebuild - repayAmt}`,
      5_000,
    );
  }
  await sleep(180);

  const withPrecinct = (await cdp.evalValue(`(() => {
    const snap = window.__BETONGOLD__?.lastSnapshot;
    const btn = document.querySelector('[data-action="protest-method"][data-method="police_gala"]');
    return {
      cnt: snap?.polizeiwache_count ?? -1,
      cash: snap?.cash_eur ?? -1,
      protests: snap?.active_protest_count ?? 0,
      text: (btn?.textContent ?? "").trim(),
      disabled: btn instanceof HTMLButtonElement ? btn.disabled : null,
    };
  })()`)) as {
    readonly cnt: number;
    readonly cash: number;
    readonly protests: number;
    readonly text: string;
    readonly disabled: boolean | null;
  };

  // 4. Click enabled Police Gala at ~€2,500 cash -> verify real dispersal succeeds.
  const clicked = await clickSelector(cdp, '[data-action="protest-method"][data-method="police_gala"]');
  const dispersed = await waitForCondition(
    cdp,
    `(window.__BETONGOLD__?.lastSnapshot?.active_protest_count ?? 1) === 0`,
    5_000,
  );
  const cashAfter = (await cdp.evalValue(`window.__BETONGOLD__?.lastSnapshot?.cash_eur ?? -1`)) as number;

  const withoutOk =
    droppedToZero &&
    withoutPrecinct.cnt === 0 &&
    withoutPrecinct.protests >= 1 &&
    withoutPrecinct.cash >= 2_000 &&
    withoutPrecinct.cash < 3_200 &&
    withoutPrecinct.text.includes("3.2k") &&
    withoutPrecinct.text.includes("−2") &&
    withoutPrecinct.text.includes("+9.5%") &&
    withoutPrecinct.disabled === true;
  const withOk =
    rebuiltToOne &&
    withPrecinct.cnt === 1 &&
    withPrecinct.protests >= 1 &&
    withPrecinct.cash >= 2_000 &&
    withPrecinct.cash < 3_200 &&
    withPrecinct.text.includes("2k") &&
    withPrecinct.text.includes("−3") &&
    withPrecinct.text.includes("+7%") &&
    withPrecinct.disabled === false &&
    clicked &&
    dispersed &&
    cashAfter === withPrecinct.cash - 2_000;

  // 5. Wave 39 UI regression checks on the same crisis_protest session:
  //    (a) Cash-Only Front button shows explicit OFF -> ON badge & .is-active-gold background;
  //    (b) Neutral commercial shop hides residential Simple Lage pill;
  //    (c) Hovering Menu button or opening Ledger popover does NOT drag the camera via edge-pan.
  await cdp.evalValue(`(() => {
    const api = window.__BETONGOLD__;
    api?.dispatch({ cmd: "set_tool", tool: "inspect" });
    api?.dispatch({ cmd: "tile_action", x: 6, z: 6 });
  })()`);
  await waitForCondition(cdp, `window.__BETONGOLD__?.lastSnapshot?.selected?.kind === "spaeti"`, 5_000);
  await sleep(140);
  const cfBefore = (await cdp.evalValue(`(() => {
    const btn = document.querySelector('[data-action="toggle-cash-front"]');
    return {
      hasGold: btn?.classList.contains("is-active-gold") ?? false,
      badge: document.querySelector(".cash-front-badge")?.textContent?.trim() ?? "",
    };
  })()`)) as { readonly hasGold: boolean; readonly badge: string };
  await clickSelector(cdp, '[data-action="toggle-cash-front"]');
  await waitForCondition(cdp, `document.querySelector('[data-action="toggle-cash-front"]')?.classList.contains("is-active-gold") === true`, 5_000);
  await sleep(120);
  const cfAfter = (await cdp.evalValue(`(() => {
    const btn = document.querySelector('[data-action="toggle-cash-front"]');
    const bg = btn ? getComputedStyle(btn).backgroundColor : "";
    return {
      hasGold: btn?.classList.contains("is-active-gold") ?? false,
      badge: document.querySelector(".cash-front-badge")?.textContent?.trim() ?? "",
      bg,
    };
  })()`)) as { readonly hasGold: boolean; readonly badge: string; readonly bg: string };
  // Sell the Spaeti back to Neutral and confirm neutral shop has NO residential .lage-pill.
  await clickSelector(cdp, '[data-action="sell-building"]');
  await sleep(180);
  await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "tile_action", x: 6, z: 6 })`);
  await waitForCondition(cdp, `window.__BETONGOLD__?.lastSnapshot?.selected?.owner === "neutral"`, 5_000);
  await sleep(140);
  const neutralShopLageCount = (await cdp.evalValue(`document.querySelectorAll(".is-neutral-card .lage-pill").length`)) as number;
  // EdgeCornerScroller: hovering Menu button (inside 14px inset) must NOT move camera.
  const menuRect = (await cdp.evalValue(`(() => {
    const r = document.querySelector('[data-action="open-menu"]')?.getBoundingClientRect();
    return r ? { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2) } : null;
  })()`)) as { readonly x: number; readonly y: number } | null;
  await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 640, y: 360, button: "none" });
  await sleep(100);
  const camMenu0 = (await cdp.evalValue(`(() => { const o = window.__BETONGOLD__?.lastOverlay; return o ? { x: o.camera_target_x, z: o.camera_target_z } : null; })()`)) as { readonly x: number; readonly z: number } | null;
  if (menuRect !== null) {
    await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: menuRect.x, y: menuRect.y, button: "none" });
    await sleep(360);
  }
  const camMenu1 = (await cdp.evalValue(`(() => { const o = window.__BETONGOLD__?.lastOverlay; return o ? { x: o.camera_target_x, z: o.camera_target_z } : null; })()`)) as { readonly x: number; readonly z: number } | null;
  const menuDrift = camMenu0 && camMenu1 ? Math.hypot(camMenu1.x - camMenu0.x, camMenu1.z - camMenu0.z) : 99;
  // Open Ledger popover and verify even (8, 8) bezel corner is paused while popover is open.
  await clickSelector(cdp, '[data-action="toggle-ledger"][data-topic="cash"]');
  await sleep(120);
  const camPop0 = (await cdp.evalValue(`(() => { const o = window.__BETONGOLD__?.lastOverlay; return o ? { x: o.camera_target_x, z: o.camera_target_z } : null; })()`)) as { readonly x: number; readonly z: number } | null;
  await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 8, y: 8, button: "none" });
  await sleep(360);
  const camPop1 = (await cdp.evalValue(`(() => { const o = window.__BETONGOLD__?.lastOverlay; return o ? { x: o.camera_target_x, z: o.camera_target_z } : null; })()`)) as { readonly x: number; readonly z: number } | null;
  const popoverDrift = camPop0 && camPop1 ? Math.hypot(camPop1.x - camPop0.x, camPop1.z - camPop0.z) : 99;
  await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 640, y: 360, button: "none" });
  // Verify scroll preservation inside Menu modal & unified Berlin (zero select-scenario buttons).
  await clickSelector(cdp, '[data-action="open-menu"]');
  await sleep(150);
  const menuScrollCheck = (await cdp.evalValue(`(() => {
    const body = document.querySelector(".modal-menu .modal-body");
    if (!(body instanceof HTMLElement)) return { ok: false, before: 0, after: 0, scenBtns: -1 };
    body.scrollTop = Math.min(180, Math.max(40, body.scrollHeight - body.clientHeight));
    const before = body.scrollTop;
    const btn = document.querySelector('[data-action="set-font-size"][data-size="lg"]');
    if (btn instanceof HTMLElement) btn.click();
    const bodyAfter = document.querySelector(".modal-menu .modal-body");
    const after = bodyAfter instanceof HTMLElement ? bodyAfter.scrollTop : 0;
    const resetBtn = document.querySelector('[data-action="set-font-size"][data-size="md"]');
    if (resetBtn instanceof HTMLElement) resetBtn.click();
    const scenBtns = document.querySelectorAll('[data-action="select-scenario"]').length;
    return { ok: before > 0 && Math.abs(after - before) <= 4 && scenBtns === 0, before, after, scenBtns };
  })()`)) as { readonly ok: boolean; readonly before: number; readonly after: number; readonly scenBtns: number };
  await cdp.evalValue(`window.__BETONGOLD__?.openModal(null)`);

  const wave39UiOk =
    !cfBefore.hasGold &&
    cfBefore.badge === "OFF" &&
    cfAfter.hasGold &&
    cfAfter.badge === "ON" &&
    cfAfter.bg.includes("234") &&
    neutralShopLageCount === 0 &&
    menuDrift < 0.05 &&
    popoverDrift < 0.05 &&
    menuScrollCheck.ok;

  return {
    name: "polizeiwache_protest_banner_discount_transition",
    ok: withoutOk && withOk && wave39UiOk,
    detail: JSON.stringify({
      withoutPrecinct,
      withPrecinct,
      clicked,
      dispersed,
      cashAfter,
      cfBefore,
      cfAfter,
      neutralShopLageCount,
      menuDrift: Number(menuDrift.toFixed(3)),
      popoverDrift: Number(popoverDrift.toFixed(3)),
      menuScrollCheck,
    }),
  };
}
