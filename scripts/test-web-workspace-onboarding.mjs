// Exercise the browser onboarding forms with an isolated Rust server and HTTPS Git origin.
import assert from "node:assert/strict";
import { spawn, execFileSync } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:https";
import net from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { chromium, expect } from "@playwright/test";

const root = await mkdtemp(join(tmpdir(), "aruvi-web-onboarding-"));
const local = join(root, "local");
const workspaces = join(root, "workspaces");
const originPath = join(root, "fixture.git");
const certificate = join(root, "cert.pem");
const key = join(root, "key.pem");
const bridgeToken = "workspace-onboarding-fixture";
const gitToken = "read-only-fixture-token";
const git = (...args) => execFileSync("git", args, { encoding: "utf8" }).trimEnd();
const headers = { Authorization: "Bearer " + bridgeToken };
let server, browser, origin;

try {
  await mkdir(workspaces);
  git("init", "-qb", "delivery", local);
  git("-C", local, "config", "user.name", "Fixture");
  git("-C", local, "config", "user.email", "fixture@example.invalid");
  await writeFile(join(local, "tracked.txt"), "base\n");
  await writeFile(join(local, ".gitignore"), "ignored.txt\n");
  git("-C", local, "add", ".");
  git("-C", local, "commit", "-qm", "Initial commit");
  git("clone", "-q", "--bare", local, originPath);
  await writeFile(join(local, "tracked.txt"), "staged\n");
  git("-C", local, "add", "tracked.txt");
  await writeFile(join(local, "tracked.txt"), "unstaged\n");
  await writeFile(join(local, "new.txt"), "untracked\n");
  await writeFile(join(local, "ignored.txt"), "ignored fixture\n");
  await writeFile(join(local, ".git", "hooks", "post-checkout"), "ignored hook");
  const originalStatus = git("-C", local, "status", "--porcelain=v1", "--ignored");

  execFileSync("openssl", ["req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
    "-subj", "/CN=127.0.0.1", "-addext", "subjectAltName=IP:127.0.0.1",
    "-keyout", key, "-out", certificate], { stdio: "ignore" });
  let privateRequests = 0;
  origin = createServer({ key: await readFile(key), cert: await readFile(certificate) }, async (req, res) => {
    const expected = "Basic " + Buffer.from("fixture:" + gitToken).toString("base64");
    if (req.headers.authorization !== expected) {
      res.writeHead(401, { "WWW-Authenticate": 'Basic realm="fixture"' }).end();
      return;
    }
    privateRequests++;
    const target = new URL(req.url, "https://127.0.0.1");
    const child = spawn("git", ["http-backend"], { env: {
      ...process.env, GIT_PROJECT_ROOT: root, GIT_HTTP_EXPORT_ALL: "1",
      REQUEST_METHOD: req.method, PATH_INFO: target.pathname,
      QUERY_STRING: target.search.slice(1), CONTENT_TYPE: req.headers["content-type"] || "",
      CONTENT_LENGTH: req.headers["content-length"] || "",
    }});
    req.pipe(child.stdin);
    const chunks = [];
    for await (const chunk of child.stdout) chunks.push(chunk);
    const result = Buffer.concat(chunks);
    const boundary = result.indexOf("\r\n\r\n");
    if (boundary < 0) return res.writeHead(500).end();
    for (const line of result.subarray(0, boundary).toString().split("\r\n")) {
      const [name, ...value] = line.split(":");
      if (name.toLowerCase() === "status") res.statusCode = Number.parseInt(value.join(":"));
      else res.setHeader(name, value.join(":").trim());
    }
    res.end(result.subarray(boundary + 4));
  });
  origin.listen(0, "127.0.0.1");
  await once(origin, "listening");
  const socket = net.createServer().listen(0, "127.0.0.1");
  await once(socket, "listening");
  const port = socket.address().port;
  await new Promise(done => socket.close(done));
  const base = "http://127.0.0.1:" + port;
  async function startServer() {
    server = spawn(resolve(process.argv[2] || "src-tauri/target/debug/aruvi-studio-server"), [], {
      stdio: ["ignore", "ignore", "inherit"],
      env: { ...process.env, ARUVI_APP_DATA_DIR: root, ARUVI_DB_PATH: join(root, "studio.db"),
        ARUVI_WORKSPACE_ROOT: workspaces, ARUVI_WORKSPACE_GIT_HOSTS: "127.0.0.1:" + origin.address().port,
        ARUVI_WORKSPACE_GIT_CA_FILE: certificate, ARUVI_WEBHOOK_HOST: "127.0.0.1",
        ARUVI_WEBHOOK_PORT: String(port), ARUVI_MOBILE_API_TOKEN: bridgeToken, ARUVI_MCP_API_TOKEN: bridgeToken },
    });
    for (let attempt = 0; attempt < 100; attempt++) {
      if (server.exitCode !== null) throw new Error("Studio exited during startup");
      if (await fetch(base + "/health").then(response => response.ok, () => false)) return;
      await new Promise(done => setTimeout(done, 100));
    }
    throw new Error("Studio did not become healthy");
  }
  await startServer();
  const product = await fetch(base + "/api/mobile/products", {
    method: "POST", headers: { ...headers, "Content-Type": "application/json" },
    body: JSON.stringify({ name: "Onboarding fixture" }),
  });
  assert.equal(product.status, 201, await product.clone().text());
  const productId = (await product.json()).id;

  browser = await chromium.launch({ executablePath: process.env.ARUVI_CHROME_PATH, headless: true });
  const page = await browser.newPage();
  await page.goto(base + "/remote");
  await page.locator("#tokenInput").fill(bridgeToken);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Workspaces", exact: true }).click();
  await page.getByText("Import a local Git folder", { exact: true }).click();
  const importForm = page.locator("#importWorkspaceForm");
  await importForm.getByLabel("Imported folder name").fill("Imported local");
  await importForm.getByLabel("Git folder").setInputFiles(local);
  const importing = page.waitForResponse(response => response.url().includes("/workspaces/import"));
  await importForm.getByRole("button", { name: "Import workspace" }).click();
  const imported = await importing;
  assert.equal(imported.status(), 201, await imported.text());
  const localRecord = await imported.json();
  assert.equal(localRecord.default_branch, "delivery");
  assert.equal(git("-C", localRecord.local_path, "status", "--porcelain=v1", "--ignored"), originalStatus);
  assert.equal(git("-C", localRecord.local_path, "show", ":tracked.txt"), "staged");
  assert.equal(await readFile(join(localRecord.local_path, "tracked.txt"), "utf8"), "unstaged\n");
  assert(!(await readdir(join(localRecord.local_path, ".git", "hooks")).catch(() => [])).includes("post-checkout"));

  await page.getByText("Clone a Git repository", { exact: true }).click();
  const cloneForm = page.locator("#cloneWorkspaceForm");
  await cloneForm.getByLabel("Clone name").fill("Cloned private");
  const url = "https://127.0.0.1:" + origin.address().port + "/fixture.git";
  await cloneForm.getByLabel("HTTPS Git URL").fill(url);
  await cloneForm.getByLabel("Git username (private repository)").fill("fixture");
  await cloneForm.getByLabel("Git access token").fill(gitToken);
  const cloning = page.waitForResponse(response => response.url().endsWith("/workspaces/clone"));
  await cloneForm.getByRole("button", { name: "Clone workspace" }).click();
  const cloned = await cloning;
  assert.equal(cloned.status(), 201, await cloned.text());
  const cloneRecord = await cloned.json();
  assert.equal(cloneRecord.default_branch, "delivery");
  assert.equal(cloneRecord.remote_url, url);
  assert(privateRequests > 0);
  assert.equal(await readFile(join(cloneRecord.local_path, "tracked.txt"), "utf8"), "base\n");
  assert(!(await readFile(join(cloneRecord.local_path, ".git", "config"), "utf8")).includes(gitToken));
  await expect(cloneForm.getByLabel("Git access token")).toHaveValue("");

  await page.locator("#repositoryProduct").selectOption(productId);
  await page.locator("#repositorySelect").selectOption(localRecord.id);
  await page.locator("#repositoryDefault").check();
  const attaching = page.waitForResponse(response =>
    response.url().endsWith("/repository-attachments") && response.request().method() === "POST");
  await page.getByRole("button", { name: "Attach workspace", exact: true }).click();
  assert((await attaching).ok());
  const card = page.locator("#repositoryList .tool-card").filter({ hasText: "Imported local" });
  await card.getByRole("button", { name: "Browse workspace" }).click();
  await page.locator("#repositoryTree").getByRole("button", { name: "tracked.txt", exact: true }).click();
  const editor = page.getByRole("textbox", { name: "Selected file contents" });
  await expect(editor).toHaveValue("unstaged\n");
  await editor.fill("edited from browser\n");
  const saving = page.waitForResponse(response => response.url().endsWith("/repository-file/save"));
  await page.getByRole("button", { name: "Save file", exact: true }).click();
  assert((await saving).ok());
  const mcp = await fetch(base + "/api/mcp", {
    method: "POST", headers: { ...headers, "Content-Type": "application/json", Accept: "application/json, text/event-stream" },
    body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: {
      name: "aruvi_repositories", arguments: { action: "read_repository_file",
        arguments: { repository_id: localRecord.id, relative_path: "tracked.txt" } },
    }}),
  }).then(response => response.json());
  assert.equal(mcp.result.structuredContent.result.content, "edited from browser\n");

  const failure = await fetch(base + "/api/mobile/workspaces/clone", {
    method: "POST", headers: { ...headers, "Content-Type": "application/json" },
    body: JSON.stringify({ name: "No access", url, username: "fixture", token: "wrong" }),
  });
  assert.equal(failure.status, 400);
  assert.equal((await readdir(workspaces)).length, 2);
  assert.equal((await fetch(base + "/api/mobile/workspaces/import?name=unauthorized",
    { method: "POST", body: "nothing" })).status, 401);

  server.kill("SIGTERM");
  await once(server, "exit");
  await startServer();
  const records = await fetch(base + "/api/mobile/repositories", { headers }).then(response => response.json());
  assert(records.some(record => record.id === localRecord.id));
  assert(records.some(record => record.id === cloneRecord.id));
  assert.equal(await readFile(join(localRecord.local_path, "new.txt"), "utf8"), "untracked\n");
  console.log("Browser private clone, local Git import, failed-auth cleanup and restart persistence passed");
} finally {
  await browser?.close();
  if (server && server.exitCode === null && server.signalCode === null) {
    server.kill("SIGTERM");
    await once(server, "exit");
  }
  origin?.close();
  await rm(root, { recursive: true, force: true });
}
