import { createReadStream, existsSync, statSync } from "node:fs";
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import { hostname } from "node:os";
import { dirname, extname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

interface ServeOptions {
  readonly port: number;
  readonly dir: string;
  readonly sandboxCsp: boolean;
}

const SCRIPT_DIR = dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = existsSync(join(resolve(SCRIPT_DIR, ".."), "Cargo.toml"))
  ? resolve(SCRIPT_DIR, "..")
  : resolve(SCRIPT_DIR, "..", "..");

const MIME_TYPES: Readonly<Record<string, string>> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".wasm": "application/wasm",
  ".glb": "model/gltf-binary",
  ".gltf": "model/gltf+json",
  ".json": "application/json; charset=utf-8",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg",
  ".webp": "image/webp",
  ".svg": "image/svg+xml",
  ".ico": "image/x-icon",
  ".txt": "text/plain; charset=utf-8",
  ".ktx2": "image/ktx2",
};

function parseArgs(argv: readonly string[]): ServeOptions {
  let port = 8852;
  let dir = join(REPO_ROOT, "dist", "web");
  let sandboxCsp = false;

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--port" && argv[i + 1] !== undefined) {
      const parsed = Number(argv[i + 1]);
      if (!Number.isInteger(parsed) || parsed < 0 || parsed > 65_535) {
        throw new Error(`Invalid --port value: ${String(argv[i + 1])}`);
      }
      port = parsed;
      i += 1;
    } else if (arg === "--dir" && argv[i + 1] !== undefined) {
      dir = resolve(argv[i + 1] ?? dir);
      i += 1;
    } else if (arg === "--sandbox-csp") {
      sandboxCsp = true;
    } else if (arg === "-h" || arg === "--help") {
      console.log(
        "Usage: node scripts/serve.ts [--port 8852] [--dir dist/web] [--sandbox-csp]",
      );
      process.exit(0);
    }
  }
  return { port, dir, sandboxCsp };
}

function sendError(res: ServerResponse, status: number, message: string): void {
  res.writeHead(status, {
    "Content-Type": "text/plain; charset=utf-8",
    "Cache-Control": "no-store",
  });
  res.end(`${message}\n`);
}

function resolveSafeFile(rootDir: string, pathname: string): string | null {
  let decoded: string;
  try {
    decoded = decodeURIComponent(pathname);
  } catch (err: unknown) {
    console.warn("[serve] Malformed URL pathname:", err);
    return null;
  }
  const cleanRel = decoded === "/" ? "index.html" : decoded.replace(/^\/+/, "");
  const candidate = resolve(rootDir, cleanRel);
  const rel = relative(rootDir, candidate);
  if (rel.startsWith("..") || rel.includes(`${sep}..`) || rel === "..") {
    return null;
  }
  if (existsSync(candidate) && statSync(candidate).isDirectory()) {
    const idx = join(candidate, "index.html");
    return existsSync(idx) && statSync(idx).isFile() ? idx : null;
  }
  return existsSync(candidate) && statSync(candidate).isFile() ? candidate : null;
}

function handleRequest(
  req: IncomingMessage,
  res: ServerResponse,
  opts: ServeOptions,
): void {
  const method = req.method ?? "GET";
  if (method !== "GET" && method !== "HEAD") {
    sendError(res, 405, "Method Not Allowed");
    return;
  }

  let parsedUrl: URL;
  try {
    parsedUrl = new URL(req.url ?? "/", "http://127.0.0.1");
  } catch (err: unknown) {
    console.warn("[serve] Bad request URL:", err);
    sendError(res, 400, "Bad Request");
    return;
  }

  const filePath = resolveSafeFile(opts.dir, parsedUrl.pathname);
  if (filePath === null) {
    sendError(res, 404, "Not Found");
    return;
  }

  const stat = statSync(filePath);
  const totalSize = stat.size;
  const ext = extname(filePath).toLowerCase();
  const contentType = MIME_TYPES[ext] ?? "application/octet-stream";
  const isSw = parsedUrl.pathname.endsWith("/sw.js");
  const isVersioned = parsedUrl.searchParams.has("v") && ext !== ".html" && !isSw;
  const cacheControl =
    ext === ".html" || isSw
      ? "no-cache"
      : isVersioned
        ? "public, max-age=31536000, immutable"
        : "no-cache";

  const headers: Record<string, string | number> = {
    "Content-Type": contentType,
    "Accept-Ranges": "bytes",
    "Cache-Control": cacheControl,
    "X-Content-Type-Options": "nosniff",
    "Access-Control-Allow-Origin": "*",
  };
  if (isSw) {
    headers["Service-Worker-Allowed"] = "/";
  }
  if (opts.sandboxCsp) {
    headers["Content-Security-Policy"] = "sandbox allow-scripts";
  }

  const rangeHeader = req.headers["range"];
  const rangeStr = typeof rangeHeader === "string" ? rangeHeader : undefined;
  if (rangeStr !== undefined && rangeStr.startsWith("bytes=")) {
    const spec = rangeStr.slice("bytes=".length).split(",")[0]?.trim() ?? "";
    const parts = spec.split("-");
    const startRaw = parts[0] ?? "";
    const endRaw = parts[1] ?? "";

    let start = 0;
    let end = totalSize - 1;
    if (startRaw === "" && endRaw !== "") {
      const suffix = Number(endRaw);
      start = Math.max(0, totalSize - suffix);
    } else {
      start = Number(startRaw);
      if (endRaw !== "") {
        end = Math.min(totalSize - 1, Number(endRaw));
      }
    }

    if (
      !Number.isInteger(start) ||
      !Number.isInteger(end) ||
      start < 0 ||
      end < start ||
      start >= totalSize
    ) {
      res.writeHead(416, { "Content-Range": `bytes */${totalSize}` });
      res.end();
      return;
    }

    headers["Content-Range"] = `bytes ${start}-${end}/${totalSize}`;
    headers["Content-Length"] = end - start + 1;
    res.writeHead(206, headers);
    if (method === "HEAD") {
      res.end();
      return;
    }
    const stream = createReadStream(filePath, { start, end });
    stream.on("error", (err) => {
      console.warn("[serve] Stream read error:", err.message);
      if (!res.headersSent) sendError(res, 500, "Read Error");
      else res.end();
    });
    stream.pipe(res);
    return;
  }

  headers["Content-Length"] = totalSize;
  res.writeHead(200, headers);
  if (method === "HEAD") {
    res.end();
    return;
  }
  const stream = createReadStream(filePath);
  stream.on("error", (err) => {
    console.warn("[serve] Stream read error:", err.message);
    if (!res.headersSent) sendError(res, 500, "Read Error");
    else res.end();
  });
  stream.pipe(res);
}

function main(): void {
  const opts = parseArgs(process.argv.slice(2));
  if (!existsSync(opts.dir)) {
    mkdirSyncHint(opts.dir);
  }
  const server = createServer((req, res) => {
    handleRequest(req, res, opts);
  });
  server.on("error", (err) => {
    console.error("[serve] Server error:", err.message);
    process.exit(1);
  });
  server.listen(opts.port, "0.0.0.0", () => {
    const addr = server.address();
    const boundPort = typeof addr === "object" && addr !== null ? addr.port : opts.port;
    const host = hostname();
    console.log(`http://${host}:${boundPort}/`);
    console.log(`[serve] Serving ${opts.dir} on 0.0.0.0:${boundPort}${opts.sandboxCsp ? " (sandbox-csp)" : ""}`);
  });

  const shutdown = (): void => {
    server.close(() => {
      process.exit(0);
    });
  };
  process.on("SIGINT", shutdown);
  process.on("SIGTERM", shutdown);
}

function mkdirSyncHint(dir: string): void {
  console.warn(`[serve] Warning: directory does not exist yet: ${dir}`);
}

main();
