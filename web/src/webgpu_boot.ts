// WebGPU adapter feature probe and async WebGPU-to-WebGL2 boot fallback controller.

import type { BetongoldWasmExports, RendererBackend } from "./types.js";

const REQUIRED_WEBGPU_BLOOM_FEATURE = "rg11b10ufloat-renderable";
const ASYNC_WEBGPU_READY_TIMEOUT_MS = 12_000;
const MOBILE_UA_RE = /Android|iPhone|iPad|iPod|Mobile|webOS|BlackBerry|IEMobile|Opera Mini/i;

/** Returns `true` on phones/tablets where browser WebGPU drivers are prone to OOM/black-canvas bugs. */
export function isMobileClient(): boolean {
  if (MOBILE_UA_RE.test(navigator.userAgent)) return true;
  if (navigator.maxTouchPoints > 0 && window.matchMedia?.("(pointer: coarse)").matches) {
    return true;
  }
  return false;
}

export function isWinitControlFlowError(err: unknown): boolean {
  const text = err instanceof Error ? err.message : String(err);
  return text.includes("Using exceptions for control flow");
}

interface GpuLimitsLike {
  readonly maxTextureDimension2D?: number;
  readonly maxTextureArrayLayers?: number;
  readonly maxStorageBuffersPerShaderStage?: number;
  readonly maxBindGroups?: number;
  readonly maxColorAttachments?: number;
  readonly maxInterStageShaderVariables?: number;
}

function meetsWebGpuLimits(limits: GpuLimitsLike | undefined): boolean {
  if (limits === undefined) return true;
  return (
    (limits.maxTextureDimension2D ?? 2048) >= 2048 &&
    (limits.maxTextureArrayLayers ?? 6) >= 6 &&
    (limits.maxStorageBuffersPerShaderStage ?? 8) >= 8 &&
    (limits.maxBindGroups ?? 4) >= 4 &&
    (limits.maxColorAttachments ?? 4) >= 4 &&
    (limits.maxInterStageShaderVariables ?? 16) >= 16
  );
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
    const adapterRec = adapter as unknown as { readonly limits?: GpuLimitsLike };
    if (!meetsWebGpuLimits(adapterRec.limits)) {
      console.warn("BETONGOLD: WebGPU adapter limits below safe floor; falling back to WebGL2.");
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

const FALLBACK_WASM_ESTIMATE_BYTES = 35_000_000;

async function fetchWithProgress(
  url: URL,
  onProgress?: (fraction: number) => void,
): Promise<Uint8Array<ArrayBuffer> | URL> {
  if (onProgress === undefined) return url;
  try {
    const res = await fetch(url);
    if (!res.ok) return url;
    if (res.body === null) {
      const buf = new Uint8Array(await res.arrayBuffer());
      onProgress(1);
      return buf;
    }
    const headerLen = Number(res.headers.get("content-length") ?? "0");
    const encoding = (res.headers.get("content-encoding") ?? "").trim().toLowerCase();
    const compressed = encoding.length > 0 && encoding !== "identity";
    const reader = res.body.getReader();
    const chunks: Uint8Array[] = [];
    let received = 0;
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      if (value !== undefined && value.byteLength > 0) {
        chunks.push(value);
        received += value.byteLength;
        const estTotal =
          !compressed && Number.isFinite(headerLen) && headerLen > 0 && received <= headerLen
            ? headerLen
            : Math.max(
                compressed && Number.isFinite(headerLen) && headerLen > 0 ? headerLen * 3.4 : 0,
                FALLBACK_WASM_ESTIMATE_BYTES,
                received * 1.08,
              );
        onProgress(Math.min(0.99, received / estTotal));
      }
    }
    const out = new Uint8Array(new ArrayBuffer(received));
    let offset = 0;
    for (const chunk of chunks) {
      out.set(chunk, offset);
      offset += chunk.byteLength;
    }
    onProgress(1);
    return out;
  } catch (err: unknown) {
    console.warn("BETONGOLD: streaming download fallback:", err);
    return url;
  }
}

export async function loadWasmBundle(
  backend: RendererBackend,
  version: string,
  onProgress?: (fraction: number) => void,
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
  const source = await fetchWithProgress(wasmUrl, onProgress);
  await mod.default({ module_or_path: source });
  return mod;
}

export interface AsyncWebGpuFallbackGuard {
  arm(): void;
  disarm(): void;
}

/**
 * Guards against Bevy 0.20's detached `spawn_local` WebGPU initialization failing, hanging, or
 * hitting runtime `uncapturederror` / `device.lost` (which leaves the 3D canvas black while the
 * HTML HUD loads). Redirects cleanly to `?renderer=webgl2&webgpu_fallback=1`.
 */
export function createAsyncWebGpuFallbackGuard(
  isReady: () => boolean,
): AsyncWebGpuFallbackGuard {
  let armed = false;
  let redirected = false;
  let watchdogId: number | null = null;
  let gpuHooked = false;

  const trigger = (reason: string, allowAfterReady = false): void => {
    if (redirected) return;
    if (!allowAfterReady && (!armed || isReady())) return;
    redirected = true;
    disarm();
    console.warn("BETONGOLD: WebGPU error detected; switching to WebGL2:", reason);
    const nextUrl = new URL(window.location.href);
    nextUrl.searchParams.set("renderer", "webgl2");
    nextUrl.searchParams.set("webgpu_fallback", "1");
    window.location.replace(nextUrl.toString());
  };

  const hookWebGpuDeviceErrors = (): void => {
    if (gpuHooked) return;
    const gpuAdapterCtor = (globalThis as unknown as {
      readonly GPUAdapter?: { prototype?: { requestDevice?: (...args: unknown[]) => Promise<unknown> } };
    }).GPUAdapter;
    const proto = gpuAdapterCtor?.prototype;
    const orig = proto?.requestDevice;
    if (proto === undefined || typeof orig !== "function") return;
    gpuHooked = true;
    proto.requestDevice = function (...args: unknown[]): Promise<unknown> {
      return orig.apply(this, args).then((dev: unknown) => {
        const d = dev as {
          addEventListener?: (type: string, fn: (ev: { readonly error?: { readonly message?: string } }) => void) => void;
          readonly lost?: Promise<{ readonly reason?: string; readonly message?: string }>;
        } | null;
        if (d !== null && typeof d.addEventListener === "function") {
          d.addEventListener("uncapturederror", (ev) => {
            trigger(`GPU uncapturederror: ${ev.error?.message ?? "unknown"}`, true);
          });
        }
        if (d !== null && d.lost !== undefined) {
          void d.lost.then((info) => {
            if (info?.reason !== "destroyed") {
              trigger(`GPU device lost: ${info?.message ?? info?.reason ?? "unknown"}`, true);
            }
          });
        }
        return dev;
      });
    };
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
    hookWebGpuDeviceErrors();
    window.addEventListener("unhandledrejection", onRejection);
    window.addEventListener("error", onError);
    watchdogId = window.setTimeout(() => {
      trigger("WebGPU readiness timeout (12s)");
    }, ASYNC_WEBGPU_READY_TIMEOUT_MS);
  };

  return { arm, disarm };
}
