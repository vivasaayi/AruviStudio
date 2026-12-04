// Exercise authenticated browser chat against the configured real coding model.
import assert from "node:assert/strict";
import { chromium } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const model = process.env.ARUVI_CODING_TEST_MODEL || "qwen25-coder-15b-q4";
const streaming = process.argv.includes("--stream");
const checkSettings = process.env.ARUVI_TEST_CHAT_SETTINGS === "1";
const checkSelectedModel = process.env.ARUVI_TEST_CHAT_SELECTED_MODEL === "1";
const plan = JSON.parse(execFileSync("bash", ["scripts/env", "worktree", "plan"], { encoding: "utf8" }));
const env = `${plan.state}/environment.env`;
const line = readFileSync(env, "utf8").split("\n").find((value) => value.startsWith("ARUVI_MOBILE_API_TOKEN="));
if (!line) throw new Error("Mobile token is not configured");
const token = line.slice("ARUVI_MOBILE_API_TOKEN=".length);
const port = execFileSync("docker", ["compose", "--project-name", plan.project, "--project-directory", process.cwd(), "--env-file", env, "-f", "deploy/compose.worktree.yaml", "port", "app", "8787"], { encoding: "utf8" }).trim();
const providers = JSON.parse(execFileSync("scripts/mcp", ["call", "aruvi_models", '{"action":"list_providers","arguments":{}}'], { encoding: "utf8" })).result;
const provider = providers.find((item) => item.name === "Aruvi Model Host (Studio Coding Validation)");
if (!provider) throw new Error("Coding validation provider is not configured");
const browser = await chromium.launch({ executablePath: process.env.ARUVI_CHROME_PATH || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", headless: true });
try {
  const page = await browser.newPage();
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = readFileSync("src-tauri/src/services/remote_app.html", "utf8");
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  await page.goto(`http://${port}/remote`);
  await page.locator("#tokenInput").fill(token);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  const card = page.locator("#modelList .tool-card").filter({ hasText: model }).filter({ hasText: provider.name });
  await card.getByRole("button", { name: "Use for this browser" }).click();
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  if (checkSettings || checkSelectedModel) {
    await page.getByText("Chat settings", { exact: true }).click();
  }
  if (checkSelectedModel) {
    const option = page.locator("#chatModel option").filter({ hasText: provider.name + " · " + model });
    await option.waitFor({ state: "attached" });
    const selected = await option.getAttribute("value");
    const [selectedProvider, selectedModel, selectedId] = JSON.parse(selected);
    assert.equal(selectedProvider, provider.id); assert.equal(selectedModel, model); assert.ok(selectedId);
    await page.locator("#chatModel").selectOption(selected);
    // A separate browser context keeps this deliberately invalid connection
    // local to the fixture. The selected Chat model must remain authoritative.
    await page.evaluate(() => { document.getElementById("providerInput").value = "fixture-unused-provider"; document.getElementById("modelInput").value = "fixture-unused-model"; });
  }
  if (checkSettings) {
    await page.locator("#chatSystemPrompt").fill("Return only JavaScript code without explanations.");
    await page.locator("#chatTemperature").fill("0.1");
    await page.locator("#chatMaxTokens").fill("512");
  }
  if (streaming) await page.getByLabel("Stream response").check();
  await page.locator("#chatComposer").fill("Write a JavaScript function sumEven(numbers) that returns the sum of even integers. Return only code.");
  const endpoint = streaming ? "/api/mobile/chat/stream" : "/api/mobile/chat/completions";
  const completed = page.waitForResponse((response) => response.url().endsWith(endpoint) && response.request().method() === "POST", { timeout: 120000 });
  await page.locator("#chatSendButton").click();
  const response = await completed;
  assert.equal(response.ok(), true, `Chat API returned ${response.status()}`);
  if (checkSelectedModel) {
    const body = response.request().postDataJSON();
    assert.equal(body.provider_id, provider.id);
    assert.equal(body.model_name, model);
    assert.ok(body.model_definition_id);
  }
  if (checkSettings) {
    const body = response.request().postDataJSON();
    assert.equal(body.temperature, 0.1);
    assert.equal(body.max_tokens, 512);
    assert.equal(body.messages[0].content, "Return only JavaScript code without explanations.");
  }
  if (!streaming) { const result = await response.json(); assert.match(result.content, /sumEven/); }
  await page.locator("#chatConversation .bubble.assistant").getByText(/sumEven/).waitFor({ timeout: 120000 });
  if (streaming) await page.locator("#status.ok").getByText("Connected", { exact: true }).waitFor({ timeout: 120000 });
  if (checkSettings) {
    await page.locator("#chatClearButton").click();
    assert.equal(await page.locator("#chatConversation .bubble").count(), 0);
  }
  console.log(`Authenticated browser ${streaming ? "streaming " : ""}chat returned real coding-model output.`);
} finally { await browser.close(); }
