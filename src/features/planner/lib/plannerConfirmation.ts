import type { PlannerPlan } from "./plannerPageTypes";

const operationTypes = new Set([
  "approve_work_item", "reject_work_item", "approve_work_item_plan",
  "reject_work_item_plan", "approve_work_item_test_review", "start_workflow", "workflow_action",
  "report_status", "report_tree",
]);

const draftMutationTypes = new Set([
  "create_product", "create_product_area", "create_capability", "apply_capability_template",
  "convert_capability_kind", "create_work_item", "update_product", "update_product_area",
  "update_capability", "update_work_item", "archive_product", "delete_product_area",
  "delete_capability", "delete_work_item",
]);

export function hasPlannerOperation(plan: PlannerPlan | null | undefined): boolean {
  return Boolean(plan?.actions.length &&
    !plan.actions.some((action) => draftMutationTypes.has(action.type)) &&
    plan.actions.some((action) => operationTypes.has(action.type)));
}
