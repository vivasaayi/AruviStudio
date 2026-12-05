// Exercise a stale browser provider draft against an MCP edit on an isolated server.
import { chromium } from "@playwright/test";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { execFileSync, spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import net from "node:net";

const root = await mkdtemp(join(tmpdir(), "aruvi-provider-browser-"));
const token = randomBytes(32).toString("hex");
const cleanEnv = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith("ARUVI_")));
const image = process.env.ARUVI_TEST_PROVIDER_IMAGE;
let server, container, browser, base;
try {
  if (image) {
    const envFile = join(root, "container.env");
    await writeFile(envFile, `ARUVI_MOBILE_API_TOKEN=${token}\nARUVI_MCP_API_TOKEN=${token}\n`, { mode: 0o600 });
    container = execFileSync("docker", ["run", "--rm", "-d", "--tmpfs", "/data:mode=1777", "--tmpfs", "/repositories:mode=1777",
      "-p", "127.0.0.1::8787", "--env-file", envFile, image], { encoding: "utf8" }).trim();
    const address = execFileSync("docker", ["port", container, "8787/tcp"], { encoding: "utf8" }).trim();
    if (!/^127\.0\.0\.1:\d+$/.test(address)) throw new Error("Fixture container is not loopback-only");
    base = `http://${address}`;
  } else {
    const port = await new Promise((yes, no) => {
      const listener = net.createServer();
      listener.once("error", no);
      listener.listen(0, "127.0.0.1", () => { const value = listener.address().port; listener.close(() => yes(value)); });
    });
    base = `http://127.0.0.1:${port}`;
    const env = { ...cleanEnv, ARUVI_APP_DATA_DIR: root, ARUVI_DB_PATH: join(root, "db.sqlite"),
      ARUVI_WEBHOOK_HOST: "127.0.0.1", ARUVI_WEBHOOK_PORT: String(port), ARUVI_MOBILE_API_TOKEN: token, ARUVI_MCP_API_TOKEN: token };
    server = spawn(resolve("src-tauri/target/debug/aruvi-studio-server"), [], { stdio: "ignore", env });
  }
  let ready = false;
  for (let i = 0; i < 120; i++) {
    if (server && (server.exitCode !== null || server.signalCode !== null)) throw new Error("Fixture server exited");
    try {
      let owned = Boolean(container);
      if (server) {
        const port = new URL(base).port;
        const owners = execFileSync("lsof", ["-nP", `-iTCP:${port}`, "-sTCP:LISTEN", "-t"], { encoding: "utf8" }).trim().split(/\s+/);
        owned = owners.includes(String(server.pid));
      }
      if (owned && (await fetch(base + "/health", { signal: AbortSignal.timeout(1000) })).ok) { ready = true; break; }
    } catch {}
    await new Promise(done => setTimeout(done, 250));
  }
  if (!ready) throw new Error("Fixture server did not start");
  async function mcp(action, args) {
    const response = await fetch(base + "/api/mcp", { method: "POST", headers: { authorization: `Bearer ${token}`, "content-type": "application/json" },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_models", arguments: { action, arguments: args } } }) });
    if (!response.ok) throw new Error(`MCP HTTP ${response.status}`);
    const result = (await response.json()).result;
    if (!result || result.isError) throw new Error(`MCP ${action} failed`);
    return result.structuredContent.result;
  }
  const provider = await mcp("create_provider", { name: "Provider fixture", base_url: "http://localhost:1234/v1" });
  browser = await chromium.launch({ executablePath: process.env.ARUVI_CHROME_PATH || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", headless: true });
  const page = await browser.newPage();
  await page.goto(base + "/remote");
  await page.locator("#tokenInput").fill(token);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  const input = page.getByLabel("Edit provider name Provider fixture", { exact: true });
  const details = page.locator("details").filter({ has: input });
  await details.locator("summary").click();
  await input.fill("Unsaved browser draft");
  await mcp("update_provider", { id: provider.id, name: "MCP rename", enabled: false });
  const updateResponse = page.waitForResponse(response => response.url().endsWith("/api/mobile/providers/update") && response.request().method() === "POST");
  await details.getByRole("button", { name: "Save provider", exact: true }).click();
  if ((await updateResponse).status() !== 409) throw new Error("Stale browser edit was not rejected");
  if (await input.inputValue() !== "Unsaved browser draft") throw new Error("Browser draft was lost after conflict");
  if (!(await page.locator("#status").innerText()).includes("Provider changed")) throw new Error("Browser did not display the conflict");
  const providers = await mcp("list_providers", {});
  const saved = providers.find(item => item.id === provider.id);
  if (!saved || saved.name !== "MCP rename" || saved.enabled !== false) throw new Error("MCP changes were not preserved");
  console.log("Browser retained stale provider draft and displayed conflict; MCP changes persisted.");
} finally {
  if (browser) await browser.close();
  if (server && server.exitCode === null && server.signalCode === null) {
    await new Promise(done => { server.once("exit", done); server.kill(); });
  }
  if (container) {
    try { execFileSync("docker", ["rm", "-f", container], { stdio: "ignore" }); } catch {}
  }
  await rm(root, { recursive: true, force: true });
}
