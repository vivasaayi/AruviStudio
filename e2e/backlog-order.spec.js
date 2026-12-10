import { test, expect } from "./support/test.js";

test("desktop backlog submits a guarded interval and disables filtered ordering", async ({ page }) => {
  await page.addInitScript(() => {
    const original = window.__ARUVI_E2E__.invoke;
    window.__backlogMoves = [];
    window.__ARUVI_E2E__.invoke = async (command, args) => {
      if (command === "move_work_item") {
        window.__backlogMoves.push(args);
        throw new Error("Order changed; refresh and review");
      }
      return original(command, args);
    };
  });
  await page.goto("/work-items");
  const source = page.locator('[draggable="true"]').filter({hasText:"Publish keyboard shortcuts guide"});
  const target = page.locator('[draggable="true"]').filter({hasText:"Refine parser error surfaces"});
  await expect(source).toBeVisible(); await expect(target).toBeVisible();
  await source.dragTo(target);
  await expect(page.getByText(/Order changed; refresh and review/)).toBeVisible();
  const moves = await page.evaluate(() => window.__backlogMoves);
  expect(moves).toHaveLength(1);
  expect(moves[0]).toMatchObject({offset:1, sourceId:"work-item-calc-product-docs", items:[
    {id:"work-item-calc-product-docs",sort_order:0}, {id:"work-item-calc-feature-multi-task-two",sort_order:1}, {id:"work-item-calc-parser-errors",sort_order:1},
  ]});
  expect(moves[0].productId).toBeTruthy();
  await page.locator('select').filter({has:page.locator('option[value="in_progress"]')}).selectOption('in_progress');
  await expect(page.getByText('Clear status and scope filters to reorder the product backlog.')).toBeVisible();
  await expect(page.locator('[draggable="true"]')).toHaveCount(0);
});

test("desktop backlog sends the absolute offset for later pages", async ({ page }) => {
  await page.addInitScript(() => {
    window.__ARUVI_E2E__.seedLargeBacklog(120);
    const original = window.__ARUVI_E2E__.invoke;
    window.__backlogMoves = [];
    window.__ARUVI_E2E__.invoke = async (command, args) => {
      if (command === "move_work_item") { window.__backlogMoves.push(args); return; }
      return original(command, args);
    };
  });
  await page.goto("/work-items");
  await page.getByRole("button", {name:"Next", exact:true}).click();
  await expect(page.getByText(/Page 2, rows 101-/)).toBeVisible();
  const cards = page.locator('[data-testid="work-item-virtual-list"] [draggable="true"]');
  await expect(cards.first()).toBeVisible();
  await cards.nth(0).dragTo(cards.nth(1));
  await expect.poll(() => page.evaluate(() => window.__backlogMoves.length)).toBe(1);
  const [move] = await page.evaluate(() => window.__backlogMoves);
  expect(move.offset).toBe(100);
  expect(move.items).toHaveLength(2);
  expect(move.sourceId).toBe(move.items[0].id);
});
