import type { PlannerPlan } from "./plannerPageTypes";

const operationTypes = new Set([
  "approve_work_item", "reject_work_item", "approve_work_item_plan",
  "reject_work_item_plan", "approve_work_item_test_review", "start_workflow", "workflow_action",
  "report_status", "report_tree",
]);

export function hasPlannerOperation(plan: PlannerPlan | null | undefined): boolean {
  return Boolean(plan?.actions.some((action) => operationTypes.has(action.type)));
}
