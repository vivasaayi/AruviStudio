// Exercise the selected-model browser flow against a disposable native server.
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { execFileSync, spawn } from "node:child_process";
import net from "node:net";

const root = await mkdtemp(join(tmpdir(), "aruvi-native-chat-model-"));
const agentTeams = process.argv[2] === "agent-teams";
const agentBindings = process.argv[2] === "agent-bindings";
const bookPreview = process.argv[2] === "book-preview";
const plannerActions = process.argv[2] === "planner-actions";
const hierarchyDrafts = process.argv[2] === "hierarchy-drafts";
let mock, server;
async function freePort() {
  return new Promise((done, reject) => {
    const socket = net.createServer();
    socket.once("error", reject);
    socket.listen(0, "127.0.0.1", () => { const port = socket.address().port; socket.close(() => done(port)); });
  });
}
async function ready(url, child) {
  const port = new URL(url).port;
  for (let i = 0; i < 120; i++) {
    if (child.exitCode !== null || child.signalCode !== null) throw new Error("Fixture process exited before becoming ready");
    try {
      const owners = execFileSync("lsof", ["-nP", `-iTCP:${port}`, "-sTCP:LISTEN", "-t"], { encoding: "utf8" }).trim().split(/\s+/);
      if (owners.includes(String(child.pid)) && (await fetch(url, { signal: AbortSignal.timeout(1500) })).ok) return;
    } catch {}
    await new Promise((done) => setTimeout(done, 250));
  }
  throw new Error("Fixture did not become ready");
}
async function stop(child) {
  if (!child || child.exitCode !== null || child.signalCode !== null) return;
  await new Promise((done) => { child.once("exit", done); child.kill(); });
}
try {
  const mockPort = await freePort();
  let appPort = await freePort();
  while (appPort === mockPort) appPort = await freePort();
  const source = await readFile("e2e-remote/mock-provider.mjs", "utf8");
  const original = 'server.listen(19876, "0.0.0.0");';
  if (!source.includes(original)) throw new Error("Mock provider listener changed");
  const mockPath = join(root, "mock-provider.mjs");
  await writeFile(mockPath, source.replace(original, `server.listen(${mockPort}, "127.0.0.1");`));
  mock = spawn(process.execPath, [mockPath], { stdio: "ignore" });
  await ready(`http://127.0.0.1:${mockPort}/v1/models`, mock);
  const token = "native-chat-model-fixture", base = `http://127.0.0.1:${appPort}`;
  const env = { ...process.env, ARUVI_APP_DATA_DIR: root, ARUVI_DB_PATH: join(root, "db.sqlite"),
    ARUVI_WEBHOOK_HOST: "127.0.0.1", ARUVI_WEBHOOK_PORT: String(appPort), ARUVI_MOBILE_API_TOKEN: token,
    ARUVI_MCP_API_TOKEN: token, ARUVI_REMOTE_URL: base, ARUVI_TEST_MODEL_URL: `http://127.0.0.1:${mockPort}/v1`,
    ARUVI_ISOLATED_WORKFLOW: "1", ARUVI_TEST_CHAT_HISTORY_HTML_SOURCE: "1", ARUVI_TEST_AGENTS_HTML_SOURCE: "1", ARUVI_CHROME_PATH: process.env.ARUVI_CHROME_PATH || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" };
  delete env.ARUVI_TEST_REMOTE_HTML_SOURCE;
  if (bookPreview || plannerActions || hierarchyDrafts) env.ARUVI_TEST_REMOTE_HTML_SOURCE = "1";
  server = spawn(resolve("src-tauri/target/debug/aruvi-studio-server"), [], { stdio: "ignore", env });
  await ready(base + "/health", server);
  const filter = bookPreview ? "browser previews Product Book HTML" : hierarchyDrafts ? "reference drafts survive pending saves|hierarchy mutations preserve other unsaved forms|browser builds a product hierarchy|browser reorders product hierarchy" : plannerActions ? "product and work actions prepare scoped planner requests|late catalog staging" : agentTeams ? "browser groups agents by team" : agentBindings ? "bulk agent model binding is atomic" : "browser chat (selects a model independently|applies settings|retains earlier turns|streams, reports errors)";
  const browser = spawn(resolve("node_modules/.bin/playwright"), ["test", "-c", "playwright.remote.config.js", bookPreview || plannerActions || hierarchyDrafts ? "remote.spec.js" : "workflow.spec.js", "-g", filter, "--workers=1"], { stdio: "inherit", env });
  const result = await new Promise((done, reject) => { browser.once("error", reject); browser.once("exit", (code, signal) => done({ code, signal })); });
  if (result.code !== 0) throw new Error(`Native browser fixture failed: ${result.code ?? result.signal}`);
} finally {
  await stop(server); await stop(mock); await rm(root, { recursive: true, force: true });
}
