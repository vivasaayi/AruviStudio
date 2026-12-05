use crate::domain::workflow::UserAction;
use crate::error::AppError;
use crate::persistence::{agent_repo, model_call_repo, workflow_repo};
use crate::state::AppState;
use serde_json::{json, Value};

use super::action_args::ToolAction;
use super::{action_ok, action_result};

pub(super) async fn handle(state: &AppState, payload: Value) -> Result<Value, AppError> {
    let tool_action = ToolAction::parse(payload)?;
    let args = tool_action.args();

    match tool_action.action.as_str() {
        "start_work_item_workflow" => {
            let work_item_id =
                args.required_string(&["work_item_id", "workItemId"], "work_item_id")?;
            let workflow_service = state.workflow_service.lock().await;
            let run = workflow_service
                .start_work_item_workflow(&work_item_id)
                .await?;
            action_result(
                "start_work_item_workflow",
                json!({ "workflow_run_id": run.id }),
            )
        }
        "get_workflow_run" => {
            let workflow_run_id =
                args.required_string(&["workflow_run_id", "workflowRunId"], "workflow_run_id")?;
            let workflow_service = state.workflow_service.lock().await;
            action_result(
                "get_workflow_run",
                workflow_service.get_workflow_run(&workflow_run_id).await?,
            )
        }
        "get_latest_workflow_run_for_work_item" => {
            let work_item_id =
                args.required_string(&["work_item_id", "workItemId"], "work_item_id")?;
            action_result(
                "get_latest_workflow_run_for_work_item",
                workflow_repo::get_latest_workflow_run_for_work_item(&state.db, &work_item_id)
                    .await?,
            )
        }
        "get_workflow_history" => {
            let workflow_run_id =
                args.required_string(&["workflow_run_id", "workflowRunId"], "workflow_run_id")?;
            let workflow_service = state.workflow_service.lock().await;
            action_result(
                "get_workflow_history",
                workflow_service
                    .get_workflow_history(&workflow_run_id)
                    .await?,
            )
        }
        "handle_workflow_user_action" => {
            let workflow_run_id =
                args.required_string(&["workflow_run_id", "workflowRunId"], "workflow_run_id")?;
            let action = match args.required_string(&["action"], "action")?.as_str() {
                "approve" => UserAction::Approve,
                "reject" => UserAction::Reject,
                "pause" => UserAction::Pause,
                "resume" => UserAction::Resume,
                "cancel" => UserAction::Cancel,
                other => {
                    return Err(AppError::Validation(format!(
                        "Unsupported workflow action: {other}"
                    )))
                }
            };
            let expected_stage = args.optional_string(&["expected_stage", "expectedStage"])?;
            let expected_status = args.optional_string(&["expected_status", "expectedStatus"])?;
            if expected_stage.is_some() != expected_status.is_some() {
                return Err(AppError::Validation(
                    "Both expected_stage and expected_status are required together".into(),
                ));
            }
            let expected = expected_stage.as_deref().zip(expected_status.as_deref());
            let workflow_service = state.workflow_service.lock().await;
            workflow_service
                .handle_user_action_checked(
                    &workflow_run_id,
                    action,
                    args.optional_string(&["notes"])?,
                    expected,
                )
                .await?;
            Ok(action_ok("handle_workflow_user_action"))
        }
        "advance_workflow" => {
            let workflow_run_id =
                args.required_string(&["workflow_run_id", "workflowRunId"], "workflow_run_id")?;
            let workflow_service = state.workflow_service.lock().await;
            workflow_service.advance_workflow(&workflow_run_id).await?;
            Ok(action_ok("advance_workflow"))
        }
        "retry_git_delivery" => {
            let workflow_run_id =
                args.required_string(&["workflow_run_id", "workflowRunId"], "workflow_run_id")?;
            let workflow_service = state.workflow_service.lock().await;
            workflow_service
                .retry_git_delivery(&workflow_run_id)
                .await?;
            Ok(action_ok("retry_git_delivery"))
        }
        "list_agent_runs_for_workflow" => {
            let workflow_run_id =
                args.required_string(&["workflow_run_id", "workflowRunId"], "workflow_run_id")?;
            action_result(
                "list_agent_runs_for_workflow",
                agent_repo::list_agent_runs_for_workflow(&state.db, &workflow_run_id).await?,
            )
        }
        "list_agent_model_calls_for_workflow" => {
            let workflow_run_id =
                args.required_string(&["workflow_run_id", "workflowRunId"], "workflow_run_id")?;
            action_result(
                "list_agent_model_calls_for_workflow",
                model_call_repo::list_model_calls_for_workflow(&state.db, &workflow_run_id).await?,
            )
        }
        "mark_workflow_run_failed" => {
            let workflow_run_id =
                args.required_string(&["workflow_run_id", "workflowRunId"], "workflow_run_id")?;
            let run = workflow_repo::get_workflow_run(&state.db, &workflow_run_id).await?;
            let expected_stage = args.optional_string(&["expected_stage", "expectedStage"])?;
            let expected_status = args.optional_string(&["expected_status", "expectedStatus"])?;
            if expected_stage.is_some() != expected_status.is_some() {
                return Err(AppError::Validation(
                    "Both expected_stage and expected_status are required together".into(),
                ));
            }
            if expected_stage.is_none() && run.current_stage == "failed" && run.status == "failed" {
                return Ok(action_ok("mark_workflow_run_failed"));
            }
            crate::services::workflow_failure::mark_workflow_failed_by_operator(
                &state.db,
                &workflow_run_id,
                expected_stage.as_deref().unwrap_or(&run.current_stage),
                expected_status.as_deref().unwrap_or(&run.status),
                args.optional_string(&["reason"])?
                    .as_deref()
                    .unwrap_or("Marked failed by MCP operator"),
            )
            .await?;
            Ok(action_ok("mark_workflow_run_failed"))
        }
        "restart_workflow_run" => {
            let workflow_run_id =
                args.required_string(&["workflow_run_id", "workflowRunId"], "workflow_run_id")?;
            let run = workflow_repo::get_workflow_run(&state.db, &workflow_run_id).await?;
            let workflow_service = state.workflow_service.lock().await;
            let next = workflow_service
                .start_work_item_workflow(&run.work_item_id)
                .await?;
            action_result(
                "restart_workflow_run",
                json!({ "workflow_run_id": next.id }),
            )
        }
        other => Err(AppError::Validation(format!(
            "unsupported aruvi_workflows action: {other}"
        ))),
    }
}
