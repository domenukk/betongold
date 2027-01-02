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
import { gzipSync } from "node:zlib";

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
const WEB_SW_DIST_DIR = join(WEB_DIR, "dist_sw");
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

interface AssetVersionHashes {
  readonly web: string;
  readonly art: string;
  readonly webgpu: string;
  readonly webgl2: string;
}

function hashFileList(files: readonly string[]): string {
  const hash = createHash("sha256");
  for (const file of files) {
    if (existsSync(file)) {
      hash.update(file);
      hash.update(readFileSync(file));
    }
  }
  return hash.digest("hex").slice(0, 10);
}

function computeAssetHashes(stagingDir: string): AssetVersionHashes {
  const webFiles = [
    ...collectFilesSorted(WEB_DIST_DIR),
    ...collectFilesSorted(WEB_SW_DIST_DIR),
    join(WEB_DIR, "index.html"),
    ...readdirSync(WEB_DIR)
      .filter((name) => name.endsWith(".css"))
      .sort()
      .map((name) => join(WEB_DIR, name)),
  ];
  const artFiles = collectFilesSorted(WEB_ART_DIR);
  const webgpuFiles = collectFilesSorted(join(stagingDir, "pkg_webgpu"));
  const webgl2Files = collectFilesSorted(join(stagingDir, "pkg_webgl2"));
  return {
    web: hashFileList(webFiles),
    art: artFiles.length > 0 ? hashFileList(artFiles) : hashFileList(webFiles),
    webgpu: webgpuFiles.length > 0 ? hashFileList(webgpuFiles) : "dev",
    webgl2: webgl2Files.length > 0 ? hashFileList(webgl2Files) : "dev",
  };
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
          "--converge",
          "--duplicate-function-elimination",
          "--merge-similar-functions",
          "--low-memory-unused",
          "--enable-bulk-memory",
          "--enable-bulk-memory-opt",
          "--enable-nontrapping-float-to-int",
          "--enable-sign-ext",
          "--enable-mutable-globals",
          "--enable-reference-types",
          "--enable-multivalue",
          "--enable-simd",
          "--strip-debug",
          "--strip-producers",
          "-o",
          outWasm,
          outWasm,
        ],
        env,
      );
    }
  }
  if (!existsSync(outWasm)) {
    throw new Error(`Emitted WASM missing: ${outWasm}`);
  }
  const wasmBytes = readFileSync(outWasm);
  if (!WebAssembly.validate(wasmBytes)) {
    throw new Error(`Emitted WASM failed standard WebAssembly.validate(): ${outWasm}`);
  }
  const gzBytes = gzipSync(wasmBytes, { level: 9 }).byteLength;
  const toMb = (n: number): string => (n / (1024 * 1024)).toFixed(2);
  console.log(
    `[build_web] ${feature}/${profile}: raw=${toMb(wasmBytes.byteLength)} MiB (${String(wasmBytes.byteLength)} B), gzip=${toMb(gzBytes)} MiB (${String(gzBytes)} B)`,
  );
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

  // 1. Compile strict TypeScript HUD -> web/dist/ and Service Worker -> web/dist_sw/
  runChecked("tsc", ["-p", join(WEB_DIR, "tsconfig.json")], env);
  if (existsSync(join(WEB_DIR, "tsconfig.sw.json"))) {
    runChecked("tsc", ["-p", join(WEB_DIR, "tsconfig.sw.json")], env);
  }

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

    // 3. Compute independent per-surface content hashes so UI/CSS edits never bust cached WASM
    const hashes = computeAssetHashes(DIST_STAGING);

    // 4. Copy compiled JS files with clean relative `.js?v=<webHash>` imports
    const jsFiles = readdirSync(WEB_DIST_DIR).filter((name) => name.endsWith(".js"));
    for (const file of jsFiles) {
      const raw = readFileSync(join(WEB_DIST_DIR, file), "utf8");
      const rewritten = rewriteRelativeJsImports(raw, hashes.web);
      writeFileSync(join(DIST_STAGING, file), rewritten);
    }

    // 4b. Copy compiled Service Worker (`sw.js`) stamped with `webHash`
    const swSrc = join(WEB_SW_DIST_DIR, "sw.js");
    if (existsSync(swSrc)) {
      const swCode = readFileSync(swSrc, "utf8").replaceAll("__BG_SW_VERSION__", hashes.web);
      writeFileSync(join(DIST_STAGING, "sw.js"), swCode);
    }

    // 5. Copy CSS files and version-stamped index.html
    const cssFiles = readdirSync(WEB_DIR).filter((name) => name.endsWith(".css"));
    for (const cssFile of cssFiles) {
      copyFileSync(join(WEB_DIR, cssFile), join(DIST_STAGING, cssFile));
    }
    let indexStamped = readFileSync(join(WEB_DIR, "index.html"), "utf8")
      .replaceAll('data-build-version="dev"', `data-build-version="${hashes.web}"`)
      .replaceAll('name="bg-build-version" content="dev"', `name="bg-build-version" content="${hashes.web}"`)
      .replaceAll('name="bg-wasm-webgpu-version" content="dev"', `name="bg-wasm-webgpu-version" content="${hashes.webgpu}"`)
      .replaceAll('name="bg-wasm-webgl2-version" content="dev"', `name="bg-wasm-webgl2-version" content="${hashes.webgl2}"`)
      .replaceAll('name="bg-art-version" content="dev"', `name="bg-art-version" content="${hashes.art}"`)
      .replaceAll("./main.js?v=dev", `./main.js?v=${hashes.web}`);
    for (const cssFile of cssFiles) {
      indexStamped = indexStamped.replaceAll(`./${cssFile}?v=dev`, `./${cssFile}?v=${hashes.web}`);
    }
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
      `[build_web] Ready: ${DIST_WEB} (web=${hashes.web}, webgpu=${hashes.webgpu}, webgl2=${hashes.webgl2}, art=${hashes.art}, mode=${opts.tsOnly ? "ts-only" : opts.release ? "wasm-release" : "wasm-fast"})`,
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
