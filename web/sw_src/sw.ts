/// <reference lib="webworker" />

// BETONGOLD Service Worker — persistent CacheStorage for content-hashed assets & WASM.
// Serving cached `.wasm` Responses through `FetchEvent.respondWith(caches.match(...))` enables
// browser compiled-WASM native code caching (`WebAssembly.instantiateStreaming`) across visits
// and survives GitHub Pages' 10-minute HTTP `max-age=600` & mobile HTTP-cache eviction.

const SW_BUILD_VERSION = "__BG_SW_VERSION__";
const WASM_CACHE_NAME = "betongold-wasm-v1";
const WEB_CACHE_NAME = "betongold-web-v1";
const ACTIVE_CACHES = new Set<string>([WASM_CACHE_NAME, WEB_CACHE_NAME]);

const sw = self as unknown as ServiceWorkerGlobalScope;

function isWasmBucketPath(pathname: string): boolean {
  return (
    pathname.endsWith(".wasm") ||
    pathname.includes("/pkg_webgpu/") ||
    pathname.includes("/pkg_webgl2/")
  );
}

function isImmutableVersionedUrl(url: URL): boolean {
  const v = url.searchParams.get("v");
  return v !== null && v.length > 0 && v !== "dev";
}

function isNavigationLike(request: Request, url: URL): boolean {
  if (request.mode === "navigate") return true;
  return url.pathname.endsWith("/") || url.pathname.endsWith("/index.html");
}

function canonicalIndexKey(): string {
  return new URL("./index.html", sw.registration.scope).href;
}

async function pruneStaleVersions(cache: Cache, freshUrl: URL): Promise<void> {
  try {
    const keys = await cache.keys();
    for (const keyReq of keys) {
      const keyUrl = new URL(keyReq.url);
      if (keyUrl.pathname === freshUrl.pathname && keyUrl.search !== freshUrl.search) {
        await cache.delete(keyReq);
      }
    }
  } catch (err: unknown) {
    console.warn("[betongold-sw] failed pruning stale cache entries:", err);
  }
}

async function handleImmutableAsset(
  request: Request,
  url: URL,
  event: FetchEvent,
): Promise<Response> {
  const bucket = isWasmBucketPath(url.pathname) ? WASM_CACHE_NAME : WEB_CACHE_NAME;
  try {
    const cache = await caches.open(bucket);
    const cached = await cache.match(request);
    if (cached !== undefined) {
      return cached;
    }
    const networkRes = await fetch(request);
    if (networkRes.ok && networkRes.status === 200) {
      const copy = networkRes.clone();
      event.waitUntil(
        cache
          .put(request, copy)
          .then(() => pruneStaleVersions(cache, url))
          .catch((err: unknown) => {
            console.warn("[betongold-sw] cache put failed:", err);
          }),
      );
    }
    return networkRes;
  } catch (err: unknown) {
    console.warn("[betongold-sw] immutable asset fetch fallback:", err);
    return fetch(request);
  }
}

async function handleNavigation(request: Request, event: FetchEvent): Promise<Response> {
  const indexKey = canonicalIndexKey();
  try {
    const fresh = await fetch(request.url, {
      cache: "no-cache",
      credentials: "same-origin",
    });
    if (fresh.ok && fresh.status === 200) {
      const copy = fresh.clone();
      event.waitUntil(
        caches
          .open(WEB_CACHE_NAME)
          .then((cache) => cache.put(indexKey, copy))
          .catch((err: unknown) => {
            console.warn("[betongold-sw] index cache put failed:", err);
          }),
      );
    }
    return fresh;
  } catch (err: unknown) {
    console.warn("[betongold-sw] offline navigation fallback:", err);
    try {
      const cache = await caches.open(WEB_CACHE_NAME);
      const fallback = await cache.match(indexKey);
      if (fallback !== undefined) {
        return fallback;
      }
    } catch (cacheErr: unknown) {
      console.warn("[betongold-sw] offline cache read failed:", cacheErr);
    }
    throw err;
  }
}

sw.addEventListener("install", (event: ExtendableEvent) => {
  void SW_BUILD_VERSION;
  event.waitUntil(sw.skipWaiting());
});

sw.addEventListener("activate", (event: ExtendableEvent) => {
  event.waitUntil(
    caches
      .keys()
      .then((names) =>
        Promise.all(
          names
            .filter((name) => name.startsWith("betongold-") && !ACTIVE_CACHES.has(name))
            .map((name) => caches.delete(name)),
        ),
      )
      .then(() => sw.clients.claim())
      .catch((err: unknown) => {
        console.warn("[betongold-sw] activate cleanup error:", err);
      }),
  );
});

sw.addEventListener("fetch", (event: FetchEvent) => {
  const req = event.request;
  if (req.method !== "GET") return;
  const url = new URL(req.url);
  if (url.origin !== sw.location.origin) return;
  if (!url.href.startsWith(sw.registration.scope)) return;
  if (url.pathname.endsWith("/sw.js")) return;

  if (isImmutableVersionedUrl(url)) {
    event.respondWith(handleImmutableAsset(req, url, event));
    return;
  }
  if (isNavigationLike(req, url)) {
    event.respondWith(handleNavigation(req, event));
  }
});
