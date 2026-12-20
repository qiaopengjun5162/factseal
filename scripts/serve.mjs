#!/usr/bin/env node
// 极简静态文件服务器（本地演示用，零依赖）。用法: node scripts/serve.mjs [port] [dir]
// 仅绑定 127.0.0.1；拒绝目录穿越；WASM 用 application/wasm 以启用流式实例化。
import { createServer } from "node:http";
import { readFile, stat } from "node:fs/promises";
import { extname, join, normalize, resolve } from "node:path";

const port = Number(process.argv[2] || 8765);
const rootDir = resolve(process.argv[3] || "web");

const types = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".wasm": "application/wasm",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".ico": "image/x-icon",
  ".map": "application/json; charset=utf-8",
};

createServer(async (req, res) => {
  try {
    const url = new URL(req.url || "/", "http://localhost");
    const rel = normalize(decodeURIComponent(url.pathname)).replace(/^(\.\.[/\\])+/, "");
    let path = resolve(join(rootDir, rel));
    if (path !== rootDir && !path.startsWith(rootDir + "/")) {
      res.writeHead(403).end("forbidden");
      return;
    }
    const st = await stat(path).catch(() => null);
    if (st?.isDirectory()) path = join(path, "index.html");
    const body = await readFile(path);
    res.writeHead(200, { "content-type": types[extname(path)] || "application/octet-stream" });
    res.end(body);
  } catch {
    res.writeHead(404, { "content-type": "text/plain; charset=utf-8" }).end("not found");
  }
}).listen(port, "127.0.0.1", () => {
  console.log(`[serve] http://127.0.0.1:${port}/  root=${rootDir}`);
});
