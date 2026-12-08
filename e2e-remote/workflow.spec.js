import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";

// Match the server's template insertion when a fixture serves current source.
function sourceRemoteHtml() {
  const html = readFileSync("src-tauri/src/services/remote_app.html", "utf8");
  const topology = readFileSync("src-tauri/resources/workflow-topology.json", "utf8");
  return html.replaceAll("__ARUVI_WORKFLOW_TOPOLOGY__", topology.replaceAll("<", "\\u003c"));
}

test("MCP discovers and invokes catalog read parity tools", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  const invoke = async (name, arguments_) => {
    const response = await request.post("/api/mcp", { headers, data: {
      jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: arguments_ },
    } });
    expect(response.ok()).toBeTruthy();
    const rpc = (await response.json()).result;
    expect(rpc.isError).not.toBeTruthy();
    return rpc.structuredContent.result;
  };
  const unauthorized = await request.post("/api/mcp", { data: {
    jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "catalog.capabilities.get", arguments: { id: "missing" } },
  } });
  expect(unauthorized.status()).toBe(401);
  const discovery = await request.post("/api/mcp", { headers, data: { jsonrpc: "2.0", id: 2, method: "tools/list", params: {} } });
  expect(discovery.ok()).toBeTruthy();
  const names = (await discovery.json()).result.tools.map((tool) => tool.name);
  for (const name of ["catalog.capabilities.get", "catalog.capabilities.list_for_product", "catalog.products.summarize_tree"]) expect(names).toContain(name);

  const product = await invoke("catalog.products.create", { name: "Catalog parity fixture" });
  const other = await invoke("catalog.products.create", { name: "Other catalog fixture" });
  const area = await invoke("catalog.product_areas.create", { productId: product.id, name: "Inventory" });
  const capability = await invoke("catalog.capabilities.create", { productAreaId: area.id, name: "Stock", nodeKind: "capability" });
  const feature = await invoke("catalog.capabilities.create", { productAreaId: area.id, parentCapabilityId: capability.id, name: "Updates", nodeKind: "feature" });
  expect((await invoke("catalog.capabilities.get", { id: feature.id })).id).toBe(feature.id);
  expect((await invoke("catalog.capabilities.list_for_product", { productId: product.id })).map((item) => item.id)).toEqual([capability.id, feature.id]);
  expect(await invoke("catalog.capabilities.list_for_product", { productId: other.id })).toEqual([]);
  const summary = await invoke("catalog.products.summarize_tree", { productId: product.id });
  expect(summary).toMatchObject({ product_id: product.id, product_area_count: 1, capability_count: 2, leaf_node_count: 1 });
  const legacy = await invoke("aruvi_catalog", { action: "summarize_product_tree", arguments: { product_id: product.id } });
  expect(legacy).toEqual(summary);
});

test("MCP applies a complete semantic chapter template", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  const invoke = async (name, arguments_) => {
    const response = await request.post("/api/mcp", { headers, data: {
      jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: arguments_ },
    } });
    expect(response.ok()).toBeTruthy();
    const rpc = (await response.json()).result;
    expect(rpc.isError, JSON.stringify(rpc)).not.toBeTruthy();
    return rpc.structuredContent.result;
  };
  const product = await invoke("catalog.products.create", { name: "Semantic template fixture" });
  const area = await invoke("catalog.product_areas.create", { productId: product.id, name: "Area" });
  const result = await invoke("aruvi_catalog", { action: "apply_capability_template", arguments: {
    product_area_id: area.id, template_kind: "operator_chapter", name: "Transactions",
    explanation: "Definition", examples: "Examples", implementation_notes: "Implementation", test_guidance: "Tests",
  } });
  expect(result.parent_node_id).toBe(area.id);
  expect(result.created_nodes).toHaveLength(4);
  expect(result.created_work_items).toHaveLength(2);
  const capabilities = await invoke("catalog.capabilities.list_for_product", { productId: product.id });
  expect(capabilities).toHaveLength(5);
  expect(capabilities.filter(item => item.parent_capability_id === result.topic_node.id)).toHaveLength(4);
  for (const item of result.created_work_items) {
    const saved = await invoke("aruvi_work_items", { action: "get_work_item", arguments: { id: item.id } });
    expect(saved.product_id).toBe(product.id);
    expect(result.created_nodes.map(node => node.id)).toContain(saved.capability_id);
  }
});

test("MCP legacy hierarchy reorder persists complete sibling order", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  const invoke = async (name, arguments_) => {
    const response = await request.post("/api/mcp", { headers, data: {
      jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: arguments_ },
    } });
    expect(response.ok()).toBeTruthy();
    const rpc = (await response.json()).result;
    expect(rpc.isError, JSON.stringify(rpc)).not.toBeTruthy();
    return rpc.structuredContent.result;
  };
  const product = await invoke("catalog.products.create", { name: "Legacy order fixture" });
  const a = await invoke("catalog.product_areas.create", { productId: product.id, name: "First" });
  const b = await invoke("catalog.product_areas.create", { productId: product.id, name: "Second" });
  const c = await invoke("catalog.capabilities.create", { productAreaId: a.id, name: "First capability" });
  const d = await invoke("catalog.capabilities.create", { productAreaId: a.id, name: "Second capability" });
  await invoke("aruvi_catalog", { action: "reorder_product_areas", arguments: { product_id: product.id, ordered_ids: [b.id, a.id] } });
  await invoke("aruvi_catalog", { action: "reorder_capabilities", arguments: { product_area_id: a.id, ordered_ids: [d.id, c.id] } });
  const tree = await invoke("aruvi_catalog", { action: "get_product_tree", arguments: { product_id: product.id } });
  expect(tree.product_areas.map(item => item.product_area.id)).toEqual([b.id, a.id]);
  const capabilities = await invoke("catalog.capabilities.list_for_product", { productId: product.id });
  expect(capabilities.map(item => item.id)).toEqual([d.id, c.id]);
});

test("quiet hours block a voice fallback when WhatsApp is unavailable", async ({ request, page }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires the disposable fixture with blocked HTTPS egress");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  const call = async (name, action, arguments_) => (await (await request.post("/api/mcp", { headers, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { action, arguments: arguments_ } } } })).json()).result;
  const now = new Date(), minute = now.getUTCHours() * 60 + now.getUTCMinutes();
  const time = (offset) => { const n = (minute + offset + 1440) % 1440; return `${String(Math.floor(n / 60)).padStart(2, "0")}:${String(n % 60).padStart(2, "0")}`; };
  for (const [key, value] of [["twilio.account_sid", "ACfixture"], ["twilio.auth_token", "fixture"], ["twilio.voice_from", "+15550000000"], ["twilio.webhook_base_url", "https://example.invalid"], ["twilio.whatsapp_from", ""], ["planner.channel_preference", "whatsapp"], ["planner.call_quiet_hours_start", time(-5)], ["planner.call_quiet_hours_end", time(5)]]) {
    expect((await call("aruvi_settings", "set_setting", { key, value })).isError).not.toBeTruthy();
  }
  const result = await call("aruvi_channels", "route_planner_contact", { to: "+15550000001", content: "Fixture" });
  expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
  expect(result.structuredContent.result).toMatchObject({ channel: "voice", status: "blocked" });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Routing", exact: true }).click();
  await page.locator("#plannerContactTo").fill("+15550000001");
  await page.locator("#plannerContactMessage").fill("Fixture");
  page.once("dialog", (dialog) => dialog.accept());
  await page.locator("#plannerContactSend").click();
  await expect(page.locator("#plannerContactResult")).toContainText("blocked · voice");
  const whatsappDestination = await call("aruvi_channels", "route_planner_contact", { to: "whatsapp:+15550000001", content: "Fixture", allow_after_hours: true });
  expect(whatsappDestination.isError).toBeTruthy();
  expect(JSON.stringify(whatsappDestination.content)).toContain("not a WhatsApp-prefixed destination");
});

test("browser contact policy is validated and protects concurrent MCP edits", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const mcpHeaders = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  expect((await request.get("/api/mobile/channel-policy")).status()).toBe(401);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Routing", exact: true }).click();
  await expect(page.locator("#saveChannelPolicy")).toBeEnabled();
  await page.locator("#channelPreference").selectOption("voice");
  await page.locator("#channelEscalate").uncheck();
  await page.locator("#channelQuietStart").fill("21:00");
  await page.locator("#channelQuietEnd").fill("08:00");
  await page.locator("#saveChannelPolicy").click();
  await expect(page.locator("#status")).toContainText("Contact policy saved");
  const saved = await (await request.get("/api/mobile/channel-policy", { headers })).json();
  expect(saved.raw).toEqual(["voice", "false", "21:00", "08:00"]);
  for (const [start, end] of [["25:00", "08:00"], ["21:00", ""]]) {
    const invalid = await request.post("/api/mobile/channel-policy", { headers, data: { expected: saved.raw, preference: "voice", escalate: false, start, end } });
    expect(invalid.status()).toBe(400);
  }
  const changed = await request.post("/api/mcp", { headers: mcpHeaders, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_settings", arguments: { action: "set_setting", arguments: { key: "planner.call_quiet_hours_end", value: "09:00" } } } } });
  expect((await changed.json()).result.isError).not.toBeTruthy();
  await page.locator("#channelQuietStart").fill("20:00");
  await page.locator("#saveChannelPolicy").click();
  await expect(page.locator("#status")).toContainText("Channel policy changed");
  expect((await (await request.get("/api/mobile/channel-policy", { headers })).json()).raw).toEqual(["voice", "false", "21:00", "09:00"]);
  await page.locator("#refreshChannelPolicy").click();
  await expect(page.locator("#channelQuietEnd")).toHaveValue("09:00");
});

test("existing planner sessions stop when their model binding changes", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const mcpHeaders = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  const mcp = async (name, action, arguments_) => {
    const result = (await (await request.post("/api/mcp", { headers: mcpHeaders, data: { jsonrpc: "2.0", id: 24, method: "tools/call", params: { name, arguments: { action, arguments: arguments_ } } } })).json()).result;
    expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
    return result.structuredContent.result;
  };
  const provider = await mcp("aruvi_models", "create_provider", { name: "Planner active binding fixture", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/channel/v1") });
  const model = await mcp("aruvi_models", "create_model_definition", { provider_id: provider.id, name: "planner-active-model" });
  const product = await mcp("aruvi_catalog", "create_product", { name: "Planner active binding product" });
  const session = await mcp("aruvi_planner", "create_planner_session", { provider_id: provider.id, model_name: model.name });
  const count = async () => (await (await request.get("http://127.0.0.1:19876/channel/requests")).json()).length;
  const initial = await count();
  const body = { product_id: product.id, user_input: "Plan this product" };
  await mcp("aruvi_models", "update_model_definition", { id: model.id, enabled: false });
  const disabled = await request.post(`/api/mobile/planner/sessions/${session.session_id}/turn`, { headers, data: body });
  expect((await disabled.json()).status).toBe("error");
  expect(await count()).toBe(initial);
  await mcp("aruvi_models", "update_model_definition", { id: model.id, enabled: true });
  const valid = await mcp("aruvi_planner", "submit_planner_turn", { session_id: session.session_id, ...body });
  expect(valid.status).not.toBe("error");
  expect(await count()).toBeGreaterThan(initial);
  const afterValid = await count();
  await mcp("aruvi_models", "update_provider", { id: provider.id, enabled: false });
  const providerDisabled = await mcp("aruvi_planner", "submit_planner_turn", { session_id: session.session_id, ...body });
  expect(providerDisabled.status).toBe("error");
  expect(await count()).toBe(afterValid);
  const repository = await mcp("aruvi_repositories", "register_repository", { name: "Planner active repository", local_path: "/repositories/planner-active-fixture" });
  const analysis = await request.post("/api/mcp", { headers: mcpHeaders, data: { jsonrpc: "2.0", id: 25, method: "tools/call", params: { name: "aruvi_planner", arguments: { action: "analyze_repository_for_planner", arguments: { session_id: session.session_id, product_id: product.id, repository_id: repository.id } } } } });
  const analysisResult = (await analysis.json()).result;
  expect(analysisResult.isError).toBeTruthy();
  expect(JSON.stringify(analysisResult.content)).toContain("requested planner provider and model");
  expect(await count()).toBe(afterValid);
  await mcp("aruvi_models", "update_provider", { id: provider.id, enabled: true });
  await mcp("aruvi_models", "update_model_definition", { id: model.id, name: "renamed-planner-model" });
  const renamed = await mcp("aruvi_planner", "submit_planner_turn", { session_id: session.session_id, ...body });
  expect(renamed.status).toBe("error");
  expect(await count()).toBe(afterValid);
});

test("planner defaults do not fall through to an unrelated provider", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const mcpHeaders = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  const mcp = async (name, action, arguments_) => (await (await request.post("/api/mcp", { headers: mcpHeaders, data: { jsonrpc: "2.0", id: 23, method: "tools/call", params: { name, arguments: { action, arguments: arguments_ } } } })).json()).result;
  const set = async (key, value) => { expect((await mcp("aruvi_settings", "set_setting", { key, value })).isError).not.toBeTruthy(); };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Planner binding fixture", base_url: process.env.ARUVI_TEST_MODEL_URL } });
  const provider = await created.json();
  const model = await (await request.post("/api/mobile/models", { headers, data: { provider_id: provider.id, name: "planner-binding-fixture-model" } })).json();
  try {
    await set("planner.default_provider_id", "missing-provider");
    await set("planner.default_model_name", model.name);
    const rejected = await request.post("/api/mobile/planner/sessions", { headers, data: {} });
    expect(rejected.status()).toBe(400);
    expect(await rejected.text()).toContain("configured planner default");
    expect((await mcp("aruvi_planner", "create_planner_session", {})).isError).toBeTruthy();
    const explicit = await mcp("aruvi_planner", "create_planner_session", { provider_id: provider.id, model_name: model.name });
    expect(explicit.isError).not.toBeTruthy();
    expect(explicit.structuredContent.result.provider_id).toBe(provider.id);
    await set("planner.default_provider_id", provider.id);
    const resolved = await request.post("/api/mobile/planner/sessions", { headers, data: {} });
    expect(resolved.ok()).toBeTruthy();
    expect(await resolved.json()).toMatchObject({ provider_id: provider.id, model_name: model.name });
    await set("planner.default_model_name", "missing-model");
    expect((await request.post("/api/mobile/planner/sessions", { headers, data: {} })).status()).toBe(400);
  } finally {
    await set("planner.default_provider_id", "");
    await set("planner.default_model_name", "");
  }
});

test("automatic transcription prefers explicit speech capabilities", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const providerResponse = await request.post("/api/mobile/providers", { headers, data: { name: "Automatic recognition fixture", base_url: process.env.ARUVI_TEST_MODEL_URL } });
  expect(providerResponse.ok()).toBeTruthy();
  const provider = await providerResponse.json();
  for (const [name, capability_tags] of [["aa-audio-tts", ["audio", "text_to_speech"]], ["ab-general-audio", ["audio"]], ["zz-synthetic-stt-model", ["speech_to_text"]]]) {
    expect((await request.post("/api/mobile/models", { headers, data: { provider_id: provider.id, name, capability_tags } })).ok()).toBeTruthy();
  }
  const payload = { provider_id: provider.id, audio_bytes_base64: Buffer.from("RIFF fixture").toString("base64"), mime_type: "audio/wav", locale: "en-US" };
  const mobile = await request.post("/api/mobile/speech/transcribe", { headers, data: payload });
  expect(mobile.ok(), await mobile.text()).toBeTruthy();
  expect((await mobile.json()).transcript).toBe("Synthetic microphone transcript");
  const mcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 22, method: "tools/call", params: { name: "aruvi_speech", arguments: { action: "transcribe_audio", arguments: payload } } } });
  const result = (await mcp.json()).result;
  expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
  expect(result.structuredContent.result.transcript).toBe("Synthetic microphone transcript");
});

test("compatible-provider fallback is preserved through browser API and MCP", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const base_url = process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/legacy-fallback/v1");
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Compatible fallback fixture", base_url } });
  expect(created.ok(), await created.text()).toBeTruthy();
  const provider = await created.json();
  const payload = { provider_id: provider.id, audio_bytes_base64: Buffer.from("RIFF fixture").toString("base64"), mime_type: "audio/wav", locale: "en-US" };
  const browser = await request.post("/api/mobile/speech/transcribe", { headers, data: payload });
  expect(browser.ok(), await browser.text()).toBeTruthy();
  expect((await browser.json()).transcript).toBe("Compatible fallback transcript");
  const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 21, method: "tools/call", params: { name: "aruvi_speech", arguments: { action: "transcribe_audio", arguments: payload } } } });
  const result = (await response.json()).result;
  expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
  expect(result.structuredContent.result.transcript).toBe("Compatible fallback transcript");
});

test("custom transcription model IDs work through browser API and MCP", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const base_url = process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/custom-voice/v1");
  const providerResponse = await request.post("/api/mobile/providers", { headers, data: { name: "Custom voice fixture", base_url } });
  expect(providerResponse.ok()).toBeTruthy();
  const provider = await providerResponse.json();
  const payload = { provider_id: provider.id, model_name: "custom-voice-v2", audio_bytes_base64: Buffer.from("synthetic audio").toString("base64"), mime_type: "audio/wav" };
  const browser = await request.post("/api/mobile/speech/transcribe", { headers, data: payload });
  expect(browser.ok(), await browser.text()).toBeTruthy();
  expect((await browser.json()).transcript).toBe("Custom model transcript");
  const mcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 21, method: "tools/call", params: { name: "aruvi_speech", arguments: { action: "transcribe_audio", arguments: payload } } } });
  const result = (await mcp.json()).result;
  expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
  expect(result.structuredContent.result.transcript).toBe("Custom model transcript");
});

test("blank transcription locale uses the saved locale through browser API and MCP", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const mcpHeaders = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  const mcp = async (name, action, arguments_) => (await (await request.post("/api/mcp", { headers: mcpHeaders, data: { jsonrpc: "2.0", id: 24, method: "tools/call", params: { name, arguments: { action, arguments: arguments_ } } } })).json()).result;
  const previous = (await mcp("aruvi_settings", "get_setting", { key: "speech.locale" })).structuredContent.result.value;
  const base_url = process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/locale-default/v1");
  const providerResponse = await request.post("/api/mobile/providers", { headers, data: { name: "Saved locale fixture", base_url } });
  expect(providerResponse.ok()).toBeTruthy();
  const provider = await providerResponse.json();
  const payload = { provider_id: provider.id, model_name: "fixture", audio_bytes_base64: Buffer.from("synthetic audio").toString("base64"), mime_type: "audio/wav", locale: "  " };
  try {
    expect((await mcp("aruvi_settings", "set_setting", { key: "speech.locale", value: "ta-IN" })).isError).not.toBeTruthy();
    const browser = await request.post("/api/mobile/speech/transcribe", { headers, data: payload });
    expect(browser.ok(), await browser.text()).toBeTruthy();
    expect((await browser.json()).transcript).toBe("Saved locale transcript");
    const result = await mcp("aruvi_speech", "transcribe_audio", payload);
    expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
    expect(result.structuredContent.result.transcript).toBe("Saved locale transcript");
  } finally {
    await mcp("aruvi_settings", "set_setting", { key: "speech.locale", value: previous ?? "" });
  }
});

test("model-only chat selects the registered provider and rejects ambiguous routes", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated providers");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const create = async (path, data) => {
    const response = await request.post(path, { headers, data });
    expect(response.ok(), await response.text()).toBeTruthy();
    return response.json();
  };
  const base = process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "");
  const earlier = await create("/api/mobile/providers", { name: "A incorrect routing fixture", base_url: `${base}/reasoning/v1` });
  const selected = await create("/api/mobile/providers", { name: "Z correct routing fixture", base_url: `${base}/usage/v1` });
  const model = await create("/api/mobile/models", { provider_id: selected.id, name: "routing-unique-fixture" });
  const body = { model_name: model.name, messages: [{ role: "user", content: "hello" }] };
  const buffered = await request.post("/api/mobile/chat/completions", { headers, data: body });
  expect(buffered.ok(), await buffered.text()).toBeTruthy();
  expect((await buffered.json()).content).toBe("buffered");
  const streaming = await request.post("/api/mobile/chat/stream", { headers, data: body });
  expect(streaming.ok()).toBeTruthy();
  expect((await streaming.text()).trim().split("\n").map(JSON.parse).at(-1).type).toBe("done");
  const unknown = { ...body, model_name: "unregistered-routing-model" };
  const statsUrl = `${base}/usage/stats`;
  const beforeUnknown = (await (await request.get(statsUrl)).json()).length;
  const reasoningBefore = (await (await request.get(`${base}/reasoning/stats`)).json()).requests;
  for (const endpoint of ["/api/mobile/chat/completions", "/api/mobile/chat/stream"]) {
    const rejected = await request.post(endpoint, { headers, data: unknown });
    expect(rejected.status()).toBe(400);
    expect(await rejected.text()).toContain("select a provider explicitly");
  }
  expect((await (await request.get(statsUrl)).json()).length).toBe(beforeUnknown);
  expect((await (await request.get(`${base}/reasoning/stats`)).json()).requests).toBe(reasoningBefore);
  expect((await request.post("/api/mobile/chat/completions", { headers, data: { ...unknown, provider_id: selected.id } })).ok()).toBeTruthy();
  const duplicate = await create("/api/mobile/models", { provider_id: earlier.id, name: model.name });
  const ambiguous = await request.post("/api/mobile/chat/completions", { headers, data: body });
  expect(ambiguous.status()).toBe(400);
  expect(await ambiguous.text()).toContain("multiple providers");
  const explicit = await request.post("/api/mobile/chat/completions", { headers, data: { ...body, provider_id: selected.id } });
  expect(explicit.ok()).toBeTruthy();
  const mcp = async (action, arguments_) => (await (await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 51, method: "tools/call", params: { name: "aruvi_models", arguments: { action, arguments: arguments_ } } } })).json()).result;
  for (const id of [model.id, duplicate.id]) expect((await mcp("update_model_definition", { id, enabled: false })).isError).not.toBeTruthy();
  const disabled = await request.post("/api/mobile/chat/stream", { headers, data: body });
  expect(disabled.status()).toBe(400);
  expect(await disabled.text()).toContain("no enabled text provider and model binding");
});

test("workspace provisioning preserves existing paths and validates scope", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and repository volume");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  const call = async (name, action, args) => (await (await request.post("/api/mcp", { headers, data: { jsonrpc: "2.0", id: 11, method: "tools/call", params: { name, arguments: { action, arguments: args } } } })).json()).result;
  const createProduct = async (name) => (await call("aruvi_catalog", "create_product", { name })).structuredContent.result;
  const occupied = await createProduct("Occupied Workspace");
  const alias = await createProduct("Alias Workspace");
  for (const product of [occupied, alias]) {
    const result = await call("aruvi_repositories", "create_local_workspace", { product_id: product.id, preferred_path: "/repositories" });
    expect(result.isError).toBeTruthy();
    expect(JSON.stringify(result.content)).toContain("Workspace path already exists");
  }
  const other = await createProduct("Other Product");
  const area = (await call("aruvi_catalog", "create_product_area", { product_id: occupied.id, name: "Foreign Area" })).structuredContent.result;
  const mismatch = await call("aruvi_repositories", "create_local_workspace", { product_id: other.id, product_area_id: area.id, preferred_path: "/repositories" });
  expect(mismatch.isError).toBeTruthy();
  expect(JSON.stringify(mismatch.content)).toContain("does not belong to the selected product");
  const empty = await createProduct("☘️");
  expect((await call("aruvi_repositories", "create_local_workspace", { product_id: empty.id, preferred_path: "/repositories" })).isError).toBeTruthy();
  const fresh = await createProduct("Fresh Workspace");
  const existing = (await call("aruvi_repositories", "register_repository", { name: "Existing", local_path: "/repositories/occupied-workspace" })).structuredContent.result;
  expect((await call("aruvi_repositories", "attach_repository", { scope_type: "product", scope_id: fresh.id, repository_id: existing.id, is_default: true })).isError).not.toBeTruthy();
  const created = await call("aruvi_repositories", "create_local_workspace", { product_id: fresh.id, preferred_path: "/repositories" });
  expect(created.isError).not.toBeTruthy();
  expect(created.structuredContent.result.created_path).toBe("/repositories/fresh-workspace");
  const attachments = (await call("aruvi_repositories", "list_repository_attachments", { scope_type: "product", scope_id: fresh.id })).structuredContent.result;
  expect(attachments).toHaveLength(2);
  expect(attachments.find((item) => item.repository_id === existing.id).is_default).toBe(false);
  expect(attachments.find((item) => item.repository_id === created.structuredContent.result.repository.id).is_default).toBe(true);
  expect((await call("aruvi_repositories", "create_local_workspace", { product_id: fresh.id, preferred_path: "/repositories" })).isError).toBeTruthy();
  const mobileHeaders = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  expect((await request.post("/api/mobile/workspaces", { data: { product_id: fresh.id, parent_path: "/repositories" } })).status()).toBe(401);
  expect((await request.post("/api/mobile/workspaces", { headers: mobileHeaders, data: { product_id: fresh.id, parent_path: "relative" } })).status()).toBe(400);
  expect((await request.post("/api/mobile/workspaces", { headers: mobileHeaders, data: { product_id: other.id, product_area_id: area.id, parent_path: "/repositories" } })).status()).toBe(400);
  const browserProduct = await createProduct("Browser Workspace");
  const browserArea = (await call("aruvi_catalog", "create_product_area", { product_id: browserProduct.id, name: "Focus" })).structuredContent.result;
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Workspaces", exact: true }).click();
  await page.locator("#repositoryProduct").selectOption(browserProduct.id);
  await expect(page.locator("#repositoryArea option").filter({ hasText: "Focus" })).toHaveCount(1);
  await page.locator("#repositoryArea").selectOption(browserArea.id);
  const response = page.waitForResponse((item) => item.url().endsWith("/api/mobile/workspaces") && item.request().method() === "POST");
  await page.getByRole("button", { name: "Create workspace for selected scope" }).click();
  const workspaceResponse = await response;
  expect(workspaceResponse.status()).toBe(201);
  const workspace = await workspaceResponse.json();
  expect(workspace.created_path).toBe("/repositories/browser-workspace-focus");
  await expect(page.locator("#repositoryAttachmentList")).toContainText("Browser Workspace / Focus · Browser Workspace · default");
  await page.getByRole("button", { name: "Create workspace for selected scope" }).click();
  await expect(page.locator("#status")).toContainText("Workspace path is already registered");
  await expect(page.locator("#repositoryAttachmentList")).toContainText("Browser Workspace / Focus · Browser Workspace · default");
});

for (const scenario of ["passed", "failed", "skipped"]) test(`isolated workflow records ${scenario} test execution`, async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable isolated server and simulated provider");
  test.setTimeout(180000);
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({contentType:"text/html", body:html}));
  }
  const mobileToken = process.env.ARUVI_MOBILE_API_TOKEN;
  const mcpToken = process.env.ARUVI_MCP_API_TOKEN;
  if (mobileToken !== "workflow-mobile-test" || mcpToken !== "workflow-mcp-test" || process.env.ARUVI_TEST_REPOSITORY_PATH !== "/repositories/workflow-test") {
    throw new Error("The workflow test must use its disposable server, tokens, and repository.");
  }
  const headers = { Authorization: `Bearer ${mobileToken}` };
  async function api(path, data) {
    const response = await request.post(path, { headers, data });
    expect(response.ok(), await response.text()).toBeTruthy();
    return response.json();
  }
  async function mcp(name, action, arguments_) {
    const response = await request.post("/api/mcp", {
      headers: { Authorization: `Bearer ${mcpToken}`, Accept: "application/json, text/event-stream" },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { action, arguments: arguments_ } } },
    });
    const result = (await response.json()).result;
    expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
    return result.structuredContent.result;
  }
  await request.post("http://127.0.0.1:19876/workflow/reset");
  const provider = await api("/api/mobile/providers", { name: "Workflow mock", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/workflow/v1") });
  const model = await api("/api/mobile/models", { provider_id: provider.id, name: "browser-test-model" });
  const agents = await (await request.get("/api/mobile/agents", { headers })).json();
  for (const agent of agents.filter((item) => item.enabled)) {
    await api("/api/mobile/agent-model-bindings", { agent_id: agent.id, model_id: model.id });
  }
  await mcp("aruvi_settings", "set_setting", { key: "workflow.auto_approve_plan", value: "false" });
  await mcp("aruvi_settings", "set_setting", { key: "workflow.auto_approve_test_review", value: scenario === "skipped" ? "true" : "false" });
  await api("/api/mobile/workflow-test-config", { argv: ["/bin/false"] });
  const product = await api("/api/mobile/products", { name: `Isolated workflow ${scenario}` });
  if (scenario === "passed") {
    await mcp("aruvi_settings", "set_setting", { key: "workflow.auto_start_after_work_item_approval", value: "false" });
    await mcp("aruvi_models", "update_model_definition", { id: model.id, enabled: false });
    const blockedItem = await mcp("aruvi_work_items", "create_work_item", { product_id: product.id, title: "Disabled model fixture", work_item_type: "task" });
    await mcp("aruvi_checkpoints", "approve_work_item", { work_item_id: blockedItem.id });
    const blocked = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${mcpToken}` }, data: { jsonrpc: "2.0", id: 7, method: "tools/call", params: { name: "aruvi_workflows", arguments: { action: "start_work_item_workflow", arguments: { work_item_id: blockedItem.id } } } } });
    const result = (await blocked.json()).result;
    expect(result.isError).toBeTruthy();
    expect(JSON.stringify(result.content)).toContain("bound model is disabled");
    expect(await (await request.get("http://127.0.0.1:19876/workflow/prompts")).json()).toEqual([]);
    await mcp("aruvi_models", "update_model_definition", { id: model.id, enabled: true });
    await mcp("aruvi_settings", "set_setting", { key: "workflow.auto_start_after_work_item_approval", value: "true" });
  }
  let assignedTeam, assignedAgent, codingPolicy;
  try {
  if (scenario === "passed") {
    assignedTeam = await api("/api/mobile/teams", { name: "Workflow owner", department: "Engineering", description: "", enabled: true, max_concurrent_workflows: 2 });
    await api("/api/mobile/team-assignments", { team_id: assignedTeam.id, product_id: product.id, scope_type: "product", scope_id: product.id });
    assignedAgent = await api("/api/mobile/agents", { name: "Workflow coding specialist", role: "specialist_coder", description: "", prompt_template_ref: "", allowed_tools: ["repo.read_file", "repo.write_file"], skill_tags: [], boundaries: { json_object_output: true }, enabled: true, employment_status: "active" });
    await api("/api/mobile/team-members", { team_id: assignedTeam.id, agent_id: assignedAgent.id, title: "Developer", is_lead: false });
    await api("/api/mobile/agent-model-bindings", { agent_id: assignedAgent.id, model_id: model.id });
    codingPolicy = await api("/api/mobile/routing-policies", { stage_name: "coding", expected: null, fields: { primary_roles: ["specialist_coder"], fallback_roles: ["developer"], coordinator_required: false } });
    const activeSkill = await api("/api/mobile/skills", { name: "Workflow active skill", category: "test", description: "", instructions: "Follow the synthetic skill instruction.", enabled: true });
    const disabledSkill = await api("/api/mobile/skills", { name: "Workflow disabled skill", category: "test", description: "", instructions: "Do not include this synthetic instruction.", enabled: false });
    for (const skill of [activeSkill, disabledSkill]) await api("/api/mobile/skill-links", { skill_id: skill.id, target_type: "team", target_id: assignedTeam.id });
  }
  const repository = await api("/api/mobile/repositories", { name: "Isolated workflow repo", local_path: `${process.env.ARUVI_TEST_REPOSITORY_PATH}-${scenario}` });
  await api("/api/mobile/repository-attachments", { product_id: product.id, repository_id: repository.id });
  const overrideRepo = scenario === "passed" ? await api("/api/mobile/repositories", { name: "Work item override repo", local_path: "/repositories/workflow-test-override" }) : null;

  await page.goto("/remote");
  await page.locator("#tokenInput").fill(mobileToken);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Work", exact: true }).click();
  await page.locator("#workProductSelect").selectOption(product.id);
  await expect(page.getByText("A passing command covers only the checks it runs. Include behavioral tests for the work item's acceptance criteria; syntax checks alone do not verify behavior.")).toBeVisible();
  await expect(page.locator("#workflowTestScopeStatus")).toContainText(`Settings for Isolated workflow ${scenario}`);
  await page.locator("#workflowTestMode").selectOption(scenario === "skipped" ? "disabled" : "custom");
  const command = scenario === "passed" ? ["/bin/sh", "-c", "test -z \"${ARUVI_MOBILE_API_TOKEN-}\" && test \"$(cat src/generated.txt)\" = \"generated by workflow test\" || exit 1; (sleep 1; touch /repositories/workflow-child-leak-marker) & exit 0"] : scenario === "failed" ? ["/bin/sh", "-c", "printf 'test failure'; head -c 50000 /dev/zero; exit 9"] : [];
  if (scenario !== "skipped") await page.locator("#workflowTestArgv").fill(JSON.stringify(command));
  await page.getByRole("button", { name: "Save test command" }).click();
  await expect(page.locator("#status")).toHaveText("Workflow test command saved");
  await page.locator("#workTitleInput").fill("Generate a test file");
  await page.locator("#workDescriptionInput").fill("Create a small generated file in the isolated repository.");
  await page.locator("#workAcceptanceInput").fill("The file contains the expected test text.");
  const created = page.waitForResponse((response) => response.url().endsWith("/api/mobile/work-items") && response.request().method() === "POST");
  await page.locator("#createWorkButton").click();
  const workItem = await (await created).json();
  await expect(page.locator("#deliveryStatus")).toHaveText("draft");
  if (overrideRepo) {
    await page.getByRole("button", { name:"Change work item workspace" }).click();
    await page.getByLabel("Work item workspace", { exact:true }).selectOption(overrideRepo.id);
    await page.getByRole("button", { name:"Save work item workspace" }).click();
    await expect(page.locator("#status")).toHaveText("Work item workspace saved");
  }
  const started = page.waitForResponse((response) => response.url().endsWith(`/work-items/${workItem.id}/approve`), { timeout: 60000 });
  await page.locator("#approveWorkButton").click();
  const startResponse = await started;
  expect(startResponse.ok(), await startResponse.text()).toBeTruthy();
  if (assignedTeam) expect((await startResponse.json()).workflow_run.assigned_team_id).toBe(assignedTeam.id);
  await expect(page.locator("#deliveryStatus")).toHaveText("pending plan approval", { timeout: 60000 });
  if (scenario === "passed") {
    await mcp("aruvi_checkpoints", "approve_work_item_plan", {work_item_id:workItem.id, notes:"Standalone review record"});
    await page.locator("#refreshDeliveryButton").click();
    const standalone = page.locator("#deliveryDetails details").filter({hasText:/Approvals · \d+ records?/});
    await standalone.locator("summary").click();
    await expect(standalone).toContainText("standalone record; does not advance a workflow");
    await expect(standalone).toContainText("Standalone review record");
    const pending = await (await request.get(`/api/mobile/work-items/${workItem.id}/delivery`, {headers})).json();
    expect(pending.workflow_run.current_stage).toBe("pending_plan_approval");
    const bypass = await request.post("/api/mcp", {headers:{Authorization:`Bearer ${mcpToken}`},data:{jsonrpc:"2.0",id:98,method:"tools/call",params:{name:"aruvi_workflows",arguments:{action:"advance_workflow",arguments:{workflow_run_id:pending.workflow_run.id}}}}});
    const result = (await bypass.json()).result;
    expect(result.isError).toBeTruthy();
    expect(JSON.stringify(result.content)).toContain("explicit approval or rejection");
    expect((await (await request.get(`/api/mobile/work-items/${workItem.id}/delivery`, {headers})).json()).workflow_run.current_stage).toBe("pending_plan_approval");
    const actionPath = `/api/mobile/workflows/${pending.workflow_run.id}/action`;
    expect((await request.post(actionPath, {headers, data:{action:"approve", expected_stage:"pending_task_approval", expected_status:"running"}})).status()).toBe(400);
    expect((await request.post(actionPath, {headers, data:{action:"approve", expected_stage:"pending_plan_approval"}})).status()).toBe(400);
    const stale = await request.post("/api/mcp", {headers:{Authorization:`Bearer ${mcpToken}`},data:{jsonrpc:"2.0",id:99,method:"tools/call",params:{name:"aruvi_workflows",arguments:{action:"handle_workflow_user_action",arguments:{workflow_run_id:pending.workflow_run.id,action:"approve",expected_stage:"pending_task_approval",expected_status:"running"}}}}});
    expect((await stale.json()).result.isError).toBeTruthy();
    expect((await (await request.get(`/api/mobile/work-items/${workItem.id}/delivery`, {headers})).json()).workflow_run.current_stage).toBe("pending_plan_approval");
  }
  if (overrideRepo) {
    const blocked = await request.post("/api/mcp", { headers: { Authorization:`Bearer ${mcpToken}` }, data: { jsonrpc:"2.0", id:91, method:"tools/call", params:{name:"aruvi_work_items", arguments:{action:"assign_work_item_workspace", arguments:{id:workItem.id, repository_id:repository.id, branch_name:"main"}}} } });
    expect((await blocked.json()).result.isError).toBeTruthy();
    const deleteBlocked = await request.post("/api/mcp", { headers: { Authorization:`Bearer ${mcpToken}` }, data: { jsonrpc:"2.0", id:93, method:"tools/call", params:{name:"aruvi_work_items", arguments:{action:"delete_work_item", arguments:{id:workItem.id}}} } });
    expect((await deleteBlocked.json()).result.isError).toBeTruthy();
  }
  const advanced = page.waitForResponse((response) => response.url().includes("/api/mobile/workflows/") && response.url().endsWith("/action"), { timeout: 90000 });
  await page.getByRole("button", { name: "Approve Gate" }).click();
  const advanceResponse = await advanced;
  expect(advanceResponse.request().postDataJSON()).toMatchObject({action:"approve",expected_stage:"pending_plan_approval",expected_status:"running"});
  if (scenario === "failed") {
    expect(advanceResponse.ok()).toBeFalsy();
    await expect(page.locator("#deliveryStatus")).toHaveText("failed", { timeout: 90000 });
  } else {
    expect(advanceResponse.ok(), await advanceResponse.text()).toBeTruthy();
    await expect(page.locator("#deliveryStatus")).toHaveText("pending test review", { timeout: 90000 });
  }
  const delivery = await (await request.get(`/api/mobile/work-items/${workItem.id}/delivery`, { headers })).json();
  expect(delivery.artifacts.some((artifact) => artifact.artifact_type === "coding_applied_files")).toBeTruthy();
  if (scenario === "passed") {
    expect(delivery.approvals.some((approval) => approval.approval_type === "plan_approval" && approval.status === "approved")).toBeTruthy();
    const approvalHistory = page.locator("#deliveryDetails details").filter({hasText:/Approvals · \d+ records?/});
    await approvalHistory.locator("summary").click();
    await expect(approvalHistory).toContainText("plan approval · approved · workflow gate");
    const artifact = delivery.artifacts.find((entry) => entry.artifact_type === "coding_applied_files");
    const artifactPath = `/api/mobile/work-items/${workItem.id}/artifacts/${artifact.id}`;
    expect((await request.get(artifactPath)).status()).toBe(401);
    expect((await request.get(`/api/mobile/work-items/other/artifacts/${artifact.id}`, { headers })).status()).toBe(404);
    const response = await request.get(artifactPath, { headers });
    expect(response.ok()).toBeTruthy();
    const content = (await response.json()).content;
    expect(content).toContain("src/generated.txt");
    expect((await mcp("aruvi_checkpoints", "read_artifact_content", { artifact_id: artifact.id })).content).toBe(content);
    await page.getByRole("button", { name: "Show artifact " + (artifact.summary || artifact.artifact_type), exact: true }).click();
    await expect(page.locator("#deliveryDetails")).toContainText("src/generated.txt");
    const artifactCard = page.getByRole("button", { name: "Show artifact " + (artifact.summary || artifact.artifact_type), exact: true }).locator("..");
    await artifactCard.getByRole("button", { name: "Read in pages", exact: true }).click();
    await expect(artifactCard).toContainText("Bytes 0–");
    await expect(artifactCard).toContainText("src/generated.txt");
    await page.getByRole("button", { name: "Review workflow stages" }).click();
    await page.getByLabel("Workflow stage").selectOption("coding");
    const stageArtifact = page.getByRole("button", { name: "Show stage artifact: " + (artifact.summary || artifact.artifact_type), exact: true }).locator("..");
    await stageArtifact.getByRole("button", { name: "Read in pages", exact: true }).click();
    await expect(stageArtifact).toContainText("Bytes 0–");
    await expect(stageArtifact).toContainText("src/generated.txt");
  }
  const testResult = delivery.artifacts.find((artifact) => artifact.artifact_type === "workflow_test_result");
  if (scenario === "passed") await expect(page.locator("#deliveryDetails")).toContainText("syntax checks alone do not verify behavior");
  expect(testResult.summary).toBe(scenario === "passed" ? "Configured test command passed" : scenario === "failed" ? "Configured test command failed" : "Tests were not run; manual test review is required");
  await page.getByRole("button", { name: "Show test result" }).click();
  await expect(page.locator("#deliveryDetails")).toContainText(`"status": "${scenario}"`);
  if (scenario === "failed") {
    await expect(page.locator("#deliveryDetails")).toContainText("test failure");
    await expect(page.locator("#deliveryDetails")).toContainText("[output truncated]");
  }
  if (assignedTeam) {
    const calls = await (await request.get("/api/mobile/model-calls?limit=100", { headers })).json();
    const snapshotCall = calls.find((item) => item.workflow_run_id === delivery.workflow_run.id && item.agent_id === assignedAgent.id && item.stage === "coding" && item.request_snapshot_path && item.response_snapshot_path);
    expect(snapshotCall).toBeTruthy();
    const mcpCalls = await mcp("aruvi_models", "list_model_calls", { limit: 100 });
    expect(mcpCalls.find((item) => item.id === snapshotCall.id)).toEqual(snapshotCall);
    const filtered = mcpCalls.filter((item) => item.source_kind === snapshotCall.source_kind);
    const mobilePage = await request.get(`/api/mobile/model-calls?${new URLSearchParams({ limit: "1", source_kind: snapshotCall.source_kind })}`, { headers });
    expect(mobilePage.ok()).toBeTruthy();
    const mobileFirst = await mobilePage.json();
    expect(mobileFirst).toEqual(filtered.slice(0, 1));
    const mobileCursor = new URLSearchParams({ limit: "100", source_kind: snapshotCall.source_kind, before_created_at: mobileFirst[0].created_at, before_id: mobileFirst[0].id });
    expect(await (await request.get(`/api/mobile/model-calls?${mobileCursor}`, { headers })).json()).toEqual(filtered.slice(1));
    expect((await request.get("/api/mobile/model-calls?before_id=bad", { headers })).status()).toBe(400);
    const firstPage = await mcp("aruvi_models", "list_model_calls", { limit: 1, source_kind: snapshotCall.source_kind });
    expect(firstPage).toEqual(filtered.slice(0, 1));
    const secondPage = await mcp("aruvi_models", "list_model_calls", { limit: 100, source_kind: snapshotCall.source_kind, before_created_at: firstPage[0].created_at, before_id: firstPage[0].id });
    expect(secondPage).toEqual(filtered.slice(1));
    expect(await mcp("aruvi_models", "list_model_calls", { source_kind: "not-a-real-source" })).toEqual([]);
    const incompleteCursor = await request.post("/api/mcp", {
      headers: { Authorization: `Bearer ${mcpToken}` },
      data: { jsonrpc: "2.0", id: 9, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "list_model_calls", arguments: { before_id: firstPage[0].id } } } },
    });
    expect((await incompleteCursor.json()).result.isError).toBeTruthy();
    expect(await mcp("aruvi_models", "get_model_call", { id: snapshotCall.id })).toEqual(snapshotCall);
    expect(await mcp("aruvi_models", "list_model_calls", { limit: 0 })).toHaveLength(1);
    const toolList = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${mcpToken}` }, data: { jsonrpc: "2.0", id: 2, method: "tools/list", params: {} } });
    const modelTool = (await toolList.json()).result.tools.find((tool) => tool.name === "aruvi_models");
    expect(modelTool.inputSchema.properties.action.enum).toEqual(expect.arrayContaining(["list_model_calls", "get_model_call"]));
    const snapshotPath = `/api/mobile/model-calls/${snapshotCall.id}/snapshots/request`;
    expect((await request.get(snapshotPath)).status()).toBe(401);
    expect((await request.get(`/api/mobile/model-calls/${snapshotCall.id}/snapshots/invalid`, { headers })).status()).toBe(400);
    const snapshot = await (await request.get(snapshotPath, { headers })).json();
    expect(snapshot.content).toContain("synthetic skill instruction");
    expect(await mcp("aruvi_models", "read_model_call_snapshot", { id: snapshotCall.id, kind: "request" })).toBe(snapshot.content);
    const responseSnapshot = await (await request.get(`/api/mobile/model-calls/${snapshotCall.id}/snapshots/response`, { headers })).json();
    expect(typeof responseSnapshot.content).toBe("string");
    expect(await mcp("aruvi_models", "read_model_call_snapshot", { id: snapshotCall.id, kind: "response" })).toBe(responseSnapshot.content);
    await page.getByRole("button", { name: "Activity", exact: true }).click();
    const callButton = page.locator("#modelCallList button").filter({ hasText: snapshotCall.source_label || snapshotCall.source_kind }).first();
    await callButton.click();
    await page.getByRole("button", { name: "Show request snapshot" }).click();
    await expect(page.locator("#modelCallDetails")).toContainText("synthetic skill instruction");
    const prompts = await (await request.get("http://127.0.0.1:19876/workflow/prompts")).json();
    expect(prompts.length).toBeGreaterThanOrEqual(3);
    expect(JSON.stringify(prompts[2])).toContain("Follow the synthetic skill instruction.");
    const providerRequests = await (await request.get("http://127.0.0.1:19876/workflow/requests")).json();
    expect(providerRequests[0].response_format).toBeNull();
    expect(providerRequests[1].response_format).toBeNull();
    expect(providerRequests[2].response_format).toEqual({ type: "json_object" });
    expect(providerRequests[3].response_format).toEqual({ type: "json_object" });
    expect(providerRequests.slice(4).every((call) => call.response_format === null)).toBe(true);
    expect(JSON.stringify(prompts)).not.toContain("Do not include this synthetic instruction.");
    expect(JSON.stringify(prompts)).not.toContain("Workflow disabled skill");
    const runs = await mcp("aruvi_workflows", "list_agent_runs_for_workflow", { workflow_run_id: delivery.workflow_run.id });
    expect(runs.some((run) => run.stage === "coding" && run.agent_id === assignedAgent.id)).toBe(true);
    const { id, name, role, description, prompt_template_ref, allowed_tools, skill_tags, boundaries, enabled, employment_status } = assignedAgent;
    const denied = await request.post("/api/mobile/agents/delete", { headers, data: { id, expected: { name, role, description, prompt_template_ref, allowed_tools, skill_tags, boundaries, enabled, employment_status } } });
    expect(denied.status()).toBe(409);
    expect(await denied.text()).toContain("execution history");
  }
  const file = await mcp("aruvi_repositories", "read_repository_file", { repository_id: overrideRepo?.id || repository.id, relative_path: "src/generated.txt" });
  expect(file.content).toBe("generated by workflow test\n");
  if (overrideRepo) {
    const untouched = await request.post("/api/mcp", { headers: { Authorization:`Bearer ${mcpToken}` }, data: { jsonrpc:"2.0", id:92, method:"tools/call", params:{name:"aruvi_repositories", arguments:{action:"read_repository_file", arguments:{repository_id:repository.id, relative_path:"src/generated.txt"}}} } });
    expect((await untouched.json()).result.isError).toBeTruthy();
  }
  if (scenario === "skipped") {
    const button = page.getByRole("button", { name: "Mark workflow failed", exact: true });
    await expect(page.locator("#deliveryDetails")).toContainText("does not stop running processes");
    page.once("dialog", (dialog) => dialog.dismiss());
    await button.click();
    expect((await (await request.get(`/api/mobile/work-items/${workItem.id}/delivery`, { headers })).json()).workflow_run.status).toBe("running");
    const onDialog = async (dialog) => { if (dialog.type() === "prompt") await dialog.accept("Fixture recovery"); else await dialog.accept(); };
    page.on("dialog", onDialog);
    const result = page.waitForResponse((response) => response.url().endsWith(`/workflows/${delivery.workflow_run.id}/mark-failed`));
    await button.click();
    expect((await result).status()).toBe(200);
    page.off("dialog", onDialog);
    await expect(page.locator("#deliveryStatus")).toHaveText("failed");
    const updated = await (await request.get(`/api/mobile/work-items/${workItem.id}/delivery`, { headers })).json();
    expect(updated.workflow_run).toMatchObject({ current_stage:"failed", status:"failed", error_message:"Fixture recovery" });
    expect((await mcp("aruvi_workflows", "get_workflow_history", { workflow_run_id:delivery.workflow_run.id })).filter((entry) => entry.trigger === "user_override")).toHaveLength(1);
    await expect(button).toHaveCount(0);
  }
  } finally {
    if (codingPolicy) {
      const { id: policyId, primary_roles, fallback_roles, coordinator_required } = codingPolicy;
      await api("/api/mobile/routing-policies/delete", { stage_name: "coding", expected: { id: policyId, primary_roles, fallback_roles, coordinator_required } });
    }
  }
});

test("MCP creates a product and drives a workflow through delivery", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires an isolated server and simulated model");
  test.setTimeout(180000);
  const auth = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  let sdkClient;
  if (process.env.ARUVI_TEST_MCP_SDK_DIR) {
    const { resolve } = await import("node:path");
    const { pathToFileURL } = await import("node:url");
    const sdk = resolve(process.env.ARUVI_TEST_MCP_SDK_DIR, "dist/esm/client");
    const { Client } = await import(pathToFileURL(resolve(sdk, "index.js")).href);
    sdkClient = new Client({ name: "aruvi-workflow-fixture", version: "1.0.0" });
    if (process.env.ARUVI_TEST_MCP_TRANSPORT === "stdio") {
      const { StdioClientTransport } = await import(pathToFileURL(resolve(sdk, "stdio.js")).href);
      const env = Object.fromEntries(["PATH", "HOME", "TMPDIR", "LANG", "ARUVI_APP_DATA_DIR", "ARUVI_DB_PATH"].filter((key) => process.env[key]).map((key) => [key, process.env[key]]));
      if (!env.ARUVI_APP_DATA_DIR || !env.ARUVI_DB_PATH || !process.env.ARUVI_TEST_MCP_BINARY) throw new Error("Stdio workflow requires the isolated native fixture");
      await sdkClient.connect(new StdioClientTransport({ command: process.env.ARUVI_TEST_MCP_BINARY, env, stderr: "pipe" }));
    } else {
      const { StreamableHTTPClientTransport } = await import(pathToFileURL(resolve(sdk, "streamableHttp.js")).href);
      await sdkClient.connect(new StreamableHTTPClientTransport(new URL("/api/mcp", process.env.ARUVI_REMOTE_URL), { requestInit: { headers: auth } }));
    }
  }
  async function mcp(name, action, arguments_) {
    let result;
    if (sdkClient) {
      result = await sdkClient.callTool({ name, arguments: { action, arguments: arguments_ } });
    } else {
      const response = await request.post("/api/mcp", { headers: auth, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { action, arguments: arguments_ } } } });
      expect(response.ok(), await response.text()).toBeTruthy();
      result = (await response.json()).result;
    }
    expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
    return result.structuredContent.result;
  }
  try {
    const reset = process.env.ARUVI_TEST_MCP_MOCK_RESET_URL || "http://127.0.0.1:19876/workflow/reset";
    await request.post(reset.replace(/\/workflow\/reset$/, "/workflow/duplicate-reset"));
    const provider = await mcp("aruvi_models", "create_provider", { name: "MCP fixture provider", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/workflow/v1") });
    const model = await mcp("aruvi_models", "create_model_definition", { provider_id: provider.id, name: "mcp-fixture-model" });
    for (const agent of (await mcp("aruvi_agents", "list_agent_definitions", {})).filter((item) => item.enabled)) {
      await mcp("aruvi_agents", "set_primary_agent_model_binding", { agent_id: agent.id, model_id: model.id });
    }
    for (const [key, value] of [["workflow.auto_start_after_work_item_approval", "false"], ["workflow.auto_approve_plan", "false"], ["workflow.auto_approve_test_review", "false"], ["workflow.test_argv", JSON.stringify([process.env.ARUVI_TEST_MCP_TEST_EXECUTABLE || "/bin/true"]) ]]) {
      await mcp("aruvi_settings", "set_setting", { key, value });
    }
    const product = await mcp("aruvi_catalog", "create_product", { name: "MCP lifecycle fixture" });
    const updated = await mcp("aruvi_catalog", "update_product", { id: product.id, description: "Managed through MCP" });
    expect(updated.description).toBe("Managed through MCP");
    const area = await mcp("aruvi_catalog", "create_product_area", { product_id: product.id, name: "MCP area" });
    const capability = await mcp("aruvi_catalog", "create_capability", { product_area_id: area.id, name: "MCP capability" });
    const repo = await mcp("aruvi_repositories", "register_repository", { name: "MCP fixture", local_path: process.env.ARUVI_TEST_MCP_REPOSITORY_PATH || "/repositories/mcp-fixture", default_branch: "main" });
    await mcp("aruvi_repositories", "attach_repository", { scope_type: "product", scope_id: product.id, repository_id: repo.id, is_default: true });
    const item = await mcp("aruvi_work_items", "create_work_item", { product_id: product.id, product_area_id: area.id, capability_id: capability.id, title: "Generate a test file", description: "Create the fixture file.", work_item_type: "task" });
    await mcp("aruvi_checkpoints", "approve_work_item", { work_item_id: item.id });
    const started = await mcp("aruvi_workflows", "start_work_item_workflow", { work_item_id: item.id });
    const runId = started.workflow_run_id;
    let run = await mcp("aruvi_workflows", "get_workflow_run", { workflow_run_id: runId });
    expect(run.current_stage).toBe("pending_plan_approval");
    await mcp("aruvi_workflows", "handle_workflow_user_action", { workflow_run_id: runId, action: "approve" });
    run = await mcp("aruvi_workflows", "get_workflow_run", { workflow_run_id: runId });
    expect(run.current_stage).toBe("pending_test_review");
    const file = await mcp("aruvi_repositories", "read_repository_file", { repository_id: repo.id, relative_path: "src/generated.txt" });
    expect(file.content).toBe("generated by workflow test\n");
    const artifacts = await mcp("aruvi_checkpoints", "list_work_item_artifacts", { work_item_id: item.id });
    const traceArtifact = artifacts.find((artifact) => artifact.artifact_type === "coding_tool_trace" && artifact.workflow_run_id === runId);
    expect(traceArtifact).toBeTruthy();
    const trace = JSON.parse((await mcp("aruvi_checkpoints", "read_artifact_content", { artifact_id: traceArtifact.id })).content);
    expect(trace.some((entry) => entry.kind === "tool_error" && entry.payload.includes("could duplicate"))).toBe(true);
    await mcp("aruvi_workflows", "handle_workflow_user_action", { workflow_run_id: runId, action: "approve" });
    run = await mcp("aruvi_workflows", "get_workflow_run", { workflow_run_id: runId });
    expect(run.current_stage).toBe("done");
    await page.goto("/remote");
    await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
    await page.locator("#saveButton").click();
    await page.getByRole("button", { name: "Products", exact: true }).click();
    await expect(page.getByRole("button", { name: /MCP lifecycle fixture/ })).toBeVisible();
  } finally {
    if (sdkClient) await sdkClient.close();
  }
});

test("DeepSeek voice uses its dedicated endpoints through browser, API and MCP", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const discovery = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 3, method: "tools/list", params: {} } });
  const speechTool = (await discovery.json()).result.tools.find((tool) => tool.name === "aruvi_speech");
  expect(speechTool.description).toContain("deepseek-voice-transcription");
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "DeepSeek voice fixture", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/deepseek/v1"), api_key: "synthetic-deepseek-key" } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json();
  const voiceModelResponse = await request.post("/api/mobile/models", { headers, data: { provider_id: provider.id, name: "deepseek-voice-transcription" } });
  expect(voiceModelResponse.ok()).toBeTruthy();
  const voiceModel = await voiceModelResponse.json();
  const chat = { provider_id: provider.id, model_name: "deepseek-voice-transcription", messages: [{ role: "user", content: "hello" }] };
  const explicitChat = await request.post("/api/mobile/chat/completions", { headers, data: chat });
  expect(explicitChat.status()).toBe(400);
  expect(await explicitChat.text()).toContain("Voice-only selectors");
  const automaticChat = await request.post("/api/mobile/chat/completions", { headers, data: { ...chat, model_name: "" } });
  expect(automaticChat.status()).toBe(400);
  expect(await automaticChat.text()).toContain("No enabled model");
  const mcpChat = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 4, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "run_model_chat_completion", arguments: { provider_id: provider.id, model: "deepseek-voice-transcription", messages: chat.messages } } } } });
  const rejectedChat = (await mcpChat.json()).result;
  expect(rejectedChat.isError).toBeTruthy();
  expect(JSON.stringify(rejectedChat.content)).toContain("Voice-only selectors");
  expect((await request.post("/api/mobile/agent-model-bindings", { headers, data: { agent_id: "coding-agent", model_id: voiceModel.id } })).status()).toBe(400);
  const agentBinding = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: "aruvi_agents", arguments: { action: "set_primary_agent_model_binding", arguments: { agent_id: "coding-agent", model_id: voiceModel.id } } } } });
  expect((await agentBinding.json()).result.isError).toBeTruthy();
  const transcript = { provider_id: provider.id, model_name: " DeepSeek-Voice-Transcription ", audio_bytes_base64: "AA==", mime_type: "audio/wav", locale: "en-US" };
  const speech = { provider_id: provider.id, model: " DeepSeek-Voice-Synthesis ", text: "Hello", voice: "tide" };
  const mcp = async (action, args) => (await (await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_speech", arguments: { action, arguments: args } } } })).json()).result;
  const wrongTranscription = { ...transcript, model_name: " DeepSeek-Voice-Synthesis " };
  const wrongSpeech = { ...speech, model: " DeepSeek-Voice-Transcription " };
  const webWrongTranscription = await request.post("/api/mobile/speech/transcribe", { headers, data: wrongTranscription });
  expect(webWrongTranscription.status()).toBe(400);
  expect(await webWrongTranscription.text()).toContain("cannot transcribe audio");
  const webWrongSpeech = await request.post("/api/mobile/speech/generate", { headers, data: wrongSpeech });
  expect(webWrongSpeech.status()).toBe(400);
  expect(await webWrongSpeech.text()).toContain("cannot generate speech");
  expect((await mcp("transcribe_audio", wrongTranscription)).isError).toBeTruthy();
  expect((await mcp("generate_speech", wrongSpeech)).isError).toBeTruthy();
  expect((await (await request.post("/api/mobile/speech/transcribe", { headers, data: transcript })).json()).transcript).toBe("DeepSeek fixture transcript");
  const transcribed = await mcp("transcribe_audio", transcript);
  expect(transcribed.isError, JSON.stringify(transcribed)).not.toBeTruthy();
  expect(transcribed.structuredContent.result.transcript).toBe("DeepSeek fixture transcript");
  const generated = await request.post("/api/mobile/speech/generate", { headers, data: speech });
  expect(generated.status()).toBe(200);
  expect((await generated.body()).subarray(0, 4).toString()).toBe("RIFF");
  const result = await mcp("generate_speech", speech);
  expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
  expect(Buffer.from(result.structuredContent.result.audio_bytes_base64, "base64").subarray(0, 4).toString()).toBe("RIFF");
  expect((await mcp("generate_speech", { ...speech, speed: 1 })).isError).toBeTruthy();
  expect((await mcp("generate_speech", { ...speech, voice: "unknown" })).isError).toBeTruthy();
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.locator("#speechProvider").selectOption(provider.id);
  await page.locator("#speechModel").fill("deepseek-voice-synthesis");
  await page.getByLabel("Voice (optional)").fill("tide");
  await page.locator("#speechText").fill("Hello");
  await page.getByRole("button", { name: "Generate speech" }).click();
  await expect(page.locator("#generatedSpeech")).toBeVisible();
  await page.getByLabel("Speed (optional)").fill("1.25");
  await page.getByRole("button", { name: "Generate speech" }).click();
  await expect(page.locator("#voiceMeta")).toContainText("does not support speed control");
  await page.getByRole("button", { name: "Models", exact: true }).click();
  await expect(page.locator("#bindingModel").locator(`option[value="${voiceModel.id}"]`)).toHaveCount(0);
});

test("remote speech generation works through UI, API and MCP", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires an isolated server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Speech fixture", base_url: process.env.ARUVI_TEST_MODEL_URL } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json();
  const payload = { provider_id: provider.id, model: "synthetic-tts", text: "Hello" };
  expect((await request.post("/api/mobile/speech/generate", { data: payload })).status()).toBe(401);
  const generated = await request.post("/api/mobile/speech/generate", { headers, data: payload });
  expect(generated.status()).toBe(200);
  expect(generated.headers()["content-type"]).toContain("audio/wav");
  expect((await generated.body()).subarray(0, 4).toString()).toBe("RIFF");
  expect((await request.post("/api/mobile/speech/generate", { headers, data: { ...payload, model: "missing" } })).status()).toBe(400);
  const mcpResponse = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_speech", arguments: { action: "generate_speech", arguments: payload } } } });
  const mcp = (await mcpResponse.json()).result;
  expect(mcp.isError, JSON.stringify(mcp)).not.toBeTruthy();
  expect(Buffer.from(mcp.structuredContent.result.audio_bytes_base64, "base64").subarray(0, 4).toString()).toBe("RIFF");
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await expect(page.locator("#speechProvider option").filter({ hasText: "Speech fixture" })).toHaveCount(1);
  await page.locator("#speechProvider").selectOption(provider.id);
  await page.locator("#speechModel").fill("synthetic-tts");
  await page.getByLabel("Voice (optional)").fill("alloy");
  await page.getByLabel("Speed (optional)").fill("1.25");
  await page.locator("#speechText").fill("Hello from the browser");
  await page.getByRole("button", { name: "Generate speech" }).click();
  await expect(page.locator("#voiceMeta")).toHaveText("Speech ready to play.");
  await expect(page.locator("#generatedSpeech")).toBeVisible();
});

test("product test policies inherit, override, and disable the default", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable isolated server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function post(path, data) {
    const response = await request.post(path, { headers, data });
    expect(response.ok(), await response.text()).toBeTruthy();
    return response.json();
  }
  const product = await post("/api/mobile/products", { name: "Test policy isolation" });
  const url = `/api/mobile/workflow-test-config?product_id=${encodeURIComponent(product.id)}`;
  await post("/api/mobile/workflow-test-config", { argv: ["/bin/true"] });
  expect(await (await request.get(url, { headers })).json()).toEqual({ mode: "inherit", argv: ["/bin/true"] });
  expect(await post("/api/mobile/workflow-test-config", { product_id: product.id, mode: "custom", argv: ["/bin/false"] })).toEqual({ mode: "custom", argv: ["/bin/false"] });
  expect(await post("/api/mobile/workflow-test-config", { product_id: product.id, mode: "disabled" })).toEqual({ mode: "disabled", argv: [] });
  expect(await post("/api/mobile/workflow-test-config", { product_id: product.id, mode: "inherit" })).toEqual({ mode: "inherit", argv: ["/bin/true"] });
  expect((await request.post("/api/mobile/workflow-test-config", { headers, data: { product_id: product.id, mode: "custom", argv: [] } })).status()).toBe(400);
  expect((await request.post("/api/mobile/workflow-test-config", { headers, data: { product_id: "missing", mode: "disabled" } })).status()).toBe(400);
});

test("browser preserves a stale workflow test command draft", async ({ page, request }) => {
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function post(path, data) {
    const response = await request.post(path, { headers, data });
    expect(response.ok(), await response.text()).toBeTruthy();
    return response.json();
  }
  await post("/api/mobile/workflow-test-config", { argv: ["/bin/true"] });
  const product = await post("/api/mobile/products", { name: "Test policy conflict fixture" });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Work", exact: true }).click();
  await page.locator("#workProductSelect").selectOption(product.id);
  await expect(page.locator("#workflowTestScopeStatus")).toContainText(product.name);
  await page.locator("#workflowTestMode").selectOption("custom");
  await page.locator("#workflowTestArgv").fill('["/bin/false"]');
  await post("/api/mobile/workflow-test-config", { argv: ["/bin/echo", "changed"] });
  await page.getByRole("button", { name: "Save test command" }).click();
  await expect(page.locator("#status")).toContainText("Test command changed");
  await expect(page.locator("#workflowTestArgv")).toHaveValue('["/bin/false"]');
  const current = await request.get(`/api/mobile/workflow-test-config?product_id=${product.id}`, { headers });
  expect(await current.json()).toEqual({ mode: "inherit", argv: ["/bin/echo", "changed"] });
  await page.getByRole("button", { name: "Reload test settings" }).click();
  await expect(page.locator("#workflowTestArgv")).toHaveValue('["/bin/echo","changed"]');
  await page.locator("#workflowTestMode").selectOption("custom");
  await page.locator("#workflowTestArgv").fill('["/bin/false"]');
  await page.getByRole("button", { name: "Save test command" }).click();
  await expect(page.locator("#status")).toHaveText("Workflow test command saved");
});

test("isolated provider key rotation uses the new credential", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const token = process.env.ARUVI_MOBILE_API_TOKEN;
  const headers = { Authorization: `Bearer ${token}` };
  const key = "synthetic-rotation-key-12345";
  const legacy = await request.post("/api/mobile/providers", { headers, data: { name: "Managed key provider", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/legacy/v1"), api_key: "synthetic-legacy-key-12345" } });
  expect(legacy.ok()).toBeTruthy();
  const legacyProvider = await legacy.json();
  const legacyTest = await request.post(`/api/mobile/providers/${legacyProvider.id}/test`, { headers });
  expect((await legacyTest.json()).message).toBe("Connection successful");
  const external = await request.post("/api/mobile/providers", { headers, data: { name: "Explicit reference provider", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/legacy/v1"), api_key: "ref:synthetic-external-reference-with-hyphens" } });
  expect(external.ok()).toBeTruthy();
  const externalProvider = await external.json();
  const externalTest = await request.post(`/api/mobile/providers/${externalProvider.id}/test`, { headers });
  expect((await externalTest.json()).message).toBe("Connection successful");
  const create = await request.post("/api/mobile/providers", { headers, data: { name: "Rotation provider", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/credential/v1") } });
  expect(create.ok()).toBeTruthy();
  const provider = await create.json();
  const expected = { name: provider.name, base_url: provider.base_url, enabled: provider.enabled };
  const payload = { id: provider.id, expected, api_key: key };
  expect((await request.post("/api/mobile/providers/credential", { data: payload })).status()).toBe(401);
  expect((await request.post("/api/mobile/providers/credential", { headers, data: { ...payload, api_key: "" } })).status()).toBe(400);
  expect((await request.post("/api/mobile/providers/credential", { headers, data: { ...payload, expected: { ...expected, name: "stale" } } })).status()).toBe(409);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(token);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  const card = page.locator("#providerList .tool-card").filter({ hasText: "Rotation provider" });
  await card.getByText("Manage provider", { exact: true }).click();
  await card.getByLabel("New API key for Rotation provider").fill(key);
  const rotated = page.waitForResponse((response) => response.url().endsWith("/api/mobile/providers/credential"));
  await card.getByRole("button", { name: "Replace API key" }).click();
  const response = await rotated;
  expect(response.ok()).toBeTruthy();
  expect(await response.text()).not.toContain(key);
  await expect(page.locator("#status")).toHaveText("Provider key replaced");
  const reloadedCard = page.locator("#providerList .tool-card").filter({ hasText: "Rotation provider" });
  await reloadedCard.getByRole("button", { name: "Test connection" }).click();
  await expect(page.locator("#status")).toHaveText("Connection successful");
  await reloadedCard.getByText("Manage provider", { exact: true }).click();
  await expect(reloadedCard.getByLabel("New API key for Rotation provider")).toHaveValue("");
  async function mcp(action, arguments_) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_models", arguments: { action, arguments: arguments_ } } } });
    const result = (await response.json()).result;
    expect(result.isError).not.toBeTruthy();
    return result.structuredContent.result;
  }
  const providers = await mcp("list_providers", {});
  const firstRef = providers.find((item) => item.id === provider.id).auth_secret_ref;
  const shared = await mcp("create_provider", { name: "Shared rotation reference", base_url: provider.base_url, auth_secret_ref: `ref:${firstRef}` });
  expect((await request.post("/api/mobile/providers/credential", { headers, data: payload })).ok()).toBeTruthy();
  const cleanupPayload = { id: provider.id, expected };
  expect((await request.post("/api/mobile/providers/credential/cleanup", { data: cleanupPayload })).status()).toBe(401);
  expect((await request.post("/api/mobile/providers/credential/cleanup", { headers, data: { ...cleanupPayload, expected: { ...expected, name: "stale" } } })).status()).toBe(409);
  async function clean(count) {
    page.once("dialog", (dialog) => dialog.accept());
    await reloadedCard.getByRole("button", { name: "Clean unused fallback keys" }).click();
    await expect(page.locator("#status")).toHaveText(`Removed ${count} unused fallback key(s)`);
  }
  await clean(0);
  expect((await (await request.post(`/api/mobile/providers/${shared.id}/test`, { headers })).json()).message).toBe("Connection successful");
  await mcp("delete_provider", { id: shared.id });
  await clean(1);
  expect((await (await request.post(`/api/mobile/providers/${provider.id}/test`, { headers })).json()).message).toBe("Connection successful");
  expect((await (await request.post(`/api/mobile/providers/${externalProvider.id}/test`, { headers })).json()).message).toBe("Connection successful");
  await clean(0);
  const listing = await (await request.get("/api/mobile/providers", { headers })).text();
  expect(listing).not.toContain(key);
  expect(listing).not.toContain("auth_secret_ref");
  const before = JSON.parse(listing).find((item) => item.id === provider.id);
  expect(before.credentials_disabled).toBeFalsy();
  const activeRef = (await mcp("list_providers", {})).find((item) => item.id === provider.id).auth_secret_ref;
  const sharedAgain = await mcp("create_provider", { name: "Shared active credential", base_url: provider.base_url, auth_secret_ref: `ref:${activeRef}` });
  expect((await request.post("/api/mobile/providers/credential", { headers, data: payload })).ok()).toBeTruthy();
  const staleClear = { id: provider.id, expected, credential_revision: before.credential_revision };
  expect((await request.post("/api/mobile/providers/credential/clear", { data: staleClear })).status()).toBe(401);
  expect((await request.post("/api/mobile/providers/credential/clear", { headers, data: staleClear })).status()).toBe(409);
  await page.reload();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  const currentCard = page.locator("#providerList .tool-card").filter({ hasText: "Rotation provider" });
  await currentCard.getByText("Manage provider", { exact: true }).click();
  page.once("dialog", (dialog) => dialog.accept());
  await currentCard.getByRole("button", { name: "Detach API key" }).click();
  await expect(page.locator("#status")).toHaveText("Provider key detached");
  const after = (await (await request.get("/api/mobile/providers", { headers })).json()).find((item) => item.id === provider.id);
  expect(after.credentials_disabled).toBeTruthy();
  expect(after.credential_revision).not.toBe(before.credential_revision);
  expect((await (await request.post(`/api/mobile/providers/${provider.id}/test`, { headers })).json()).message).not.toBe("Connection successful");
  expect((await (await request.post(`/api/mobile/providers/${sharedAgain.id}/test`, { headers })).json()).message).toBe("Connection successful");
  const oldState = await mcp("get_provider_credential_state", { id: sharedAgain.id });
  expect(oldState.credentials_disabled).toBeFalsy();
  const sharedView = (await (await request.get("/api/mobile/providers", { headers })).json()).find((item) => item.id === sharedAgain.id);
  const sharedExpected = { name: sharedView.name, base_url: sharedView.base_url, enabled: sharedView.enabled, protocol: sharedView.protocol };
  expect((await request.post("/api/mobile/providers/credential", { headers, data: { id: sharedAgain.id, expected: sharedExpected, api_key: key } })).ok()).toBeTruthy();
  const staleMcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
    data: { jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "detach_provider_credential", arguments: { id: sharedAgain.id, credential_revision: oldState.credential_revision } } } } });
  expect((await staleMcp.json()).result.isError).toBeTruthy();
  expect((await (await request.post(`/api/mobile/providers/${sharedAgain.id}/test`, { headers })).json()).message).toBe("Connection successful");
  const currentState = await mcp("get_provider_credential_state", { id: sharedAgain.id });
  await mcp("detach_provider_credential", { id: sharedAgain.id, credential_revision: currentState.credential_revision });
  expect((await mcp("get_provider_credential_state", { id: sharedAgain.id })).credentials_disabled).toBeTruthy();
  expect((await (await request.post(`/api/mobile/providers/${sharedAgain.id}/test`, { headers })).json()).message).not.toBe("Connection successful");
});


test("disabled providers reject transcription and MCP chat until re-enabled", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires an isolated server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Disabled speech fixture", base_url: process.env.ARUVI_TEST_MODEL_URL } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json();
  const expected = { name: provider.name, base_url: provider.base_url, enabled: true };
  const updated = await request.post("/api/mobile/providers/update", { headers, data: { id: provider.id, expected, fields: { ...expected, enabled: false } } });
  expect(updated.ok()).toBeTruthy();
  const payload = { provider_id: provider.id, model_name: "synthetic-stt-model", audio_bytes_base64: "AA==", mime_type: "audio/wav" };
  const web = await request.post("/api/mobile/speech/transcribe", { headers, data: payload });
  expect(web.status()).toBe(400);
  expect(await web.text()).toContain("Selected provider is disabled");
  const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_speech", arguments: { action: "transcribe_audio", arguments: payload } } } });
  const mcp = (await response.json()).result;
  expect(mcp.isError).toBeTruthy();
  expect(JSON.stringify(mcp.content)).toContain("Selected provider is disabled");
  const completion = { provider_id: provider.id, model: "browser-test-model", messages: [{ role: "user", content: "hello" }] };
  const mcpChat = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "run_model_chat_completion", arguments: completion } } } });
  const disabledChat = (await mcpChat.json()).result;
  expect(disabledChat.isError).toBeTruthy();
  expect(JSON.stringify(disabledChat.content)).toContain("Selected provider is disabled");
  const reenabled = await request.post("/api/mobile/providers/update", { headers, data: { id: provider.id, expected: { ...expected, enabled: false }, fields: expected } });
  expect(reenabled.ok()).toBeTruthy();
  const enabledChat = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 3, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "run_model_chat_completion", arguments: completion } } } });
  expect((await enabledChat.json()).result.isError).toBeFalsy();
});

test("MCP planner repairs missing draft parent without premature persistence", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires isolated server and simulated provider");
  async function mcp(name, action, arguments_) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { action, arguments: arguments_ } } } });
    const result = (await response.json()).result;
    expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
    return result.structuredContent.result;
  }
  const provider = await mcp("aruvi_models", "create_provider", { name: "Planner repair fixture", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/planner-repair/v1") });
  await mcp("aruvi_models", "create_model_definition", { provider_id: provider.id, name: "fixture" });
  const product = await mcp("aruvi_catalog", "create_product", { name: "Repair fixture" });
  const session = await mcp("aruvi_planner", "create_planner_session", { provider_id: provider.id, model_name: "fixture" });
  const turn = await mcp("aruvi_planner", "submit_planner_turn", { session_id: session.session_id, product_id: product.id, user_input: "Add Inventory and stock tracking" });
  expect(turn.status).toBe("proposal");
  expect(turn.trace_events.filter((event) => event.stage === "draft_retry")).toHaveLength(1);
  expect(JSON.stringify(turn.draft_tree_nodes)).toContain("Stock");
  expect(await mcp("aruvi_catalog", "list_product_areas", { product_id: product.id })).toEqual([]);
  const confirmation = await mcp("aruvi_planner", "confirm_planner_plan", { session_id: session.session_id });
  expect(confirmation.status).not.toBe("error");
  const areas = await mcp("aruvi_catalog", "list_product_areas", { product_id: product.id });
  expect(areas.some((area) => area.name === "Inventory")).toBeTruthy();
});

test("MCP repository analysis repairs invalid actions and bounds failed retries", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires isolated server and simulated provider");
  async function raw(name, action, arguments_) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { action, arguments: arguments_ } } } });
    return (await response.json()).result;
  }
  async function mcp(name, action, arguments_) {
    const result = await raw(name, action, arguments_);
    expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
    return result.structuredContent.result;
  }
  const provider = await mcp("aruvi_models", "create_provider", { name: "Repository repair", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/repository-repair/v1") });
  for (const name of ["repair-ok", "repair-fail"]) await mcp("aruvi_models", "create_model_definition", { provider_id: provider.id, name });
  const product = await mcp("aruvi_catalog", "create_product", { name: "Repository repair fixture" });
  const repository = await mcp("aruvi_repositories", "register_repository", { name: "Repository repair source", local_path: "/repositories/workflow-test" });
  const session = await mcp("aruvi_planner", "create_planner_session", { provider_id: provider.id, model_name: "repair-ok" });
  const args = { session_id: session.session_id, product_id: product.id, repository_id: repository.id };
  const turn = await mcp("aruvi_planner", "analyze_repository_for_planner", args);
  expect(turn.status).toBe("proposal");
  expect(turn.trace_events.filter((event) => event.stage === "draft_retry")).toHaveLength(1);
  expect(JSON.stringify(turn.draft_tree_nodes)).toContain("Stock");
  expect(await mcp("aruvi_catalog", "list_product_areas", { product_id: product.id })).toEqual([]);
  const failing = await mcp("aruvi_planner", "create_planner_session", { provider_id: provider.id, model_name: "repair-fail" });
  const failed = await raw("aruvi_planner", "analyze_repository_for_planner", { ...args, session_id: failing.session_id });
  expect(failed.isError).toBeTruthy();
  expect(JSON.stringify(failed.content)).toContain("Draft product area is required");
  expect(await mcp("aruvi_catalog", "list_product_areas", { product_id: product.id })).toEqual([]);
  const stats = await (await request.get(process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/repository-repair/stats"))).json();
  expect(stats).toMatchObject({ "repair-ok": 2, "repair-fail": 3 });
  const confirmation = await mcp("aruvi_planner", "confirm_planner_plan", { session_id: session.session_id });
  expect(confirmation.status).not.toBe("error");
  expect((await mcp("aruvi_catalog", "list_product_areas", { product_id: product.id })).some((area) => area.name === "Inventory")).toBeTruthy();
});

test("provider creation and edits reject unusable or credential-bearing URLs", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires an isolated server");
  const mobileHeaders = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const mcpHeaders = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  async function mcp(action, arguments_) {
    const response = await request.post("/api/mcp", { headers: mcpHeaders, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_models", arguments: { action, arguments: arguments_ } } } });
    return (await response.json()).result;
  }
  for (const url of ["https://user:private-password@example.invalid/v1", "https://example.invalid/v1?key=private-query", "https://example.invalid/v1#private-fragment"]) {
    const mobile = await request.post("/api/mobile/providers", { headers: mobileHeaders, data: { name: "Rejected URL", base_url: url, api_key: "private-api-key" } });
    expect(mobile.status()).toBe(400);
    expect(await mobile.text()).not.toContain("private-");
    const result = await mcp("create_provider", { name: "Rejected URL", base_url: url, auth_secret_ref: "private-api-key" });
    expect(result.isError).toBeTruthy();
    expect(JSON.stringify(result.content)).not.toContain("private-");
  }
  const baseUrl = process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/credential/v1");
  const created = await mcp("create_provider", { name: "Valid URL", base_url: baseUrl, auth_secret_ref: "synthetic-rotation-key-12345" });
  expect(created.isError).toBeFalsy();
  const provider = created.structuredContent.result;
  const expected = { name: provider.name, base_url: provider.base_url, enabled: provider.enabled, protocol: provider.protocol };
  const invalidWebUpdate = await request.post("/api/mobile/providers/update", { headers: mobileHeaders, data: { id: provider.id, expected, fields: { ...expected, base_url: "https://example.invalid/v1#private-fragment" } } });
  expect(invalidWebUpdate.status()).toBe(400);
  expect(await invalidWebUpdate.text()).not.toContain("private-fragment");
  const invalidUpdate = await mcp("update_provider", { id: provider.id, base_url: "https://example.invalid/v1?key=private-query", auth_secret_ref: "wrong-key" });
  expect(invalidUpdate.isError).toBeTruthy();
  expect(JSON.stringify(invalidUpdate.content)).not.toContain("private-query");
  expect((await (await request.post(`/api/mobile/providers/${provider.id}/test`, { headers: mobileHeaders })).json()).message).toBe("Connection successful");
  const providers = (await mcp("list_providers", {})).structuredContent.result;
  expect(providers.find((item) => item.id === provider.id).base_url).toBe(baseUrl);
  expect(providers.some((item) => item.name === "Rejected URL")).toBeFalsy();
});

test("browser installs a fixed speech preset and reuses its existing file", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires an isolated server");
  test.setTimeout(180000);
  const endpoint = "/api/mobile/models/local-install";
  expect((await request.post(endpoint, { data: { preset: "whisper-tiny-en" } })).status()).toBe(401);
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  expect((await request.post(endpoint, { headers, data: { preset: "unknown", download_url: "http://127.0.0.1/" } })).status()).toBe(400);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  await page.getByLabel("Managed Whisper preset").selectOption("whisper-tiny-en");
  const installed = page.waitForResponse((r) => r.url().endsWith(endpoint) && r.request().method() === "POST", { timeout: 150000 });
  await page.getByRole("button", { name: "Install speech preset" }).click();
  const response = await installed;
  if (process.env.ARUVI_TEST_WHISPER_MODE === "corrupt") {
    expect(response.status()).toBe(400);
    expect(await response.text()).toContain("checksum");
    await expect(page.locator("#status")).toContainText("checksum");
    return;
  }
  expect(response.ok()).toBeTruthy();
  const result = await response.json();
  expect(result.downloaded).toBe(process.env.ARUVI_TEST_WHISPER_MODE === "download");
  expect(result.provider).not.toHaveProperty("auth_secret_ref");
  await expect(page.locator("#modelList")).toContainText("whisper-tiny.en");
  const repeated = await request.post(endpoint, { headers, data: { preset: "whisper-tiny-en" } });
  expect(repeated.ok()).toBeTruthy();
  expect((await repeated.json()).model_definition.id).toBe(result.model_definition.id);
  if (process.env.ARUVI_TEST_LOCAL_AUDIO) {
    if (process.env.ARUVI_TEST_WHISPER_MODE === "existing") {
      const card = page.locator("#providerList .tool-card").filter({ hasText: result.provider.name });
      await card.getByText("Manage provider", { exact: true }).click();
      await card.getByLabel(`Edit server model path ${result.provider.name}`).fill("/data/models/fixture/alternative.bin");
      await card.getByRole("button", { name: "Save provider" }).click();
      await expect(page.locator("#status")).toHaveText("Provider saved");
      const providers = await (await request.get("/api/mobile/providers", { headers })).json();
      expect(providers.find((provider) => provider.id === result.provider.id).base_url).toBe("/data/models/fixture/alternative.bin");
    }
    const wav = readFileSync(process.env.ARUVI_TEST_LOCAL_AUDIO);
    const data = { provider_id: result.provider.id, model_name: result.model_definition.name,
      audio_bytes_base64: wav.toString("base64"), mime_type: "audio/wav", locale: "en" };
    const transcription = await request.post("/api/mobile/speech/transcribe", { headers, data, timeout: 120000 });
    expect(transcription.ok(), await transcription.text()).toBeTruthy();
    const text = (await transcription.json()).transcript.toLowerCase();
    expect(text).toMatch(/\bfox\b/); expect(text).toMatch(/\bdog\b/);
    const mcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, timeout: 120000,
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_speech", arguments: { action: "transcribe_audio", arguments: data } } } });
    const mcpResult = (await mcp.json()).result;
    expect(mcpResult.isError).toBeFalsy();
    const mcpText = mcpResult.structuredContent.result.transcript.toLowerCase();
    expect(mcpText).toMatch(/\bfox\b/); expect(mcpText).toMatch(/\bdog\b/);
    let offset = 12, format, pcm;
    while (offset + 8 <= wav.length) {
      const kind = wav.toString("ascii", offset, offset + 4), length = wav.readUInt32LE(offset + 4), start = offset + 8;
      if (kind === "fmt ") format = { codec: wav.readUInt16LE(start), channels: wav.readUInt16LE(start + 2), rate: wav.readUInt32LE(start + 4), bits: wav.readUInt16LE(start + 14) };
      if (kind === "data") { pcm = wav.subarray(start, start + length); break; }
      offset = start + length + (length & 1);
    }
    expect(format).toMatchObject({ codec: 1, channels: 1, bits: 16 });
    expect(pcm?.length).toBeGreaterThan(0);
    const samples = Array.from({ length: pcm.length / 2 }, (_, i) => pcm.readInt16LE(i * 2) / 32768);
    await page.evaluate(({ samples, rate }) => {
      Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: { getUserMedia: async () => ({ getTracks: () => [{ stop() {} }] }) } });
      window.AudioContext = class {
        constructor() { this.sampleRate = rate; this.destination = {}; }
        createMediaStreamSource() { return { connect() {}, disconnect() {} }; }
        createScriptProcessor() { return { connect() { setTimeout(() => this.onaudioprocess({ inputBuffer: { getChannelData: () => Float32Array.from(samples) }, outputBuffer: { getChannelData: () => new Float32Array(1) } }), 10); }, disconnect() {} }; }
        async close() {}
      };
    }, { samples, rate: format.rate });
    await page.getByRole("button", { name: "Voice", exact: true }).click();
    await expect(page.getByLabel("Transcription provider", { exact: true }).locator(`option[value="${result.provider.id}"]`)).toHaveCount(1);
    await page.getByLabel("Transcription provider", { exact: true }).selectOption(result.provider.id);
    await page.getByLabel("Transcription model", { exact: true }).fill(result.model_definition.name);
    await page.getByLabel("Speech locale", { exact: true }).fill("en");
    await page.getByRole("button", { name: "Record", exact: true }).click();
    await page.getByRole("button", { name: "Stop", exact: true }).waitFor();
    await page.waitForTimeout(100);
    await page.getByRole("button", { name: "Stop", exact: true }).click();
    await expect(page.locator("#voiceComposer")).toHaveValue(/fox/i, { timeout: 120000 });
    await expect(page.locator("#voiceComposer")).toHaveValue(/dog/i);
  }
});

test("browser registers a server local speech model and preserves it on repeat", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires an isolated server");
  const data = { provider_name: "Browser local fixture", model_name: "fixture-stt", model_path: "/data/models/fixture/existing.bin" };
  const endpoint = "/api/mobile/models/local-register";
  expect((await request.post(endpoint, { data })).status()).toBe(401);
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  expect((await request.post(endpoint, { headers, data: { ...data, model_path: "/data/models/fixture" } })).status()).toBe(400);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  await page.getByLabel("Local provider name").fill(data.provider_name);
  await page.getByLabel("Local model name").fill(data.model_name);
  await page.getByLabel("Server model path", { exact: true }).fill(data.model_path);
  const created = page.waitForResponse((r) => r.url().endsWith(endpoint) && r.request().method() === "POST");
  await page.getByRole("button", { name: "Register local speech model" }).click();
  const response = await created;
  expect(response.ok()).toBeTruthy();
  const registered = await response.json();
  expect(registered.provider.provider_type).toBe("local_runtime");
  expect(registered.provider).not.toHaveProperty("auth_secret_ref");
  expect(registered.model_definition.capability_tags).toEqual(["speech_to_text", "transcription", "audio", "local_runtime"]);
  await expect(page.locator("#providerList")).toContainText(data.provider_name);
  await expect(page.locator("#modelList")).toContainText(data.model_name);
  const repeat = await request.post(endpoint, { headers, data });
  expect(repeat.ok()).toBeTruthy();
  expect((await repeat.json()).model_definition.id).toBe(registered.model_definition.id);
  let localCard = page.locator("#providerList .tool-card").filter({ hasText: data.provider_name });
  await localCard.getByText("Manage provider", { exact: true }).click();
  await expect(localCard.getByLabel(`Edit server model path ${data.provider_name}`)).toHaveValue(data.model_path);
  await localCard.getByLabel("Provider enabled").uncheck();
  await localCard.getByRole("button", { name: "Save provider" }).click();
  await expect(page.locator("#status")).toHaveText("Provider saved");
  localCard = page.locator("#providerList .tool-card").filter({ hasText: data.provider_name });
  await expect(localCard).toContainText("disabled");
  const providers = await (await request.get("/api/mobile/providers", { headers })).json();
  const local = providers.find((provider) => provider.id === registered.provider.id);
  const localExpected = { name: local.name, base_url: local.base_url, enabled: local.enabled, protocol: local.protocol, completion_profile: local.completion_profile };
  const invalid = await request.post("/api/mobile/providers/update", { headers, data: { id: local.id, expected: localExpected, fields: { ...localExpected, base_url: "/data/models/fixture/missing.bin" } } });
  expect(invalid.status()).toBe(400);
  await localCard.getByText("Manage provider", { exact: true }).click();
  await localCard.getByLabel(`Edit server model path ${data.provider_name}`).fill("/data/models/fixture/alternative.bin");
  await localCard.getByLabel("Provider enabled").check();
  await localCard.getByRole("button", { name: "Save provider" }).click();
  await expect(page.locator("#status")).toHaveText("Provider saved");
  const updatedLocal = (await (await request.get("/api/mobile/providers", { headers })).json()).find((provider) => provider.id === local.id);
  expect(updatedLocal.base_url).toBe("/data/models/fixture/alternative.bin");
  const stale = await request.post("/api/mobile/providers/update", { headers, data: { id: local.id, expected: localExpected, fields: { ...localExpected, name: "stale local edit" } } });
  expect(stale.status()).toBe(409);
  await expect(page.locator("#bindingModel").locator(`option[value="${registered.model_definition.id}"]`)).toHaveCount(0);
  async function agents(action, arguments_) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_agents", arguments: { action, arguments: arguments_ } } } });
    return (await response.json()).result;
  }
  const before = (await agents("list_agent_model_bindings", {})).structuredContent.result.filter((b) => b.agent_id === "coding-agent");
  const rejected = await agents("set_primary_agent_model_binding", { agent_id: "coding-agent", model_id: registered.model_definition.id });
  expect(rejected.isError).toBeTruthy();
  expect(JSON.stringify(rejected.content)).toContain("Local Whisper models cannot");
  const after = (await agents("list_agent_model_bindings", {})).structuredContent.result.filter((b) => b.agent_id === "coding-agent");
  expect(after).toEqual(before);
  expect(before.length).toBeGreaterThan(0);
  const models = await (await request.get("/api/mobile/models", { headers })).json();
  const bound = models.find((model) => model.id === before[0].model_id);
  expect(bound).toBeTruthy();
  const expected = { name: bound.name, provider_id: bound.provider_id, context_window: bound.context_window, notes: bound.notes, enabled: bound.enabled };
  const changed = await request.post("/api/mobile/models/update", { headers, data: { id: bound.id, expected, fields: { ...expected, provider_id: registered.provider.id } } });
  expect(changed.status()).toBe(400);
  expect(await changed.text()).toContain("Bound agent models cannot");
  const mcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` },
    data: { jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "update_provider", arguments: { id: bound.provider_id, provider_type: "local_runtime", base_url: data.model_path } } } } });
  const providerResult = (await mcp.json()).result;
  expect(providerResult.isError).toBeTruthy();
  expect(JSON.stringify(providerResult.content)).toContain("Providers with bound agent models");
  expect((await (await request.get("/api/mobile/models", { headers })).json()).find((model) => model.id === bound.id).provider_id).toBe(bound.provider_id);
  expect((await agents("list_agent_model_bindings", {})).structuredContent.result.filter((b) => b.agent_id === "coding-agent")).toEqual(before);
  const previousChat = await page.locator("#modelInput").inputValue();
  await page.locator("#modelList .tool-card").filter({ hasText: data.model_name }).getByRole("button", { name: "Use for transcription" }).click();
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await expect(page.getByLabel("Transcription provider", { exact: true })).toHaveValue(registered.provider.id);
  await expect(page.getByLabel("Transcription model", { exact: true })).toHaveValue(data.model_name);
  expect(await page.locator("#modelInput").inputValue()).toBe(previousChat);
  await page.reload();
  await expect(page.getByLabel("Transcription provider", { exact: true })).toHaveValue(registered.provider.id);
  await expect(page.getByLabel("Transcription model", { exact: true })).toHaveValue(data.model_name);
});

test("MCP managed local model install confines paths and reuses the completed file", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires an isolated server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  async function call(args) {
    const response = await request.post("/api/mcp", { headers, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "install_managed_local_model", arguments: args } } } });
    return (await response.json()).result;
  }
  const args = { provider_name: "Managed fixture", model_name: "fixture", file_name: "fixture.bin", download_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/local-model.bin") };
  expect((await call({ ...args, file_name: "../escape.bin" })).isError).toBeTruthy();
  const first = await call(args);
  expect(first.isError).toBeFalsy();
  expect(first.structuredContent.result.downloaded).toBe(true);
  expect(first.structuredContent.result.provider.provider_type).toBe("local_runtime");
  const second = await call(args);
  expect(second.isError).toBeFalsy();
  expect(second.structuredContent.result.downloaded).toBe(false);
  expect(second.structuredContent.result.provider.id).toBe(first.structuredContent.result.provider.id);
});

test("MCP transport errors omit the provider URL path", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires an isolated server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  async function call(action, arguments_) {
    const response = await request.post("/api/mcp", { headers, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_models", arguments: { action, arguments: arguments_ } } } });
    return (await response.json()).result;
  }
  const created = await call("create_provider", { name: "Unreachable provider", base_url: "http://127.0.0.1:1/sensitive-proxy-path" });
  expect(created.isError).toBeFalsy();
  const provider = created.structuredContent.result;
  const failed = await call("run_model_chat_completion", { provider_id: provider.id, model: "fixture", messages: [{ role: "user", content: "hello" }] });
  expect(failed.isError).toBeTruthy();
  expect(failed.structuredContent.provider_transport_kind).toBe("connect");
  expect(JSON.stringify(failed.content)).toContain("Request failed");
  expect(JSON.stringify(failed.content)).not.toContain("sensitive-proxy-path");
  const stream = await request.post("/api/mobile/chat/stream", { headers: { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` }, data: { provider_id: provider.id, model_name: "fixture", messages: [{ role: "user", content: "hello" }] } });
  const error = JSON.parse((await stream.text()).trim());
  expect(error).toMatchObject({ type: "error", provider_transport_kind: "connect" });
  expect(JSON.stringify(error)).not.toContain("sensitive-proxy-path");
  const mobileHeaders = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const buffered = await request.post("/api/mobile/chat/completions", { headers: mobileHeaders, data: { provider_id: provider.id, model_name: "fixture", messages: [{ role: "user", content: "hello" }] } });
  expect(buffered.status()).toBe(400);
  expect(buffered.headers()["x-aruvi-provider-transport-kind"]).toBe("connect");
  expect(await buffered.text()).not.toContain("sensitive-proxy-path");
  const repoCall = async (action, arguments_) => (await (await request.post("/api/mcp", { headers, data: { jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: "aruvi_repositories", arguments: { action, arguments: arguments_ } } } })).json()).result.structuredContent.result;
  const repository = await repoCall("register_repository", { name: "Transport error fixture", local_path: "/repositories/planner-active-fixture" });
  const sha = await repoCall("get_repository_file_sha256", { repository_id: repository.id, relative_path: "README.md" });
  const copilot = { repository_id: repository.id, relative_path: "README.md", expected_sha256: sha.sha256, provider_id: provider.id, model_name: "fixture", question: "Explain" };
  const mobileCopilot = await request.post("/api/mobile/repository-file/copilot", { headers: mobileHeaders, data: copilot });
  expect(mobileCopilot.status()).toBe(400);
  expect(mobileCopilot.headers()["x-aruvi-provider-transport-kind"]).toBe("connect");
  expect(await mobileCopilot.text()).not.toContain("sensitive-proxy-path");
  const mcpCopilot = await call("run_file_copilot", copilot);
  expect(mcpCopilot.isError).toBeTruthy();
  expect(mcpCopilot.structuredContent.provider_transport_kind).toBe("connect");
  expect(JSON.stringify(mcpCopilot)).not.toContain("sensitive-proxy-path");
  const invalid = await request.post("/api/mobile/repository-file/copilot", { headers: mobileHeaders, data: { ...copilot, question: "" } });
  expect(invalid.status()).toBe(400);
  expect(invalid.headers()["x-aruvi-provider-transport-kind"]).toBeUndefined();
});

test("reasoning provider persists through browser and MCP and sends the right request fields", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const mcpHeaders = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  const baseUrl = process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/reasoning/v1");
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  await page.getByLabel("Provider name", { exact: true }).fill("Reasoning fixture");
  await page.locator("#providerProtocol").selectOption("openai_reasoning");
  await page.getByLabel("API base URL").fill(baseUrl);
  const created = page.waitForResponse((response) => response.url().endsWith("/api/mobile/providers") && response.request().method() === "POST");
  await page.getByRole("button", { name: "Add provider", exact: true }).click();
  const response = await created;
  expect(response.ok()).toBeTruthy();
  const provider = await response.json();
  expect(provider.completion_profile).toBe("openai_reasoning");
  const card = page.locator("#providerList .tool-card").filter({ hasText: "Reasoning fixture" });
  await card.getByText("Manage provider", { exact: true }).click();
  await expect(card.getByLabel("Edit provider protocol Reasoning fixture")).toHaveValue("openai_reasoning");
  const saved = page.waitForResponse((r) => r.url().endsWith("/api/mobile/providers/update"));
  await card.getByRole("button", { name: "Save provider" }).click();
  expect((await saved).ok()).toBeTruthy();
  const expected = { name: provider.name, base_url: baseUrl, enabled: true, protocol: "openai_compatible", completion_profile: "standard" };
  const stale = await request.post("/api/mobile/providers/update", { headers, data: { id: provider.id, expected, fields: expected } });
  expect(stale.status()).toBe(409);
  const messages = [{ role: "user", content: "hello" }];
  const body = { provider_id: provider.id, model_name: "fixture", messages, max_tokens: 80, temperature: 0.5 };
  const ordinary = await request.post("/api/mobile/chat/completions", { headers, data: body });
  expect(ordinary.ok()).toBeTruthy();
  expect(JSON.stringify(await ordinary.json())).toContain("Reasoning fixture");
  const stream = await request.post("/api/mobile/chat/stream", { headers, data: body });
  expect(stream.ok()).toBeTruthy();
  expect(await stream.text()).toContain("Reasoning fixture");
  const mcp = await request.post("/api/mcp", { headers: mcpHeaders, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "run_model_chat_completion", arguments: { provider_id: provider.id, model: "fixture", messages, max_tokens: 80, temperature: 0.5 } } } } });
  const result = (await mcp.json()).result;
  expect(result.isError).toBeFalsy();
  expect(JSON.stringify(result.structuredContent)).toContain("Reasoning fixture");
  async function mcpCall(action, args) {
    const response = await request.post("/api/mcp", { headers: mcpHeaders, data: { jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: "aruvi_models", arguments: { action, arguments: args } } } });
    return (await response.json()).result;
  }
  const mcpCreated = await mcpCall("create_provider", { name: "MCP reasoning fixture", base_url: baseUrl, completion_profile: "openai_reasoning" });
  expect(mcpCreated.isError).toBeFalsy();
  const mcpProvider = mcpCreated.structuredContent.result;
  expect(mcpProvider.completion_profile).toBe("openai_reasoning");
  const mcpRenamed = await mcpCall("update_provider", { id: mcpProvider.id, name: "MCP reasoning renamed" });
  expect(mcpRenamed.structuredContent.result.completion_profile).toBe("openai_reasoning");
  const incompatible = await mcpCall("update_provider", { id: mcpProvider.id, protocol: "anthropic" });
  expect(incompatible.isError).toBeTruthy();
});

test("browser chat selects a model independently and handles unavailable selections", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function post(url, data) { const response = await request.post(url, { headers, data }); expect(response.ok()).toBeTruthy(); return response.json(); }
  const first = await post("/api/mobile/providers", { name: "Chat connection provider", base_url: process.env.ARUVI_TEST_MODEL_URL });
  const second = await post("/api/mobile/providers", { name: "Chat selected provider", base_url: process.env.ARUVI_TEST_MODEL_URL });
  await post("/api/mobile/models", { provider_id: first.id, name: "connection-chat-fixture" });
  const selectedModel = await post("/api/mobile/models", { provider_id: second.id, name: "selected-chat-fixture" });
  await post("/api/mobile/models", { provider_id: second.id, name: "deepseek-voice-synthesis" });
  const sent = [];
  page.on("request", (r) => { if (r.method() === "POST" && r.url().endsWith("/api/mobile/chat/completions")) sent.push(r.postDataJSON()); });
  async function setEnabled(enabled) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "update_provider", arguments: { id: second.id, enabled } } } } });
    expect((await response.json()).result.isError).not.toBeTruthy();
  }
  async function setModelEnabled(enabled) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "update_model_definition", arguments: { id: selectedModel.id, enabled } } } } });
    expect((await response.json()).result.isError).not.toBeTruthy();
  }
  await page.goto("/remote"); await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#providerInput").fill(first.id); await page.locator("#modelInput").fill("connection-chat-fixture");
  await page.locator("#saveButton").click(); await page.getByRole("button", { name: "Chat", exact: true }).click();
  await page.getByText("Chat settings", { exact: true }).click();
  const select = page.locator("#chatModel"), value = JSON.stringify([second.id, "selected-chat-fixture", selectedModel.id]);
  await expect(select.locator("option", { hasText: "Chat selected provider · selected-chat-fixture" })).toHaveCount(1);
  await expect(select.locator("option", { hasText: "deepseek-voice-synthesis" })).toHaveCount(0);
  await select.selectOption(value); await page.locator("#chatComposer").fill("selected provider question"); await page.locator("#chatSendButton").click();
  await expect(page.locator("#status")).toHaveText("Connected");
  expect(sent[0]).toMatchObject({ provider_id: second.id, model_name: "selected-chat-fixture", model_definition_id: selectedModel.id });
  await expect(page.locator("#providerInput")).toHaveValue(first.id); await expect(page.locator("#modelInput")).toHaveValue("connection-chat-fixture");
  await setModelEnabled(false);
  const statsUrl = process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/chat/stats");
  const beforeStale = (await (await request.get(statsUrl)).json()).requests;
  for (const streaming of [false, true]) {
    await page.getByLabel("Stream response").setChecked(streaming);
    await page.locator("#chatComposer").fill("stale registered model draft"); await page.locator("#chatSendButton").click();
    await expect(page.locator("#status")).toContainText("unavailable");
    await expect(page.locator("#chatComposer")).toHaveValue("stale registered model draft");
  }
  expect((await (await request.get(statsUrl)).json()).requests).toBe(beforeStale);
  expect(sent).toHaveLength(2);
  await page.getByLabel("Stream response").uncheck(); await setModelEnabled(true);
  await setEnabled(false); await page.locator("#refreshChatModels").click();
  await expect(page.locator("#chatModelStatus")).toContainText("unavailable"); await expect(select).toHaveValue(value);
  await page.locator("#chatComposer").fill("preserved draft"); await page.locator("#chatSendButton").click();
  await expect(page.locator("#status")).toContainText("unavailable"); expect(sent).toHaveLength(2);
  await expect(page.locator("#chatComposer")).toHaveValue("preserved draft");
  await setEnabled(true); await page.locator("#refreshChatModels").click();
  await expect(page.locator("#chatModelStatus")).toContainText("does not change Connection"); await expect(select).toHaveValue(value);
  await page.locator("#chatSendButton").click(); await expect(page.locator("#status")).toHaveText("Connected");
  expect(sent[2]).toMatchObject({ provider_id: second.id, model_name: "selected-chat-fixture", model_definition_id: selectedModel.id });
  await page.route("**/api/mobile/providers", (route) => route.abort());
  await page.locator("#refreshChatModels").click();
  await expect(page.locator("#chatModelStatus")).toContainText("Could not refresh");
  await page.locator("#chatComposer").fill("draft after refresh failure"); await page.locator("#chatSendButton").click();
  await expect(page.locator("#status")).toContainText("unavailable"); expect(sent).toHaveLength(3);
  await expect(page.locator("#chatComposer")).toHaveValue("draft after refresh failure");
  await page.unroute("**/api/mobile/providers"); await page.locator("#refreshChatModels").click();
  await expect(page.locator("#chatModelStatus")).toContainText("does not change Connection");
  await select.selectOption(""); await page.locator("#chatComposer").fill("connection provider question"); await page.locator("#chatSendButton").click();
  await expect(page.locator("#status")).toHaveText("Connected"); expect(sent[3]).toMatchObject({ provider_id: first.id, model_name: "connection-chat-fixture" });
});

test("browser chat applies settings and clears its conversation", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Chat settings fixture", base_url: process.env.ARUVI_TEST_MODEL_URL } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json(), sent = [];
  await page.addInitScript(() => {
    window.fixtureSpokenChat = [];
    window.SpeechSynthesisUtterance = class { constructor(text) { this.text = text; } };
    Object.defineProperty(window, "speechSynthesis", { configurable: true, value: { cancel() {}, speak(utterance) { window.fixtureSpokenChat.push(utterance.text); } } });
  });
  page.on("request", (r) => { if (r.method() === "POST" && /\/api\/mobile\/chat\/(completions|stream)$/.test(r.url())) sent.push(r.postDataJSON()); });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#providerInput").fill(provider.id); await page.locator("#modelInput").fill("browser-test-model");
  await page.locator("#saveButton").click(); await page.getByRole("button", { name: "Chat", exact: true }).click();
  await page.getByText("Chat settings", { exact: true }).click();
  await page.locator("#chatSystemPrompt").fill("Answer in a short fixture format.");
  await page.locator("#chatTemperature").fill("0.3"); await page.locator("#chatMaxTokens").fill("0");
  await page.locator("#chatComposer").fill("first chat question"); await page.locator("#chatSendButton").click();
  await expect(page.locator("#status")).toContainText("positive whole-number token limit");
  expect(sent).toHaveLength(0); await expect(page.locator("#chatComposer")).toHaveValue("first chat question");
  await page.locator("#chatMaxTokens").fill("128"); await page.locator("#chatSendButton").click();
  await expect(page.locator("#status")).toHaveText("Connected");
  expect(sent[0]).toMatchObject({ provider_id: provider.id, model_name: "browser-test-model", temperature: 0.3, max_tokens: 128,
    messages: [{ role: "system", content: "Answer in a short fixture format." }, { role: "user", content: "first chat question" }] });
  expect(await page.evaluate(() => window.fixtureSpokenChat)).toEqual([]);
  await page.getByLabel("Speak chat replies on this device").check();
  await page.getByLabel("Stream response").check(); await page.locator("#chatComposer").fill("stream success"); await page.locator("#chatSendButton").click();
  await expect(page.locator("#chatClearButton")).toBeDisabled();
  await page.locator("#chatComposer").fill("do not send while busy"); await page.locator("#chatComposer").press("Control+Enter");
  expect(sent).toHaveLength(2); await expect(page.locator("#status")).toHaveText("Connected");
  expect(sent[1].temperature).toBe(0.3); expect(sent[1].max_tokens).toBe(128); expect(sent[1].messages).toHaveLength(4);
  expect(await page.evaluate(() => window.fixtureSpokenChat)).toEqual(["First second"]);
  await page.locator("#chatComposer").fill("stream failure"); await page.locator("#chatSendButton").click();
  await expect(page.locator("#status")).toContainText("truncated");
  expect(await page.evaluate(() => window.fixtureSpokenChat)).toEqual(["First second"]);
  await expect(page.locator("#chatConversation")).toContainText("Response incomplete");
  await page.locator("#chatComposer").fill("unsent draft"); await page.locator("#chatClearButton").click();
  await expect(page.locator("#chatConversation .bubble")).toHaveCount(0);
  await expect(page.locator("#chatComposer")).toHaveValue("unsent draft");
  await page.getByLabel("Stream response").uncheck(); await page.locator("#chatSendButton").click();
  await expect(page.locator("#status")).toHaveText("Connected");
  expect(sent[3].messages).toEqual([{ role: "system", content: "Answer in a short fixture format." }, { role: "user", content: "unsent draft" }]);
  await page.setViewportSize({ width: 390, height: 844 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBeTruthy();
});

test("browser chat retains earlier turns and uses the desktop default prompt", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Chat history fixture", base_url: process.env.ARUVI_TEST_MODEL_URL } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json(), sent = [];
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1" || process.env.ARUVI_TEST_CHAT_HISTORY_HTML_SOURCE === "1") {
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: sourceRemoteHtml() }));
  }
  page.on("request", (r) => { if (r.method() === "POST" && r.url().endsWith("/api/mobile/chat/completions")) sent.push(r.postDataJSON()); });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#providerInput").fill(provider.id); await page.locator("#modelInput").fill("browser-test-model");
  await page.locator("#saveButton").click(); await page.getByRole("button", { name: "Chat", exact: true }).click();
  for (let i = 0; i < 12; i++) {
    await page.locator("#chatComposer").fill(`history turn ${i}`); await page.locator("#chatSendButton").click();
    await expect(page.locator("#status")).toHaveText("Connected");
  }
  expect(sent).toHaveLength(12);
  expect(sent[11].messages).toHaveLength(24);
  expect(sent[11].max_tokens).toBe(2048);
  expect(sent[11].messages[0]).toEqual({ role: "system", content: "Always reply in English unless the user explicitly asks for another language." });
  expect(sent[11].messages[1]).toEqual({ role: "user", content: "history turn 0" });
  expect(sent[11].messages[23]).toEqual({ role: "user", content: "history turn 11" });
});

test("browser chat streams, reports errors, and can stop", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Streaming fixture", base_url: process.env.ARUVI_TEST_MODEL_URL } });
  const provider = await created.json();
  const body = { provider_id: provider.id, model_name: "browser-test-model", messages: [{ role: "user", content: "hello" }] };
  expect((await request.post("/api/mobile/chat/stream", { data: body })).status()).toBe(401);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#providerInput").fill(provider.id);
  await page.locator("#modelInput").fill("browser-test-model");
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await page.getByLabel("Stream response").check();
  async function send(text) { await page.locator("#chatComposer").fill(text); await page.locator("#chatSendButton").click(); }
  await send("stream success");
  await expect(page.locator("#chatConversation .assistant").last()).toHaveText("First ");
  await expect(page.locator("#chatConversation .assistant").last()).toHaveText("First second");
  await expect(page.locator("#status")).toHaveText("Connected");
  await send("stream full message");
  await expect(page.locator("#chatConversation .assistant").last()).toHaveText("First second");
  await expect(page.locator("#status")).toHaveText("Connected");
  await send("stream conflicting message");
  await expect(page.locator("#chatConversation .assistant").last()).toContainText("full message conflicts");
  await expect(page.locator("#status")).toContainText("full message conflicts");
  await send("stream failure");
  await expect(page.locator("#chatConversation")).toContainText("Response incomplete");
  await expect(page.locator("#status")).toContainText("truncated");
  await send("stream malformed");
  await expect(page.locator("#chatConversation .assistant").last()).toContainText("Invalid model content");
  await expect(page.locator("#status")).toContainText("Invalid model content");
  await send("stream message tool");
  await expect(page.locator("#chatConversation .assistant").last()).toContainText("tool-use responses are not supported");
  await expect(page.locator("#status")).toContainText("tool-use responses are not supported");
  const statsUrl = process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/stream/stats");
  const beforeStop = (await (await request.get(statsUrl)).json()).disconnects;
  await send("stream cancel");
  await expect(page.locator("#chatConversation .assistant").last()).toHaveText("First ");
  await page.getByRole("button", { name: "Stop", exact: true }).click();
  await expect(page.locator("#status")).toHaveText("Stream stopped");
  await expect.poll(async () => (await (await request.get(statsUrl)).json()).disconnects).toBeGreaterThan(beforeStop);
  await expect.poll(async () => {
    const calls = await (await request.get("/api/mobile/model-calls?limit=100", { headers })).json();
    return calls.filter((call) => call.provider_id === provider.id && call.source_kind === "mobile_chat").map((call) => call.status).sort();
  }).toEqual(["completed", "completed", "failed", "failed", "failed", "failed", "failed"]);
});

test("browser streams Anthropic text and preserves errors and usage", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Anthropic streaming fixture", protocol: "anthropic", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/anthropic/v1"), api_key: "synthetic-anthropic-key" } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json();
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#providerInput").fill(provider.id);
  await page.locator("#modelInput").fill("claude-fixture");
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await page.getByLabel("Stream response").check();
  await page.locator("#chatComposer").fill("stream success");
  await page.locator("#chatSendButton").click();
  await expect(page.locator("#chatConversation .assistant").last()).toHaveText("Claude ");
  await expect(page.locator("#chatConversation .assistant").last()).toHaveText("Claude fixture");
  await expect(page.locator("#status")).toHaveText("Connected");
  await page.locator("#chatComposer").fill("stream failure");
  await page.locator("#chatSendButton").click();
  await expect(page.locator("#chatConversation")).toContainText("Response incomplete");
  await expect(page.locator("#status")).toContainText("token limit");
  await page.locator("#chatComposer").fill("stream malformed");
  await page.locator("#chatSendButton").click();
  await expect(page.locator("#status")).toContainText("Invalid Anthropic message delta");
  await page.locator("#chatComposer").fill("embedded stream error");
  await page.locator("#chatSendButton").click();
  await expect(page.locator("#status")).toContainText("Anthropic stream returned an error");
  await expect(page.locator("#status")).not.toContainText("private-anthropic-fixture");
  await expect(page.locator("#chatConversation .assistant").nth(-2)).toContainText("Response incomplete");
  await expect(page.locator("#chatConversation .assistant").last()).toContainText("Anthropic stream returned an error");
  await page.locator("#chatComposer").fill("initial content");
  await page.locator("#chatSendButton").click();
  await expect(page.locator("#status")).toContainText("initial message contains unsupported content");
  await expect(page.locator("#chatConversation .assistant").last()).toContainText("initial message contains unsupported content");
  const calls = (await (await request.get("/api/mobile/model-calls?limit=100", { headers })).json()).filter((call) => call.provider_id === provider.id);
  expect(calls.map((call) => call.status).sort()).toEqual(["completed", "failed", "failed", "failed", "failed"]);
  expect(calls.find((call) => call.status === "completed")).toMatchObject({ token_count_input: 17, token_count_output: 3 });
});

test("web and MCP reject partial mixed provider content", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  for (const [protocol, prefix] of [["openai_compatible", "malformed"], ["anthropic", "anthropic-malformed"]]) {
    const created = await request.post("/api/mobile/providers", { headers, data: { name: `Malformed ${protocol}`, protocol, base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, `/${prefix}/v1`), api_key: "synthetic-key" } });
    expect(created.ok()).toBeTruthy();
    const provider = await created.json();
    const messages = [{ role: "user", content: "hello" }];
    const web = await request.post("/api/mobile/chat/completions", { headers, data: { provider_id: provider.id, model_name: "fixture", messages } });
    expect(web.status()).toBe(400);
    expect(await web.text()).toContain("unsupported or invalid");
    const mcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "run_model_chat_completion", arguments: { provider_id: provider.id, model: "fixture", messages } } } } });
    const result = (await mcp.json()).result;
    expect(result.isError).toBeTruthy();
    expect(JSON.stringify(result.content)).toContain("unsupported or invalid");
  }
});

test("web and MCP report empty buffered completions as errors", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Empty completion fixture", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/empty/v1") } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json(), messages = [{ role: "user", content: "hello" }];
  const web = await request.post("/api/mobile/chat/completions", { headers, data: { provider_id: provider.id, model_name: "fixture", messages } });
  expect(web.status()).toBe(400);
  expect(await web.text()).toContain("no text");
  const mcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "run_model_chat_completion", arguments: { provider_id: provider.id, model: "fixture", messages } } } } });
  const result = (await mcp.json()).result;
  expect(result.isError).toBeTruthy();
  expect(JSON.stringify(result.content)).toContain("no text");
});

test("MCP preserves upstream provider HTTP status without provider body", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Rate limit fixture", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/rate-limit/v1") } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json(), messages = [{ role: "user", content: "hello" }];
  const web = await request.post("/api/mobile/chat/completions", { headers, data: { provider_id: provider.id, model_name: "fixture", messages } });
  expect(web.status()).toBe(400);
  expect(web.headers()["x-aruvi-provider-http-status"]).toBe("429");
  expect(await web.text()).not.toContain("synthetic-provider-private-body");
  const mcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_models", arguments: { action: "run_model_chat_completion", arguments: { provider_id: provider.id, model: "fixture", messages } } } } });
  const result = (await mcp.json()).result;
  expect(result.isError).toBeTruthy();
  expect(result.structuredContent.provider_http_status).toBe(429);
  expect(JSON.stringify(result)).not.toContain("synthetic-provider-private-body");
  const mcpHeaders = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  const call = async (name, action, arguments_) => (await (await request.post("/api/mcp", { headers: mcpHeaders, data: { jsonrpc: "2.0", id: 3, method: "tools/call", params: { name, arguments: { action, arguments: arguments_ } } } })).json()).result;
  const repository = (await call("aruvi_repositories", "register_repository", { name: "Rate limit fixture", local_path: "/repositories/planner-active-fixture" })).structuredContent.result;
  const sha = (await call("aruvi_repositories", "get_repository_file_sha256", { repository_id: repository.id, relative_path: "README.md" })).structuredContent.result.sha256;
  const copilot = { repository_id: repository.id, relative_path: "README.md", expected_sha256: sha, provider_id: provider.id, model_name: "fixture", question: "Explain" };
  const mobileCopilot = await request.post("/api/mobile/repository-file/copilot", { headers, data: copilot });
  expect(mobileCopilot.status()).toBe(400);
  expect(mobileCopilot.headers()["x-aruvi-provider-http-status"]).toBe("429");
  expect(await mobileCopilot.text()).not.toContain("synthetic-provider-private-body");
  const mcpCopilot = await call("aruvi_models", "run_file_copilot", copilot);
  expect(mcpCopilot.isError).toBeTruthy();
  expect(mcpCopilot.structuredContent.provider_http_status).toBe(429);
  expect(JSON.stringify(mcpCopilot)).not.toContain("synthetic-provider-private-body");
  const streamed = await request.post("/api/mobile/chat/stream", { headers, data: { provider_id: provider.id, model_name: "fixture", messages } });
  expect(streamed.status()).toBe(200);
  const streamError = JSON.parse((await streamed.text()).trim());
  expect(streamError.type).toBe("error");
  expect(streamError.provider_http_status).toBe(429);
  expect(JSON.stringify(streamError)).not.toContain("synthetic-provider-private-body");
  for (const [action, args] of [
    ["transcribe_audio", { provider_id: provider.id, model_name: "whisper-1", audio_bytes_base64: "AA==", mime_type: "audio/wav" }],
    ["generate_speech", { provider_id: provider.id, model: "fixture", text: "hello" }],
  ]) {
    const speech = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: "aruvi_speech", arguments: { action, arguments: args } } } });
    const speechResult = (await speech.json()).result;
    expect(speechResult.isError).toBeTruthy();
    expect(speechResult.structuredContent.provider_http_status).toBe(429);
    expect(JSON.stringify(speechResult)).not.toContain("synthetic-provider-private-body");
  }
});

test("browser voice can send a scoped transcript to the planner", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const provider = await (await request.post("/api/mobile/providers", { headers, data: { name: "Planner voice fixture", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/planner-voice/v1") } })).json();
  const model = await request.post("/api/mobile/models", { headers, data: { provider_id: provider.id, name: "browser-test-model" } });
  expect(model.ok()).toBeTruthy();
  const product = await (await request.post("/api/mobile/products", { headers, data: { name: "Planner voice scope" } })).json();
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#providerInput").fill(provider.id);
  await page.locator("#modelInput").fill("browser-test-model");
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Planner", exact: true }).click();
  await expect(page.locator("#plannerProductSelect")).toBeEnabled();
  await page.locator("#plannerProductSelect").selectOption(product.id);
  await page.locator("#composer").fill("Add inventory and stock tracking");
  await page.locator("#sendButton").click();
  const stock = page.locator("#draftTree button").filter({ hasText: "Stock" });
  await expect(stock).toBeVisible();
  await stock.click();
  const selectedNode = await page.evaluate(() => localStorage.getItem("aruvi.remote.selected_node"));
  expect(selectedNode).toBeTruthy();
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.getByLabel("Send transcript to").selectOption("planner");
  await page.locator("#voiceComposer").fill("Show draft.");
  const submitted = page.waitForResponse((response) => response.url().endsWith("/voice-turn"));
  await page.locator("#voiceSendButton").click();
  const response = await submitted;
  expect(response.status()).toBe(200);
  expect(response.request().postDataJSON()).toMatchObject({ user_input: "Show draft.", product_id: product.id, selected_draft_node_id: selectedNode });
  const draftResponse = await response.json();
  expect(draftResponse.selected_draft_node_id).toBe(selectedNode);
  expect(draftResponse.view_hint).toBe("draft");
  await expect(stock).toBeVisible();
  await expect(page.locator("#voiceConversation")).toContainText("Stock");
  await expect(page.locator("#voiceMeta")).toHaveText("Planner reply ready.");
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.locator("#voiceComposer").fill("Show trace.");
  const traceResponse = page.waitForResponse((response) => response.url().endsWith("/voice-turn"));
  await page.locator("#voiceSendButton").click();
  expect((await (await traceResponse).json()).view_hint).toBe("trace");
  await expect(page.locator("#plannerTrace")).toHaveAttribute("open", "");
  await expect(page.locator("#plannerTraceContent")).not.toHaveText("No planner trace yet.");
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.locator("#voiceComposer").fill("Back to chat.");
  const chatResponse = page.waitForResponse((response) => response.url().endsWith("/voice-turn"));
  await page.locator("#voiceSendButton").click();
  expect((await (await chatResponse).json()).view_hint).toBe("conversation");
  await expect(page.locator("#conversation")).toBeVisible();
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.locator("#voiceComposer").fill("Collapse all.");
  const collapseResponse = page.waitForResponse((response) => response.url().endsWith("/voice-turn"));
  await page.locator("#voiceSendButton").click();
  const collapsed = await (await collapseResponse).json();
  expect(collapsed.view_hint).toBe("collapse_draft");
  expect(collapsed.selected_draft_node_id).toBe(selectedNode);
  await expect(stock).toHaveCount(0);
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.locator("#voiceComposer").fill("Select stock");
  const selectResponse = page.waitForResponse((response) => response.url().endsWith("/voice-turn"));
  await page.locator("#voiceSendButton").click();
  const selected = await (await selectResponse).json();
  expect(selected.view_hint).toBe("draft");
  expect(selected.selected_draft_node_id).toBe(selectedNode);
  await expect(stock).toBeVisible();
  for (const [command, hint, visible] of [["Collapse inventory", "collapse_node", false], ["Expand inventory", "expand_node", true]]) {
    await page.getByRole("button", { name: "Voice", exact: true }).click();
    await page.locator("#voiceComposer").fill(command);
    const result = page.waitForResponse((response) => response.url().endsWith("/voice-turn"));
    await page.locator("#voiceSendButton").click();
    const view = await (await result).json();
    expect(view.view_hint).toBe(hint);
    expect(view.view_node_id).toBeTruthy();
    expect(view.selected_draft_node_id).toBe(selectedNode);
    if (visible) await expect(stock).toBeVisible(); else await expect(stock).toHaveCount(0);
  }
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.locator("#voiceComposer").fill("Open all branches.");
  const expandResponse = page.waitForResponse((response) => response.url().endsWith("/voice-turn"));
  await page.locator("#voiceSendButton").click();
  expect((await (await expandResponse).json()).view_hint).toBe("expand_draft");
  await expect(stock).toBeVisible();
  await page.locator("#collapseDraftButton").click();
  await expect(stock).toHaveCount(0);
  await page.locator("#expandDraftButton").click();
  await expect(stock).toBeVisible();
});

test("unsent planner, chat and voice drafts warn before reload", async ({ page }) => {
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  await page.goto("/remote");
  const preventsUnload = () => page.evaluate(() => {
    const event = new Event("beforeunload", { cancelable: true });
    window.dispatchEvent(event);
    return event.defaultPrevented;
  });
  expect(await preventsUnload()).toBe(false);
  for (const [tab, selector] of [["Planner", "#composer"], ["Chat", "#chatComposer"], ["Voice", "#voiceComposer"]]) {
    await page.getByRole("button", { name: tab, exact: true }).click();
    await page.locator(selector).fill("Unsent " + tab + " draft");
    expect(await preventsUnload()).toBe(true);
    await page.locator(selector).fill("");
    expect(await preventsUnload()).toBe(false);
  }
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await page.locator("#chatComposer").fill("Unsent transcript");
  const dialogPromise = page.waitForEvent("dialog");
  const reload = page.reload({ timeout: 5000 }).catch(() => null);
  const dialog = await dialogPromise;
  expect(dialog.type()).toBe("beforeunload");
  await dialog.dismiss();
  await reload;
  await expect(page.locator("#chatComposer")).toHaveValue("Unsent transcript");
  await page.locator("#chatComposer").fill("");
  await page.reload();
  expect(await preventsUnload()).toBe(false);
});

test("voice preserves failed messages without overwriting a newer draft", async ({ page }) => {
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  let release, requestStarted;
  const started = new Promise((resolve) => { requestStarted = resolve; });
  const pending = new Promise((resolve) => { release = resolve; });
  let count = 0;
  await page.route("**/api/mobile/chat/completions", async (route) => {
    if (++count === 2) { requestStarted(); await pending; }
    await route.fulfill({ status: 503, contentType: "application/json", body: JSON.stringify({ error: "Fixture provider unavailable" }) });
  });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill("voice-error-fixture");
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  const composer = page.locator("#voiceComposer");
  await composer.fill("A transcript to retry");
  await page.getByRole("button", { name: "Submit", exact: true }).click();
  await expect(composer).toHaveValue("A transcript to retry");
  await expect(page.locator("#status")).toHaveClass(/error/);
  await composer.fill("An earlier transcript");
  await page.getByRole("button", { name: "Submit", exact: true }).click();
  try {
    await started;
    await composer.fill("A newer draft");
  } finally { release(); }
  await expect(page.getByRole("button", { name: "Submit", exact: true })).toBeEnabled();
  await expect(page.locator("#status")).toHaveClass(/error/);
  await expect(composer).toHaveValue("A newer draft");
  expect(count).toBe(2);
});

test("voice records, reviews, and sends a transcribed message", async ({ page, request }) => {
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Voice fixture", base_url: process.env.ARUVI_TEST_MODEL_URL } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json();
  const speechModel = await request.post("/api/mobile/models", { headers, data: { provider_id: provider.id, name: "synthetic-stt-model", capability_tags: ["transcription"] } });
  expect(speechModel.ok()).toBeTruthy();
  const clearModelSetting = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_settings", arguments: { action: "set_setting", arguments: { key: "speech.transcription_model_name", value: "" } } } } });
  expect((await clearModelSetting.json()).result.isError).not.toBeTruthy();
  expect((await request.post("/api/mobile/speech/transcribe", { data: { audio_bytes_base64: "", mime_type: "audio/wav" } })).status()).toBe(401);
  const emptyAudio = { provider_id: provider.id, model_name: "synthetic-stt-model", audio_bytes_base64: "", mime_type: "audio/wav" };
  const invalid = await request.post("/api/mobile/speech/transcribe", { headers, data: emptyAudio });
  expect(invalid.status()).toBe(400);
  expect(await invalid.text()).toContain("nonempty audio");
  const invalidMcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_speech", arguments: { action: "transcribe_audio", arguments: emptyAudio } } } });
  const invalidMcpResult = (await invalidMcp.json()).result;
  expect(invalidMcpResult.isError).toBeTruthy();
  expect(JSON.stringify(invalidMcpResult.content)).toContain("nonempty audio");
  await page.addInitScript(() => {
    window.fixtureTracksStopped = 0;
    Object.defineProperty(navigator, "mediaDevices", { value: { getUserMedia: async () => ({ getTracks: () => [{ stop() { window.fixtureTracksStopped++; } }] }) } });
    window.AudioContext = class {
      constructor() { this.sampleRate = 16000; this.destination = {}; }
      createMediaStreamSource() { return { connect() {}, disconnect() {} }; }
      createScriptProcessor() {
        return { connect() { setTimeout(() => this.onaudioprocess({ inputBuffer: { getChannelData: () => new Float32Array([0, 0.5, -0.5]) }, outputBuffer: { getChannelData: () => new Float32Array(3) } }), 10); }, disconnect() {} };
      }
      async close() {}
    };
  });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#providerInput").fill(provider.id);
  await page.locator("#modelInput").fill("browser-test-model");
  await page.locator("#saveButton").click();
  expect((await request.get("/api/mobile/speech-defaults")).status()).toBe(401);
  const defaultsLoaded = page.waitForResponse((response) => response.url().endsWith("/api/mobile/speech-defaults") && response.request().method() === "GET");
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await defaultsLoaded;
  await page.getByLabel("Default transcription provider").selectOption(provider.id);
  await page.getByLabel("Default transcription model").fill("");
  await page.getByLabel("Default speech locale").fill("en-US");
  await page.getByRole("button", { name: "Save speech defaults" }).click();
  await expect(page.locator("#status")).toHaveText("Speech defaults saved");
  const concurrentLocale = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_settings", arguments: { action: "set_setting", arguments: { key: "speech.locale", value: "en-GB" } } } } });
  expect((await concurrentLocale.json()).result.isError).not.toBeTruthy();
  await page.getByLabel("Default transcription model").fill("unsaved-model");
  const stale = page.waitForResponse((response) => response.url().endsWith("/api/mobile/speech-defaults") && response.request().method() === "POST");
  await page.getByRole("button", { name: "Save speech defaults" }).click();
  expect((await stale).status()).toBe(409);
  expect(await (await request.get("/api/mobile/speech-defaults", { headers })).json()).toEqual({ provider: provider.id, model: "", locale: "en-GB" });
  await page.getByRole("button", { name: "Refresh speech defaults" }).click();
  await expect(page.getByLabel("Default speech locale")).toHaveValue("en-GB");
  await page.getByLabel("Default speech locale").fill("en-US");
  await page.getByRole("button", { name: "Save speech defaults" }).click();
  await expect(page.locator("#status")).toHaveText("Speech defaults saved");
  await expect(page.getByLabel("Transcription provider", { exact: true }).locator(`option[value="${provider.id}"]`)).toHaveCount(1);
  await page.getByLabel("Transcription provider", { exact: true }).selectOption(provider.id);
  await page.getByLabel("Transcription model", { exact: true }).fill("synthetic-stt-model");
  await page.getByLabel("Speech locale", { exact: true }).fill("en-US");
  await page.reload();
  await expect(page.getByLabel("Transcription provider", { exact: true })).toHaveValue(provider.id);
  await expect(page.getByLabel("Transcription model", { exact: true })).toHaveValue("synthetic-stt-model");
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  // Reload on Chat so the saved voice provider must work before the Voice tab
  // has populated its provider selector.
  await page.reload();
  await page.locator("#chatComposer").fill("Existing chat draft");
  await page.getByRole("button", { name: "Record for Chat" }).click();
  await expect(page.getByRole("button", { name: "Stop recording" })).toBeVisible();
  await page.locator("#chatComposer").fill("Edited while recording");
  await page.waitForTimeout(50);
  const chatTranscription = page.waitForResponse((response) => response.url().endsWith("/api/mobile/speech/transcribe") && response.request().method() === "POST");
  await page.getByRole("button", { name: "Stop recording" }).click();
  const chatSpeech = await chatTranscription;
  expect(chatSpeech.request().postDataJSON().provider_id).toBe(provider.id);
  expect(chatSpeech.request().postDataJSON().model_name).toBe("synthetic-stt-model");
  await expect(page.locator("#chatComposer")).toHaveValue("Edited while recording Synthetic microphone transcript");
  await expect(page.locator("#chatVoiceMeta")).toHaveText("Transcript added to Chat draft.");
  await page.locator("#chatComposer").fill("Existing chat draft");
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.getByRole("button", { name: "Record", exact: true }).click();
  await expect(page.getByRole("button", { name: "Stop", exact: true })).toBeVisible();
  await page.waitForTimeout(50);
  await page.getByRole("button", { name: "Stop", exact: true }).click();
  await expect(page.locator("#voiceComposer")).toHaveValue("Synthetic microphone transcript");
  expect(await page.evaluate(() => window.fixtureTracksStopped)).toBe(2);
  await expect(page.locator("#voiceConversation")).not.toContainText("Synthetic microphone transcript");
  await page.getByRole("button", { name: "Insert transcript into Chat" }).click();
  await expect(page.locator("#chatComposer")).toHaveValue("Existing chat draft Synthetic microphone transcript");
  await expect(page.locator("#chatConversation .bubble")).toHaveCount(0);
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await expect(page.locator("#voiceComposer")).toHaveValue("");
  await page.locator("#voiceComposer").fill("Synthetic microphone transcript");
  await page.getByRole("button", { name: "Speak On" }).click();
  await page.getByRole("button", { name: "Submit", exact: true }).click();
  await expect(page.locator("#voiceConversation")).toContainText("Synthetic microphone transcript");
  await expect(page.locator("#voiceConversation")).toContainText("Container provider reply");
  await page.evaluate(() => { window.AudioContext = class { constructor() { throw new Error("Audio setup failed"); } }; });
  await page.getByRole("button", { name: "Record", exact: true }).click();
  await expect(page.locator("#voiceMeta")).toHaveText("Audio setup failed");
  expect(await page.evaluate(() => window.fixtureTracksStopped)).toBe(3);
  await expect(page.getByRole("button", { name: "Record", exact: true })).toBeEnabled();
  await page.evaluate(() => {
    window.AudioContext = class {
      constructor() { this.sampleRate = 16000; this.destination = {}; }
      createMediaStreamSource() { return { connect() {}, disconnect() {} }; }
      createScriptProcessor() { return { connect() { setTimeout(() => this.onaudioprocess({ inputBuffer: { getChannelData: () => new Float32Array(650000) }, outputBuffer: { getChannelData: () => new Float32Array(1) } }), 10); }, disconnect() {} }; }
      async close() {}
    };
  });
  await page.getByLabel("Review transcript before sending").uncheck();
  await page.getByLabel("Transcription provider", { exact: true }).selectOption("");
  await page.getByLabel("Transcription model", { exact: true }).fill("");
  await page.getByLabel("Speech locale", { exact: true }).fill("");
  const transcription = page.waitForResponse((response) => response.url().endsWith("/api/mobile/speech/transcribe"));
  await page.getByRole("button", { name: "Record", exact: true }).click();
  const cappedResponse = await transcription;
  expect(cappedResponse.ok()).toBeTruthy();
  const cappedRequest = cappedResponse.request().postDataJSON();
  expect(cappedRequest.audio_bytes_base64.length).toBeLessThan(1280100);
  expect(cappedRequest.model_name).toBeUndefined();
  expect(cappedRequest.provider_id).toBeUndefined();
  const autoMcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_speech", arguments: { action: "transcribe_audio", arguments: cappedRequest } } } });
  expect((await autoMcp.json()).result.isError).not.toBeTruthy();
  const otherProvider = await (await request.post("/api/mobile/providers", { headers, data: { name: "Other speech provider", base_url: process.env.ARUVI_TEST_MODEL_URL } })).json();
  const defaults = await (await request.get("/api/mobile/speech-defaults", { headers })).json();
  const setOther = await request.post("/api/mobile/speech-defaults", { headers, data: { expected: defaults, provider: otherProvider.id, model: "whisper-other", locale: "en-US" } });
  expect(setOther.ok()).toBeTruthy();
  const overrideMcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" }, data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_speech", arguments: { action: "transcribe_audio", arguments: { ...cappedRequest, provider_id: provider.id } } } } });
  expect((await overrideMcp.json()).result.isError).not.toBeTruthy();
  await expect(page.getByRole("button", { name: "Record", exact: true })).toBeEnabled();
  expect(await page.evaluate(() => window.fixtureTracksStopped)).toBe(4);
  await expect(page.locator("#voiceConversation").getByText("Container provider reply", { exact: true })).toHaveCount(2);
  await page.getByLabel("Review transcript before sending").check();
  await page.getByLabel("Transcription provider", { exact: true }).selectOption(provider.id);
  await page.evaluate(() => {
    window.fixtureContextRates = [];
    window.AudioContext = class {
      constructor(options) {
        window.fixtureContextRates.push(options?.sampleRate ?? null);
        if (options) throw new Error("Requested sample rate unavailable");
        this.sampleRate = 48000; this.destination = {};
      }
      createMediaStreamSource() { return { connect() {}, disconnect() {} }; }
      createScriptProcessor() { return { connect() { setTimeout(() => this.onaudioprocess({ inputBuffer: { getChannelData: () => new Float32Array(650000) }, outputBuffer: { getChannelData: () => new Float32Array(1) } }), 250); }, disconnect() {} }; }
      async close() {}
    };
  });
  const fallbackTranscription = page.waitForResponse((response) => response.url().endsWith("/api/mobile/speech/transcribe"));
  await page.getByRole("button", { name: "Record", exact: true }).click();
  await expect(page.locator("#voiceMeta")).toHaveText("Listening (up to 12.5 seconds)...");
  const fallbackResponse = await fallbackTranscription;
  expect(fallbackResponse.ok()).toBeTruthy();
  const fallbackAudio = Buffer.from(fallbackResponse.request().postDataJSON().audio_bytes_base64, "base64");
  expect(fallbackAudio.readUInt32LE(24)).toBe(48000);
  expect(fallbackAudio.length).toBe(44 + 600000 * 2);
  expect(await page.evaluate(() => window.fixtureContextRates)).toEqual([16000, null]);
  expect(await page.evaluate(() => window.fixtureTracksStopped)).toBe(5);
  await expect(page.locator("#voiceMeta")).toHaveText("Transcript ready.");
});

test("browser groups agents by team and opens their editors", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function post(path, data) { const response = await request.post(path, { headers, data }); expect(response.ok()).toBeTruthy(); return response.json(); }
  const fields = { role: "developer", description: "", prompt_template_ref: "", allowed_tools: [], skill_tags: [], boundaries: {}, enabled: true, employment_status: "active" };
  const agent = await post("/api/mobile/agents", { ...fields, name: "Grouped fixture agent" });
  await post("/api/mobile/agents", { ...fields, name: "Unassigned fixture agent" });
  const team = await post("/api/mobile/teams", { name: "Grouped fixture team", department: "", description: "", enabled: true, max_concurrent_workflows: 2 });
  await post("/api/mobile/team-members", { team_id: team.id, agent_id: agent.id, title: "Reviewer", is_lead: true });
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1" || process.env.ARUVI_TEST_AGENTS_HTML_SOURCE === "1") {
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: sourceRemoteHtml() }));
  }
  await page.goto("/remote"); await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN); await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Agents", exact: true }).click();
  const grouped = page.locator("#agentsByTeam");
  await grouped.getByText("Grouped fixture team", { exact: true }).click();
  await grouped.getByRole("button", { name: "Grouped fixture agent · developer · Reviewer · lead" }).click();
  await expect(page.getByLabel("Agent name Grouped fixture agent")).toBeVisible();
  await grouped.getByText("Unassigned agents", { exact: true }).click();
  await expect(grouped.getByRole("button", { name: "Unassigned fixture agent · developer" })).toBeVisible();
  await grouped.getByRole("button", { name: "Manage team Grouped fixture team" }).click();
  await expect(page.getByLabel("Edit team name Grouped fixture team")).toBeVisible();
  await expect(page.getByLabel("Edit team name Grouped fixture team")).toHaveValue("Grouped fixture team");
});

test("browser manages teams and preserves concurrent edits", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function mcp(action, args) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_agents", arguments: { action, arguments: args } } } });
    const result = (await response.json()).result;
    expect(result.isError).not.toBeTruthy();
    return result.structuredContent.result;
  }
  const agent = await mcp("create_agent_definition", { name: "Team fixture agent", role: "test" });
  const fields = { name: "Browser team", department: "Engineering", description: "Team fixture", enabled: true, max_concurrent_workflows: 103 };
  expect((await request.get("/api/mobile/teams")).status()).toBe(401);
  expect((await request.post("/api/mobile/teams", { data: fields })).status()).toBe(401);
  expect((await request.post("/api/mobile/teams", { headers, data: { ...fields, max_concurrent_workflows: 0 } })).status()).toBe(400);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Teams", exact: true }).click();
  await page.getByLabel("Team name", { exact: true }).fill(fields.name);
  await page.getByLabel("Team department", { exact: true }).fill(fields.department);
  await page.getByLabel("Team description", { exact: true }).fill(fields.description);
  await page.getByLabel("Team capacity", { exact: true }).fill("103");
  const created = page.waitForResponse((response) => response.url().endsWith("/api/mobile/teams") && response.request().method() === "POST");
  await page.getByRole("button", { name: "Create team", exact: true }).click();
  const team = await (await created).json();
  await expect(page.locator("#status")).toHaveText("Team created");
  const memberData = { team_id: team.id, agent_id: agent.id, title: "Reviewer", is_lead: true };
  expect((await request.post("/api/mobile/team-members", { data: memberData })).status()).toBe(401);
  expect((await request.post("/api/mobile/team-members", { headers, data: { ...memberData, agent_id: "missing" } })).status()).toBe(400);
  let card = page.locator("#teamList .tool-card").filter({ hasText: "Browser team" }).first();
  await card.getByText("Manage team", { exact: true }).click();
  await card.getByLabel("Add agent to Browser team").selectOption(agent.id);
  await card.getByLabel("Member title for Browser team").fill("Reviewer");
  await card.getByLabel("Team lead").check();
  await card.getByRole("button", { name: "Add member" }).click();
  await expect(page.locator("#status")).toHaveText("Member added");
  card = page.locator("#teamList .tool-card").filter({ hasText: "Browser team" }).first();
  await card.getByText("Manage team", { exact: true }).click();
  await expect(card).toContainText("Team fixture agent · Reviewer · lead");
  await card.getByLabel("Edit team name Browser team").fill("Unsaved team name");
  await mcp("update_agent_team", { id: team.id, description: "Concurrent team edit" });
  const conflict = page.waitForResponse((response) => response.url().endsWith("/api/mobile/teams/update"));
  await card.getByRole("button", { name: "Save team" }).click();
  expect((await conflict).status()).toBe(409);
  await expect(card.getByLabel("Edit team name Browser team")).toHaveValue("Unsaved team name");
  expect((await request.post("/api/mobile/teams/delete", { headers, data: { id: team.id, expected: fields } })).status()).toBe(409);
  await page.getByRole("button", { name: "Refresh", exact: true }).click();
  card = page.locator("#teamList .tool-card").filter({ hasText: "Browser team" }).first();
  await card.getByText("Manage team", { exact: true }).click();
  await card.getByLabel("Edit team name Browser team").fill("Renamed team");
  await card.getByRole("button", { name: "Save team" }).click();
  await expect(page.locator("#status")).toHaveText("Team saved");
  card = page.locator("#teamList .tool-card").filter({ hasText: "Renamed team" }).first();
  await card.getByText("Manage team", { exact: true }).click();
  page.once("dialog", (dialog) => dialog.accept());
  await card.getByRole("button", { name: "Remove Team fixture agent from Renamed team" }).click();
  await expect(page.locator("#status")).toHaveText("Member removed");
  card = page.locator("#teamList .tool-card").filter({ hasText: "Renamed team" }).first();
  await card.getByText("Manage team", { exact: true }).click();
  await card.getByLabel("Add agent to Renamed team").selectOption(agent.id);
  await card.getByRole("button", { name: "Add member" }).click();
  await expect(page.locator("#status")).toHaveText("Member added");
  card = page.locator("#teamList .tool-card").filter({ hasText: "Renamed team" }).first();
  await card.getByText("Manage team", { exact: true }).click();
  page.once("dialog", (dialog) => dialog.accept());
  await card.getByRole("button", { name: "Delete team" }).click();
  await expect(page.locator("#status")).toHaveText("Team deleted");
  expect((await mcp("list_agent_teams", {})).some((item) => item.id === team.id)).toBe(false);
  expect((await mcp("list_team_memberships", {})).some((item) => item.team_id === team.id)).toBe(false);
  await mcp("delete_agent_definition", { id: agent.id });
});

test("browser assigns and removes product hierarchy scopes", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function mcp(name, action, args) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { action, arguments: args } } } });
    const result = (await response.json()).result;
    expect(result.isError).not.toBeTruthy();
    return result.structuredContent.result;
  }
  async function post(path, data) {
    const response = await request.post(path, { headers, data });
    expect(response.ok(), await response.text()).toBeTruthy();
    return response.json();
  }
  const product = await post("/api/mobile/products", { name: "Scope fixture product" });
  const other = await post("/api/mobile/products", { name: "Other scope product" });
  const area = await mcp("aruvi_catalog", "create_product_area", { product_id: product.id, name: "Scope fixture area" });
  const capability = await mcp("aruvi_catalog", "create_capability", { product_area_id: area.id, name: "Scope fixture capability" });
  const feature = await mcp("aruvi_catalog", "create_capability", { product_area_id: area.id, parent_capability_id: capability.id, name: "Scope fixture feature" });
  const team = await post("/api/mobile/teams", { name: "Scope fixture team", department: "", description: "", enabled: true, max_concurrent_workflows: 2 });
  const assignment = { team_id: team.id, product_id: product.id, scope_type: "capability", scope_id: capability.id };
  const invalidMcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
    data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_agents", arguments: { action: "assign_team_scope", arguments: { team_id: team.id, scope_type: "capability", scope_id: "missing" } } } } });
  expect((await invalidMcp.json()).result.isError).toBe(true);
  expect((await request.get("/api/mobile/team-assignments")).status()).toBe(401);
  expect((await request.post("/api/mobile/team-assignments", { data: assignment })).status()).toBe(401);
  expect((await request.post("/api/mobile/team-assignments", { headers, data: { ...assignment, product_id: other.id } })).status()).toBe(409);
  expect((await request.post("/api/mobile/team-assignments", { headers, data: { ...assignment, scope_id: "missing" } })).status()).toBe(409);
  expect((await request.post("/api/mobile/team-assignments", { headers, data: { ...assignment, scope_type: "invalid" } })).status()).toBe(400);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Teams", exact: true }).click();
  const card = page.locator("#teamList .tool-card").filter({ hasText: "Scope fixture team" }).first();
  async function assign(label) {
    await card.getByText("Manage team", { exact: true }).click();
    await card.getByLabel("Assignment product for Scope fixture team").selectOption(product.id);
    const scope = card.getByLabel("Assignment scope for Scope fixture team");
    await expect(scope).toBeEnabled();
    await scope.selectOption({ label });
    await card.getByRole("button", { name: "Assign scope" }).click();
    await expect(page.locator("#status")).toHaveText("Scope assigned");
  }
  await assign("Product: Scope fixture product");
  await assign("Area: Scope fixture area");
  await assign("Area: Scope fixture area / Scope fixture capability");
  await assign("Area: Scope fixture area / Scope fixture capability / Scope fixture feature");
  await card.getByText("Manage team", { exact: true }).click();
  await expect(card).toContainText("Scope fixture product · product: Scope fixture product");
  await expect(card).toContainText("Scope fixture product · product area: Scope fixture area");
  await expect(card).toContainText("Scope fixture product · capability: Scope fixture feature");
  expect((await request.post("/api/mobile/team-assignments", { headers, data: assignment })).status()).toBe(400);
  const assignments = (await (await request.get("/api/mobile/team-assignments", { headers })).json()).filter((entry) => entry.team_id === team.id);
  expect(assignments).toHaveLength(4);
  const featureAssignment = assignments.find((entry) => entry.scope_id === feature.id);
  expect((await request.post("/api/mobile/team-assignments/remove", { headers, data: { ...featureAssignment, scope_id: "wrong" } })).status()).toBe(409);
  page.once("dialog", (dialog) => dialog.accept());
  await card.getByRole("button", { name: "Remove scope Scope fixture feature from Scope fixture team" }).click();
  await expect(page.locator("#status")).toHaveText("Scope removed");
  expect((await mcp("aruvi_agents", "list_team_assignments", {})).some((entry) => entry.id === featureAssignment.id)).toBe(false);
});

test("browser manages skills and links without overwriting concurrent edits", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function mcp(action, args) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_agents", arguments: { action, arguments: args } } } });
    const result = (await response.json()).result;
    expect(result.isError).not.toBeTruthy();
    return result.structuredContent.result;
  }
  const agent = await mcp("create_agent_definition", { name: "Skill fixture agent", role: "test" });
  const team = await mcp("create_agent_team", { name: "Skill fixture team" });
  const fields = { name: "Browser skill", category: "testing", description: "Fixture description", instructions: "Fixture instructions", enabled: true };
  expect((await request.get("/api/mobile/skills")).status()).toBe(401);
  expect((await request.post("/api/mobile/skills", { data: fields })).status()).toBe(401);
  expect((await request.post("/api/mobile/skills", { headers, data: { ...fields, name: "  " } })).status()).toBe(400);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Skills", exact: true }).click();
  await expect(page.getByText("Agent runs include enabled linked skill instructions", { exact: false })).toBeVisible();
  await page.getByLabel("Skill name", { exact: true }).fill(fields.name);
  await page.getByLabel("Skill category", { exact: true }).fill(fields.category);
  await page.getByLabel("Skill description", { exact: true }).fill(fields.description);
  await page.getByLabel("Skill instructions", { exact: true }).fill(fields.instructions);
  const created = page.waitForResponse((response) => response.url().endsWith("/api/mobile/skills") && response.request().method() === "POST");
  await page.getByRole("button", { name: "Create skill", exact: true }).click();
  const skill = await (await created).json();
  await expect(page.locator("#status")).toHaveText("Skill created");
  const linkData = { skill_id: skill.id, target_type: "agent", target_id: agent.id, proficiency: "expert" };
  expect((await request.post("/api/mobile/skill-links", { data: linkData })).status()).toBe(401);
  expect((await request.post("/api/mobile/skill-links", { headers, data: { ...linkData, target_id: "missing" } })).status()).toBe(400);
  expect((await request.post("/api/mobile/skill-links", { headers, data: { ...linkData, proficiency: "invalid" } })).status()).toBe(400);
  const card = page.locator("#skillList .tool-card").filter({ hasText: "Browser skill" }).first();
  await card.getByText("Manage skill", { exact: true }).click();
  await card.getByLabel("Link agent to Browser skill").selectOption(agent.id);
  await card.getByLabel("Proficiency for Browser skill").selectOption("expert");
  await card.getByRole("button", { name: "Link agent", exact: true }).click();
  await expect(page.locator("#status")).toHaveText("Skill linked");
  expect((await request.post("/api/mobile/skill-links", { headers, data: linkData })).status()).toBe(400);
  await card.getByText("Manage skill", { exact: true }).click();
  await card.getByLabel("Link team to Browser skill").selectOption(team.id);
  await card.getByRole("button", { name: "Link team", exact: true }).click();
  await expect(page.locator("#status")).toHaveText("Skill linked");
  await card.getByText("Manage skill", { exact: true }).click();
  await expect(card).toContainText("Agent: Skill fixture agent · expert");
  await expect(card).toContainText("Team: Skill fixture team");
  await card.getByLabel("Edit skill name Browser skill").fill("Unsaved skill");
  await mcp("update_skill", { id: skill.id, description: "Concurrent edit" });
  const conflict = page.waitForResponse((response) => response.url().endsWith("/api/mobile/skills/update"));
  await card.getByRole("button", { name: "Save skill" }).click();
  expect((await conflict).status()).toBe(409);
  await expect(card.getByLabel("Edit skill name Browser skill")).toHaveValue("Unsaved skill");
  expect((await request.post("/api/mobile/skills/delete", { headers, data: { id: skill.id, expected: fields } })).status()).toBe(409);
  await page.getByRole("button", { name: "Refresh", exact: true }).click();
  await card.getByText("Manage skill", { exact: true }).click();
  await card.getByLabel("Edit skill name Browser skill").fill("Renamed skill");
  await card.getByLabel("Skill enabled").uncheck();
  await card.getByRole("button", { name: "Save skill" }).click();
  await expect(page.locator("#status")).toHaveText("Skill saved");
  const renamed = page.locator("#skillList .tool-card").filter({ hasText: "Renamed skill" }).first();
  await expect(renamed).toContainText("disabled");
  await renamed.getByText("Manage skill", { exact: true }).click();
  page.once("dialog", (dialog) => dialog.accept());
  await renamed.getByRole("button", { name: "Remove Agent: Skill fixture agent · expert from Renamed skill" }).click();
  await expect(page.locator("#status")).toHaveText("Skill link removed");
  await renamed.getByText("Manage skill", { exact: true }).click();
  page.once("dialog", (dialog) => dialog.accept());
  await renamed.getByRole("button", { name: "Delete skill" }).click();
  await expect(page.locator("#status")).toHaveText("Skill deleted");
  expect((await mcp("list_team_skill_links", {})).some((item) => item.skill_id === skill.id)).toBe(false);
  expect((await mcp("list_agent_skill_links", {})).some((item) => item.skill_id === skill.id)).toBe(false);
});

test("browser manages agent definitions and detects conflicts", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function mcp(action, args) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_agents", arguments: { action, arguments: args } } } });
    const result = (await response.json()).result;
    expect(result.isError).not.toBeTruthy();
    return result.structuredContent.result;
  }
  const fields = { name: "Browser fixture agent", role: "developer", description: "Fixture agent", prompt_template_ref: "fixture-template", allowed_tools: ["repo.read_file"], skill_tags: ["test"], boundaries: { max_tokens: 1000, allowed_paths: ["src"] }, enabled: true, employment_status: "active" };
  expect((await request.post("/api/mobile/agents", { data: fields })).status()).toBe(401);
  expect((await request.post("/api/mobile/agents", { headers, data: { ...fields, name: " " } })).status()).toBe(400);
  expect((await request.post("/api/mobile/agents", { headers, data: { ...fields, boundaries: { max_tokens: "invalid" } } })).status()).toBe(400);
  expect((await request.post("/api/mobile/agents", { headers, data: { ...fields, boundaries: { blocked_path: ["secret"] } } })).status()).toBe(400);
  expect((await request.post("/api/mobile/agents", { headers, data: { ...fields, employment_status: "unknown" } })).status()).toBe(400);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Agents", exact: true }).click();
  await expect(page.getByText("An empty allowed-tools list uses the default repository tools", { exact: false })).toBeVisible();
  await expect(page.getByText("Older references remain inactive metadata", { exact: false }).first()).toBeVisible();
  const createForm = page.locator("#createAgentEditor");
  await createForm.getByLabel("Agent name", { exact: true }).fill(fields.name);
  await createForm.getByLabel("Agent role", { exact: true }).fill(fields.role);
  await createForm.getByLabel("Agent description", { exact: true }).fill(fields.description);
  await createForm.getByLabel("Prompt template reference", { exact: true }).fill(fields.prompt_template_ref);
  await createForm.getByLabel("Allowed tools (JSON array)", { exact: true }).fill(JSON.stringify(fields.allowed_tools));
  await createForm.getByLabel("Skill tags (JSON array)", { exact: true }).fill(JSON.stringify(fields.skill_tags));
  await createForm.getByLabel("Execution boundaries (JSON object)", { exact: true }).fill("not json");
  await createForm.getByRole("button", { name: "Create agent" }).click();
  await expect(page.locator("#status")).toContainText("JSON arrays");
  await expect(createForm.getByLabel("Agent name", { exact: true })).toHaveValue(fields.name);
  await createForm.getByLabel("Execution boundaries (JSON object)", { exact: true }).fill(JSON.stringify(fields.boundaries));
  const created = page.waitForResponse((response) => response.url().endsWith("/api/mobile/agents") && response.request().method() === "POST");
  await createForm.getByRole("button", { name: "Create agent" }).click();
  const agent = await (await created).json();
  expect(agent).toMatchObject(fields);
  await expect(page.locator("#status")).toHaveText("Agent created");
  const team = await mcp("create_agent_team", { name: "Agent fixture team" });
  const skill = await mcp("create_skill", { name: "Agent fixture skill" });
  await mcp("add_team_member", { team_id: team.id, agent_id: agent.id });
  await mcp("link_skill_to_agent", { agent_id: agent.id, skill_id: skill.id });
  let card = page.locator("#agentList .tool-card").filter({ hasText: "Browser fixture agent" }).first();
  await card.getByText("Manage agent", { exact: true }).click();
  await card.getByLabel("Agent name Browser fixture agent").fill("Unsaved agent");
  await mcp("update_agent_definition", { id: agent.id, description: "Concurrent agent edit" });
  const conflict = page.waitForResponse((response) => response.url().endsWith("/api/mobile/agents/update"));
  await card.getByRole("button", { name: "Save agent" }).click();
  expect((await conflict).status()).toBe(409);
  await expect(card.getByLabel("Agent name Browser fixture agent")).toHaveValue("Unsaved agent");
  expect((await request.post("/api/mobile/agents/delete", { headers, data: { id: agent.id, expected: fields } })).status()).toBe(409);
  await page.getByRole("button", { name: "Refresh", exact: true }).click();
  card = page.locator("#agentList .tool-card").filter({ hasText: "Browser fixture agent" }).first();
  await card.getByText("Manage agent", { exact: true }).click();
  await card.getByLabel("Agent name Browser fixture agent").fill("Renamed fixture agent");
  await card.getByLabel("Employment status Browser fixture agent").selectOption("inactive");
  await card.getByLabel("Agent enabled").uncheck();
  await card.getByRole("button", { name: "Save agent" }).click();
  await expect(page.locator("#status")).toHaveText("Agent saved");
  const saved = (await mcp("list_agent_definitions", {})).find((entry) => entry.id === agent.id);
  expect(saved).toMatchObject({ name: "Renamed fixture agent", role: fields.role, description: "Concurrent agent edit", allowed_tools: fields.allowed_tools, boundaries: fields.boundaries, enabled: false, employment_status: "inactive" });
  const renamed = page.locator("#agentList .tool-card").filter({ hasText: "Renamed fixture agent" }).first();
  await renamed.getByText("Manage agent", { exact: true }).click();
  page.once("dialog", (dialog) => dialog.accept());
  await renamed.getByRole("button", { name: "Delete agent" }).click();
  await expect(page.locator("#status")).toHaveText("Agent deleted");
  expect((await mcp("list_team_memberships", {})).some((entry) => entry.agent_id === agent.id)).toBe(false);
  expect((await mcp("list_agent_skill_links", {})).some((entry) => entry.agent_id === agent.id)).toBe(false);
});

test("invalid boundaries imported through MCP stop agent execution", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function post(path, data) {
    const response = await request.post(path, { headers, data });
    expect(response.ok(), await response.text()).toBeTruthy();
    return response.json();
  }
  async function mcp(action, args) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_agents", arguments: { action, arguments: args } } } });
    const result = (await response.json()).result;
    expect(result.isError).not.toBeTruthy();
    return result.structuredContent.result;
  }
  const provider = await post("/api/mobile/providers", { name: "Boundary test provider", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/workflow/v1") });
  const model = await post("/api/mobile/models", { provider_id: provider.id, name: "browser-test-model" });
  const product = await post("/api/mobile/products", { name: "Invalid boundary product" });
  const team = await post("/api/mobile/teams", { name: "Invalid boundary team", department: "", description: "", enabled: true, max_concurrent_workflows: 2 });
  const agent = await post("/api/mobile/agents", { name: "Invalid boundary agent", role: "requirement_analysis", description: "", prompt_template_ref: "", allowed_tools: [], skill_tags: [], boundaries: {}, enabled: true, employment_status: "active" });
  await post("/api/mobile/team-members", { team_id: team.id, agent_id: agent.id, title: "", is_lead: false });
  await post("/api/mobile/team-assignments", { team_id: team.id, product_id: product.id, scope_type: "product", scope_id: product.id });
  await post("/api/mobile/agent-model-bindings", { agent_id: agent.id, model_id: model.id });
  await mcp("update_agent_definition", { id: agent.id, boundaries: { blocked_path: ["secret"] } });
  const work = await post("/api/mobile/work-items", { product_id: product.id, title: "Invalid boundary work" });
  const response = await request.post(`/api/mobile/work-items/${work.id}/approve`, { headers, data: {} });
  expect(response.ok()).toBe(false);
  expect(await response.text()).toContain("Invalid agent execution boundaries");
  await mcp("update_agent_definition", { id: agent.id, enabled: false });
});

test("browser edits and resets stage routing without overwriting concurrent changes", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function mcp(action, args) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_agents", arguments: { action, arguments: args } } } });
    const result = (await response.json()).result;
    expect(result.isError).not.toBeTruthy();
    return result.structuredContent.result;
  }
  const fields = { primary_roles: ["specialist", "developer"], fallback_roles: ["coding"], coordinator_required: false };
  const payload = { stage_name: "coding", expected: null, fields };
  expect((await request.get("/api/mobile/routing-policies")).status()).toBe(401);
  expect((await request.post("/api/mobile/routing-policies", { data: payload })).status()).toBe(401);
  expect((await request.post("/api/mobile/routing-policies", { headers, data: { ...payload, stage_name: "draft" } })).status()).toBe(400);
  expect((await request.post("/api/mobile/routing-policies", { headers, data: { ...payload, fields: { ...fields, primary_roles: [" "] } } })).status()).toBe(400);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Routing", exact: true }).click();
  await expect(page.getByText("Coordinator review runs only when an active coordinator is available", { exact: false })).toBeVisible();
  const card = page.locator("#routingList .tool-card").filter({ hasText: "coding · default" }).first();
  await card.getByText("Manage routing", { exact: true }).click();
  await card.getByLabel("Primary roles (JSON array) coding").fill("invalid json");
  await card.getByRole("button", { name: "Save routing" }).click();
  await expect(page.locator("#status")).toContainText("JSON arrays");
  await card.getByLabel("Primary roles (JSON array) coding").fill(JSON.stringify(fields.primary_roles));
  await card.getByLabel("Fallback roles (JSON array) coding").fill(JSON.stringify(fields.fallback_roles));
  await card.getByLabel("Request coordinator review when available").uncheck();
  const created = page.waitForResponse((response) => response.url().endsWith("/api/mobile/routing-policies") && response.request().method() === "POST");
  await card.getByRole("button", { name: "Save routing" }).click();
  const policy = await (await created).json();
  expect(policy).toMatchObject({ stage_name: "coding", ...fields });
  await expect(page.locator("#status")).toHaveText("Routing saved");
  expect((await request.post("/api/mobile/routing-policies", { headers, data: payload })).status()).toBe(409);
  let current = page.locator("#routingList .tool-card").filter({ hasText: "coding · custom" }).first();
  await current.getByText("Manage routing", { exact: true }).click();
  await current.getByLabel("Primary roles (JSON array) coding").fill('["unsaved_role"]');
  await mcp("upsert_workflow_stage_policy", { stage_name: "coding", primary_roles: ["concurrent_role"], fallback_roles: [], coordinator_required: true });
  const conflict = page.waitForResponse((response) => response.url().endsWith("/api/mobile/routing-policies") && response.request().method() === "POST");
  await current.getByRole("button", { name: "Save routing" }).click();
  expect((await conflict).status()).toBe(409);
  await expect(current.getByLabel("Primary roles (JSON array) coding")).toHaveValue('["unsaved_role"]');
  const oldSnapshot = { id: policy.id, ...fields };
  expect((await request.post("/api/mobile/routing-policies/delete", { headers, data: { stage_name: "coding", expected: oldSnapshot } })).status()).toBe(409);
  await page.getByRole("button", { name: "Refresh", exact: true }).click();
  current = page.locator("#routingList .tool-card").filter({ hasText: "coding · custom" }).first();
  await current.getByText("Manage routing", { exact: true }).click();
  await expect(current.getByLabel("Primary roles (JSON array) coding")).toHaveValue(/concurrent_role/);
  await current.getByLabel("Fallback roles (JSON array) coding").fill('["fallback_role"]');
  await current.getByRole("button", { name: "Save routing" }).click();
  await expect(page.locator("#status")).toHaveText("Routing saved");
  const saved = (await mcp("list_workflow_stage_policies", {})).find((item) => item.stage_name === "coding");
  expect(saved).toMatchObject({ primary_roles: ["concurrent_role"], fallback_roles: ["fallback_role"], coordinator_required: true });
  current = page.locator("#routingList .tool-card").filter({ hasText: "coding · custom" }).first();
  await current.getByText("Manage routing", { exact: true }).click();
  page.once("dialog", (dialog) => dialog.accept());
  await current.getByRole("button", { name: "Reset routing to default" }).click();
  await expect(page.locator("#status")).toHaveText("Routing reset");
  expect((await mcp("list_workflow_stage_policies", {})).some((item) => item.stage_name === "coding")).toBe(false);
});

test("MCP workflow start respects team capacity without leaving a phantom run", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  test.setTimeout(180000);
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const mcpHeaders = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  async function post(path, data) {
    const response = await request.post(path, { headers, data });
    expect(response.ok(), await response.text()).toBeTruthy();
    return response.json();
  }
  async function call(name, action, args) {
    const response = await request.post("/api/mcp", { headers: mcpHeaders,
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { action, arguments: args } } } });
    return (await response.json()).result;
  }
  async function mcp(name, action, args) {
    const result = await call(name, action, args);
    expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
    return result.structuredContent.result;
  }
  await request.post("http://127.0.0.1:19876/workflow/reset");
  const provider = await post("/api/mobile/providers", { name: "Capacity provider", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/workflow/v1") });
  const model = await post("/api/mobile/models", { provider_id: provider.id, name: "browser-test-model" });
  const agents = await (await request.get("/api/mobile/agents", { headers })).json();
  for (const agent of agents.filter((a) => a.enabled && a.employment_status === "active"))
    await post("/api/mobile/agent-model-bindings", { agent_id: agent.id, model_id: model.id });
  await mcp("aruvi_settings", "set_setting", { key: "workflow.auto_start_after_work_item_approval", value: "false" });
  await mcp("aruvi_settings", "set_setting", { key: "workflow.auto_approve_plan", value: "false" });
  const product = await post("/api/mobile/products", { name: "Team capacity fixture" });
  const repository = await post("/api/mobile/repositories", { name: "Capacity fixture repository", local_path: process.env.ARUVI_TEST_REPOSITORY_PATH });
  await post("/api/mobile/repository-attachments", { product_id: product.id, repository_id: repository.id });
  const team = await post("/api/mobile/teams", { name: "Capacity fixture team", department: "", description: "", enabled: true, max_concurrent_workflows: 1 });
  await post("/api/mobile/team-assignments", { team_id: team.id, product_id: product.id, scope_type: "product", scope_id: product.id });
  const first = await mcp("aruvi_work_items", "create_work_item", { product_id: product.id, title: "First capacity work", work_item_type: "task" });
  const second = await mcp("aruvi_work_items", "create_work_item", { product_id: product.id, title: "Second capacity work", work_item_type: "task" });
  for (const item of [first, second]) await mcp("aruvi_checkpoints", "approve_work_item", { work_item_id: item.id });
  const started = await mcp("aruvi_workflows", "start_work_item_workflow", { work_item_id: first.id });
  const firstDelivery = await (await request.get(`/api/mobile/work-items/${first.id}/delivery`, { headers })).json();
  expect(firstDelivery.workflow_run.id).toBe(started.workflow_run_id);
  expect(firstDelivery.workflow_run.assigned_team_id).toBe(team.id);
  const rejected = await call("aruvi_workflows", "start_work_item_workflow", { work_item_id: second.id });
  expect(rejected.isError).toBeTruthy();
  expect(JSON.stringify(rejected.content)).toContain("at capacity");
  const blockedDelivery = await (await request.get(`/api/mobile/work-items/${second.id}/delivery`, { headers })).json();
  expect(blockedDelivery.workflow_run).toBeNull();
  await mcp("aruvi_agents", "update_agent_team", { id: team.id, max_concurrent_workflows: 2 });
  const retried = await mcp("aruvi_workflows", "start_work_item_workflow", { work_item_id: second.id });
  const secondDelivery = await (await request.get(`/api/mobile/work-items/${second.id}/delivery`, { headers })).json();
  expect(secondDelivery.workflow_run.id).toBe(retried.workflow_run_id);
  expect(secondDelivery.workflow_run.assigned_team_id).toBe(team.id);
});

test("workflow replaces a disabled coordinator before the next review", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  test.setTimeout(180000);
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function post(path, data) {
    const response = await request.post(path, { headers, data });
    expect(response.ok(), await response.text()).toBeTruthy();
    return response.json();
  }
  async function mcp(name, action, args) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { action, arguments: args } } } });
    const result = (await response.json()).result;
    expect(result.isError).not.toBeTruthy();
    return result.structuredContent.result;
  }
  await request.post("http://127.0.0.1:19876/coordinator/reset");
  const provider = await post("/api/mobile/providers", { name: "Coordinator fixture provider", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/coordinator/v1") });
  const model = await post("/api/mobile/models", { provider_id: provider.id, name: "browser-test-model" });
  const existing = await (await request.get("/api/mobile/agents", { headers })).json();
  for (const agent of existing.filter((item) => item.enabled && item.employment_status === "active")) await post("/api/mobile/agent-model-bindings", { agent_id: agent.id, model_id: model.id });
  const product = await post("/api/mobile/products", { name: "Coordinator fixture product" });
  const repository = await post("/api/mobile/repositories", { name: "Coordinator fixture repository", local_path: process.env.ARUVI_TEST_REPOSITORY_PATH });
  await post("/api/mobile/repository-attachments", { product_id: product.id, repository_id: repository.id });
  const team = await post("/api/mobile/teams", { name: "Coordinator fixture team", department: "", description: "", enabled: true, max_concurrent_workflows: 2 });
  await post("/api/mobile/team-assignments", { team_id: team.id, product_id: product.id, scope_type: "product", scope_id: product.id });
  async function createAgent(name, role) {
    const agent = await post("/api/mobile/agents", { name, role, description: "", prompt_template_ref: "", allowed_tools: [], skill_tags: [], boundaries: {}, enabled: true, employment_status: "active" });
    await post("/api/mobile/agent-model-bindings", { agent_id: agent.id, model_id: model.id });
    return agent;
  }
  const first = await createAgent("Coordinator first", "manager");
  const second = await createAgent("Coordinator second", "coordinator");
  await post("/api/mobile/team-members", { team_id: team.id, agent_id: first.id, title: "", is_lead: true });
  await post("/api/mobile/team-members", { team_id: team.id, agent_id: second.id, title: "", is_lead: false });
  await mcp("aruvi_settings", "set_setting", { key: "workflow.auto_approve_plan", value: "false" });
  await post("/api/mobile/workflow-test-config", { product_id: product.id, mode: "disabled" });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Work", exact: true }).click();
  await page.locator("#workProductSelect").selectOption(product.id);
  await page.locator("#workTitleInput").fill("Coordinator handoff fixture");
  await page.locator("#workDescriptionInput").fill("Exercise coordinator reassignment with a simulated provider.");
  await page.locator("#workAcceptanceInput").fill("A generated fixture exists.");
  const created = page.waitForResponse((response) => response.url().endsWith("/api/mobile/work-items") && response.request().method() === "POST");
  await page.locator("#createWorkButton").click();
  const work = await (await created).json();
  const started = page.waitForResponse((response) => response.url().endsWith(`/work-items/${work.id}/approve`), { timeout: 60000 });
  await page.locator("#approveWorkButton").click();
  const start = await started;
  expect(start.ok(), await start.text()).toBeTruthy();
  await expect(page.locator("#deliveryStatus")).toHaveText("pending plan approval", { timeout: 60000 });
  const before = await (await request.get(`/api/mobile/work-items/${work.id}/delivery`, { headers })).json();
  const initialRuns = await mcp("aruvi_workflows", "list_agent_runs_for_workflow", { workflow_run_id: before.workflow_run.id });
  expect((await request.get(`/api/mobile/workflows/${before.workflow_run.id}/history`)).status()).toBe(401);
  const history = await mcp("aruvi_workflows", "get_workflow_history", { workflow_run_id: before.workflow_run.id });
  const browserHistory = await (await request.get(`/api/mobile/workflows/${before.workflow_run.id}/history`, { headers })).json();
  expect(browserHistory.map((entry) => entry.id)).toEqual(history.map((entry) => entry.id));
  expect(history.length).toBeGreaterThan(0);
  await page.getByRole("button", { name: "Review workflow stages" }).click();
  await expect(page.locator("#deliveryDetails").getByRole("button", { name: "Lead merge", exact: true })).toContainText("Current");
  await page.getByLabel("Workflow stage").selectOption(history[0].to_stage);
  await expect(page.locator("#deliveryDetails")).toContainText(`${history[0].from_stage} → ${history[0].to_stage}`);
  await page.locator("#deliveryDetails").getByRole("button", { name: "Coding", exact: true }).click();
  await expect(page.getByLabel("Workflow stage")).toHaveValue("coding");
  await expect(page.locator("#deliveryDetails").getByRole("button", { name: "Coding", exact: true })).toHaveAttribute("aria-pressed", "true");
  await page.getByText("Show workflow diagram", { exact: true }).click();
  const diagram = page.locator("#deliveryDetails svg[aria-hidden=true]");
  await expect(diagram.locator("line")).toHaveCount(27);
  await expect(diagram.locator('line[x1="492"]')).toHaveCount(4);
  await expect(diagram.locator('line[x2="838"]')).toHaveCount(4);
  await expect(diagram.locator('line[x1="1282"]')).toHaveCount(6);
  await expect(diagram.locator('line[x2="1838"]')).toHaveCount(6);
  await page.locator("#deliveryDetails").getByRole("button", { name: "Integration plan", exact: true }).click();
  await expect(diagram.locator('[data-graph-node="integration_test_plan"] rect')).toHaveAttribute("stroke", "#8ecbff");
  await page.locator("#deliveryDetails").getByRole("button", { name: "Coding", exact: true }).click();
  await page.getByLabel("Focus diagram on selected stage").check();
  await expect(diagram).toHaveAttribute("viewBox", "760 0 600 260");
  await page.locator("#deliveryDetails").getByRole("button", { name: "Done", exact: true }).click();
  await expect(diagram).toHaveAttribute("viewBox", "1880 0 600 260");
  expect((await request.get(`/api/mobile/workflows/${before.workflow_run.id}/agent-runs`)).status()).toBe(401);
  const browserRuns = await (await request.get(`/api/mobile/workflows/${before.workflow_run.id}/agent-runs`, { headers })).json();
  expect(browserRuns.map((run) => run.id)).toEqual(initialRuns.map((run) => run.id));
  expect((await request.get(`/api/mobile/workflows/${before.workflow_run.id}/model-calls`)).status()).toBe(401);
  const calls = await mcp("aruvi_workflows", "list_agent_model_calls_for_workflow", { workflow_run_id: before.workflow_run.id });
  expect(calls.length).toBeGreaterThan(0);
  expect(calls.every((call) => call.workflow_run_id === before.workflow_run.id)).toBe(true);
  if (calls[0].stage) {
    await page.getByLabel("Workflow stage").selectOption(calls[0].stage);
    await expect(page.locator("#deliveryDetails")).toContainText(calls[0].model_name);
  }
  expect(await mcp("aruvi_workflows", "list_agent_model_calls_for_workflow", { workflow_run_id: "nonexistent-workflow" })).toEqual([]);
  const browserCalls = await (await request.get(`/api/mobile/workflows/${before.workflow_run.id}/model-calls`, { headers })).json();
  expect(browserCalls.map((call) => call.id)).toEqual(calls.map((call) => call.id));
  await page.getByRole("button", { name: "Show workflow model calls" }).click();
  await expect(page.locator("#deliveryDetails")).toContainText(calls[0].model_name);
  await expect(page.locator("#deliveryDetails")).toContainText("Source: per-call telemetry");
  await expect(page.locator("#deliveryDetails")).toContainText(`Calls: ${calls.length}`);
  expect(initialRuns.filter((run) => run.stage === "coordinator_review").length).toBeGreaterThanOrEqual(2);
  expect(initialRuns.filter((run) => run.stage === "coordinator_review").every((run) => run.agent_id === first.id)).toBe(true);
  await mcp("aruvi_agents", "update_agent_definition", { id: first.id, enabled: false });
  const advanced = page.waitForResponse((response) => response.url().includes("/api/mobile/workflows/") && response.url().endsWith("/action"), { timeout: 90000 });
  await page.getByRole("button", { name: "Approve Gate" }).click();
  const advance = await advanced;
  expect(advance.ok(), await advance.text()).toBeTruthy();
  await expect(page.locator("#deliveryStatus")).toHaveText("pending test review", { timeout: 90000 });
  const after = await (await request.get(`/api/mobile/work-items/${work.id}/delivery`, { headers })).json();
  expect(after.workflow_run.coordinator_agent_id).toBe(second.id);
  const runs = await mcp("aruvi_workflows", "list_agent_runs_for_workflow", { workflow_run_id: after.workflow_run.id });
  const reviews = runs.filter((run) => run.stage === "coordinator_review");
  expect(reviews.filter((run) => run.agent_id === first.id)).toHaveLength(initialRuns.filter((run) => run.stage === "coordinator_review").length);
  expect(reviews.some((run) => run.agent_id === second.id)).toBe(true);
});

test("workflow commits and pushes generated files to a disposable local remote", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1" || process.env.ARUVI_TEST_PUSH_REPOSITORY_PATH !== "/repositories/push-fixture", "Requires the disposable local Git fixture");
  test.setTimeout(180000);
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function post(path, data) {
    const response = await request.post(path, { headers, data });
    expect(response.ok(), await response.text()).toBeTruthy();
    return response.json();
  }
  async function mcp(name, action, args) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { action, arguments: args } } } });
    const result = (await response.json()).result;
    expect(result.isError).not.toBeTruthy();
    return result.structuredContent.result;
  }
  await request.post("http://127.0.0.1:19876/workflow/reset");
  const provider = await post("/api/mobile/providers", { name: "Push fixture provider", base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/workflow/v1") });
  const model = await post("/api/mobile/models", { provider_id: provider.id, name: "browser-test-model" });
  const agents = await (await request.get("/api/mobile/agents", { headers })).json();
  for (const agent of agents.filter((item) => item.enabled && item.employment_status === "active")) await post("/api/mobile/agent-model-bindings", { agent_id: agent.id, model_id: model.id });
  await mcp("aruvi_settings", "set_setting", { key: "workflow.auto_approve_plan", value: "false" });
  await mcp("aruvi_settings", "set_setting", { key: "workflow.auto_approve_test_review", value: "false" });
  const product = await post("/api/mobile/products", { name: "Push fixture product" });
  const repository = await post("/api/mobile/repositories", { name: "Push fixture repository", local_path: process.env.ARUVI_TEST_PUSH_REPOSITORY_PATH });
  await post("/api/mobile/repository-attachments", { product_id: product.id, repository_id: repository.id });
  await post("/api/mobile/workflow-test-config", { product_id: product.id, mode: "custom", argv: ["/bin/true"] });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Work", exact: true }).click();
  await page.locator("#workProductSelect").selectOption(product.id);
  await page.locator("#workTitleInput").fill("Push generated fixture");
  await page.locator("#workDescriptionInput").fill("Create a generated file and deliver it to the local fixture remote.");
  await page.locator("#workAcceptanceInput").fill("The generated file is present in the local remote.");
  const created = page.waitForResponse((response) => response.url().endsWith("/api/mobile/work-items") && response.request().method() === "POST");
  await page.locator("#createWorkButton").click();
  const work = await (await created).json();
  const started = page.waitForResponse((response) => response.url().endsWith(`/work-items/${work.id}/approve`), { timeout: 60000 });
  await page.locator("#approveWorkButton").click();
  const start = await started;
  expect(start.ok(), await start.text()).toBeTruthy();
  await expect(page.locator("#deliveryStatus")).toHaveText("pending plan approval", { timeout: 60000 });
  const coding = page.waitForResponse((response) => response.url().includes("/api/mobile/workflows/") && response.url().endsWith("/action"), { timeout: 90000 });
  await page.getByRole("button", { name: "Approve Gate" }).click();
  const codingResponse = await coding;
  expect(codingResponse.ok(), await codingResponse.text()).toBeTruthy();
  await expect(page.locator("#deliveryStatus")).toHaveText("pending test review", { timeout: 90000 });
  const push = page.waitForResponse((response) => response.url().includes("/api/mobile/workflows/") && response.url().endsWith("/action"), { timeout: 90000 });
  await page.getByRole("button", { name: "Approve Gate" }).click();
  const pushResponse = await push;
  expect(pushResponse.ok(), await pushResponse.text()).toBeTruthy();
  await expect(page.locator("#deliveryStatus")).toHaveText("done", { timeout: 90000 });
});

for (const scenario of ["staged", "changed", "remote"]) test(`workflow handles failed ${scenario} delivery`, async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires disposable local Git fixtures");
  test.setTimeout(180000);
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  async function post(path, data) {
    const response = await request.post(path, { headers, data });
    expect(response.ok(), await response.text()).toBeTruthy();
    return response.json();
  }
  async function mcp(name, action, args) {
    const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
      data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { action, arguments: args } } } });
    const result = (await response.json()).result;
    expect(result.isError).not.toBeTruthy();
    return result.structuredContent.result;
  }
  await request.post("http://127.0.0.1:19876/workflow/reset");
  const provider = await post("/api/mobile/providers", { name: `Push ${scenario} provider`, base_url: process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/workflow/v1") });
  const model = await post("/api/mobile/models", { provider_id: provider.id, name: "browser-test-model" });
  const agents = await (await request.get("/api/mobile/agents", { headers })).json();
  for (const agent of agents.filter((item) => item.enabled && item.employment_status === "active")) await post("/api/mobile/agent-model-bindings", { agent_id: agent.id, model_id: model.id });
  await mcp("aruvi_settings", "set_setting", { key: "workflow.auto_approve_plan", value: "false" });
  await mcp("aruvi_settings", "set_setting", { key: "workflow.auto_approve_test_review", value: "false" });
  const product = await post("/api/mobile/products", { name: `Push ${scenario} product` });
  const repository = await post("/api/mobile/repositories", { name: `Push ${scenario} repo`, local_path: `/repositories/push-${scenario}-fixture` });
  await post("/api/mobile/repository-attachments", { product_id: product.id, repository_id: repository.id });
  await post("/api/mobile/workflow-test-config", { product_id: product.id, mode: "custom", argv: ["/bin/true"] });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Work", exact: true }).click();
  await page.locator("#workProductSelect").selectOption(product.id);
  await page.locator("#workTitleInput").fill(`Push ${scenario} fixture`);
  await page.locator("#workDescriptionInput").fill("Exercise safe delivery in a disposable repository.");
  const created = page.waitForResponse((response) => response.url().endsWith("/api/mobile/work-items") && response.request().method() === "POST");
  await page.locator("#createWorkButton").click();
  const work = await (await created).json();
  const started = page.waitForResponse((response) => response.url().endsWith(`/work-items/${work.id}/approve`), { timeout: 60000 });
  await page.locator("#approveWorkButton").click();
  const start = await started; expect(start.ok(), await start.text()).toBeTruthy();
  await expect(page.locator("#deliveryStatus")).toHaveText("pending plan approval", { timeout: 60000 });
  const coding = page.waitForResponse((response) => response.url().includes("/api/mobile/workflows/") && response.url().endsWith("/action"), { timeout: 90000 });
  await page.getByRole("button", { name: "Approve Gate" }).click();
  const coded = await coding; expect(coded.ok(), await coded.text()).toBeTruthy();
  await expect(page.locator("#deliveryStatus")).toHaveText("pending test review", { timeout: 90000 });
  if (scenario === "changed") await mcp("aruvi_repositories", "write_repository_file", { repository_id: repository.id, relative_path: "src/generated.txt", content: "edited by user after coding\n" });
  const delivery = page.waitForResponse((response) => response.url().includes("/api/mobile/workflows/") && response.url().endsWith("/action"), { timeout: 90000 });
  await page.getByRole("button", { name: "Approve Gate" }).click();
  const rejected = await delivery;
  expect(rejected.ok()).toBe(false);
  const error = await rejected.text();
  expect(error).toContain(scenario === "staged" ? "staged changes" : scenario === "changed" ? "changed after coding" : "Failed to push");
  const state = await (await request.get(`/api/mobile/work-items/${work.id}/delivery`, { headers })).json();
  expect(state.workflow_run.status).toBe("failed");
  expect(state.retryable_git_delivery).toBe(true);
  expect((await request.post(`/api/mobile/workflows/${state.workflow_run.id}/retry-git-delivery`)).status()).toBe(401);
  if (scenario === "staged") return;
  if (scenario === "changed") await mcp("aruvi_repositories", "write_repository_file", { repository_id: repository.id, relative_path: "src/generated.txt", content: "generated by workflow test\n" });
  if (scenario === "remote") {
    await mcp("aruvi_repositories", "write_repository_file", { repository_id: repository.id, relative_path: "allow-push", content: "allow fixture push\n" });
    await expect.poll(async () => JSON.stringify(await mcp("aruvi_repositories", "list_repository_tree", { repository_id: repository.id })), { timeout: 10000 }).toContain("origin-ready");
  }
  const retryButton = page.getByRole("button", { name: "Retry Git delivery" });
  await expect(retryButton).toBeVisible();
  page.once("dialog", (dialog) => dialog.accept());
  const retry = page.waitForResponse((response) => response.url().endsWith("/retry-git-delivery"), { timeout: 90000 });
  await retryButton.click();
  const retryResponse = await retry;
  expect(retryResponse.ok(), await retryResponse.text()).toBeTruthy();
  await expect(page.locator("#deliveryStatus")).toHaveText("done", { timeout: 90000 });
  const finished = await (await request.get(`/api/mobile/work-items/${work.id}/delivery`, { headers })).json();
  expect(finished.workflow_run.status).toBe("completed");
  expect(finished.retryable_git_delivery).toBe(false);
});

test("browser key rotation rejects a stale credential revision", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Stale rotation fixture", base_url: process.env.ARUVI_TEST_MODEL_URL } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json();
  await page.goto("/remote"); await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN); await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  const card = page.locator("#providerList .tool-card").filter({ hasText: "Stale rotation fixture" });
  await card.getByText("Manage provider", { exact: true }).click();
  const input = card.getByLabel("New API key for Stale rotation fixture");
  await input.fill("synthetic-browser-key");
  const expected = { name: provider.name, base_url: provider.base_url, enabled: provider.enabled };
  // The legacy API request intentionally omits the revision for compatibility.
  expect((await request.post("/api/mobile/providers/credential", { headers, data: { id: provider.id, expected, api_key: "synthetic-other-key" } })).ok()).toBeTruthy();
  const current = (await (await request.get("/api/mobile/providers", { headers })).json()).find((item) => item.id === provider.id);
  const stale = page.waitForResponse((response) => response.url().endsWith("/api/mobile/providers/credential"));
  await card.getByRole("button", { name: "Replace API key" }).click();
  expect((await stale).status()).toBe(409);
  await expect(input).toHaveValue("synthetic-browser-key");
  const listed = await (await request.get("/api/mobile/providers", { headers })).json();
  expect(listed.find((item) => item.id === provider.id).credential_revision).toBe(current.credential_revision);
});

test("browser reviews and updates server database settings", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server database");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  expect((await request.get("/api/mobile/database-settings")).status()).toBe(401);
  expect((await request.post("/api/mobile/database-settings", { data: { path: "/tmp/no-auth.db" } })).status()).toBe(401);
  const before = await (await request.get("/api/mobile/database-settings", { headers })).json();
  expect(before.health.applied_migrations).toBeGreaterThan(0);
  expect((await request.post("/api/mobile/database-settings", { headers, data: { path: "relative.db" } })).status()).toBe(400);
  expect((await request.post("/api/mobile/database-settings", { headers, data: {} })).ok()).toBeFalsy();
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Routing", exact: true }).click();
  await expect(page.locator("#databaseStatus")).toContainText("Migrations:");
  await expect(page.locator("#databaseMigrations")).toContainText("applied");
  page.on("dialog", (dialog) => dialog.accept());
  await page.locator("#databaseOverride").fill("/tmp/isolated-new-database.db");
  const other = await request.post("/api/mcp", {
    headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}`, Accept: "application/json, text/event-stream" },
    data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_settings", arguments: { action: "set_database_path_override", arguments: { db_path: "/tmp/concurrent-database.db" } } } },
  });
  expect((await other.json()).result.isError).not.toBeTruthy();
  const conflict = page.waitForResponse(response => response.url().endsWith("/api/mobile/database-settings") && response.request().method() === "POST");
  await page.locator("#saveDatabaseOverride").click();
  expect((await conflict).status()).toBe(409);
  await expect(page.locator("#databaseOverride")).toHaveValue("/tmp/isolated-new-database.db");
  await page.getByRole("button", { name: "Discard draft and reload" }).click();
  await expect(page.locator("#databaseOverride")).toHaveValue("/tmp/concurrent-database.db");
  await page.locator("#databaseOverride").fill("/tmp/isolated-new-database.db");
  await page.locator("#saveDatabaseOverride").click();
  await expect.poll(async () => (await (await request.get("/api/mobile/database-settings", { headers })).json()).override_path).toBe("/tmp/isolated-new-database.db");
  const after = await (await request.get("/api/mobile/database-settings", { headers })).json();
  expect(after.active_path).toBe(before.active_path);
  expect(after.environment_path_set).toBeTruthy();
  await expect(page.locator("#databaseStatus")).toContainText("environment controls");
  await page.locator("#clearDatabaseOverride").click();
  await expect.poll(async () => (await (await request.get("/api/mobile/database-settings", { headers })).json()).override_path).toBeNull();
});

test("bulk agent model binding is atomic and checks confirmed targets", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const post = async (url, data) => {
    const response = await request.post(url, { headers, data });
    expect(response.ok(), await response.text()).toBeTruthy();
    return response.json();
  };
  const provider = await post("/api/mobile/providers", { name: "Bulk fixture", base_url: process.env.ARUVI_TEST_MODEL_URL });
  const model = await post("/api/mobile/models", { provider_id: provider.id, name: "bulk-fixture-model" });
  const secondModel = await post("/api/mobile/models", { provider_id: provider.id, name: "bulk-second-model" });
  for (const [name, role, enabled, employment_status] of [["Bulk developer", "developer", true, "active"], ["Bulk coder disabled", "coding", false, "active"], ["Bulk inactive developer", "developer", true, "inactive"], ["Bulk reviewer", "reviewer", true, "active"]]) {
    await post("/api/mobile/agents", { name, role, enabled, employment_status, description: "", prompt_template_ref: "", allowed_tools: [], skill_tags: [], boundaries: {} });
  }
  const agents = await (await request.get("/api/mobile/agents", { headers })).json();
  const coding = agents.filter((agent) => agent.enabled && /coding|developer/i.test(agent.role));
  const active = agents.filter((agent) => agent.enabled && agent.employment_status === "active");
  const bindings = async (modelId = model.id) => (await (await request.get("/api/mobile/agent-model-bindings", { headers })).json()).filter((binding) => binding.model_id === modelId);
  expect((await request.post("/api/mobile/agent-model-bindings/group", { data: { model_id: model.id, group: "active", expected_agent_ids: active.map((item) => item.id) } })).status()).toBe(401);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  await expect(page.locator("#bindingModel option", { hasText: "bulk-fixture-model" })).toHaveCount(1);
  await page.locator("#bindingModel").selectOption(model.id);
  const dismissed = page.waitForEvent("dialog").then((dialog) => dialog.dismiss());
  await page.locator("#bindCodingAgentsButton").click();
  await dismissed;
  await expect(page.locator("#bindCodingAgentsButton")).toBeEnabled();
  expect(await bindings()).toHaveLength(0);
  page.once("dialog", (dialog) => dialog.accept());
  await page.locator("#bindCodingAgentsButton").click();
  await expect(page.locator("#status")).toContainText(`Bound ${coding.length} agents`);
  expect((await bindings()).map((item) => item.agent_id).sort()).toEqual(coding.map((item) => item.id).sort());
  await page.locator("#bindingModel").selectOption(secondModel.id);
  const mcpGroup = async (expected) => (await (await request.post("/api/mcp", {
    headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` },
    data: { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "aruvi_agents", arguments: {
      action: "set_agent_group_model_binding", arguments: { group: "active", model_id: secondModel.id, expected_agent_ids: expected },
    } } },
  })).json()).result;
  expect((await mcpGroup(active.slice(1).map((item) => item.id))).isError).toBeTruthy();
  expect(await bindings(secondModel.id)).toHaveLength(0);
  let writes = 0;
  await page.route("**/api/mobile/agent-model-bindings/group", async (route) => {
    if (route.request().method() === "POST") { writes++; return route.fulfill({ status: 500, contentType: "application/json", body: JSON.stringify({ error: "fixture failure" }) }); }
    await route.continue();
  });
  page.once("dialog", (dialog) => dialog.accept());
  await page.locator("#bindActiveAgentsButton").click();
  await expect(page.locator("#status")).toContainText("fixture failure");
  expect(writes).toBe(1);
  expect(active.length).toBeGreaterThan(1);
  expect(await bindings(secondModel.id)).toHaveLength(0);
  await page.unroute("**/api/mobile/agent-model-bindings/group");
  await expect(page.locator("#bindActiveAgentsButton")).toBeEnabled();
  page.once("dialog", (dialog) => dialog.accept());
  await page.locator("#bindActiveAgentsButton").click();
  await expect(page.locator("#status")).toContainText(`Bound ${active.length} agents`);
  expect((await bindings(secondModel.id)).map((item) => item.agent_id).sort()).toEqual(active.map((item) => item.id).sort());
  expect((await bindings()).map((item) => item.agent_id)).toContain(agents.find((agent) => agent.name === "Bulk inactive developer").id);
  const result = await mcpGroup(active.map((item) => item.id));
  expect(result.isError, JSON.stringify(result)).not.toBeTruthy();
  expect(result.structuredContent.result.map((item) => item.agent_id).sort()).toEqual(active.map((item) => item.id).sort());
});

test("agent model inspection reports bindings and discovery in browser and MCP", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const post = async (url, data) => {
    const response = await request.post(url, { headers, data });
    expect(response.ok()).toBeTruthy();
    return response.json();
  };
  const provider = await post("/api/mobile/providers", { name: "Readiness fixture", base_url: process.env.ARUVI_TEST_MODEL_URL });
  const model = await post("/api/mobile/models", { provider_id: provider.id, name: "browser-test-model" });
  const missing = await post("/api/mobile/models", { provider_id: provider.id, name: "not-advertised-model" });
  const agent = await post("/api/mobile/agents", { name: "Readiness agent", role: "developer", description: "", prompt_template_ref: "", allowed_tools: [], skill_tags: [], boundaries: {}, enabled: true, employment_status: "active" });
  const url = `/api/mobile/agents/${agent.id}/model-readiness`;
  expect((await request.get(url)).status()).toBe(401);
  const fallback = await (await request.get(url, { headers })).json();
  expect(fallback.selection).toBe("fallback");
  await post("/api/mobile/agent-model-bindings", { agent_id: agent.id, model_id: model.id });
  const direct = await (await request.get(url, { headers })).json();
  expect(direct).toMatchObject({ selection: "binding", model_id: model.id, discovery: "advertised" });
  const mcp = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 91, method: "tools/call", params: { name: "aruvi_agents", arguments: { action: "inspect_agent_model", arguments: { agent_id: agent.id } } } } });
  const result = (await mcp.json()).result;
  expect(result.isError).not.toBeTruthy();
  expect(JSON.stringify(result)).toContain("advertised");
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  await expect(page.locator("#bindingAgent option", { hasText: "Readiness agent" })).toHaveCount(1);
  await page.locator("#bindingAgent").selectOption(agent.id);
  await page.locator("#checkAgentModelButton").click();
  await expect(page.locator("#agentModelReadiness")).toContainText("advertised by provider");
  await post("/api/mobile/agent-model-bindings", { agent_id: agent.id, model_id: missing.id });
  await page.locator("#checkAgentModelButton").click();
  await expect(page.locator("#agentModelReadiness")).toContainText("not advertised by provider");
});

test("transcription language format is configurable across browser and MCP", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const base_url = process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/array-voice/v1");
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Array voice fixture", base_url } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json();
  const url = `/api/mobile/providers/${provider.id}/transcription-language-mode`;
  expect((await request.get(url)).status()).toBe(401);
  expect(await (await request.get(url, { headers })).json()).toMatchObject({ mode: "auto", raw: null });
  expect((await request.post(url, { headers, data: { expected_raw: null, mode: "invalid" } })).status()).toBe(400);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  const selector = page.getByLabel("Transcription language field for Array voice fixture");
  await expect(selector).toBeEnabled();
  await selector.selectOption("array");
  await expect.poll(async () => (await (await request.get(url, { headers })).json()).mode).toBe("array");
  const payload = { provider_id: provider.id, model_name: "proxy-model", audio_bytes_base64: Buffer.from("synthetic audio").toString("base64"), mime_type: "audio/wav", locale: "ta-IN" };
  const browser = await request.post("/api/mobile/speech/transcribe", { headers, data: payload });
  expect(browser.ok(), await browser.text()).toBeTruthy();
  expect((await browser.json()).transcript).toBe("Array language transcript");
  const mcp = async (name, action, args) => (await (await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 92, method: "tools/call", params: { name, arguments: { action, arguments: args } } } })).json()).result;
  expect((await mcp("aruvi_speech", "transcribe_audio", payload)).structuredContent.result.transcript).toBe("Array language transcript");
  expect((await mcp("aruvi_models", "get_provider_transcription_language_mode", { id: provider.id })).structuredContent.result.mode).toBe("array");
  expect((await mcp("aruvi_models", "set_provider_transcription_language_mode", { id: provider.id, mode: "singular" })).isError).not.toBeTruthy();
  expect((await request.post(url, { headers, data: { expected_raw: "array", mode: "auto" } })).status()).toBe(409);
  expect((await mcp("aruvi_models", "set_provider_transcription_language_mode", { id: provider.id, mode: "unsafe" })).isError).toBeTruthy();
  expect((await mcp("aruvi_models", "delete_provider", { id: provider.id })).isError).not.toBeTruthy();
  const setting = await mcp("aruvi_settings", "get_setting", { key: `model.provider.${provider.id}.transcription_language_mode` });
  expect(setting.structuredContent.result.value).toBeNull();
});

test("provider streaming usage is opt-in across browser and MCP", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const base = process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/usage/v1");
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Usage fixture", base_url: base } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json();
  const url = `/api/mobile/providers/${provider.id}/stream-usage`;
  expect((await request.get(url)).status()).toBe(401);
  expect(await (await request.get(url, { headers })).json()).toMatchObject({ enabled: false, raw: null });
  const body = { provider_id: provider.id, model_name: "fixture", messages: [{ role: "user", content: "hello" }] };
  const stream = async () => {
    const result = await request.post("/api/mobile/chat/stream", { headers, data: body });
    expect(result.ok()).toBeTruthy();
    return (await result.text()).trim().split("\n").map(JSON.parse);
  };
  await stream();
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Models", exact: true }).click();
  const toggle = page.getByLabel("Request streaming usage for Usage fixture");
  await expect(toggle).toBeEnabled();
  await toggle.check();
  await expect.poll(async () => (await (await request.get(url, { headers })).json()).enabled).toBe(true);
  const events = await stream();
  expect(events.at(-1)).toMatchObject({ type: "done", metadata: { usage: { prompt_tokens: 3, completion_tokens: 1 } } });
  const buffered = await request.post("/api/mobile/chat/completions", { headers, data: body });
  expect(buffered.ok()).toBeTruthy();
  const stats = await (await request.get(process.env.ARUVI_TEST_MODEL_URL.replace(/\/v1\/?$/, "/usage/stats"))).json();
  expect(stats.slice(-3)).toEqual([{stream:true,stream_options:null},{stream:true,stream_options:{include_usage:true}},{stream:false,stream_options:null}]);
  const mcp = async (action, args) => (await (await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 92, method: "tools/call", params: { name: "aruvi_models", arguments: { action, arguments: args } } } })).json()).result;
  expect((await mcp("get_provider_stream_usage", { id: provider.id })).structuredContent.result.enabled).toBe(true);
  expect((await mcp("set_provider_stream_usage", { id: provider.id, enabled: false })).isError).not.toBeTruthy();
  expect((await request.post(url, { headers, data: { expected_raw: "true", enabled: false } })).status()).toBe(409);
  expect((await (await request.get(url, { headers })).json()).enabled).toBe(false);
  expect((await mcp("delete_provider", { id: provider.id })).isError).not.toBeTruthy();
  const setting = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 93, method: "tools/call", params: { name: "aruvi_settings", arguments: { action: "get_setting", arguments: { key: `model.provider.${provider.id}.stream_usage` } } } } });
  expect((await setting.json()).result.structuredContent.result.value).toBeNull();
});

test("browser contact defaults preserve drafts and reject stale MCP edits", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  expect((await request.get("/api/mobile/planner/contact-defaults")).status()).toBe(401);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Routing", exact: true }).click();
  await expect(page.locator("#saveContactDefaults")).toBeEnabled();
  await page.locator("#contactDefaultTarget").fill("+15550000002");
  await page.locator("#contactDefaultMessage").fill("Saved opening");
  await page.locator("#saveContactDefaults").click();
  await expect(page.locator("#status")).toContainText("Contact defaults saved");
  await page.locator("#useContactDefaults").click();
  await expect(page.locator("#plannerContactTo")).toHaveValue("+15550000002");
  await expect(page.locator("#plannerContactMessage")).toHaveValue("Saved opening");
  await page.locator("#plannerContactMessage").fill("Unsaved contact draft");
  const response = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 7, method: "tools/call", params: { name: "aruvi_settings", arguments: { action: "set_setting", arguments: { key: "planner.contact_opening_message", value: "MCP update" } } } } });
  expect((await response.json()).result.isError).not.toBeTruthy();
  await page.locator("#contactDefaultTarget").fill("+15550000003");
  await page.locator("#saveContactDefaults").click();
  await expect(page.locator("#status")).toContainText("Contact defaults changed");
  expect((await (await request.get("/api/mobile/planner/contact-defaults", { headers })).json()).raw).toEqual(["+15550000002", "MCP update"]);
  await page.locator("#refreshContactDefaults").click();
  await expect(page.locator("#contactDefaultMessage")).toHaveValue("MCP update");
  await expect(page.locator("#plannerContactMessage")).toHaveValue("Unsaved contact draft");
});

test("browser Twilio settings mask credentials and reject stale rotation", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  expect((await request.get("/api/mobile/twilio-settings")).status()).toBe(401);
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Routing", exact: true }).click();
  await expect(page.locator("#saveTwilioSettings")).toBeEnabled();
  await page.locator("#twilioAccountSid").fill("ACbrowserfixture");
  await page.locator("#twilioWhatsappFrom").fill("whatsapp:+15550000000");
  await page.locator("#twilioVoiceFrom").fill("+15550000000");
  await page.locator("#twilioWebhookUrl").fill("https://example.invalid");
  await page.locator("#twilioTokenAction").selectOption("replace");
  await page.locator("#twilioNewToken").fill("private-browser-token");
  await page.locator("#saveTwilioSettings").click();
  await expect(page.locator("#status")).toContainText("Twilio settings saved");
  await expect(page.locator("#twilioNewToken")).toHaveValue("");
  await expect(page.locator("#twilioOverrideStatus")).toContainText("stored token is configured");
  const current = await (await request.get("/api/mobile/twilio-settings", { headers })).json();
  expect(JSON.stringify(current)).not.toContain("private-browser-token");
  expect(current.raw).toEqual(["ACbrowserfixture", "whatsapp:+15550000000", "+15550000000", "https://example.invalid"]);
  const invalid = await request.post("/api/mobile/twilio-settings", { headers, data: { expected: current.raw, token_revision: current.token_revision, values: ["ACbrowserfixture", "", "", "https://user:secret@example.invalid"], token_action: "keep", token: null } });
  expect(invalid.status()).toBe(400);
  const changed = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 4, method: "tools/call", params: { name: "aruvi_settings", arguments: { action: "set_setting", arguments: { key: "twilio.auth_token", value: "private-mcp-token" } } } } });
  expect((await changed.json()).result.isError).not.toBeTruthy();
  await page.locator("#twilioAccountSid").fill("ACstale");
  await page.locator("#twilioTokenAction").selectOption("replace");
  await page.locator("#twilioNewToken").fill("private-stale-token");
  await page.locator("#saveTwilioSettings").click();
  await expect(page.locator("#status")).toContainText("Twilio settings changed");
  await expect(page.locator("#twilioNewToken")).toHaveValue("private-stale-token");
  const after = await (await request.get("/api/mobile/twilio-settings", { headers })).json();
  expect(after.raw[0]).toBe("ACbrowserfixture");
  expect(after.token_revision).not.toBe(current.token_revision);
  expect(JSON.stringify(after)).not.toContain("private-mcp-token");
  await page.locator("#refreshTwilioSettings").click();
  await expect(page.locator("#twilioNewToken")).toHaveValue("");
  await page.locator("#twilioTokenAction").selectOption("clear");
  page.once("dialog", (dialog) => dialog.accept());
  await page.locator("#saveTwilioSettings").click();
  await expect(page.locator("#twilioOverrideStatus")).toContainText("No stored token is configured");
  const legacy = await request.post("/api/mcp", { headers: { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` }, data: { jsonrpc: "2.0", id: 5, method: "tools/call", params: { name: "aruvi_settings", arguments: { action: "set_setting", arguments: { key: "twilio.webhook_base_url", value: "https://user:private-legacy-secret@example.invalid" } } } } });
  expect((await legacy.json()).result.isError).not.toBeTruthy();
  const unsafe = await request.get("/api/mobile/twilio-settings", { headers });
  expect(unsafe.status()).toBe(409);
  expect(await unsafe.text()).not.toContain("private-legacy-secret");
});

test("browser continuous voice conversation uses Studio transcription and chat", async ({ page, request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server and simulated provider");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MOBILE_API_TOKEN}` };
  const created = await request.post("/api/mobile/providers", { headers, data: { name: "Continuous voice fixture", base_url: process.env.ARUVI_TEST_MODEL_URL } });
  expect(created.ok()).toBeTruthy();
  const provider = await created.json();
  const model = await request.post("/api/mobile/models", { headers, data: { provider_id: provider.id, name: "browser-test-model" } });
  expect(model.ok()).toBeTruthy();
  await page.addInitScript(() => {
    window.fixtureVoiceMicCalls = 0; window.fixtureVoiceStops = 0;
    Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: { getUserMedia: async () => {
      window.fixtureVoiceMicCalls++;
      return { getTracks: () => [{ stop() { window.fixtureVoiceStops++; } }] };
    } } });
    window.AudioContext = class {
      constructor() { this.sampleRate = 16000; this.destination = {}; }
      createMediaStreamSource() { return { connect() {}, disconnect() {} }; }
      createScriptProcessor() { return { connect() {
        if (window.fixtureVoiceMicCalls !== 1) return;
        // A short answer occupies 200 ms in one real-sized capture buffer.
        setTimeout(() => { const shortAnswer = new Float32Array(4096); shortAnswer.fill(0.5, 0, 3200); for (const chunk of [shortAnswer, ...Array.from({ length: 5 }, () => new Float32Array(4096))]) this.onaudioprocess({ inputBuffer: { getChannelData: () => chunk }, outputBuffer: { getChannelData: () => new Float32Array(chunk.length) } }); }, 30);
      }, disconnect() {} }; }
      async close() {}
    };
    window.SpeechSynthesisUtterance = class { constructor(text) { this.text = text; } };
    Object.defineProperty(window, "speechSynthesis", { configurable: true, value: { cancel() {}, speak(utterance) { window.fixtureVoiceFinishSpeech = () => utterance.onend(); } } });
  });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#providerInput").fill(provider.id);
  await page.locator("#modelInput").fill("browser-test-model");
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await expect(page.getByLabel("Transcription provider", { exact: true }).locator(`option[value="${provider.id}"]`)).toHaveCount(1);
  await page.getByLabel("Transcription provider", { exact: true }).selectOption(provider.id);
  await page.getByLabel("Transcription model", { exact: true }).fill("synthetic-stt-model");
  await page.getByLabel("Speech locale", { exact: true }).fill("en-US");
  await page.getByRole("button", { name: "Start voice conversation" }).click();
  await expect(page.locator("#voiceConversation")).toContainText("Synthetic microphone transcript");
  await expect(page.locator("#voiceConversation")).toContainText("Container provider reply");
  expect(await page.evaluate(() => window.fixtureVoiceMicCalls)).toBe(1);
  await page.evaluate(() => window.fixtureVoiceFinishSpeech());
  await expect.poll(() => page.evaluate(() => window.fixtureVoiceMicCalls)).toBe(2);
  await page.getByRole("button", { name: "End voice conversation" }).click();
  await expect(page.getByRole("button", { name: "Start voice conversation" })).toBeEnabled();
  expect(await page.evaluate(() => window.fixtureVoiceStops)).toBe(2);
});

test("continuous voice discards a silent capture", async ({ page }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable Studio server");
  await page.addInitScript(() => {
    window.fixtureSilentMicCalls = 0; window.fixtureSilentStops = 0;
    Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: { getUserMedia: async () => {
      window.fixtureSilentMicCalls++;
      return { getTracks: () => [{ stop() { window.fixtureSilentStops++; } }] };
    } } });
    window.AudioContext = class {
      constructor() { this.sampleRate = 16000; this.destination = {}; }
      createMediaStreamSource() { return { connect() {}, disconnect() {} }; }
      createScriptProcessor() { return { connect() {
        if (window.fixtureSilentMicCalls !== 1) return;
        setTimeout(() => { const chunk = new Float32Array(288000); this.onaudioprocess({ inputBuffer: { getChannelData: () => chunk }, outputBuffer: { getChannelData: () => new Float32Array(chunk.length) } }); }, 30);
      }, disconnect() {} }; }
      async close() {}
    };
  });
  let transcriptions = 0;
  page.on("request", (request) => { if (request.url().endsWith("/api/mobile/speech/transcribe")) transcriptions++; });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.getByRole("button", { name: "Start voice conversation" }).click();
  await expect.poll(() => page.evaluate(() => window.fixtureSilentMicCalls)).toBe(2);
  expect(transcriptions).toBe(0);
  await page.getByRole("button", { name: "End voice conversation" }).click();
  await expect(page.getByRole("button", { name: "Start voice conversation" })).toBeEnabled();
  expect(await page.evaluate(() => window.fixtureSilentStops)).toBe(2);
});

test("continuous voice reports a context that remains suspended", async ({ page }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable Studio server");
  await page.addInitScript(() => {
    window.suspendedStops = 0; window.suspendedCloses = 0;
    Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: { getUserMedia: async () => ({ getTracks: () => [{ stop() { window.suspendedStops++; } }] }) } });
    window.AudioContext = class {
      constructor() { this.state = "suspended"; this.sampleRate = 16000; this.destination = {}; }
      async resume() {}
      async close() { window.suspendedCloses++; }
    };
  });
  let transcriptions = 0;
  page.on("request", (request) => { if (request.url().endsWith("/api/mobile/speech/transcribe")) transcriptions++; });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.getByRole("button", { name: "Start voice conversation" }).click();
  await expect(page.locator("#voiceMeta")).toHaveText("Microphone audio could not start in this browser.");
  await expect(page.getByRole("button", { name: "Start voice conversation" })).toBeEnabled();
  expect(await page.evaluate(() => [window.suspendedStops, window.suspendedCloses])).toEqual([1, 1]);
  expect(transcriptions).toBe(0);
});

test("continuous voice releases a microphone while audio resume is pending", async ({ page }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable Studio server");
  await page.addInitScript(() => {
    window.pendingVoiceStops = 0; window.pendingVoiceCloses = 0; window.pendingVoiceResumes = 0;
    Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: { getUserMedia: async () => ({ getTracks: () => [{ stop() { window.pendingVoiceStops++; } }] }) } });
    window.AudioContext = class {
      constructor() { this.state = "suspended"; this.sampleRate = 16000; this.destination = {}; }
      resume() { window.pendingVoiceResumes++; return new Promise((resolve) => { window.finishVoiceResume = resolve; }); }
      async close() { window.pendingVoiceCloses++; }
    };
  });
  let transcriptions = 0;
  page.on("request", (request) => { if (request.url().endsWith("/api/mobile/speech/transcribe")) transcriptions++; });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.getByRole("button", { name: "Start voice conversation" }).click();
  await expect.poll(() => page.evaluate(() => window.pendingVoiceResumes)).toBe(1);
  await page.getByRole("button", { name: "End voice conversation" }).click();
  await expect(page.getByRole("button", { name: "Start voice conversation" })).toBeEnabled();
  expect(await page.evaluate(() => [window.pendingVoiceStops, window.pendingVoiceCloses])).toEqual([1, 1]);
  await page.evaluate(() => window.finishVoiceResume());
  await expect(page.locator("#voiceMeta")).toHaveText("Voice conversation stopped.");
  expect(transcriptions).toBe(0);
});

test("browser navigation discards manual voice capture", async ({ page }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable Studio server");
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  await page.addInitScript(() => {
    window.fixtureManualStops = 0;
    Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: { getUserMedia: async () => ({ getTracks: () => [{ stop() { window.fixtureManualStops++; } }] }) } });
    window.AudioContext = class {
      constructor() { this.sampleRate = 16000; this.destination = {}; }
      createMediaStreamSource() { return { connect() {}, disconnect() {} }; }
      createScriptProcessor() { return { connect() {}, disconnect() {} }; }
      async close() {}
    };
  });
  let transcriptions = 0;
  page.on("request", (request) => { if (request.url().endsWith("/api/mobile/speech/transcribe")) transcriptions++; });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.locator("#voiceRecordButton").click();
  await expect(page.locator("#voiceRecordButton")).toHaveText("Stop");
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.fixtureManualStops)).toBe(1);
  expect(transcriptions).toBe(0);
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await expect(page.locator("#voiceMeta")).toHaveText("Recording discarded.");
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await page.locator("#chatRecordButton").click();
  await expect(page.locator("#chatRecordButton")).toHaveText("Stop recording");
  await page.getByRole("button", { name: "Planner", exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.fixtureManualStops)).toBe(2);
  expect(transcriptions).toBe(0);
});

test("chat recording releases a microphone granted after navigation", async ({ page }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable Studio server");
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  await page.addInitScript(() => {
    window.fixtureChatStops = 0;
    Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: {
      getUserMedia: () => new Promise((resolve) => { window.resolveChatMicrophone = () => resolve({ getTracks: () => [{ stop() { window.fixtureChatStops++; } }] }); }),
    } });
  });
  let transcriptions = 0;
  page.on("request", (request) => { if (request.url().endsWith("/api/mobile/speech/transcribe")) transcriptions++; });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await page.locator("#chatComposer").fill("Unsent chat draft");
  await page.locator("#chatRecordButton").click();
  await expect.poll(() => page.evaluate(() => typeof window.resolveChatMicrophone)).toBe("function");
  await page.getByRole("button", { name: "Planner", exact: true }).click();
  await page.evaluate(() => window.resolveChatMicrophone());
  await expect.poll(() => page.evaluate(() => window.fixtureChatStops)).toBe(1);
  expect(transcriptions).toBe(0);
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await expect(page.locator("#chatComposer")).toHaveValue("Unsent chat draft");
  await expect(page.locator("#chatVoiceMeta")).toHaveText("Recording discarded.");
});

test("chat recording ignores a transcription that finishes after navigation", async ({ page }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable Studio server");
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: { getUserMedia: async () => ({ getTracks: () => [{ stop() {} }] }) } });
    window.AudioContext = class {
      constructor() { this.sampleRate = 16000; this.destination = {}; }
      createMediaStreamSource() { return { connect() {}, disconnect() {} }; }
      createScriptProcessor() { return { connect() { setTimeout(() => this.onaudioprocess({ inputBuffer: { getChannelData: () => new Float32Array([0.4]) }, outputBuffer: { getChannelData: () => new Float32Array(1) } }), 10); }, disconnect() {} }; }
      async close() {}
    };
  });
  let release, markStarted;
  const started = new Promise((resolve) => { markStarted = resolve; });
  const gate = new Promise((resolve) => { release = resolve; });
  await page.route("**/api/mobile/speech/transcribe", async (route) => {
    markStarted(); await gate;
    await route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ transcript: "late transcript" }) }).catch(() => {});
  });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await page.locator("#chatComposer").fill("Unsent chat draft");
  await page.locator("#chatRecordButton").click();
  await expect(page.locator("#chatRecordButton")).toHaveText("Stop recording");
  await page.waitForTimeout(50);
  await page.locator("#chatRecordButton").click();
  await started;
  await page.getByRole("button", { name: "Planner", exact: true }).click();
  release();
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await expect(page.locator("#chatComposer")).toHaveValue("Unsent chat draft");
  await expect(page.locator("#chatVoiceMeta")).toHaveText("Recording discarded.");
});

test("manual voice resumes suspended audio and releases it when navigation interrupts resume", async ({ page }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable Studio server");
  if (process.env.ARUVI_TEST_REMOTE_HTML_SOURCE === "1") {
    const html = sourceRemoteHtml();
    await page.route("**/remote", (route) => route.fulfill({ contentType: "text/html", body: html }));
  }
  await page.addInitScript(() => {
    window.manualResumes = 0; window.manualStops = 0; window.manualCloses = 0;
    Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: { getUserMedia: async () => ({ getTracks: () => [{ stop() { window.manualStops++; } }] }) } });
    window.AudioContext = class {
      constructor() { this.state = "suspended"; this.sampleRate = 16000; this.destination = {}; }
      resume() {
        window.manualResumes++;
        if (window.manualResumes === 1) { this.state = "running"; return Promise.resolve(); }
        if (window.manualResumes === 2) return new Promise((resolve) => { window.finishManualResume = resolve; });
        return Promise.resolve(); // Simulate a browser that remains suspended.
      }
      createMediaStreamSource() { return { connect() {}, disconnect() {} }; }
      createScriptProcessor() { return { connect() {}, disconnect() {} }; }
      async close() { window.manualCloses++; }
    };
  });
  let transcriptions = 0;
  page.on("request", (request) => { if (request.url().endsWith("/api/mobile/speech/transcribe")) transcriptions++; });
  await page.goto("/remote");
  await page.locator("#tokenInput").fill(process.env.ARUVI_MOBILE_API_TOKEN);
  await page.locator("#saveButton").click();
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.locator("#voiceRecordButton").click();
  await expect(page.locator("#voiceRecordButton")).toHaveText("Stop");
  expect(await page.evaluate(() => window.manualResumes)).toBe(1);
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.manualStops)).toBe(1);
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await page.locator("#voiceRecordButton").click();
  await expect.poll(() => page.evaluate(() => window.manualResumes)).toBe(2);
  await page.getByRole("button", { name: "Chat", exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.manualStops)).toBe(2);
  await expect.poll(() => page.evaluate(() => window.manualCloses)).toBe(2);
  await page.evaluate(() => window.finishManualResume());
  await page.getByRole("button", { name: "Voice", exact: true }).click();
  await expect(page.locator("#voiceRecordButton")).toHaveText("Record");
  await expect(page.locator("#voiceMeta")).toHaveText("Recording discarded.");
  await page.locator("#voiceRecordButton").click();
  await expect(page.locator("#voiceMeta")).toHaveText("Microphone audio could not start in this browser.");
  await expect.poll(() => page.evaluate(() => window.manualStops)).toBe(3);
  await expect.poll(() => page.evaluate(() => window.manualCloses)).toBe(3);
  await expect(page.locator("#voiceRecordButton")).toHaveText("Record");
  expect(transcriptions).toBe(0);
});

test("MCP exposes scoped work summaries and attachment inventory", async ({ request }) => {
  test.skip(process.env.ARUVI_ISOLATED_WORKFLOW !== "1", "Requires a disposable server");
  const headers = { Authorization: `Bearer ${process.env.ARUVI_MCP_API_TOKEN}` };
  const invoke = async (name, arguments_) => {
    const response = await request.post("/api/mcp", { headers, data: {
      jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: arguments_ },
    } });
    expect(response.ok()).toBeTruthy();
    const rpc = (await response.json()).result;
    expect(rpc.isError).not.toBeTruthy();
    return rpc.structuredContent.result;
  };
  const discovery = await request.post("/api/mcp", { headers, data: { jsonrpc: "2.0", id: 2, method: "tools/list", params: {} } });
  const names = (await discovery.json()).result.tools.map((tool) => tool.name);
  expect(names).toContain("work_items.summarize_by_scope");
  expect(names).toContain("repositories.attachments.list_all");
  const product = await invoke("catalog.products.create", { name: "MCP scoped summary fixture" });
  const other = await invoke("catalog.products.create", { name: "Other summary fixture" });
  await invoke("work_items.create", { productId: product.id, title: "Scoped task", workItemType: "task" });
  await invoke("work_items.create", { productId: other.id, title: "Other task", workItemType: "task" });
  const rows = await invoke("work_items.summarize_by_scope", { productId: product.id });
  expect(rows).toHaveLength(1);
  expect(rows[0]).toMatchObject({ product_id: product.id, total_count: 1 });
  expect(await invoke("aruvi_work_items", { action: "summarize_work_items_by_scope", arguments: { product_id: product.id } })).toEqual(rows);
  const all = await invoke("work_items.summarize_by_scope", {});
  expect(all.some((row) => row.product_id === product.id)).toBeTruthy();
  expect(all.some((row) => row.product_id === other.id)).toBeTruthy();
  await invoke("repositories.workspaces.create_for_scope", { productId: product.id, preferredPath: "/repositories/mcp-scope-summary-fixture" });
  const attachments = await invoke("repositories.attachments.list_all", {});
  expect(attachments.some((row) => row.scope_type === "product" && row.scope_id === product.id)).toBeTruthy();
  expect(await invoke("aruvi_repositories", { action: "list_all_repository_attachments", arguments: {} })).toEqual(attachments);
});
