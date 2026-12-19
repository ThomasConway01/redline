// Redline for Stream Deck: live AI usage limits on your keys.
//
// Zero dependencies: it uses the fetch() and WebSocket built into Node.js 24,
// which Stream Deck 7.1+ provides. Every few seconds it asks the Redline app's
// local API for a ready-made key image and puts it on each visible key.
//
// Protocol reference: https://docs.elgato.com/streamdeck/sdk/references/websocket/plugin
"use strict";

const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");

const POLL_MS = 10_000;
const DEFAULT_PORT = 8276;

// Stream Deck starts us with: -port <n> -pluginUUID <id> -registerEvent <name> -info <json>
const args = {};
for (let i = 2; i < process.argv.length - 1; i++) {
  if (process.argv[i].startsWith("-")) args[process.argv[i].replace(/^-+/, "")] = process.argv[i + 1];
}

/** Which provider each action shows (see manifest.json). */
const PROVIDERS = {
  "dev.redline.usage.top": "top",
  "dev.redline.usage.claude": "claude",
  "dev.redline.usage.codex": "codex",
  "dev.redline.usage.antigravity": "antigravity",
};

/** Read Redline's own config so a custom API port just works. */
function apiBase() {
  if (process.env.REDLINE_API) return process.env.REDLINE_API;
  const home = os.homedir();
  const configDir =
    process.platform === "win32"
      ? path.join(process.env.APPDATA || path.join(home, "AppData", "Roaming"), "Redline")
      : process.platform === "darwin"
        ? path.join(home, "Library", "Application Support", "Redline")
        : path.join(process.env.XDG_CONFIG_HOME || path.join(home, ".config"), "Redline");
  let port = DEFAULT_PORT;
  try {
    port = JSON.parse(fs.readFileSync(path.join(configDir, "config.json"), "utf8")).api_port || DEFAULT_PORT;
  } catch {
    // No config yet: Redline uses the default port.
  }
  return `http://127.0.0.1:${port}`;
}

const keys = new Map(); // context -> action UUID
let socket;

function send(message) {
  if (socket && socket.readyState === WebSocket.OPEN) socket.send(JSON.stringify(message));
}

function svgDataUrl(svg) {
  return "data:image/svg+xml;base64," + Buffer.from(svg, "utf8").toString("base64");
}

/** Shown when Redline isn't running or its API is switched off. */
function offlineImage(provider) {
  const name = provider === "top" ? "Redline" : provider[0].toUpperCase() + provider.slice(1);
  return svgDataUrl(
    `<svg xmlns="http://www.w3.org/2000/svg" width="144" height="144" viewBox="0 0 144 144">` +
      `<rect width="144" height="144" fill="#0A0A0D"/>` +
      `<path d="M 39.5 98.5 A 46 46 0 1 1 104.5 98.5" fill="none" stroke="#25252E" stroke-width="11" stroke-linecap="round"/>` +
      `<text x="72" y="72" text-anchor="middle" font-family="Segoe UI, Helvetica, Arial, sans-serif" font-size="15" font-weight="700" fill="#A1A1AA">Open</text>` +
      `<text x="72" y="90" text-anchor="middle" font-family="Segoe UI, Helvetica, Arial, sans-serif" font-size="15" font-weight="700" fill="#A1A1AA">Redline</text>` +
      `<text x="72" y="133" text-anchor="middle" font-family="Segoe UI, Helvetica, Arial, sans-serif" font-size="16" font-weight="700" fill="#FF3B47">${name}</text>` +
      `</svg>`,
  );
}

async function render(context) {
  const action = keys.get(context);
  if (!action) return;
  const provider = PROVIDERS[action] || "top";
  let image;
  try {
    const res = await fetch(`${apiBase()}/v1/key/${provider}.svg?size=144`, { signal: AbortSignal.timeout(4000) });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    image = svgDataUrl(await res.text());
  } catch {
    image = offlineImage(provider);
  }
  send({ event: "setImage", context, payload: { image, target: 0 } });
}

async function refresh(context) {
  try {
    // 202 = refresh started, 429 = Redline refreshed seconds ago (both fine).
    const res = await fetch(`${apiBase()}/v1/refresh`, { method: "POST", signal: AbortSignal.timeout(4000) });
    if (res.status !== 202 && res.status !== 429) throw new Error(`HTTP ${res.status}`);
    send({ event: "showOk", context });
    setTimeout(() => keys.forEach((_, ctx) => render(ctx)), 4000);
  } catch {
    send({ event: "showAlert", context });
  }
}

function onMessage(raw) {
  let msg;
  try {
    msg = JSON.parse(raw);
  } catch {
    return;
  }
  switch (msg.event) {
    case "willAppear":
      keys.set(msg.context, msg.action);
      render(msg.context);
      break;
    case "willDisappear":
      keys.delete(msg.context);
      break;
    case "keyUp":
      refresh(msg.context);
      break;
  }
}

function connect() {
  socket = new WebSocket(`ws://127.0.0.1:${args.port}`);
  socket.onopen = () => send({ event: args.registerEvent, uuid: args.pluginUUID });
  socket.onmessage = (e) => onMessage(typeof e.data === "string" ? e.data : Buffer.from(e.data).toString("utf8"));
  // Stream Deck restarts plugins that exit, so a lost connection is simply the end.
  socket.onclose = () => process.exit(0);
}

setInterval(() => keys.forEach((_, ctx) => render(ctx)), POLL_MS);
connect();
