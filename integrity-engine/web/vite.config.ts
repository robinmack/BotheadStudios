import { fileURLToPath } from "node:url";
import { resolve } from "node:path";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { execSync } from "node:child_process";
import { defineConfig, type Plugin } from "vite";
import basicSsl from "@vitejs/plugin-basic-ssl";

const root = fileURLToPath(new URL(".", import.meta.url));

// Save a screenshot the client POSTs (a PNG data URL) to web/shots/, so on-device visual bugs (e.g.
// levitating particles) can be captured and inspected. The button in main.ts POSTs to /__shot.
function shotSink(): Plugin {
  return {
    name: "screenshot-sink",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use("/__shot", (req, res) => {
        if (req.method !== "POST") {
          res.statusCode = 405;
          res.end();
          return;
        }
        // Collect raw Buffer chunks — concatenating as strings truncates/corrupts a large PNG data URL.
        const chunks: Buffer[] = [];
        req.on("data", (c: Buffer) => chunks.push(c));
        req.on("end", () => {
          try {
            const body = Buffer.concat(chunks).toString("utf8");
            // OUTSIDE web/ (the Vite-watched root) so saving a screenshot can never trigger a reload.
            const dir = resolve(root, "..", "shots");
            mkdirSync(dir, { recursive: true });
            // ★ NUMBERED (Robin, 2026-11-08): a shot is "#17", not a timestamp nobody can quote.
            // The counter is a file beside the shots, so the numbers survive a restart.
            const counter = resolve(dir, ".next");
            const n = existsSync(counter) ? Number(readFileSync(counter, "utf8")) || 1 : 1;
            writeFileSync(counter, String(n + 1));
            const isJson = (req.headers["content-type"] || "").includes("application/json");
            const record = isJson ? (JSON.parse(body) as { png: string } & Record<string, unknown>) : null;
            const dataUrl = record ? record.png : body;
            const b64 = dataUrl.replace(/^data:image\/\w+;base64,/, "");
            const buf = Buffer.from(b64, "base64");
            const file = resolve(dir, `shot-${n}.png`);
            writeFileSync(file, buf);
            if (record) {
              const { png: _png, ...rest } = record;
              writeFileSync(resolve(dir, `shot-${n}.json`), JSON.stringify({ n, ...rest }, null, 1));
            }
            server.config.logger.info(
              `[client] 📷 shot #${n} saved: ${file} (${buf.length} bytes${record ? ", with its record" : ""})`,
            );
            res.statusCode = 200;
            res.setHeader("content-type", "application/json");
            res.end(JSON.stringify({ n }));
          } catch (e) {
            server.config.logger.error(`[client] screenshot save failed: ${String(e)}`);
            res.statusCode = 500;
            res.end();
          }
        });
      });
    },
  };
}

// Relay the client's console output + errors to the dev-server stdout, so console-less devices
// (iPad Safari, etc.) can be debugged. The page POSTs JSON {level, msg} to /__log.
function logRelay(): Plugin {
  return {
    name: "client-log-relay",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use("/__log", (req, res) => {
        if (req.method !== "POST") {
          res.statusCode = 405;
          res.end();
          return;
        }
        let body = "";
        req.on("data", (c) => (body += c));
        req.on("end", () => {
          let line = body;
          try {
            const j = JSON.parse(body) as { level?: string; msg?: string };
            line = `[${j.level ?? "log"}] ${j.msg ?? ""}`;
          } catch {
            /* fall back to raw body */
          }
          server.config.logger.info(`[client] ${line}`);
          res.statusCode = 204;
          res.end();
        });
      });
    },
  };
}

// wasm-pack (--target web) emits ESM glue that fetches `*_bg.wasm` via `import.meta.url`.
// Vite serves that fine in dev; for build we make sure .wasm is treated as an asset and the
// glue isn't pre-bundled (which would break the relative wasm URL).
//
// LAN=1 serves over self-signed HTTPS bound to all interfaces, so another machine on the local
// network can view the app directly. HTTPS is REQUIRED because WebGPU (`navigator.gpu`) is only
// exposed in a secure context — and a plain-http LAN IP is NOT secure (only https or localhost is).
// Default (no LAN): plain http on 127.0.0.1 only — reach it via an SSH tunnel.
const lan = process.env.LAN === "1";

// A human-readable build stamp, computed once when this config is loaded (i.e. per `npm run build` and
// per dev-server start). Injected as the global `__BUILD_ID__` and shown in the HUD, so we can tell at a
// glance whether the browser is running the code we just shipped — the antidote to Safari serving a stale
// cache. Format: YYYYMMDD.HHMMSS (sortable). (Node context here, so `new Date()` is fine.)
//
// The stamp says WHEN the bundle was built; `__BUILD_REL__` says WHAT is in it — the commit, plus a `+`
// when the tree was dirty at build time. A timestamp alone cannot answer "is the fix I just merged live?",
// which is the question actually asked after every deploy (and was being answered by curling asset hashes).
// Falls back to "nogit" rather than failing the build: a tarball with no .git must still build.
const pad = (n: number): string => String(n).padStart(2, "0");
const now = new Date();
const BUILD_ID =
  `${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}` +
  `.${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}`;

const BUILD_REL = (() => {
  try {
    const sha = execSync("git rev-parse --short HEAD", { cwd: root, encoding: "utf8" }).trim();
    const dirty = execSync("git status --porcelain", { cwd: root, encoding: "utf8" }).trim() !== "";
    return dirty ? `${sha}+` : sha;
  } catch {
    return "nogit";
  }
})();

// **A body's height and cover pyramids are served by the site, not built into it** (docs/73 §8.3,
// §8.8): on the server they sit at `bodies/<body>/height/` and `bodies/<body>/cover/`, outside the
// bundle. For the dev and preview servers, name the folder that holds `<body>/height/` (and
// `<body>/cover/`) in BODY_HEIGHTS_ROOT and this serves both at the same URLs; left
// unset, the requests fall through (a 404) and a scene runs on what it had before.
function bodyHeights(): Plugin {
  const held = process.env.BODY_HEIGHTS_ROOT;
  const serve = (
    req: { url?: string },
    res: { statusCode: number; setHeader(k: string, v: string): void; end(b?: Buffer): void },
    next: () => void,
  ) => {
    const m = /^\/bodies\/([a-z0-9-]+)\/(height|cover)\/((?:\d+\/\d+\/\d+\.png)|manifest\.json)(?:\?.*)?$/.exec(req.url ?? "");
    if (!held || !m) return next();
    const file = resolve(held, m[1], m[2], m[3]);
    if (!existsSync(file)) return next();
    res.statusCode = 200;
    res.setHeader("content-type", file.endsWith(".png") ? "image/png" : "application/json");
    res.end(readFileSync(file));
  };
  return {
    name: "body-heights",
    configureServer(server) {
      server.middlewares.use(serve);
    },
    configurePreviewServer(server) {
      server.middlewares.use(serve);
    },
  };
}

// Belt-and-suspenders cache defeat for Safari: the built JS/CSS/wasm are content-hashed (safe to cache
// forever), but a stale HTML or a stable-URL dev wasm will pin old code. Tell the dev AND preview servers
// to never store anything, so every refresh re-fetches. (A static host still needs no-cache on *.html;
// the hashed assets take care of themselves.)
const NO_STORE = { "Cache-Control": "no-store, max-age=0" };

// Where the site is mounted. Local dev and deploy.sh serve from the domain root ("/"); a static host
// that mounts the site under a subpath (e.g. GitHub Pages serves at /<repo>/) sets BASE_PATH so every
// built asset URL, the wasm, and the public rasters resolve under that prefix. Runtime code must join
// root-absolute paths through `withBase` (src/base-url.ts) for the same reason.
const BASE_PATH = process.env.BASE_PATH ?? "/";

export default defineConfig({
  base: BASE_PATH,
  assetsInclude: ["**/*.wasm"],
  define: {
    __BUILD_ID__: JSON.stringify(BUILD_ID),
    __BUILD_REL__: JSON.stringify(BUILD_REL),
  },
  plugins: [logRelay(), shotSink(), bodyHeights(), ...(lan ? [basicSsl()] : [])],
  preview: { headers: NO_STORE },
  server: {
    host: lan ? true : "127.0.0.1",
    port: 5173,
    strictPort: true,
    headers: NO_STORE,
    // Don't hot-reload when a screenshot is written into web/shots — that was reloading (and
    // "crashing") the app every time the 📷 button fired.
    watch: { ignored: ["**/shots/**"] },
    fs: {
      // Allow importing the generated wasm package that lives under src/wasm.
      allow: [".."],
    },
  },
  optimizeDeps: {
    exclude: ["engine"],
  },
  build: {
    rollupOptions: {
      // Multi-page: the landing page (index), the terrain slice, the space band (orbit), the two-moon test.
      // Every page MUST be listed here — vite's dev server resolves any .html off root, so an
      // unregistered page works in `npm run dev` and silently disappears from `npm run build`.
      input: {
        main: resolve(root, "index.html"),
        architecture: resolve(root, "architecture.html"),
        gallery: resolve(root, "gallery.html"), // rig shots, published without a rebuild // docs/65 — the scene/assembly/engine model, for readers
        terra: resolve(root, "terra.html"), // docs/43 — the data-defined Earth world
        yarr: resolve(root, "yarr.html"), // the same Terra scene, sited on a gun emplacement
        orbit: resolve(root, "orbit.html"),
        groundzero: resolve(root, "groundzero.html"), // the docs/23 demo as one data world (ground-zero)
        birth: resolve(root, "birth.html"),
        twomoons: resolve(root, "twomoons.html"),
        gpuProbe: resolve(root, "gpu-probe.html"), // cross-device GPU probe (no scene, compute only)
      },
    },
  },
});
