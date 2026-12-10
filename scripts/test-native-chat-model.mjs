// Exercise the selected-model browser flow against a disposable native server.
import { link, mkdir, mkdtemp, open, readFile, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { execFileSync, spawn } from "node:child_process";
import net from "node:net";

const agentTeams = process.argv[2] === "agent-teams";
const agentBindings = process.argv[2] === "agent-bindings";
const workspacePatches = process.argv[2] === "workspace-patches";
const mcpWorkflow = process.argv[2] === "mcp-workflow";
if (mcpWorkflow && process.env.ARUVI_TEST_MCP_TRANSPORT && !["http", "stdio"].includes(process.env.ARUVI_TEST_MCP_TRANSPORT)) throw new Error("MCP fixture transport must be http or stdio");
if (mcpWorkflow && process.env.ARUVI_TEST_MCP_TRANSPORT === "stdio" && !process.env.ARUVI_TEST_MCP_SDK_DIR) throw new Error("The stdio workflow fixture requires ARUVI_TEST_MCP_SDK_DIR");
const root = await mkdtemp(join(tmpdir(), "aruvi-native-chat-model-"));
const chatRecording = process.argv[2] === "chat-recording";
const bookPreview = process.argv[2] === "book-preview";
const plannerActions = process.argv[2] === "planner-actions";
const hierarchyDrafts = process.argv[2] === "hierarchy-drafts";
const voiceUnicode = process.argv[2] === "voice-unicode";
let mock, server, mcpOrigin;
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
    ARUVI_ISOLATED_WORKFLOW: "1", ARUVI_TEST_CHAT_HISTORY_HTML_SOURCE: "1", ARUVI_TEST_AGENTS_HTML_SOURCE: "1" };
  // Use installed Chrome on macOS; on Linux let Playwright select its bundled
  // Chromium unless the caller explicitly chose a browser executable.
  if (!env.ARUVI_CHROME_PATH && process.platform === "darwin") env.ARUVI_CHROME_PATH = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
  if (mcpWorkflow) {
    const repo = join(root, "mcp-workspace"), remote = join(root, "mcp-origin.git");
    mcpOrigin = remote;
    await mkdir(repo);
    execFileSync("git", ["init", "-q", "-b", "main", repo]);
    execFileSync("git", ["init", "-q", "--bare", remote]);
    execFileSync("git", ["-C", repo, "config", "user.name", "MCP fixture"]);
    execFileSync("git", ["-C", repo, "config", "user.email", "mcp-fixture@example.invalid"]);
    await writeFile(join(repo, "README.md"), "MCP workflow fixture\n");
    execFileSync("git", ["-C", repo, "add", "README.md"]);
    execFileSync("git", ["-C", repo, "commit", "-q", "-m", "initial"]);
    execFileSync("git", ["-C", repo, "remote", "add", "origin", remote]);
    execFileSync("git", ["-C", repo, "push", "-q", "-u", "origin", "main"]);
    env.ARUVI_TEST_MCP_REPOSITORY_PATH = await realpath(repo);
    env.ARUVI_TEST_MCP_TEST_EXECUTABLE = "/usr/bin/true";
    env.ARUVI_TEST_MCP_MOCK_RESET_URL = `http://127.0.0.1:${mockPort}/workflow/reset`;
    env.ARUVI_TEST_MCP_BINARY = resolve("src-tauri/target/debug/aruvi-studio-mcp");
  }
  if (workspacePatches) {
    const path = join(root, "workspace");
    await mkdir(path); const repo = await realpath(path); execFileSync("git", ["init", "-q", repo]);
    await writeFile(join(repo, "git-diff.txt"), "base line\n");
    execFileSync("git", ["-C", repo, "add", "git-diff.txt"]);
    execFileSync("git", ["-C", repo, "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-q", "-m", "fixture"]);
    await writeFile(join(repo, "git-diff.txt"), "staged line\n");
    execFileSync("git", ["-C", repo, "add", "git-diff.txt"]);
    await writeFile(join(repo, "git-diff.txt"), "working line\n");
    for (const name of ["second", "node_modules", "nested"]) await mkdir(join(repo, name));
    execFileSync("git", ["init", "-q", join(repo, "second")]);
    for (const [name, content] of Object.entries({"nested/target-file.txt":"nested fixture\n", "patch-safety-fixture.txt":"", "inspection.txt":"workspace inspection fixture\n", "windows.txt":"windows line\r\n", "mixed.txt":"one\r\ntwo\n", "node_modules/excluded.txt":"hidden fixture\n", "aaa_unicode.txt":"é".repeat(1500)})) await writeFile(join(repo, name), content);
    await writeFile(join(repo, "nested/binary.bin"), Buffer.from([0,255,17,128,1]));
    for (const [name, size] of [["nested/boundary.bin",8388608],["nested/too-large.bin",8388609],["oversized.txt",2097153]]) { const f = await open(join(repo, name), "w"); await f.truncate(size); await f.close(); }
    await link(join(repo, "patch-safety-fixture.txt"), join(repo, "patch-alias.txt"));
    await symlink("/etc/passwd", join(repo, "outside-link"));
    env.ARUVI_TEST_INSPECT = "1"; env.ARUVI_TEST_REPOSITORY_PATH = repo; env.ARUVI_TEST_SECOND_REPOSITORY_PATH = join(repo, "second");
    env.ARUVI_PDF_NODE = process.execPath;
    if (env.ARUVI_CHROME_PATH) env.ARUVI_PDF_BROWSER = env.ARUVI_CHROME_PATH;
    env.ARUVI_MONACO_ASSETS_DIR = resolve("node_modules/monaco-editor/min/vs");
  }
  delete env.ARUVI_TEST_REMOTE_HTML_SOURCE;
  if ((bookPreview || plannerActions || hierarchyDrafts || chatRecording) && process.env.ARUVI_TEST_PACKAGED_HTML !== "1") env.ARUVI_TEST_REMOTE_HTML_SOURCE = "1";
  server = spawn(resolve(process.env.ARUVI_TEST_NATIVE_SERVER || "src-tauri/target/debug/aruvi-studio-server"), [], { stdio: "ignore", env });
  await ready(base + "/health", server);
  const filter = voiceUnicode ? "voice stages an existing catalog node through browser and MCP" : mcpWorkflow ? "MCP creates a product and drives a workflow through delivery" : workspacePatches ? "browser registers and attaches a container workspace" : chatRecording ? "unsent planner, chat and voice drafts warn before reload|voice preserves failed messages without overwriting a newer draft|voice records, reviews, and sends a transcribed message|browser navigation discards manual voice capture|chat recording (releases a microphone|ignores a transcription)|manual voice resumes suspended audio" : bookPreview ? "browser previews Product Book HTML" : hierarchyDrafts ? "reference drafts survive pending saves|hierarchy mutations preserve other unsaved forms|browser builds a product hierarchy|browser reorders product hierarchy" : plannerActions ? "product and work actions prepare scoped planner requests|late catalog staging" : agentTeams ? "browser groups agents by team" : agentBindings ? "bulk agent model binding is atomic" : "browser chat (selects a model independently|applies settings|retains earlier turns|streams, reports errors)";
  const browser = spawn(resolve("node_modules/.bin/playwright"), ["test", "-c", "playwright.remote.config.js", voiceUnicode || workspacePatches || bookPreview || plannerActions || hierarchyDrafts ? "remote.spec.js" : "workflow.spec.js", "-g", filter, "--workers=1"], { stdio: "inherit", env });
  const result = await new Promise((done, reject) => { browser.once("error", reject); browser.once("exit", (code, signal) => done({ code, signal })); });
  if (result.code !== 0) throw new Error(`Native browser fixture failed: ${result.code ?? result.signal}`);
  if (mcpWorkflow) {
    const delivered = execFileSync("git", ["--git-dir", mcpOrigin, "show", "refs/heads/main:src/generated.txt"], {encoding:"utf8"});
    if (delivered !== "generated by workflow test\n") throw new Error("MCP workflow did not deliver the expected file to the fixture origin");
    console.log("MCP workflow delivered the generated file to the disposable Git origin.");
  }
} finally {
  await stop(server); await stop(mock); await rm(root, { recursive: true, force: true });
}
