// Exercise an explicitly registered Chat model on an isolated native server.
import assert from "node:assert/strict";
import { chromium } from "@playwright/test";

const { ARUVI_FIXTURE_URL: url, ARUVI_FIXTURE_TOKEN: token, ARUVI_FIXTURE_PROVIDER: provider,
  ARUVI_FIXTURE_MODEL: model, ARUVI_FIXTURE_MODEL_ID: modelId } = process.env;
if (![url, token, provider, model, modelId].every(Boolean)) throw new Error("Missing native Chat fixture configuration");
const browser = await chromium.launch({ executablePath: process.env.ARUVI_CHROME_PATH || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", headless: true });
try {
  const page = await browser.newPage();
  await page.goto(url + "/remote");
  await page.locator("#tokenInput").fill(token); await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await page.getByText("Chat settings", { exact: true }).click();
  const option = JSON.stringify([provider, model, modelId]);
  await page.locator("#chatModel option").filter({ hasText: model }).waitFor({ state: "attached" });
  await page.locator("#chatModel").selectOption(option);
  await page.locator("#chatSystemPrompt").fill("Return only JavaScript code without explanations.");
  await page.locator("#chatTemperature").fill("0.1"); await page.locator("#chatMaxTokens").fill("512");
  for (const streaming of [false, true]) {
    await page.getByLabel("Stream response").setChecked(streaming);
    await page.locator("#chatComposer").fill("Write a JavaScript function sumEven(numbers) that returns the sum of even integers. Return only code.");
    const endpoint = streaming ? "/api/mobile/chat/stream" : "/api/mobile/chat/completions";
    const pending = page.waitForResponse((response) => response.url().endsWith(endpoint) && response.request().method() === "POST", { timeout: 120000 });
    await page.locator("#chatSendButton").click();
    const response = await pending;
    assert.equal(response.ok(), true, `Chat API returned ${response.status()}`);
    const body = response.request().postDataJSON();
    assert.equal(body.provider_id, provider); assert.equal(body.model_name, model); assert.equal(body.model_definition_id, modelId);
    await page.locator("#chatConversation .bubble.assistant").getByText(/sumEven/).waitFor({ timeout: 120000 });
    await page.locator("#status.ok").getByText("Connected", { exact: true }).waitFor({ timeout: 120000 });
    await page.locator("#chatClearButton").click();
  }
  console.log("Native browser used a registered Model Host coding model in buffered and streaming Chat.");
} finally { await browser.close(); }
