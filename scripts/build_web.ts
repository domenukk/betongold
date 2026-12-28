import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  copyFileSync,
  cpSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  renameSync,
  rmSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

interface BuildOptions {
  readonly release: boolean;
  readonly tsOnly: boolean;
  readonly targetDir: string;
  readonly jobs: string;
}

const SCRIPT_DIR = dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = existsSync(join(resolve(SCRIPT_DIR, ".."), "Cargo.toml"))
  ? resolve(SCRIPT_DIR, "..")
  : resolve(SCRIPT_DIR, "..", "..");
const WEB_DIR = join(REPO_ROOT, "web");
const WEB_ART_DIR = join(WEB_DIR, "art");
const WEB_DIST_DIR = join(WEB_DIR, "dist");
const ASSETS_DIR = join(REPO_ROOT, "assets");
const DIST_ROOT = join(REPO_ROOT, "dist");
const DIST_WEB = join(DIST_ROOT, "web");
const DIST_STAGING = join(DIST_ROOT, `web_staging_${process.pid}`);

function parseArgs(argv: readonly string[]): BuildOptions {
  let release = false;
  let tsOnly = false;
  let jobs = "4";
  const defaultTarget =
    process.env["CARGO_TARGET_DIR"] ?? join(REPO_ROOT, "target");
  let targetDir = defaultTarget;

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--release") {
      release = true;
    } else if (arg === "--ts-only") {
      tsOnly = true;
    } else if (arg === "--target-dir" && argv[i + 1] !== undefined) {
      targetDir = resolve(argv[i + 1] ?? defaultTarget);
      i += 1;
    } else if (arg === "--jobs" && argv[i + 1] !== undefined) {
      jobs = argv[i + 1] ?? "4";
      i += 1;
    } else if (arg === "-h" || arg === "--help") {
      console.log(
        "Usage: node scripts/build_web.ts [--ts-only] [--release] [--target-dir <dir>] [--jobs <n>]",
      );
      process.exit(0);
    }
  }
  return { release, tsOnly, targetDir, jobs };
}

function buildEnv(targetDir: string): Record<string, string | undefined> {
  const cargoBin = join(homedir(), ".cargo", "bin");
  const localBin = join(homedir(), ".local", "bin");
  let nextPath = process.env["PATH"] ?? "";
  for (const dir of [localBin, cargoBin]) {
    if (!nextPath.includes(dir)) {
      nextPath = `${dir}:${nextPath}`;
    }
  }
  return {
    ...process.env,
    PATH: nextPath,
    CARGO_TARGET_DIR: targetDir,
  };
}

function findWasmOpt(env: Readonly<Record<string, string | undefined>>): string | null {
  const localCandidate = join(homedir(), ".local", "bin", "wasm-opt");
  if (existsSync(localCandidate)) {
    return localCandidate;
  }
  const probe = spawnSync("wasm-opt", ["--version"], { env, stdio: "pipe" });
  return probe.error === undefined && probe.status === 0 ? "wasm-opt" : null;
}

function runChecked(
  cmd: string,
  args: readonly string[],
  env: Readonly<Record<string, string | undefined>>,
): void {
  console.log(`[build_web] $ ${cmd} ${args.join(" ")}`);
  const res = spawnSync(cmd, args, {
    cwd: REPO_ROOT,
    env,
    stdio: "inherit",
  });
  if (res.error !== undefined) {
    throw new Error(`Failed to execute ${cmd}: ${res.error.message}`);
  }
  if (res.status !== 0) {
    throw new Error(`Command exited with status ${String(res.status)}: ${cmd} ${args.join(" ")}`);
  }
}

function collectFilesSorted(dir: string): readonly string[] {
  if (!existsSync(dir)) return [];
  const out: string[] = [];
  const entries = readdirSync(dir, { withFileTypes: true });
  for (const entry of entries) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      for (const nested of collectFilesSorted(full)) {
        out.push(nested);
      }
    } else if (entry.isFile()) {
      out.push(full);
    }
  }
  out.sort();
  return out;
}

function rewriteRelativeJsImports(source: string, versionHash: string): string {
  // Ensure every relative ESM import ends with `.js` and carries `?v=<hash>`.
  return source.replace(
    /(\bfrom\s*["'])(\.\.?\/[^"'?]+)(["'])/g,
    (_match, prefix: string, spec: string, suffix: string) => {
      const normalized = spec.endsWith(".js") ? spec : `${spec}.js`;
      return `${prefix}${normalized}?v=${versionHash}${suffix}`;
    },
  );
}

function computeContentHash(stagingDir: string): string {
  const hash = createHash("sha256");
  const webFiles = [
    ...collectFilesSorted(WEB_DIST_DIR),
    ...collectFilesSorted(WEB_ART_DIR),
    join(WEB_DIR, "index.html"),
    ...readdirSync(WEB_DIR)
      .filter((name) => name.endsWith(".css"))
      .sort()
      .map((name) => join(WEB_DIR, name)),
  ];
  for (const file of webFiles) {
    if (existsSync(file)) {
      hash.update(file);
      hash.update(readFileSync(file));
    }
  }
  for (const pkg of ["pkg_webgpu", "pkg_webgl2"]) {
    const pkgDir = join(stagingDir, pkg);
    for (const file of collectFilesSorted(pkgDir)) {
      hash.update(file);
      hash.update(readFileSync(file));
    }
  }
  return hash.digest("hex").slice(0, 10);
}

function buildWasmBackend(
  feature: "webgpu" | "webgl2",
  profile: "wasm-fast" | "wasm-release",
  opts: BuildOptions,
  env: Readonly<Record<string, string | undefined>>,
  outDir: string,
): void {
  runChecked(
    "cargo",
    [
      "build",
      "-p",
      "bg_app",
      "--lib",
      "--target",
      "wasm32-unknown-unknown",
      "--no-default-features",
      "--features",
      feature,
      "--profile",
      profile,
      "-j",
      opts.jobs,
    ],
    env,
  );
  const wasmPath = join(opts.targetDir, "wasm32-unknown-unknown", profile, "bg_app.wasm");
  if (!existsSync(wasmPath)) {
    throw new Error(`Expected compiled WASM artifact at ${wasmPath}`);
  }
  mkdirSync(outDir, { recursive: true });
  runChecked(
    "wasm-bindgen",
    [
      "--target",
      "web",
      "--no-typescript",
      "--out-dir",
      outDir,
      wasmPath,
    ],
    env,
  );
  const outWasm = join(outDir, "bg_app_bg.wasm");
  if (profile === "wasm-release") {
    const wasmOpt = findWasmOpt(env);
    if (wasmOpt !== null && existsSync(outWasm)) {
      runChecked(
        wasmOpt,
        [
          "-Oz",
          "--enable-bulk-memory",
          "--enable-bulk-memory-opt",
          "--enable-nontrapping-float-to-int",
          "--enable-sign-ext",
          "--enable-mutable-globals",
          "--enable-reference-types",
          "--enable-multivalue",
          "--enable-simd",
          "--strip-debug",
          "-o",
          outWasm,
          outWasm,
        ],
        env,
      );
    }
  }
  if (!existsSync(outWasm) || !WebAssembly.validate(readFileSync(outWasm))) {
    throw new Error(`Emitted WASM failed standard WebAssembly.validate(): ${outWasm}`);
  }
}

function atomicSwap(stagingDir: string, liveDir: string): void {
  const backupDir = join(DIST_ROOT, `web_prev_${process.pid}`);
  rmSync(backupDir, { recursive: true, force: true });

  let hadLive = false;
  if (existsSync(liveDir)) {
    const st = lstatSync(liveDir);
    if (st.isSymbolicLink()) {
      unlinkSync(liveDir);
    } else {
      renameSync(liveDir, backupDir);
      hadLive = true;
    }
  }
  try {
    renameSync(stagingDir, liveDir);
  } catch (err: unknown) {
    if (hadLive && existsSync(backupDir)) {
      renameSync(backupDir, liveDir);
    }
    throw err;
  }
  if (hadLive) {
    rmSync(backupDir, { recursive: true, force: true });
  }
}

function main(): void {
  const opts = parseArgs(process.argv.slice(2));
  const env = buildEnv(opts.targetDir);

  // 1. Compile strict TypeScript HUD -> web/dist/
  runChecked("tsc", ["-p", join(WEB_DIR, "tsconfig.json")], env);

  // 2. Prepare staging directory
  mkdirSync(DIST_ROOT, { recursive: true });
  rmSync(DIST_STAGING, { recursive: true, force: true });
  mkdirSync(DIST_STAGING, { recursive: true });

  try {
    if (opts.tsOnly) {
      for (const pkg of ["pkg_webgpu", "pkg_webgl2"]) {
        const existing = join(DIST_WEB, pkg);
        if (existsSync(existing)) {
          cpSync(existing, join(DIST_STAGING, pkg), { recursive: true, force: true });
          console.log(`[build_web] Preserved existing ${pkg}/`);
        }
      }
    } else {
      const profile = opts.release ? "wasm-release" : "wasm-fast";
      buildWasmBackend("webgpu", profile, opts, env, join(DIST_STAGING, "pkg_webgpu"));
      buildWasmBackend("webgl2", profile, opts, env, join(DIST_STAGING, "pkg_webgl2"));
    }

    // 3. Compute version hash for cache-busting `?v=<hash>`
    const versionHash = computeContentHash(DIST_STAGING);

    // 4. Copy compiled JS files with clean relative `.js?v=<hash>` imports
    const jsFiles = readdirSync(WEB_DIST_DIR).filter((name) => name.endsWith(".js"));
    for (const file of jsFiles) {
      const raw = readFileSync(join(WEB_DIST_DIR, file), "utf8");
      const rewritten = rewriteRelativeJsImports(raw, versionHash);
      writeFileSync(join(DIST_STAGING, file), rewritten);
    }

    // 5. Copy CSS files and version-stamped index.html
    for (const cssFile of readdirSync(WEB_DIR).filter((name) => name.endsWith(".css"))) {
      copyFileSync(join(WEB_DIR, cssFile), join(DIST_STAGING, cssFile));
    }
    const indexRaw = readFileSync(join(WEB_DIR, "index.html"), "utf8");
    const indexStamped = indexRaw
      .replaceAll('data-build-version="dev"', `data-build-version="${versionHash}"`)
      .replaceAll('name="bg-build-version" content="dev"', `name="bg-build-version" content="${versionHash}"`)
      .replaceAll("./styles.css?v=dev", `./styles.css?v=${versionHash}`)
      .replaceAll("./styles_overlays.css?v=dev", `./styles_overlays.css?v=${versionHash}`)
      .replaceAll("./styles_v2.css?v=dev", `./styles_v2.css?v=${versionHash}`)
      .replaceAll("./styles_v3.css?v=dev", `./styles_v3.css?v=${versionHash}`)
      .replaceAll("./styles_v4.css?v=dev", `./styles_v4.css?v=${versionHash}`)
      .replaceAll("./styles_v5.css?v=dev", `./styles_v5.css?v=${versionHash}`)
      .replaceAll("./styles_v6.css?v=dev", `./styles_v6.css?v=${versionHash}`)
      .replaceAll("./art/portrait_hebel.webp?v=dev", `./art/portrait_hebel.webp?v=${versionHash}`)
      .replaceAll("./main.js?v=dev", `./main.js?v=${versionHash}`);
    writeFileSync(join(DIST_STAGING, "index.html"), indexStamped);

    // 5b. Copy web/art/ portraits if present
    if (existsSync(WEB_ART_DIR)) {
      cpSync(WEB_ART_DIR, join(DIST_STAGING, "art"), { recursive: true, force: true });
    }

    // 6. Write .nojekyll for static hosts (GitHub Pages) and copy non-GLB assets if present.
    // All 37 meshes and 10 PBR textures are baked in-memory via bg_forge/bg_render; models/*.glb
    // are offline exports only and are excluded to keep the web bundle lean.
    writeFileSync(join(DIST_STAGING, ".nojekyll"), "");
    if (existsSync(ASSETS_DIR)) {
      for (const entry of readdirSync(ASSETS_DIR)) {
        if (entry === "models") {
          continue;
        }
        cpSync(join(ASSETS_DIR, entry), join(DIST_STAGING, "assets", entry), {
          recursive: true,
          force: true,
        });
      }
    }

    // 7. Atomically swap staging -> dist/web
    atomicSwap(DIST_STAGING, DIST_WEB);
    console.log(
      `[build_web] Ready: ${DIST_WEB} (v=${versionHash}, mode=${opts.tsOnly ? "ts-only" : opts.release ? "wasm-release" : "wasm-fast"})`,
    );
  } catch (err: unknown) {
    rmSync(DIST_STAGING, { recursive: true, force: true });
    throw err;
  }
}

try {
  main();
} catch (err: unknown) {
  console.error("[build_web] ERROR:", err instanceof Error ? err.message : String(err));
  process.exit(1);
}
