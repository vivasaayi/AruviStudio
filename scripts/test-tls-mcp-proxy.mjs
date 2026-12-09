// Exercise browser MCP through a disposable TLS proxy with its real Host header.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import https from "node:https";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { chromium } from "@playwright/test";

const root = process.cwd();
let project, envFile;
if (process.env.ARUVI_TEST_PROJECT || process.env.ARUVI_TEST_ENV_FILE) {
  project = process.env.ARUVI_TEST_PROJECT;
  envFile = process.env.ARUVI_TEST_ENV_FILE;
  if (!/^aruvi-studio-fixture-[a-z0-9-]+$/.test(project || "") || !envFile || !process.env.ARUVI_TEST_APP_IMAGE) {
    throw new Error("Explicit TLS fixture requires a disposable project, environment file and image.");
  }
} else {
  const plan = JSON.parse(execFileSync("bash", ["scripts/env", "worktree", "plan"], { encoding: "utf8" }));
  project = plan.project;
  envFile = path.join(plan.state, "environment.env");
}
const values = Object.fromEntries(readFileSync(envFile, "utf8").split("\n").filter((line) => line.includes("=")).map((line) => {
  const index = line.indexOf("="); return [line.slice(0, index), line.slice(index + 1)];
}));
const image = process.env.ARUVI_TEST_APP_IMAGE || values.APP_IMAGE;
if (!image || (process.env.ARUVI_TEST_PROJECT && image !== values.APP_IMAGE)) throw new Error("TLS fixture image does not match its environment.");
const temporary = mkdtempSync(path.join(os.tmpdir(), "aruvi-tls-proxy-"));
const suffix = String(process.pid), container = `${project}-tls-mcp-${suffix}`;
const socket = `${project}_tls_mcp_socket_${suffix}`, pdf = `${socket}_pdf`;
const env = { ...process.env, APP_IMAGE: image, PRODUCT_SOURCE: root, TEST_SOCKET_NAME: socket, TEST_PDF_SOCKET_NAME: pdf, COMPOSE_IGNORE_ORPHANS: "true" };
const compose = ["compose", "--project-name", project, "--project-directory", root, "--env-file", envFile, "-f", "deploy/compose.test.yaml"];
let browser, proxy, created = false;
let volumesOwned = false;
try {
  for (const [kind, name] of [["container", container], ["volume", socket], ["volume", pdf]]) {
    try { execFileSync("docker", [kind, "inspect", name], { stdio: "ignore" }); throw new Error(`Fixture ${kind} already exists: ${name}`); }
    catch (error) { if (!Number.isInteger(error.status)) throw error; }
  }
  volumesOwned = true;
  execFileSync("openssl", ["req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", `${temporary}/key.pem`, "-out", `${temporary}/cert.pem`, "-days", "1", "-subj", "/CN=studio.test", "-addext", "subjectAltName=DNS:studio.test,DNS:localhost"], { stdio: "ignore" });
  let target;
  let redirectMcp = false, redirectedRequests = 0;
  proxy = https.createServer({ key: readFileSync(`${temporary}/key.pem`), cert: readFileSync(`${temporary}/cert.pem`) }, (incoming, outgoing) => {
    if (incoming.url === "/redirect-receiver") { redirectedRequests++; outgoing.writeHead(200); outgoing.end(); return; }
    if (redirectMcp && incoming.url === "/api/mcp" && incoming.headers.authorization) {
      outgoing.writeHead(302, { Location: "/redirect-receiver" }); outgoing.end(); return;
    }
    const upstream = http.request({ hostname: "127.0.0.1", port: target, path: incoming.url, method: incoming.method, headers: incoming.headers }, (response) => {
      outgoing.writeHead(response.statusCode, response.headers); response.pipe(outgoing);
    });
    upstream.on("error", () => { if (!outgoing.headersSent) outgoing.writeHead(502); outgoing.end(); });
    incoming.pipe(upstream);
  });
  await new Promise((resolve) => proxy.listen(0, "127.0.0.1", resolve));
  const origin = `https://studio.test:${proxy.address().port}`;
  const localOrigin = `https://localhost:${proxy.address().port}`;
  execFileSync("docker", [...compose, "run", "--rm", "-d", "--name", container, "-p", "127.0.0.1::8787", "-e", `ARUVI_MCP_ALLOWED_ORIGINS=${origin},${localOrigin}`, "fixture"], { env, stdio: "ignore" });
  created = true;
  const address = execFileSync("docker", ["port", container, "8787/tcp"], { encoding: "utf8" }).trim();
  assert.match(address, /^127\.0\.0\.1:\d+$/);
  target = Number(address.split(":").pop());
  let ready = false;
  for (let attempt = 0; attempt < 100; attempt++) {
    try { if ((await fetch(`http://127.0.0.1:${target}/health`)).ok) { ready = true; break; } } catch {}
    await new Promise((resolve) => setTimeout(resolve, 200));
  }
  assert.ok(ready, "disposable Studio fixture did not become healthy");
  const browserPath = process.env.ARUVI_CHROME_PATH || (process.platform === "darwin" ? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" : "");
  browser = await chromium.launch({ ...(browserPath ? { executablePath: browserPath } : {}), headless: true, args: ["--host-resolver-rules=MAP studio.test 127.0.0.1, MAP evil.test 127.0.0.1", "--no-proxy-server"] });
  const context = await browser.newContext({ ignoreHTTPSErrors: true });
  const page = await context.newPage();
  await page.goto(`${origin}/remote`);
  const result = await page.evaluate(async () => {
    const send = async (token) => (await fetch("/api/mcp", { method: "POST", headers: { "Content-Type": "application/json", ...(token ? { Authorization: `Bearer ${token}` } : {}) }, body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "ping" }) })).status;
    return [await send("workflow-mcp-test"), await send(null)];
  });
  assert.deepEqual(result, [200, 401]);
  const untrusted = await context.newPage();
  await untrusted.goto(`https://evil.test:${proxy.address().port}/remote`);
  const denied = await untrusted.evaluate(async () => (await fetch("/api/mcp", { method: "POST", headers: { "Content-Type": "application/json", Authorization: "Bearer workflow-mcp-test" }, body: JSON.stringify({ jsonrpc: "2.0", id: 2, method: "ping" }) })).status);
  assert.equal(denied, 403);
  const runIngressProbe = async (expectSuccess, trust = true, allowed = localOrigin) => {
    const source = `import os,runpy,ssl
module=runpy.run_path('scripts/test-https-ingress')
for bad in ('http://studio.test', 'https://studio.test/path', 'https://user:pass@studio.test'):
    try: module['validate_origin'](bad, bad)
    except ValueError: pass
    else: raise AssertionError('Invalid origin accepted')
c=ssl.create_default_context(cafile=os.environ['TEST_CERT']) if os.environ['TEST_TRUST']=='yes' else None
module['probe'](os.environ['TEST_ORIGIN'], os.environ['TEST_ALLOWED'], 'workflow-mobile-test', 'workflow-mcp-test', c)`;
    const child = spawn("python3", ["-c", source], { cwd:root, stdio:"ignore", env:{...process.env, TEST_CERT:`${temporary}/cert.pem`, TEST_ORIGIN:localOrigin, TEST_ALLOWED:allowed, TEST_TRUST:trust ? "yes" : "no"} });
    const status = await new Promise((resolve, reject) => { child.once("error", reject); child.once("exit", resolve); });
    assert.equal(status === 0, expectSuccess, "HTTPS ingress probe result differed");
  };
  await runIngressProbe(true);
  await runIngressProbe(false, false);
  await runIngressProbe(false, true, "https://different.invalid");
  redirectMcp = true;
  await runIngressProbe(false);
  assert.equal(redirectedRequests, 0, "Ingress probe followed a credential-bearing redirect");
  console.log("Browser MCP succeeded through a real TLS proxy; missing token and untrusted origin were rejected.");
  console.log("HTTPS ingress probe verified TLS and authentication, and did not follow a redirect.");
} finally {
  if (browser) await browser.close();
  if (proxy) await new Promise((resolve) => proxy.close(resolve));
  if (created) { try { execFileSync("docker", ["rm", "-f", container], { stdio: "ignore" }); } catch {} }
  if (volumesOwned) { try { execFileSync("docker", ["volume", "rm", socket, pdf], { stdio: "ignore" }); } catch {} }
  rmSync(temporary, { recursive: true, force: true });
}
