import { describe, expect, it } from "vitest";
import { hasPlannerOperation } from "./plannerConfirmation";
import type { PlannerPlan } from "./plannerPageTypes";

const plan = (actions: PlannerPlan["actions"]): PlannerPlan => ({
  assistant_response: "review", needs_confirmation: true, clarification_question: null, actions,
});

describe("planner confirmation classification", () => {
  it("classifies a report-only proposal as an operation", () => {
    expect(hasPlannerOperation(plan([{type:"report_tree"}]))).toBe(true);
  });
  it("classifies a design with a tree report as a design", () => {
    expect(hasPlannerOperation(plan([{type:"create_product_area", name:"Area"}, {type:"report_tree"}]))).toBe(false);
  });
});
