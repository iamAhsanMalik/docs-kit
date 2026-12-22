import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const port = Number(process.env.PORT || 4173);
const host = process.env.HOST || "127.0.0.1";
const rawBase = (process.env.BASE_PATH || "").replace(/^\/+|\/+$/g, "");
const basePrefix = rawBase ? `/${rawBase}` : "";

const candidateDirs = [
  process.env.SERVE_DIR,
  path.resolve(__dirname, "../dist-pages"),
  path.resolve(__dirname, "../preview/target/dx/docs-kit-preview/release/web/public"),
  path.resolve(__dirname, "../target/dx/docs-kit-preview/release/web/public"),
  path.resolve(__dirname, "../preview/target/dx/docs-kit-preview/debug/web/public"),
].filter(Boolean);

const rootDir = candidateDirs.find((dir) => fs.existsSync(path.join(dir, "index.html")));
if (!rootDir) {
  console.error("Could not find built web/public/index.html. Run `dx bundle --web --release` or set SERVE_DIR.");
  process.exit(1);
}

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".mjs": "application/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".wasm": "application/wasm",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".ico": "image/x-icon",
  ".json": "application/json; charset=utf-8",
  ".txt": "text/plain; charset=utf-8",
  ".md": "text/markdown; charset=utf-8",
  ".woff2": "font/woff2",
};

const server = http.createServer((req, res) => {
  const urlPath = (req.url || "/").split("?")[0];
  let rel = urlPath;
  if (basePrefix && rel.startsWith(basePrefix)) {
    rel = rel.slice(basePrefix.length) || "/";
  }
  const safePath = path.normalize(rel).replace(/^(\.\.(\/|\\|$))+/, "");
  let filePath = path.join(rootDir, safePath === "/" ? "index.html" : safePath);

  if (!fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
    filePath = path.join(rootDir, "index.html");
  }

  const ext = path.extname(filePath).toLowerCase();
  res.writeHead(200, {
    "Content-Type": MIME[ext] || "application/octet-stream",
    "Cache-Control": "no-cache",
  });
  fs.createReadStream(filePath).pipe(res);
});

server.listen(port, host, () => {
  console.log(`Serving ${rootDir} at http://${host}:${port}${basePrefix}/`);
});
