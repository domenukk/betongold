// WebGPU adapter feature probe, persistent CacheStorage + Service Worker streaming WASM
// loader (`WebAssembly.instantiateStreaming`), and async WebGPU-to-WebGL2 fallback controller.

import type { BetongoldWasmExports, RendererBackend, WasmCacheSource } from "./types.js";

const REQUIRED_WEBGPU_BLOOM_FEATURE = "rg11b10ufloat-renderable";
const ASYNC_WEBGPU_READY_TIMEOUT_MS = 12_000;
const MOBILE_UA_RE = /Android|iPhone|iPad|iPod|Mobile|webOS|BlackBerry|IEMobile|Opera Mini/i;
const FALLBACK_WASM_ESTIMATE_BYTES = 35_000_000;
const WASM_CACHE_NAME = "betongold-wasm-v1";

export interface AssetVersionManifest {
  readonly web: string;
  readonly webgpu: string;
  readonly webgl2: string;
  readonly art: string;
}

export interface WasmLoadResult {
  readonly exports: BetongoldWasmExports;
  readonly cacheSource: WasmCacheSource;
}

function readMetaContent(name: string, fallback: string): string {
  const meta = document.querySelector<HTMLMetaElement>(`meta[name="${name}"]`);
  const val = meta?.content?.trim();
  return val !== undefined && val.length > 0 ? val : fallback;
}

/** Reads independent content hashes stamped by `build_web.ts` so UI edits never bust WASM cache. */
export function readAssetVersions(): AssetVersionManifest {
  const web = readMetaContent("bg-build-version", "dev");
  const webgpu = readMetaContent("bg-wasm-webgpu-version", web);
  const webgl2 = readMetaContent("bg-wasm-webgl2-version", web);
  const art = readMetaContent("bg-art-version", web);
  return { web, webgpu, webgl2, art };
}

/** Registers the persistent asset Service Worker (enabling zero-network repeat visits & compiled WASM cache). */
export function registerAssetServiceWorker(): void {
  if (typeof navigator === "undefined" || !("serviceWorker" in navigator)) {
    return;
  }
  const proto = window.location.protocol;
  const host = window.location.hostname;
  const secureOrigin =
    proto === "https:" || host === "localhost" || host === "127.0.0.1" || host === "[::1]";
  if (!secureOrigin) {
    return;
  }
  const swUrl = new URL("./sw.js", document.baseURI);
  const scopeUrl = new URL("./", document.baseURI);
  void navigator.serviceWorker
    .register(swUrl.href, { scope: scopeUrl.href })
    .catch((err: unknown) => {
      console.warn("BETONGOLD: service worker registration skipped:", err);
    });
}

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

async function openWasmCache(): Promise<Cache | null> {
  if (typeof window === "undefined" || typeof window.caches === "undefined") {
    return null;
  }
  try {
    return await window.caches.open(WASM_CACHE_NAME);
  } catch (err: unknown) {
    console.warn("BETONGOLD: CacheStorage unavailable:", err);
    return null;
  }
}

async function persistWasmResponse(cache: Cache, url: URL, response: Response): Promise<void> {
  try {
    await cache.put(url.href, response);
    const keys = await cache.keys();
    for (const req of keys) {
      const keyUrl = new URL(req.url);
      if (keyUrl.pathname === url.pathname && keyUrl.search !== url.search) {
        await cache.delete(req);
      }
    }
  } catch (err: unknown) {
    console.warn("BETONGOLD: failed persisting WASM in CacheStorage:", err);
  }
}

function createStreamingProgressResponse(
  res: Response,
  onProgress?: (fraction: number) => void,
): Response {
  if (onProgress === undefined || res.body === null || typeof ReadableStream !== "function") {
    return res;
  }
  const headerLen = Number(res.headers.get("content-length") ?? "0");
  const encoding = (res.headers.get("content-encoding") ?? "").trim().toLowerCase();
  const compressed = encoding.length > 0 && encoding !== "identity";
  const reader = res.body.getReader();
  let received = 0;

  const stream = new ReadableStream<Uint8Array>({
    async pull(controller) {
      const { done, value } = await reader.read();
      if (done) {
        onProgress(1);
        controller.close();
        return;
      }
      if (value !== undefined && value.byteLength > 0) {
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
        controller.enqueue(value);
      }
    },
    cancel(reason) {
      return reader.cancel(reason);
    },
  });

  return new Response(stream, {
    status: res.status,
    statusText: res.statusText,
    headers: { "Content-Type": "application/wasm" },
  });
}

async function ensureWasmContentType(res: Response): Promise<Response> {
  const ct = (res.headers.get("content-type") ?? "").toLowerCase();
  if (ct.includes("application/wasm")) {
    return res;
  }
  return new Response(res.body, {
    status: res.status,
    statusText: res.statusText,
    headers: { "Content-Type": "application/wasm" },
  });
}

export async function loadWasmBundle(
  backend: RendererBackend,
  version: string,
  onProgress?: (fraction: number) => void,
): Promise<WasmLoadResult> {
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

  const isVersioned = version.length > 0 && version !== "dev";
  const cache = isVersioned ? await openWasmCache() : null;
  const swControlling =
    typeof navigator !== "undefined" &&
    "serviceWorker" in navigator &&
    navigator.serviceWorker.controller !== null;

  // Warm Path A/B: serve immutable content-hashed WASM straight from CacheStorage.
  // When controlled by our Service Worker, passing `wasmUrl` lets SW `caches.match()` serve
  // the real CacheStorage Response into `WebAssembly.instantiateStreaming`, unlocking browser
  // persistent compiled-WASM native-code caching with zero network transfer.
  if (cache !== null) {
    try {
      const cached = await cache.match(wasmUrl.href);
      if (cached !== undefined && cached.ok) {
        onProgress?.(0.95);
        if (swControlling) {
          await mod.default({ module_or_path: wasmUrl });
          onProgress?.(1);
          return { exports: mod, cacheSource: "sw-cache" };
        }
        const typedRes = await ensureWasmContentType(cached);
        await mod.default({ module_or_path: typedRes });
        onProgress?.(1);
        return { exports: mod, cacheSource: "cache-storage" };
      }
    } catch (err: unknown) {
      console.warn("BETONGOLD: CacheStorage WASM lookup failed; falling back to network:", err);
    }
  }

  // Cold Path: stream directly into `WebAssembly.instantiateStreaming` with live chunk progress
  // (no duplicate 35 MB Uint8Array heap allocation) while persisting into CacheStorage for next visit.
  try {
    const res = await fetch(wasmUrl);
    if (!res.ok) {
      await mod.default({ module_or_path: wasmUrl });
      onProgress?.(1);
      return { exports: mod, cacheSource: "network" };
    }
    const cacheWritePromise =
      cache !== null && !swControlling
        ? persistWasmResponse(cache, wasmUrl, res.clone())
        : Promise.resolve();
    const streamingRes = createStreamingProgressResponse(res, onProgress);
    await mod.default({ module_or_path: streamingRes });
    onProgress?.(1);
    await cacheWritePromise;
    return { exports: mod, cacheSource: "network" };
  } catch (err: unknown) {
    console.warn("BETONGOLD: streaming WASM boot fallback:", err);
    await mod.default({ module_or_path: wasmUrl });
    onProgress?.(1);
    return { exports: mod, cacheSource: "network" };
  }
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
