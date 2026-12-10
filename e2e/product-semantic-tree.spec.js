import { test, expect } from "./support/test.js";

test("desktop reset sends the displayed product name to the backend", async ({ page }) => {
  await page.goto("/products");
  await page.getByRole("button", { name: "Product Management" }).click();
  await page.getByRole("button", { name: "Reset Plan", exact: true }).click();
  await page.getByPlaceholder("Calculator", { exact: true }).fill("Calculator");
  await page.getByLabel("I understand the product areas, capabilities, and features will be deleted.").check();
  await page.getByRole("button", { name: "Reset Plan", exact: true }).last().click();
  await expect.poll(() => page.evaluate(() => window.__ARUVI_E2E__.getInvokeCalls("reset_product_plan")))
    .toEqual([expect.objectContaining({ args: expect.objectContaining({ expectedName: "Calculator" }) })]);
});

test("product overview opens the selected nested delivery task", async ({ page }) => {
  await page.goto("/products");
  await page.getByRole("button", { name: "Product Overview", exact: true }).click();
  await page.getByRole("button", { name: "Load delivery items" }).click();
  await page.getByText("Core Math Engine", { exact: true }).click();
  await page.getByText("Expression Evaluation", { exact: true }).click();
  await page.getByText("Scientific Mode Slice", { exact: true }).click();
  await page.getByText("Load selected story tasks through get_sub_work_items", { exact: true }).click();
  await expect(page).toHaveURL(/\/work-items\/work-item-calc-feature-multi-task-one$/);
});

test("product management exposes area, capability, feature, and work item tabs", async ({ page }) => {
  await page.goto("/products");

  await expect(page.getByRole("heading", { name: "Products" })).toBeVisible();
  await page.getByRole("button", { name: "Product Management" }).click();

  await expect(page.getByRole("button", { name: "Product Areas" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Capabilities" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Features" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Work Items" })).toBeVisible();
  await expect(page.getByText("Core Math Engine", { exact: true }).first()).toBeVisible();
  await expect(page.getByRole("button", { name: "+ Product Area" })).toBeVisible();

  await page.getByRole("button", { name: "Capabilities" }).click();
  await expect(page.getByText("Expression Evaluation", { exact: true }).first()).toBeVisible();
  await expect(page.getByRole("button", { name: "+ Capability" })).toBeVisible();

  await page.getByRole("button", { name: "Features" }).click();
  await expect(page.getByText("Scientific Mode Slice", { exact: true }).first()).toBeVisible();
  await expect(page.getByRole("button", { name: "+ Feature" })).toBeVisible();

  await page.getByRole("button", { name: "Work Items" }).click();
  await expect(page.getByText("Ship scientific mode slice checklist", { exact: true }).first()).toBeVisible();
  await expect(page.getByText("Story Details", { exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: "Open Builder" })).toBeVisible();

  await page.getByRole("button", { name: "+ Story" }).click();
  await expect(page.getByLabel("Story title")).toBeVisible();
  await page.getByLabel("Story title").fill("Validate option payoff story");
  await page.getByLabel("Problem Statement").fill("Option payoff needs deterministic validation.");
  await page.getByLabel("Description").fill("Confirm option payoff output is deterministic.");
  await page.getByLabel("Acceptance Criteria").fill("Payoff output is reproducible for the same inputs.");
  await page.getByRole("button", { name: "Add Story" }).click();
  await expect(page.getByText("Validate option payoff story", { exact: true }).first()).toBeVisible();
  await expect(page.getByText("Option payoff needs deterministic validation.", { exact: true })).toBeVisible();

  await page.getByRole("button", { name: "Edit" }).last().click();
  await expect(page.getByLabel("Story title")).toBeVisible();
  await page.getByLabel("Story title").fill("Validate option payoff story edited");
  await page.getByRole("button", { name: "Save Story" }).click();
  await expect(page.getByText("Validate option payoff story edited", { exact: true }).first()).toBeVisible();

  await page.getByRole("button", { name: "+ Task" }).click();
  await expect(page.getByLabel("Task title")).toBeVisible();
  await page.getByLabel("Task title").fill("Add payoff fixture");
  await page.getByLabel("Description").fill("Create a fixture for deterministic option payoff output.");
  await page.getByRole("button", { name: "Add Task" }).click();
  await expect(page.getByText("Add payoff fixture", { exact: true })).toBeVisible();

  await page.getByRole("button", { name: "Edit" }).last().click();
  await expect(page.getByLabel("Task title")).toBeVisible();
  await page.getByLabel("Task title").fill("Add payoff fixture edited");
  await page.getByRole("button", { name: "Save Task" }).click();
  await expect(page.getByText("Add payoff fixture edited", { exact: true })).toBeVisible();

  await page.getByRole("button", { name: "Delete" }).last().click();
  await page.getByLabel("Type the title to confirm").fill("Add payoff fixture edited");
  await page.getByRole("checkbox").check();
  await page.getByRole("button", { name: "Delete task" }).click();
  await expect(page.getByText("Add payoff fixture edited", { exact: true })).toHaveCount(0);

  await page.getByRole("button", { name: "Delete" }).last().click();
  await page.getByLabel("Type the title to confirm").fill("Validate option payoff story edited");
  await page.getByRole("checkbox").check();
  await page.getByRole("button", { name: "Delete story" }).click();
  await expect(page.getByText("Validate option payoff story edited", { exact: true })).toHaveCount(0);
});

test("delivery builder shows owner badges and product-level ownership", async ({ page }) => {
  await page.goto("/work-items");

  await expect(page.getByRole("heading", { name: "Delivery / Builder" })).toBeVisible();
  await expect(page.getByText("Publish keyboard shortcuts guide")).toBeVisible();
  await expect(page.getByText("Owner: Product", { exact: true })).toBeVisible();
  await expect(page.getByText("Owner: Capability", { exact: true }).first()).toBeVisible();
  await expect(page.getByText("Calculator / Core Math Engine / Expression Evaluation", { exact: true })).toBeVisible();
  await expect(page.getByText("Owner: Feature", { exact: true }).first()).toBeVisible();
  await expect(page.getByText("Calculator / Core Math Engine / Expression Evaluation / Scientific Mode Slice", { exact: true }).first()).toBeVisible();
});

test("delivery backlog virtualizes large work-item pages and polls only rendered rows", async ({ page }) => {
  await page.goto("/");
  await page.evaluate(() => window.__ARUVI_E2E__.seedLargeBacklog(120));
  await page.getByTestId("nav-work-items").click();

  await expect(page.getByRole("heading", { name: "Delivery / Builder" })).toBeVisible();
  await expect(page.getByText("Virtual backlog story 001", { exact: true })).toBeVisible();
  await expect(page.getByText("Virtual backlog story 050", { exact: true })).toHaveCount(0);
  await page.waitForTimeout(200);

  const initialWorkflowPolls = await page.evaluate(() =>
    window.__ARUVI_E2E__.getInvokeCallCount("get_latest_workflow_run_for_work_item"),
  );
  expect(initialWorkflowPolls).toBeGreaterThan(0);
  expect(initialWorkflowPolls).toBeLessThan(40);

  await page.getByTestId("work-item-virtual-list").evaluate((element) => {
    element.scrollTo(0, 6200);
    element.dispatchEvent(new Event("scroll", { bubbles: true }));
  });
  await expect(page.getByText("Virtual backlog story 050", { exact: true })).toBeVisible();
});

test("product management renders every child task for the selected story", async ({ page }) => {
  await page.goto("/products");

  await page.getByRole("button", { name: "Product Management" }).click();
  await page.getByRole("button", { name: "Work Items" }).click();
  await page.getByText("Make story task lists reliable after task creation", { exact: true }).click();

  await expect(page.getByText("Make story task lists reliable after task creation", { exact: true }).first()).toBeVisible();
  await expect(page.getByText("Load selected story tasks through get_sub_work_items", { exact: true })).toBeVisible();
  await expect(page.getByText("Add regression coverage for multi-task story display", { exact: true })).toBeVisible();
  await expect(page.getByText("Tasks", { exact: true })).toBeVisible();
});

test("product overview edit preserves the selected product area across navigation", async ({ page }) => {
  await page.goto("/product-overview");
  await expect(page.getByRole("heading", { name: "Product Book" })).toBeVisible();
  await page.evaluate(() => {
    const bridge = window.__ARUVI_E2E__, original = bridge.invoke;
    bridge.invoke = (command, args) => {
      if (command !== "update_product_area") return original(command, args);
      window.__savedArea = args.request;
      return Promise.resolve({ id: args.request.id });
    };
  });
  await page.getByRole("button", { name: "Edit Product Area", exact: true }).first().click();
  await expect(page.getByText("Edit Product Area: Core Math Engine", { exact: true })).toBeVisible();
  await expect(page.locator('input[value="Core Math Engine"]')).toBeVisible();
  await page.locator('input[value="Core Math Engine"]').fill("Core Math Engine revised");
  await page.getByRole("button", { name: "Save Product Area" }).click();
  await expect.poll(() => page.evaluate(() => window.__savedArea)).toMatchObject({
    id: "calc-core-math-engine", name: "Core Math Engine revised",
  });
});

test("product overview edit preserves the selected capability across navigation", async ({ page }) => {
  await page.goto("/product-overview");
  await page.evaluate(() => {
    const bridge = window.__ARUVI_E2E__, original = bridge.invoke;
    bridge.invoke = (command, args) => {
      if (command !== "update_capability") return original(command, args);
      window.__savedCapability = args.request;
      return Promise.resolve({ id: args.request.id });
    };
  });
  await page.getByText("Core Math Engine", { exact: true }).click();
  await expect(page.getByText("Expression Evaluation", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Edit Capability", exact: true }).first().click();
  await expect(page.getByText("Edit Capability: Expression Evaluation", { exact: true })).toBeVisible();
  await expect(page.locator('input[value="Expression Evaluation"]')).toBeVisible();
  await page.locator('input[value="Expression Evaluation"]').fill("Expression Evaluation revised");
  await page.getByRole("button", { name: "Save Capability" }).click();
  await expect.poll(() => page.evaluate(() => window.__savedCapability)).toMatchObject({
    id: "calc-expression-evaluation", name: "Expression Evaluation revised",
  });
});

test("product overview loads delayed chapters and refreshes after capability edits", async ({ page }) => {
  await page.goto("/product-overview");
  await expect(page.getByRole("heading", { name: "Product Book" })).toBeVisible();
  await page.evaluate(() => {
    const bridge = window.__ARUVI_E2E__, original = bridge.invoke;
    let first = true, editedName = null;
    bridge.invoke = (command, args) => {
      if (command === "update_capability") {
        editedName = args.request.name;
        return Promise.resolve({ id: args.request.id });
      }
      if (command !== "list_capabilities") return original(command, args);
      const load = async () => (await original(command, args)).map((item) =>
        item.id === "calc-expression-evaluation" && editedName ? { ...item, name: editedName } : item);
      if (!first) return load();
      first = false;
      return new Promise((resolve, reject) => { window.__releaseChapter = () => load().then(resolve, reject); });
    };
  });
  await page.getByText("Core Math Engine", { exact: true }).click();
  await expect(page.getByText("Loading chapter sections...")).toBeVisible();
  await page.evaluate(() => window.__releaseChapter());
  await expect(page.getByText("Expression Evaluation", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Edit Capability", exact: true }).first().click();
  await page.locator('input[value="Expression Evaluation"]').fill("Expression Evaluation revised");
  await page.getByRole("button", { name: "Save Capability" }).click();
  await expect(page.getByText("Edit Capability: Expression Evaluation", { exact: true })).toBeHidden();
  await page.getByRole("button", { name: "Product Overview", exact: true }).click();
  await page.getByText("Core Math Engine", { exact: true }).click();
  await expect(page.getByText("Expression Evaluation revised", { exact: true })).toBeVisible();
});

test("refreshing an open product chapter reloads its capabilities", async ({ page }) => {
  await page.goto("/products");
  await page.getByRole("button", { name: "Product Overview", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Product Book" })).toBeVisible();
  await page.evaluate(() => {
    const bridge = window.__ARUVI_E2E__, original = bridge.invoke;
    window.__chapterName = "Expression Evaluation";
    bridge.invoke = async (command, args) => {
      const result = await original(command, args);
      return command === "list_capabilities"
        ? result.map((item) => item.id === "calc-expression-evaluation" ? { ...item, name: window.__chapterName } : item)
        : result;
    };
  });
  await page.getByText("Core Math Engine", { exact: true }).click();
  await expect(page.getByText("Expression Evaluation", { exact: true })).toBeVisible();
  await page.evaluate(() => { window.__chapterName = "Expression Evaluation refreshed"; });
  await page.getByRole("button", { name: "Refresh Overview" }).click();
  await expect(page.getByText("Expression Evaluation refreshed", { exact: true })).toBeVisible();
});

test("a failed chapter load can be retried by reopening it", async ({ page }) => {
  await page.goto("/product-overview");
  await expect(page.getByRole("heading", { name: "Product Book" })).toBeVisible();
  await page.evaluate(() => {
    const bridge = window.__ARUVI_E2E__, original = bridge.invoke;
    let first = true;
    bridge.invoke = (command, args) => {
      if (command === "list_capabilities" && first) {
        first = false;
        return Promise.reject(new Error("temporary chapter failure"));
      }
      return original(command, args);
    };
  });
  await page.getByText("Core Math Engine", { exact: true }).click();
  await expect(page.getByText(/Unable to load chapter sections/)).toBeVisible();
  await page.getByText("Core Math Engine", { exact: true }).click();
  await page.getByText("Core Math Engine", { exact: true }).click();
  await expect(page.getByText("Expression Evaluation", { exact: true })).toBeVisible();
});

test("product overview avoids full tree and work item loads until a chapter is opened", async ({ page }) => {
  await page.goto("/products");

  await expect(page.getByRole("heading", { name: "Products" })).toBeVisible();
  await page.waitForTimeout(200);
  expect(await page.evaluate(() => window.__ARUVI_E2E__.getInvokeCallCount("get_product_tree"))).toBe(0);
  expect(await page.evaluate(() => window.__ARUVI_E2E__.getInvokeCallCount("summarize_product_tree"))).toBeGreaterThan(0);
  await page.evaluate(() => window.__ARUVI_E2E__.clearInvokeCalls());

  await page.getByRole("button", { name: "Product Overview", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Product Book" })).toBeVisible();
  await expect(page.getByText("Product areas read as chapters. Capabilities and features read as sections. Stories and tasks remain delivery notes.")).toBeVisible();
  await page.waitForTimeout(200);

  const overviewLoadCalls = await page.evaluate(() => ({
    fullTree: window.__ARUVI_E2E__.getInvokeCallCount("get_product_tree"),
    workItems: window.__ARUVI_E2E__.getInvokeCallCount("list_work_items"),
    pagedWorkItems: window.__ARUVI_E2E__.getInvokeCallCount("list_work_items_page"),
    exportWorkItems: window.__ARUVI_E2E__.getInvokeCallCount("list_product_export_work_items"),
  }));
  expect(overviewLoadCalls.fullTree).toBe(0);
  expect(overviewLoadCalls.workItems).toBe(0);
  expect(overviewLoadCalls.pagedWorkItems).toBe(0);
  expect(overviewLoadCalls.exportWorkItems).toBe(0);

  await page.evaluate(() => window.__ARUVI_E2E__.clearInvokeCalls());
  await page.getByRole("button", { name: "Refresh Overview" }).click();
  await expect(page.getByRole("button", { name: "Refresh Overview" })).toBeVisible();
  await page.waitForTimeout(200);

  const refreshCalls = await page.evaluate(() => ({
    productAreas: window.__ARUVI_E2E__.getInvokeCallCount("list_product_areas"),
    treeSummary: window.__ARUVI_E2E__.getInvokeCallCount("summarize_product_tree"),
    workItems: window.__ARUVI_E2E__.getInvokeCallCount("list_work_items"),
    pagedWorkItems: window.__ARUVI_E2E__.getInvokeCallCount("list_work_items_page"),
    fullTree: window.__ARUVI_E2E__.getInvokeCallCount("get_product_tree"),
  }));
  expect(refreshCalls.productAreas).toBeGreaterThan(0);
  expect(refreshCalls.treeSummary).toBeGreaterThan(0);
  expect(refreshCalls.workItems).toBe(0);
  expect(refreshCalls.pagedWorkItems).toBe(0);
  expect(refreshCalls.fullTree).toBe(0);

  await page.getByText("Core Math Engine", { exact: true }).click();
  await expect(page.getByText("Expression Evaluation", { exact: true })).toBeVisible();

  const lazyCapabilityCallCount = await page.evaluate(() => window.__ARUVI_E2E__.getInvokeCallCount("list_capabilities"));
  const getProductTreeCallCountAfterOpen = await page.evaluate(() => window.__ARUVI_E2E__.getInvokeCallCount("get_product_tree"));
  expect(lazyCapabilityCallCount).toBe(1);
  expect(getProductTreeCallCountAfterOpen).toBe(0);
});

test("product status defaults to aggregate work status without full tree loads", async ({ page }) => {
  await page.goto("/products");

  await expect(page.getByRole("heading", { name: "Products" })).toBeVisible();
  await page.evaluate(() => window.__ARUVI_E2E__.clearInvokeCalls());

  await page.getByRole("button", { name: "Product Status" }).click();
  await expect(page.getByLabel("Status pivot")).toHaveValue("work_status");
  await expect(page.getByText("Work Status", { exact: true }).first()).toBeVisible();
  await page.waitForTimeout(200);

  const statusLoadCalls = await page.evaluate(() => ({
    fullTree: window.__ARUVI_E2E__.getInvokeCallCount("get_product_tree"),
    treeSummary: window.__ARUVI_E2E__.getInvokeCallCount("summarize_product_tree"),
    scopeSummary: window.__ARUVI_E2E__.getInvokeCallCount("summarize_work_items_by_scope"),
    workItems: window.__ARUVI_E2E__.getInvokeCallCount("list_work_items"),
    pagedWorkItems: window.__ARUVI_E2E__.getInvokeCallCount("list_work_items_page"),
  }));
  expect(statusLoadCalls.fullTree).toBe(0);
  expect(statusLoadCalls.scopeSummary).toBeGreaterThan(0);
  expect(statusLoadCalls.workItems).toBe(0);
  expect(statusLoadCalls.pagedWorkItems).toBe(0);

  await page.evaluate(() => window.__ARUVI_E2E__.clearInvokeCalls());
  await page.getByRole("button", { name: "Refresh Status" }).click();
  await page.waitForTimeout(200);

  const statusRefreshCalls = await page.evaluate(() => ({
    fullTree: window.__ARUVI_E2E__.getInvokeCallCount("get_product_tree"),
    treeSummary: window.__ARUVI_E2E__.getInvokeCallCount("summarize_product_tree"),
    scopeSummary: window.__ARUVI_E2E__.getInvokeCallCount("summarize_work_items_by_scope"),
    workItems: window.__ARUVI_E2E__.getInvokeCallCount("list_work_items"),
    pagedWorkItems: window.__ARUVI_E2E__.getInvokeCallCount("list_work_items_page"),
  }));
  expect(statusRefreshCalls.fullTree).toBe(0);
  expect(statusRefreshCalls.treeSummary).toBeGreaterThan(0);
  expect(statusRefreshCalls.scopeSummary).toBeGreaterThan(0);
  expect(statusRefreshCalls.workItems).toBe(0);
  expect(statusRefreshCalls.pagedWorkItems).toBe(0);
});

test("portfolio and products expose cross-product capability dependencies", async ({ page }) => {
  await page.goto("/portfolio");

  await expect(page.getByRole("heading", { name: "Portfolio" })).toBeVisible();
  await expect(page.getByText("Shared Platforms", { exact: true })).toBeVisible();
  await expect(page.getByText("WiFi Platform", { exact: true }).first()).toBeVisible();
  await expect(page.getByText("Calculator", { exact: true }).first()).toBeVisible();
  await expect(page.getByText("depends on WiFi Platform", { exact: true })).toBeVisible();

  await page.getByTestId("nav-products").click();
  await page.getByRole("button", { name: "Dependencies" }).first().click();
  await expect(page.getByText("platform · active", { exact: true })).toBeVisible();
  await expect(page.getByText("depends on WiFi Platform / Connectivity Services / Secure Device Pairing", { exact: true })).toBeVisible();
});

test("portfolio manage tab edits strategy hierarchy with modals and double-confirm delete", async ({ page }) => {
  await page.goto("/portfolio");

  await expect(page.getByRole("heading", { name: "Portfolio" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Summary" })).toBeVisible();
  await page.getByRole("button", { name: "Manage" }).click();

  await expect(page.getByText("Strategy Hierarchy")).toBeVisible();
  await page.getByRole("button", { name: "Add Strategic Product Area" }).click();
  await expect(page.getByText("Add Strategy Node")).toBeVisible();
  await page.getByLabel("Strategy node name").fill("Connected Devices");
  await page.getByLabel("Owner or hat").fill("Founder");
  await page.getByLabel("Strategy node description").fill("Devices and wearables strategy.");
  await page.getByRole("button", { name: "Save Node" }).click();

  await expect(page.getByText("Connected Devices", { exact: true }).first()).toBeVisible();
  await page.getByLabel("Product to link").selectOption({ label: "Calculator" });
  await page.getByRole("button", { name: "Link Product" }).click();
  await expect(page.getByText("Linked Products", { exact: true })).toBeVisible();
  await expect(page.getByText("Calculator", { exact: true }).first()).toBeVisible();

  await page.getByRole("button", { name: "Add child to Connected Devices" }).click();
  await page.getByLabel("Strategy node name").fill("Wearables");
  await page.getByRole("button", { name: "Save Node" }).click();
  await expect(page.getByText("Wearables", { exact: true }).first()).toBeVisible();

  await page.getByRole("button", { name: "Edit Wearables" }).click();
  await page.getByLabel("Strategy node name").fill("Wearable Computing");
  await page.getByRole("button", { name: "Save Node" }).click();
  await expect(page.getByText("Wearable Computing", { exact: true }).first()).toBeVisible();

  await page.getByRole("button", { name: "Delete Wearable Computing" }).click();
  await expect(page.getByText("Delete Strategy Node")).toBeVisible();
  await expect(page.getByRole("button", { name: "Delete Node" })).toBeDisabled();
  await page.getByLabel("I understand this removes the selected strategy branch.").check();
  await page.locator("input").last().fill("Wearable Computing");
  await expect(page.getByRole("button", { name: "Delete Node" })).toBeEnabled();
  await page.getByRole("button", { name: "Delete Node" }).click();
  await expect(page.getByText("Wearable Computing", { exact: true })).toHaveCount(0);
});

test("desktop work detail requests backend workflow readiness", async ({ page }) => {
  await page.goto("/work-items");
  await page.getByText("Publish keyboard shortcuts guide", { exact: true }).click();
  await expect(page.getByText("Workflow Readiness Check")).toBeVisible();
  await expect(page.getByText("Advisory snapshot.")).toBeVisible();
  await expect(page.getByText("Suggested Execution Steps")).toBeVisible();
  await expect(page.getByText("Confirm requirements, constraints, and acceptance criteria are complete.")).toBeVisible();
  await expect.poll(() => page.evaluate(() => window.__ARUVI_E2E__.getInvokeCalls("inspect_workflow_readiness").some((call) => call.args.workItemId === "work-item-calc-product-docs"))).toBe(true);
});
