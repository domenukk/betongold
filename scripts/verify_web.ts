import { spawn, type ChildProcess } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { request as httpRequest } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

interface VerifyOptions {
  readonly dir: string;
  readonly outDir: string;
  readonly timeoutMs: number;
  readonly chromeBin: string;
  readonly sandboxCsp: boolean;
  readonly demoScreens: boolean;
}

interface DemoChecksReport {
  readonly portraitsOk: boolean;
  readonly portraitsChecked: number;
  readonly minimapOk: boolean;
  readonly senateShot: string | null;
  readonly decreesShot: string | null;
  readonly empireShot: string | null;
  readonly menuShot: string | null;
  readonly inspectorShot: string | null;
  readonly dilemmaShot: string | null;
}

interface CdpResponse {
  readonly id?: number;
  readonly result?: Record<string, unknown>;
  readonly error?: { readonly message?: string };
  readonly method?: string;
  readonly params?: Record<string, unknown>;
}

interface RendererReport {
  readonly requested: "webgl2" | "webgpu";
  readonly actualBackend: string | null;
  readonly ok: boolean;
  readonly ready: boolean;
  readonly frameCount: number;
  readonly curtainGuardPassed: boolean;
  readonly playTransitionPassed: boolean;
  readonly modalExclusivityPassed: boolean;
  readonly escExitPassed: boolean;
  readonly toolBeforeEsc?: string | null;
  readonly toolAfterEsc?: string | null;
  readonly cleanHudPassed: boolean;
  readonly demoChecks?: DemoChecksReport;
  readonly consoleErrors: readonly string[];
  readonly pageErrors: readonly string[];
  readonly httpErrors: readonly string[];
  readonly screenshots: readonly string[];
  readonly failureReason: string | null;
}

interface WebGpuFallbackChecksReport {
  readonly ok: boolean;
  readonly missingFeatureFallbackOk: boolean;
  readonly missingFeatureBackend: string | null;
  readonly asyncInitFallbackOk: boolean;
  readonly asyncInitBackend: string | null;
  readonly asyncInitUrlSearch: string;
}

const SCRIPT_DIR = dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = existsSync(join(resolve(SCRIPT_DIR, ".."), "Cargo.toml"))
  ? resolve(SCRIPT_DIR, "..")
  : resolve(SCRIPT_DIR, "..", "..");

function parseArgs(argv: readonly string[]): VerifyOptions {
  let dir = join(REPO_ROOT, "dist", "web");
  let outDir = join(REPO_ROOT, "dist", "verify");
  let timeoutMs = 28_000;
  let chromeBin = "/usr/bin/google-chrome";
  let sandboxCsp = false;
  let demoScreens = false;

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--dir" && argv[i + 1] !== undefined) {
      dir = resolve(argv[i + 1] ?? dir);
      i += 1;
    } else if (arg === "--out-dir" && argv[i + 1] !== undefined) {
      outDir = resolve(argv[i + 1] ?? outDir);
      i += 1;
    } else if (arg === "--timeout-ms" && argv[i + 1] !== undefined) {
      timeoutMs = Math.max(5_000, Number(argv[i + 1]) || timeoutMs);
      i += 1;
    } else if (arg === "--chrome" && argv[i + 1] !== undefined) {
      chromeBin = argv[i + 1] ?? chromeBin;
      i += 1;
    } else if (arg === "--sandbox-csp") {
      sandboxCsp = true;
    } else if (arg === "--demo-screens") {
      demoScreens = true;
    } else if (arg === "-h" || arg === "--help") {
      console.log(
        "Usage: node scripts/verify_web.ts [--dir dist/web] [--out-dir dist/verify] [--timeout-ms 28000] [--sandbox-csp] [--demo-screens]",
      );
      process.exit(0);
    }
  }
  return { dir, outDir, timeoutMs, chromeBin, sandboxCsp, demoScreens };
}

async function terminateChild(proc: ChildProcess): Promise<void> {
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

function sleep(ms: number): Promise<void> {
  return new Promise((resolveFn) => {
    setTimeout(resolveFn, ms);
  });
}

function fetchJson(url: string, method: "GET" | "PUT" = "GET"): Promise<unknown> {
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

class CdpClient {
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
        console.warn("[verify_web] Malformed CDP message:", err);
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

  public async pressKey(key: string, code: string, keyCode: number): Promise<void> {
    await this.send("Input.dispatchKeyEvent", {
      type: "keyDown",
      key,
      code,
      windowsVirtualKeyCode: keyCode,
      nativeVirtualKeyCode: keyCode,
    });
    await this.send("Input.dispatchKeyEvent", {
      type: "keyUp",
      key,
      code,
      windowsVirtualKeyCode: keyCode,
      nativeVirtualKeyCode: keyCode,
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

async function startServer(
  dir: string,
  sandboxCsp: boolean,
): Promise<{ readonly proc: ChildProcess; readonly port: number }> {
  const serveJs = join(SCRIPT_DIR, "serve.js");
  const serveEntry = existsSync(serveJs) ? serveJs : join(SCRIPT_DIR, "serve.ts");
  const args = [serveEntry, "--port", "0", "--dir", dir];
  if (sandboxCsp) args.push("--sandbox-csp");

  const proc = spawn(process.execPath, args, {
    cwd: REPO_ROOT,
    stdio: ["ignore", "pipe", "pipe"],
  });

  const port = await new Promise<number>((resolveFn, rejectFn) => {
    let buf = "";
    const timer = setTimeout(() => {
      rejectFn(new Error("Timed out waiting for serve.ts to print bound port"));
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
      const text = typeof chunk === "string" ? chunk : Buffer.from(chunk).toString("utf8");
      console.warn("[serve stderr]", text.trim());
    });
    proc.on("exit", (code) => {
      clearTimeout(timer);
      rejectFn(new Error(`serve.ts exited early with code ${String(code)}`));
    });
  });

  return { proc, port };
}

async function startChrome(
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
  const proc = spawn(chromeBin, args, {
    stdio: ["ignore", "pipe", "pipe"],
  });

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
      rejectFn(new Error(`Chrome exited early with code ${String(code)}: ${buf.slice(-400)}`));
    });
  });

  return { proc, debugPort };
}

async function waitForFrames(
  cdp: CdpClient,
  minFrames: number,
  maxMs: number,
): Promise<number> {
  const deadline = Date.now() + maxMs;
  let frames = 0;
  while (Date.now() < deadline) {
    const val = await cdp.evalValue(`(() => {
      const api = window.__BETONGOLD__;
      if (!api) return 0;
      const snap = api.pollForce() ?? api.lastSnapshot;
      return snap && typeof snap.frame_count === "number" ? snap.frame_count : 0;
    })()`);
    if (typeof val === "number" && Number.isFinite(val)) {
      frames = val;
      if (frames >= minFrames) {
        return frames;
      }
    }
    await sleep(250);
  }
  return frames;
}

async function waitForTool(
  cdp: CdpClient,
  expected: string,
  maxMs: number,
): Promise<string | null> {
  const deadline = Date.now() + maxMs;
  let latest: string | null = null;
  while (Date.now() < deadline) {
    const val = await cdp.evalValue(`(() => {
      const api = window.__BETONGOLD__;
      if (!api) return null;
      const snap = api.pollForce() ?? api.lastSnapshot;
      return snap && typeof snap.active_tool === "string" ? snap.active_tool : null;
    })()`);
    latest = typeof val === "string" ? val : null;
    if (latest === expected) {
      return latest;
    }
    await sleep(250);
  }
  return latest;
}

async function verifyRenderer(
  debugPort: number,
  baseUrl: string,
  requested: "webgl2" | "webgpu",
  outDir: string,
  timeoutMs: number,
  captureShots: boolean,
  demoScreens: boolean,
): Promise<RendererReport> {
  const consoleErrors: string[] = [];
  const pageErrors: string[] = [];
  const httpErrors: string[] = [];
  const screenshots: string[] = [];

  const targetRes = (await fetchJson(
    `http://127.0.0.1:${debugPort}/json/new?about:blank`,
    "PUT",
  )) as { readonly id?: string; readonly webSocketDebuggerUrl?: string };
  if (typeof targetRes.webSocketDebuggerUrl !== "string") {
    throw new Error("Could not open new Chrome target");
  }

  const cdp = await CdpClient.connect(targetRes.webSocketDebuggerUrl);
  let actualBackend: string | null = null;
  let ready = false;
  let frameCount = 0;
  let curtainGuardPassed = false;
  let playTransitionPassed = false;
  let modalExclusivityPassed = false;
  let escExitPassed = false;
  let toolBeforeEsc: string | null = null;
  let toolAfterEsc: string | null = null;
  let cleanHudPassed = false;
  let demoChecks: DemoChecksReport | undefined;
  let failureReason: string | null = null;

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
      const status = resp?.status ?? 0;
      if (status >= 400) {
        httpErrors.push(`${status} ${resp?.url ?? ""}`);
      }
    });

    // Inject script to check behind-curtain hotkey guard right on document start
    await cdp.send("Page.navigate", { url: `${baseUrl}?renderer=${requested}` });
    await sleep(250);

    // Fire hotkeys while loading curtain is still active
    const duringCurtain = (await cdp.evalValue(`(() => {
      const api = window.__BETONGOLD__;
      return api ? { curtain: api.curtainActive, modal: api.activeModal, tray: api.buildTrayOpen } : null;
    })()`)) as { readonly curtain: boolean; readonly modal: string | null; readonly tray: boolean } | null;

    if (duringCurtain === null || duringCurtain.curtain) {
      await cdp.pressKey("Tab", "Tab", 9);
      await cdp.pressKey("b", "KeyB", 66);
      await cdp.pressKey("m", "KeyM", 77);
      await sleep(100);
      const afterCurtainKeys = (await cdp.evalValue(`(() => {
        const api = window.__BETONGOLD__;
        if (!api) return true;
        if (!api.curtainActive) return true;
        return api.activeModal === null && api.buildTrayOpen === false;
      })()`)) as boolean;
      curtainGuardPassed = afterCurtainKeys === true;
    } else {
      curtainGuardPassed = true;
    }

    // Wait for ready & curtain dismissed
    const deadline = Date.now() + timeoutMs;
    while (Date.now() < deadline) {
      const state = (await cdp.evalValue(`(() => {
        const api = window.__BETONGOLD__;
        if (!api) return null;
        return {
          ready: api.ready,
          curtain: api.curtainActive,
          backend: api.backend,
          err: api.lastError,
          frames: api.lastSnapshot ? api.lastSnapshot.frame_count : 0,
        };
      })()`)) as
        | {
            readonly ready: boolean;
            readonly curtain: boolean;
            readonly backend: string;
            readonly err: string | null;
            readonly frames: number;
          }
        | null;

      if (state !== null) {
        actualBackend = state.backend;
        frameCount = state.frames;
        if (state.err !== null) {
          failureReason = `WASM boot error: ${state.err}`;
          break;
        }
        if (state.ready && !state.curtain) {
          ready = true;
          break;
        }
      }
      await sleep(250);
    }

    if (!ready) {
      failureReason = failureReason ?? `Timed out waiting for ${requested} ready state`;
      if (captureShots) {
        const failShot = join(outDir, `${requested}_timeout.png`);
        await cdp.screenshot(failShot);
        screenshots.push(failShot);
      }
    } else {
      frameCount = Math.max(frameCount, await waitForFrames(cdp, 4, timeoutMs));
      if (captureShots) {
        const titleShot = join(outDir, `${requested}_title.png`);
        await cdp.screenshot(titleShot);
        screenshots.push(titleShot);
      }

      // Click PLAY
      const clicked = await cdp.evalValue(`(() => {
        const btn = document.querySelector('[data-action="start-game"]');
        if (btn instanceof HTMLElement) { btn.click(); return true; }
        return false;
      })()`);
      if (clicked === true) {
        const playDeadline = Date.now() + Math.min(timeoutMs, 10_000);
        while (Date.now() < playDeadline) {
          await sleep(200);
          const phase = await cdp.evalValue(
            `(window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.phase ?? null`,
          );
          if (phase === "playing") {
            playTransitionPassed = true;
            break;
          }
        }
      }

      if (playTransitionPassed) {
        await sleep(200);
        // Switch to sandbox (Stage 6) or hero_kreuzkiez so all modals, tools, and minimap are unlocked.
        await cdp.evalValue(`(() => {
          const api = window.__BETONGOLD__;
          if (!api) return;
          api.dispatch({ cmd: "start_game", archetype: "rent_shark", seed: 2027, sandbox: true });
        })()`);
        const stageDeadline = Date.now() + 15_000;
        while (Date.now() < stageDeadline) {
          await sleep(180);
          const st = await cdp.evalValue(
            `(window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.unlock_stage ?? 1`,
          );
          if (typeof st === "number" && st >= 4) break;
        }
        const stAfter = await cdp.evalValue(
          `(window.__BETONGOLD__?.lastSnapshot)?.unlock_stage ?? 1`,
        );
        if (typeof stAfter !== "number" || stAfter < 4) {
          await cdp.evalValue(`window.__BETONGOLD__?.loadGamestate("hero_kreuzkiez")`);
          await sleep(400);
        }
        await cdp.evalValue(`window.__BETONGOLD__?.pollForce()`);
        await sleep(150);

        const introAutoClosed = await cdp.evalValue(`window.__BETONGOLD__?.isIntroOpen() === false`);
        if (introAutoClosed !== true) {
          failureReason = "Sandbox start did not auto-close intro overlay";
        }

        // Verify N×N modal exclusivity across senate, menu & trophies
        const modalCheck = await cdp.evalValue(`(() => {
          const api = window.__BETONGOLD__;
          if (!api) return false;
          const modals = ["senate", "menu", "trophies"];
          for (const a of modals) {
            for (const b of modals) {
              api.openModal(a);
              if (document.querySelectorAll(".modal-sheet").length !== 1 || api.activeModal !== a) return false;
              api.openModal(b);
              if (document.querySelectorAll(".modal-sheet").length !== 1 || api.activeModal !== b) return false;
            }
          }
          api.openModal(null);
          return document.querySelectorAll(".modal-sheet").length === 0 && api.activeModal === null;
        })()`);
        modalExclusivityPassed = modalCheck === true && introAutoClosed === true;

        // Open build tray (B), select merge (M), press Esc to return to inspect
        await cdp.pressKey("b", "KeyB", 66);
        await sleep(120);
        await cdp.pressKey("m", "KeyM", 77);
        toolBeforeEsc = await waitForTool(cdp, "merge_block", 12_000);
        await cdp.pressKey("Escape", "Escape", 27);
        toolAfterEsc = await waitForTool(cdp, "inspect", 12_000);
        const trayAfterEsc = await cdp.evalValue(`window.__BETONGOLD__?.buildTrayOpen ?? true`);
        escExitPassed =
          toolBeforeEsc === "merge_block" &&
          toolAfterEsc === "inspect" &&
          trayAfterEsc === false;

        if (captureShots) {
          frameCount = Math.max(frameCount, await waitForFrames(cdp, 4, timeoutMs));
          const playShot = join(outDir, `${requested}_gameplay.png`);
          await cdp.screenshot(playShot);
          screenshots.push(playShot);
        }

        if (demoScreens) {
          const portraitRes = (await cdp.evalValue(`(async () => {
            const ids = ["hebel","baerbel","faxmann","matti","streng","quadratmeter"];
            let ok = 0;
            for (const id of ids) {
              const r = await fetch("./art/portrait_" + id + ".webp");
              if (r.status === 200) ok += 1;
            }
            return { ok: ok === ids.length, count: ok };
          })()`)) as { readonly ok: boolean; readonly count: number } | null;

          const minimapOk = (await cdp.evalValue(`(() => {
            const snap = window.__BETONGOLD__?.lastSnapshot;
            const c = document.getElementById("minimap-canvas");
            if (!(c instanceof HTMLCanvasElement)) return false;
            if (!snap || !Array.isArray(snap.minimap_codes) || snap.minimap_codes.length !== 400) return false;
            const r = c.getBoundingClientRect();
            if (r.width < 100 || r.height < 100) return false;
            const ctx = c.getContext("2d");
            if (!ctx) return false;
            const d = ctx.getImageData(0, 0, c.width, c.height).data;
            const first = d[0] + "," + d[1] + "," + d[2];
            for (let i = 4; i < d.length; i += 64) {
              if (d[i] + "," + d[i+1] + "," + d[i+2] !== first) return true;
            }
            return false;
          })()`)) === true;

          let senateShot: string | null = null;
          let decreesShot: string | null = null;
          let empireShot: string | null = null;
          let menuShot: string | null = null;
          let inspectorShot: string | null = null;
          let dilemmaShot: string | null = null;

          // 3-tab Senate drawer: Grants, Decrees, Empire
          await cdp.evalValue(`window.__BETONGOLD__?.openModal("senate")`);
          await sleep(180);
          senateShot = join(outDir, `${requested}_senate.png`);
          await cdp.screenshot(senateShot);
          screenshots.push(senateShot);

          await cdp.evalValue(`document.querySelector('[data-action="senate-tab"][data-tab="decrees"]')?.click()`);
          await sleep(150);
          decreesShot = join(outDir, `${requested}_decrees.png`);
          await cdp.screenshot(decreesShot);
          screenshots.push(decreesShot);

          await cdp.evalValue(`document.querySelector('[data-action="senate-tab"][data-tab="empire"]')?.click()`);
          await sleep(150);
          empireShot = join(outDir, `${requested}_empire.png`);
          await cdp.screenshot(empireShot);
          screenshots.push(empireShot);

          // Menu modal
          await cdp.evalValue(`window.__BETONGOLD__?.openModal("menu")`);
          await sleep(150);
          menuShot = join(outDir, `${requested}_menu.png`);
          await cdp.screenshot(menuShot);
          screenshots.push(menuShot);

          await cdp.evalValue(`window.__BETONGOLD__?.openModal(null)`);
          await sleep(120);

          // Select starter building for Inspector screenshot
          const hasSelected = await cdp.evalValue(`(() => {
            const api = window.__BETONGOLD__;
            if (!api) return false;
            if (api.lastSnapshot?.selected) return true;
            api.dispatch({ cmd: "tile_action", x: 6, z: 6 });
            return true;
          })()`);
          if (hasSelected === true) {
            await sleep(400);
            let selNow = await cdp.evalValue(`Boolean((window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.selected)`);
            if (selNow !== true) {
              await cdp.evalValue(`window.__BETONGOLD__?.dispatch({ cmd: "select_building", id: 1 })`);
              await sleep(250);
              selNow = await cdp.evalValue(`Boolean((window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.selected)`);
            }
            if (selNow === true) {
              inspectorShot = join(outDir, `${requested}_inspector.png`);
              await cdp.screenshot(inspectorShot);
              screenshots.push(inspectorShot);
            }
          }

          // Capture dilemma modal if active
          const hasDilemma = await cdp.evalValue(`Boolean((window.__BETONGOLD__?.pollForce() ?? window.__BETONGOLD__?.lastSnapshot)?.active_dilemma)`);
          if (hasDilemma === true) {
            await cdp.evalValue(`window.__BETONGOLD__?.openModal("dilemma")`);
            await sleep(180);
            dilemmaShot = join(outDir, `${requested}_dilemma.png`);
            await cdp.screenshot(dilemmaShot);
            screenshots.push(dilemmaShot);
            await cdp.evalValue(`window.__BETONGOLD__?.openModal(null)`);
          }

          demoChecks = {
            portraitsOk: portraitRes?.ok === true,
            portraitsChecked: portraitRes?.count ?? 0,
            minimapOk,
            senateShot,
            decreesShot,
            empireShot,
            menuShot,
            inspectorShot,
            dilemmaShot,
          };
        }
      }

      // Check clean_hud=1 navigation
      await cdp.send("Page.navigate", { url: `${baseUrl}?renderer=${requested}&clean_hud=1&gamestate=hero_kreuzkiez` });
      const cleanDeadline = Date.now() + timeoutMs;
      while (Date.now() < cleanDeadline) {
        const isReady = await cdp.evalValue(`Boolean(window.__BETONGOLD__?.ready && !window.__BETONGOLD__?.curtainActive)`);
        if (isReady === true) break;
        await sleep(250);
      }
      await waitForFrames(cdp, 4, timeoutMs);
      const cleanCheck = await cdp.evalValue(`(() => {
        const attr = document.documentElement.getAttribute("data-clean-hud");
        const hud = document.getElementById("hud-root");
        const disp = hud ? window.getComputedStyle(hud).display : "none";
        return attr === "true" && disp === "none";
      })()`);
      cleanHudPassed = cleanCheck === true;

      if (captureShots && cleanHudPassed) {
        const cleanShot = join(outDir, `${requested}_clean_hud.png`);
        await cdp.screenshot(cleanShot);
        screenshots.push(cleanShot);
      }
    }
  } finally {
    cdp.close();
    if (typeof targetRes.id === "string") {
      try {
        await fetchJson(`http://127.0.0.1:${debugPort}/json/close/${targetRes.id}`);
      } catch (err: unknown) {
        console.warn("[verify_web] Target close warning:", err);
      }
    }
  }

  const demoOk = demoChecks === undefined || (demoChecks.portraitsOk && demoChecks.minimapOk);
  const ok =
    ready &&
    curtainGuardPassed &&
    playTransitionPassed &&
    modalExclusivityPassed &&
    escExitPassed &&
    cleanHudPassed &&
    demoOk &&
    consoleErrors.length === 0 &&
    pageErrors.length === 0 &&
    httpErrors.length === 0;

  return {
    requested,
    actualBackend,
    ok,
    ready,
    frameCount,
    curtainGuardPassed,
    playTransitionPassed,
    modalExclusivityPassed,
    escExitPassed,
    ...(escExitPassed ? {} : { toolBeforeEsc, toolAfterEsc }),
    cleanHudPassed,
    ...(demoChecks !== undefined ? { demoChecks } : {}),
    consoleErrors,
    pageErrors,
    httpErrors,
    screenshots,
    failureReason,
  };
}

async function verifyWebGpuFallbackPaths(
  debugPort: number,
  baseUrl: string,
  timeoutMs: number,
): Promise<WebGpuFallbackChecksReport> {
  const runCase = async (
    stubScript: string,
  ): Promise<{ readonly ready: boolean; readonly backend: string | null; readonly search: string }> => {
    const targetRes = (await fetchJson(
      `http://127.0.0.1:${debugPort}/json/new?about:blank`,
      "PUT",
    )) as { readonly id?: string; readonly webSocketDebuggerUrl?: string };
    if (typeof targetRes.webSocketDebuggerUrl !== "string") {
      return { ready: false, backend: null, search: "" };
    }
    const cdp = await CdpClient.connect(targetRes.webSocketDebuggerUrl);
    try {
      await cdp.send("Page.enable");
      await cdp.send("Runtime.enable");
      await cdp.send("Page.addScriptToEvaluateOnNewDocument", { source: stubScript });
      await cdp.send("Page.navigate", { url: baseUrl });
      const deadline = Date.now() + timeoutMs;
      let ready = false;
      while (Date.now() < deadline) {
        try {
          const val = await cdp.evalValue(
            `Boolean(window.__BETONGOLD__?.ready && !window.__BETONGOLD__?.curtainActive)`,
          );
          if (val === true) {
            ready = true;
            break;
          }
        } catch (err: unknown) {
          // Expected briefly while window.location.replace reloads to ?renderer=webgl2.
          void err;
        }
        await sleep(250);
      }
      const info = (await cdp.evalValue(`({
        backend: window.__BETONGOLD__?.backend ?? null,
        search: window.location.search,
      })`)) as { readonly backend: string | null; readonly search: string };
      return { ready, backend: info.backend, search: info.search };
    } finally {
      cdp.close();
      if (typeof targetRes.id === "string") {
        try {
          await fetchJson(`http://127.0.0.1:${debugPort}/json/close/${targetRes.id}`);
        } catch (err: unknown) {
          console.warn("[verify_web] Fallback target close warning:", err);
        }
      }
    }
  };

  // Case 1: Adapter lacks "rg11b10ufloat-renderable" -> probeWebGpu skips WebGPU immediately.
  const missingRes = await runCase(`
    Object.defineProperty(navigator, "gpu", {
      configurable: true,
      value: {
        async requestAdapter() {
          return {
            features: new Set(),
            async requestDevice() { return { destroy() {} }; },
          };
        },
      },
    });
  `);

  // Case 2: Probe succeeds, then Bevy's detached async WebGPU init rejects -> guard redirects to WebGL2.
  const asyncRes = await runCase(`
    let bgGpuCalls = 0;
    Object.defineProperty(navigator, "gpu", {
      configurable: true,
      value: {
        async requestAdapter() {
          bgGpuCalls += 1;
          if (bgGpuCalls === 1) {
            return {
              features: new Set(["rg11b10ufloat-renderable"]),
              async requestDevice() { return { destroy() {} }; },
            };
          }
          throw new Error("Simulated async WebGPU adapter init failure");
        },
      },
    });
  `);

  const missingFeatureFallbackOk = missingRes.ready && missingRes.backend === "webgl2";
  const asyncInitFallbackOk =
    asyncRes.ready &&
    asyncRes.backend === "webgl2" &&
    asyncRes.search.includes("renderer=webgl2") &&
    asyncRes.search.includes("webgpu_fallback=1");

  return {
    ok: missingFeatureFallbackOk && asyncInitFallbackOk,
    missingFeatureFallbackOk,
    missingFeatureBackend: missingRes.backend,
    asyncInitFallbackOk,
    asyncInitBackend: asyncRes.backend,
    asyncInitUrlSearch: asyncRes.search,
  };
}

async function main(): Promise<void> {
  const opts = parseArgs(process.argv.slice(2));
  if (!existsSync(opts.chromeBin)) {
    throw new Error(`Chrome binary not found at ${opts.chromeBin}`);
  }
  if (!existsSync(join(opts.dir, "index.html"))) {
    throw new Error(`Built bundle not found at ${opts.dir} (run node scripts/build_web.ts first)`);
  }
  mkdirSync(opts.outDir, { recursive: true });
  const profileDir = mkdtempSync(join(tmpdir(), "betongold-cdp-"));

  const server = await startServer(opts.dir, opts.sandboxCsp);
  let chrome: { readonly proc: ChildProcess; readonly debugPort: number } | null = null;

  try {
    chrome = await startChrome(opts.chromeBin, profileDir);
    const baseUrl = `http://127.0.0.1:${server.port}/`;

    const webgl2 = await verifyRenderer(
      chrome.debugPort,
      baseUrl,
      "webgl2",
      opts.outDir,
      opts.timeoutMs,
      true,
      opts.demoScreens,
    );
    const webgpu = await verifyRenderer(
      chrome.debugPort,
      baseUrl,
      "webgpu",
      opts.outDir,
      opts.timeoutMs,
      true,
      opts.demoScreens,
    );
    const webgpuFallbacks = await verifyWebGpuFallbackPaths(
      chrome.debugPort,
      baseUrl,
      opts.timeoutMs,
    );

    const report = {
      ok: webgl2.ok && webgpu.ok && webgpuFallbacks.ok,
      dir: opts.dir,
      outDir: opts.outDir,
      sandboxCsp: opts.sandboxCsp,
      results: { webgl2, webgpu, webgpuFallbacks },
    };
    const json = JSON.stringify(report, null, 2);
    writeFileSync(join(opts.outDir, "verify_report.json"), json);
    console.log(json);
    if (!report.ok) {
      process.exitCode = 1;
    }
  } finally {
    if (chrome !== null) {
      await terminateChild(chrome.proc);
    }
    await terminateChild(server.proc);
    try {
      rmSync(profileDir, { recursive: true, force: true });
    } catch (err: unknown) {
      console.warn("[verify_web] Temp profile cleanup warning:", err);
    }
  }
}

void main().catch((err: unknown) => {
  console.error("[verify_web] ERROR:", err instanceof Error ? err.message : String(err));
  process.exit(1);
});
