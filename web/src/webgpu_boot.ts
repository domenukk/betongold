// WebGPU adapter feature probe and async WebGPU-to-WebGL2 boot fallback controller.

import type { BetongoldWasmExports, RendererBackend } from "./types.js";

const REQUIRED_WEBGPU_BLOOM_FEATURE = "rg11b10ufloat-renderable";
const ASYNC_WEBGPU_READY_TIMEOUT_MS = 12_000;

export function isWinitControlFlowError(err: unknown): boolean {
  const text = err instanceof Error ? err.message : String(err);
  return text.includes("Using exceptions for control flow");
}

export async function probeWebGpu(): Promise<boolean> {
  const gpu = navigator.gpu;
  if (gpu === undefined) {
    return false;
  }
  try {
    const adapter = await gpu.requestAdapter({ powerPreference: "high-performance" });
    if (adapter === null) {
      return false;
    }
    if (adapter.features !== undefined && !adapter.features.has(REQUIRED_WEBGPU_BLOOM_FEATURE)) {
      console.warn(
        `BETONGOLD: WebGPU adapter lacks ${REQUIRED_WEBGPU_BLOOM_FEATURE}; falling back to WebGL2.`,
      );
      return false;
    }
    const device = await adapter.requestDevice();
    if (device === null) {
      return false;
    }
    device.destroy();
    return true;
  } catch (err: unknown) {
    console.warn("BETONGOLD: WebGPU adapter probe failed; falling back to WebGL2:", err);
    return false;
  }
}

export function isWasmExports(mod: unknown): mod is BetongoldWasmExports {
  if (typeof mod !== "object" || mod === null) return false;
  const rec = mod as Record<string, unknown>;
  return (
    typeof rec["default"] === "function" &&
    typeof rec["bg_dispatch_cmd"] === "function" &&
    typeof rec["bg_poll_snapshot_json"] === "function"
  );
}

export async function loadWasmBundle(
  backend: RendererBackend,
  version: string,
): Promise<BetongoldWasmExports> {
  const dir = backend === "webgpu" ? "pkg_webgpu" : "pkg_webgl2";
  const jsUrl = new URL(`./${dir}/bg_app.js?v=${encodeURIComponent(version)}`, document.baseURI);
  const wasmUrl = new URL(
    `./${dir}/bg_app_bg.wasm?v=${encodeURIComponent(version)}`,
    document.baseURI,
  );
  const mod: unknown = await import(jsUrl.href);
  if (!isWasmExports(mod)) {
    throw new Error(`Invalid WASM exports from ${jsUrl.href}`);
  }
  await mod.default({ module_or_path: wasmUrl });
  return mod;
}

export interface AsyncWebGpuFallbackGuard {
  arm(): void;
  disarm(): void;
}

/**
 * Guards against Bevy 0.20's detached `spawn_local` WebGPU initialization failing or hanging
 * after winit's synchronous control-flow return. If WebGPU throws asynchronously or does not
 * render a ready frame within 12 s, redirects cleanly to `?renderer=webgl2&webgpu_fallback=1`.
 */
export function createAsyncWebGpuFallbackGuard(
  isReady: () => boolean,
): AsyncWebGpuFallbackGuard {
  let armed = false;
  let redirected = false;
  let watchdogId: number | null = null;

  const trigger = (reason: string): void => {
    if (!armed || redirected || isReady()) return;
    redirected = true;
    disarm();
    console.warn("BETONGOLD: async WebGPU init failed; switching to WebGL2:", reason);
    const nextUrl = new URL(window.location.href);
    nextUrl.searchParams.set("renderer", "webgl2");
    nextUrl.searchParams.set("webgpu_fallback", "1");
    window.location.replace(nextUrl.toString());
  };

  const onRejection = (ev: PromiseRejectionEvent): void => {
    const msg = ev.reason instanceof Error ? ev.reason.message : String(ev.reason);
    trigger(msg);
  };

  const onError = (ev: ErrorEvent): void => {
    if (isWinitControlFlowError(ev.error ?? ev.message)) return;
    trigger(ev.message || "WebGPU startup error");
  };

  const disarm = (): void => {
    if (!armed) return;
    armed = false;
    if (watchdogId !== null) {
      window.clearTimeout(watchdogId);
      watchdogId = null;
    }
    window.removeEventListener("unhandledrejection", onRejection);
    window.removeEventListener("error", onError);
  };

  const arm = (): void => {
    if (armed || redirected) return;
    armed = true;
    window.addEventListener("unhandledrejection", onRejection);
    window.addEventListener("error", onError);
    watchdogId = window.setTimeout(() => {
      trigger("WebGPU readiness timeout (12s)");
    }, ASYNC_WEBGPU_READY_TIMEOUT_MS);
  };

  return { arm, disarm };
}
