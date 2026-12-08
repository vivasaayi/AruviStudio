use crate::error::AppError;
use crate::persistence::product_repo;
use crate::services::planner_action_fields::target_field;
use crate::services::planner_catalog::build_tree_nodes;
use crate::services::planner_draft::build_draft_tree_nodes;
use crate::services::planner_draft_apply::apply_actions_to_draft;
use crate::services::planner_execution::execute_plan;
use crate::services::planner_response::push_trace;
use crate::services::planner_session::{
    get_or_load_session, lock_planner_session, persist_draft_state, persist_proposal,
    persist_session_exchange, PlannerConversationEntry, PlannerService, PlannerSession,
};
use crate::services::planner_text_turn_commit::commit_confirmed_draft_plan;
use crate::services::planner_text_turn_response::{
    clarification_response, planner_error_response, proposal_response, selection_required_response,
    session_draft_tree_nodes, ProposalResponseInput,
};
use crate::services::planner_tool_loop::{run_tool_loop, PlannerToolLoopInput};
use crate::services::planner_turn_policy::{
    ensure_draft_product_scope, has_draft_mutations, heuristic_plan, is_informational_only,
    requires_confirmation, scope_plan_to_selected_product, seed_draft_with_product,
};
use crate::services::planner_types::PlannerTurnResponse;
use crate::state::AppState;
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::Mutex;

pub(crate) fn planner_confirmation_input(kind: Option<&str>) -> Result<String, AppError> {
    match kind {
        None => Ok("confirm".into()),
        Some("operation") => Ok("confirm operation".into()),
        Some("design") => Ok("confirm design".into()),
        Some(_) => Err(AppError::Validation(
            "Invalid planner confirmation kind".into(),
        )),
    }
}

pub async fn submit_planner_turn(
    planner_service: Arc<Mutex<PlannerService>>,
    state: &AppState,
    session_id: String,
    user_input: String,
    selected_draft_node_id: Option<String>,
    selected_product_id: Option<String>,
) -> Result<PlannerTurnResponse, AppError> {
    let _session_guard = lock_planner_session(&planner_service, &state.db, &session_id).await?;
    submit_planner_turn_locked(
        planner_service,
        state,
        session_id,
        user_input,
        selected_draft_node_id,
        selected_product_id,
        None,
    )
    .await
}

pub async fn confirm_planner_turn(
    planner_service: Arc<Mutex<PlannerService>>,
    state: &AppState,
    session_id: String,
    user_input: String,
    selected_product_id: Option<String>,
    expected_proposal_id: Option<String>,
) -> Result<PlannerTurnResponse, AppError> {
    let _session_guard = lock_planner_session(&planner_service, &state.db, &session_id).await?;
    submit_planner_turn_locked(
        planner_service,
        state,
        session_id,
        user_input,
        None,
        selected_product_id,
        expected_proposal_id,
    )
    .await
}

pub(crate) async fn submit_planner_turn_locked(
    planner_service: Arc<Mutex<PlannerService>>,
    state: &AppState,
    session_id: String,
    user_input: String,
    selected_draft_node_id: Option<String>,
    selected_product_id: Option<String>,
    expected_proposal_id: Option<String>,
) -> Result<PlannerTurnResponse, AppError> {
    let mut trace = vec![];
    let mut session = get_or_load_session(&planner_service, &state.db, &session_id).await?;
    let selected_product = if let Some(product_id) = selected_product_id.as_deref() {
        let product = product_repo::get_product(&state.db, product_id).await?;
        ensure_draft_product_scope(&state.db, session.draft_plan.as_ref(), &product).await?;
        Some(product)
    } else {
        None
    };
    if let Some(expected) = expected_proposal_id.as_deref() {
        if session
            .pending_plan
            .as_ref()
            .and_then(|plan| plan.proposal_id.as_deref())
            != Some(expected)
        {
            return Ok(planner_error_response(
                session_id,
                &session,
                "The pending proposal changed. Refresh and review it before confirming.".into(),
                None,
                trace,
            ));
        }
    }
    push_trace(
        &mut trace,
        "session",
        "Loaded planner session",
        format!(
            "session_id={}\nprovider_id={:?}\nmodel_name={:?}\nhas_pending_plan={}\nhas_draft_plan={}\nselected_draft_node_id={:?}",
            session_id,
            session.provider_id,
            session.model_name,
            session.pending_plan.is_some(),
            session.draft_plan.is_some(),
            session.selected_draft_node_id
        ),
    );

    let normalized = user_input.trim().to_lowercase();
    let is_confirmation = matches!(
        normalized.as_str(),
        "yes" | "confirm" | "go ahead" | "confirm operation" | "confirm design"
    );
    if !is_confirmation && selected_draft_node_id != session.selected_draft_node_id {
        push_trace(
            &mut trace,
            "selection",
            "Updated selected design node",
            format!(
                "previous={:?}\nnext={:?}",
                session.selected_draft_node_id, selected_draft_node_id
            ),
        );
        session.selected_draft_node_id = selected_draft_node_id.clone();
        persist_draft_state(
            &state.db,
            &session_id,
            session.draft_plan.as_ref(),
            session.selected_draft_node_id.as_deref(),
        )
        .await?;
        planner_service
            .lock()
            .await
            .save_session(&session_id, session.clone());
    }

    if is_confirmation {
        let pending_operation = session
            .pending_plan
            .as_ref()
            .is_some_and(|plan| !has_draft_mutations(plan) && !plan.actions.is_empty());
        if (normalized == "confirm operation" && !pending_operation)
            || (normalized == "confirm design"
                && (pending_operation || session.draft_plan.is_none()))
        {
            return Ok(planner_error_response(
                session_id,
                &session,
                "The pending confirmation changed. Refresh and review it before confirming.".into(),
                None,
                trace,
            ));
        }
        if normalized != "confirm design"
            && !pending_operation
            && session.pending_plan.is_none()
            && session.conversation.last().is_some_and(|entry| {
                entry.role == "assistant"
                    && (entry.content.starts_with(OPERATION_STARTED)
                        || entry.content.starts_with(OPERATION_COMPLETED)
                        || entry.content.starts_with(OPERATION_FAILED))
            })
        {
            return Ok(planner_error_response(session_id, &session, "The operation was already consumed. Review its result; explicitly confirm the staged design separately if needed.".into(), None, trace));
        }
        if let Some(plan) = session.pending_plan.as_ref() {
            if !has_draft_mutations(plan) && !plan.actions.is_empty() {
                let mut scoped = plan.clone();
                if let Some(product) = selected_product.as_ref() {
                    scope_plan_to_selected_product(&mut scoped, product)?;
                } else {
                    let root_id = session
                        .draft_plan
                        .as_ref()
                        .and_then(|draft| {
                            draft.nodes.iter().find(|node| {
                                node.node_type == "product" && node.parent_id.is_none()
                            })
                        })
                        .map(|node| node.id.as_str())
                        .ok_or_else(|| {
                            AppError::Validation(
                                "Select the product before confirming this operation.".into(),
                            )
                        })?;
                    let product = product_repo::get_product(&state.db, root_id)
                        .await
                        .map_err(|error| match error {
                            AppError::NotFound(_) => AppError::Validation(
                                "Select the product before confirming this operation.".into(),
                            ),
                            other => other,
                        })?;
                    scope_plan_to_selected_product(&mut scoped, &product)?;
                }
                session.pending_plan = Some(scoped);
                return confirm_pending_operations(
                    planner_service,
                    state,
                    session_id,
                    &user_input,
                    session,
                    trace,
                )
                .await;
            }
        }
    }
    if is_confirmation && session.draft_plan.is_some() {
        return commit_confirmed_draft_plan(
            planner_service,
            state,
            session_id,
            &user_input,
            session,
            trace,
        )
        .await;
    }

    if selected_product.is_none() && session.draft_plan.is_none() {
        return Ok(selection_required_response(session_id, &session, trace));
    }

    if let Some(product) = selected_product.as_ref() {
        let seeded_draft = seed_draft_with_product(session.draft_plan.clone(), product);
        session.draft_plan = Some(seeded_draft);
        if session.selected_draft_node_id.is_none() {
            session.selected_draft_node_id = Some(product.id.clone());
        }
        persist_draft_state(
            &state.db,
            &session_id,
            session.draft_plan.as_ref(),
            session.selected_draft_node_id.as_deref(),
        )
        .await?;
        // The model call can fail after seeding; keep the cached draft in sync.
        planner_service
            .lock()
            .await
            .save_session(&session_id, session.clone());
    }

    let mut plan = if let (Some(provider_id), Some(model_name)) =
        (session.provider_id.clone(), session.model_name.clone())
    {
        match run_tool_loop(
            PlannerToolLoopInput {
                db: &state.db,
                artifact_base_path: &state.artifact_base_path,
                session_id: &session_id,
                provider_id: &provider_id,
                model_name: &model_name,
                conversation: &session.conversation,
                pending_plan: session.pending_plan.as_ref(),
                draft_plan: session.draft_plan.as_ref(),
                selected_draft_node_id: session.selected_draft_node_id.as_deref(),
                selected_product: selected_product.as_ref(),
                user_input: &user_input,
            },
            &mut trace,
        )
        .await
        {
            Ok(plan) => plan,
            Err(error) => {
                push_trace(
                    &mut trace,
                    "error",
                    "Planner tool loop failed",
                    error.to_string(),
                );
                return Ok(planner_error_response(
                    session_id,
                    &session,
                    error.to_string(),
                    None,
                    trace,
                ));
            }
        }
    } else {
        push_trace(
            &mut trace,
            "fallback",
            "Using heuristic planner",
            "No configured provider/model for planner session.",
        );
        heuristic_plan(&user_input)
    };
    if let Some(product) = selected_product.as_ref() {
        scope_plan_to_selected_product(&mut plan, product)?;
    }
    plan.proposal_id = Some(uuid::Uuid::new_v4().to_string());
    push_trace(
        &mut trace,
        "plan",
        "Planner plan ready",
        serde_json::to_string_pretty(&plan)?,
    );

    let tree_nodes = if plan
        .actions
        .iter()
        .any(|action| action.get("type").and_then(Value::as_str) == Some("report_tree"))
    {
        build_tree_nodes(
            &state.db,
            plan.actions
                .iter()
                .find(|action| action.get("type").and_then(Value::as_str) == Some("report_tree"))
                .and_then(|action| target_field(action, "productName")),
        )
        .await
        .ok()
    } else {
        None
    };

    let draft_tree_nodes = session_draft_tree_nodes(&session);

    if has_draft_mutations(&plan) {
        push_trace(
            &mut trace,
            "draft",
            "Applying actions to staged design",
            serde_json::to_string_pretty(&plan.actions)?,
        );
        let updated_draft = match apply_actions_to_draft(
            session.draft_plan.clone(),
            session.selected_draft_node_id.as_deref(),
            &plan.actions,
        ) {
            Ok(draft) => draft,
            Err(error) => {
                push_trace(
                    &mut trace,
                    "error",
                    "Draft mutation failed",
                    error.to_string(),
                );
                return Ok(planner_error_response(
                    session_id,
                    &session,
                    error.to_string(),
                    tree_nodes,
                    trace,
                ));
            }
        };
        let updated_draft_tree_nodes = Some(build_draft_tree_nodes(
            &updated_draft,
            session.selected_draft_node_id.as_deref(),
        ));
        session.draft_plan = Some(updated_draft.clone());
        session.pending_plan = Some(plan.clone());
        persist_proposal(
            &state.db,
            &session_id,
            &plan,
            Some(&updated_draft),
            session.selected_draft_node_id.as_deref(),
            &user_input,
            &plan.assistant_response,
        )
        .await?;
        session.conversation.push(PlannerConversationEntry {
            role: "user".to_string(),
            content: user_input.clone(),
        });
        session.conversation.push(PlannerConversationEntry {
            role: "assistant".to_string(),
            content: plan.assistant_response.clone(),
        });
        let mut service = planner_service.lock().await;
        service.save_session(&session_id, session.clone());
        return Ok(proposal_response(ProposalResponseInput {
            session_id,
            assistant_message: plan.assistant_response.clone(),
            pending_plan: plan,
            tree_nodes,
            draft_tree_nodes: updated_draft_tree_nodes,
            selected_draft_node_id: session.selected_draft_node_id.clone(),
            execution_lines: vec!["Updated the design plan.".to_string()],
            trace_events: trace,
        }));
    }

    if requires_confirmation(&plan) {
        session.pending_plan = Some(plan.clone());
        persist_proposal(
            &state.db,
            &session_id,
            &plan,
            session.draft_plan.as_ref(),
            session.selected_draft_node_id.as_deref(),
            &user_input,
            &plan.assistant_response,
        )
        .await?;
        session.conversation.push(PlannerConversationEntry {
            role: "user".to_string(),
            content: user_input.clone(),
        });
        session.conversation.push(PlannerConversationEntry {
            role: "assistant".to_string(),
            content: plan.assistant_response.clone(),
        });
        let selected_draft_node_id = session.selected_draft_node_id.clone();
        let mut service = planner_service.lock().await;
        service.save_session(&session_id, session);
        return Ok(proposal_response(ProposalResponseInput {
            session_id,
            assistant_message: plan.assistant_response.clone(),
            pending_plan: plan,
            tree_nodes,
            draft_tree_nodes,
            selected_draft_node_id,
            execution_lines: vec![],
            trace_events: trace,
        }));
    }

    if plan.actions.is_empty() {
        let assistant_message = plan
            .clarification_question
            .clone()
            .unwrap_or_else(|| plan.assistant_response.clone());
        persist_session_exchange(
            &state.db,
            &session_id,
            session.pending_plan.as_ref(),
            session.draft_plan.as_ref(),
            session.selected_draft_node_id.as_deref(),
            &user_input,
            &assistant_message,
        )
        .await?;
        session.conversation.push(PlannerConversationEntry {
            role: "user".to_string(),
            content: user_input.clone(),
        });
        session.conversation.push(PlannerConversationEntry {
            role: "assistant".to_string(),
            content: assistant_message.clone(),
        });
        let pending_plan = session.pending_plan.clone();
        let selected_draft_node_id = session.selected_draft_node_id.clone();
        let mut service = planner_service.lock().await;
        service.save_session(&session_id, session);
        return Ok(clarification_response(
            session_id,
            assistant_message,
            pending_plan,
            tree_nodes,
            draft_tree_nodes,
            selected_draft_node_id,
            trace,
        ));
    }

    push_trace(
        &mut trace,
        "execution",
        "Executing planner actions immediately",
        serde_json::to_string_pretty(&plan.actions)?,
    );
    let (execution_lines, execution_errors) = execute_plan(state, &plan).await?;
    if !execution_errors.is_empty() {
        push_trace(
            &mut trace,
            "execution",
            "Execution errors",
            execution_errors.join("\n"),
        );
    }
    let assistant_message = plan.assistant_response.clone();
    session.pending_plan = None;
    persist_session_exchange(
        &state.db,
        &session_id,
        session.pending_plan.as_ref(),
        session.draft_plan.as_ref(),
        session.selected_draft_node_id.as_deref(),
        &user_input,
        &assistant_message,
    )
    .await?;
    session.conversation.push(PlannerConversationEntry {
        role: "user".to_string(),
        content: user_input,
    });
    session.conversation.push(PlannerConversationEntry {
        role: "assistant".to_string(),
        content: assistant_message.clone(),
    });
    let selected_draft_node_id = session.selected_draft_node_id.clone();
    let mut service = planner_service.lock().await;
    service.save_session(&session_id, session);
    Ok(PlannerTurnResponse {
        view_hint: None,
        view_node_id: None,
        session_id,
        status: if is_informational_only(&plan) {
            "report".to_string()
        } else {
            "execution".to_string()
        },
        assistant_message,
        pending_plan: None,
        tree_nodes,
        draft_tree_nodes,
        selected_draft_node_id,
        execution_lines,
        execution_errors,
        trace_events: trace,
    })
}

const OPERATION_STARTED: &str = "Confirmed actions are being applied.";
const OPERATION_COMPLETED: &str = "Confirmed actions completed.";
const OPERATION_FAILED: &str = "Some confirmed actions failed.";

// Consume a confirmed operation before invoking it. This avoids silently replaying
// an external workflow action if its response is lost or the process stops.
async fn confirm_pending_operations(
    planner_service: Arc<Mutex<PlannerService>>,
    state: &AppState,
    session_id: String,
    user_input: &str,
    mut session: PlannerSession,
    mut trace: Vec<crate::services::planner_types::PlannerTraceEvent>,
) -> Result<PlannerTurnResponse, AppError> {
    let plan = session
        .pending_plan
        .take()
        .ok_or_else(|| AppError::Validation("No pending operation".into()))?;
    let started = format!(
        "{OPERATION_STARTED} If the result is unavailable, check their status before retrying.\nActions: {}",
        serde_json::to_string(&plan.actions)?
    );
    persist_session_exchange(
        &state.db,
        &session_id,
        None,
        session.draft_plan.as_ref(),
        session.selected_draft_node_id.as_deref(),
        user_input,
        &started,
    )
    .await?;
    session.conversation.push(PlannerConversationEntry {
        role: "user".into(),
        content: user_input.into(),
    });
    session.conversation.push(PlannerConversationEntry {
        role: "assistant".into(),
        content: started.clone(),
    });
    planner_service
        .lock()
        .await
        .save_session(&session_id, session.clone());

    let (lines, errors) = execute_plan(state, &plan).await?;
    let status = if errors.is_empty() {
        "execution"
    } else {
        "error"
    };
    let message = if errors.is_empty() {
        OPERATION_COMPLETED.to_string()
    } else {
        format!("{OPERATION_FAILED} Check their status before retrying.")
    };
    push_trace(
        &mut trace,
        "execution",
        "Confirmed operation results",
        format!("lines: {}\nerrors: {}", lines.join("; "), errors.join("; ")),
    );
    let mut recorded_message = message.clone();
    for line in &lines {
        recorded_message.push_str("\n");
        recorded_message.push_str(line);
    }
    for error in &errors {
        recorded_message.push_str("\nError: ");
        recorded_message.push_str(error);
    }
    sqlx::query("INSERT INTO planner_conversation_entries (id, session_id, role, content) VALUES (?, ?, ?, ?)")
        .bind(uuid::Uuid::new_v4().to_string()).bind(&session_id).bind("assistant").bind(&recorded_message)
        .execute(&state.db).await?;
    session.conversation.push(PlannerConversationEntry {
        role: "assistant".into(),
        content: recorded_message,
    });
    let draft_tree_nodes = session_draft_tree_nodes(&session);
    let selected_draft_node_id = session.selected_draft_node_id.clone();
    planner_service
        .lock()
        .await
        .save_session(&session_id, session);
    Ok(PlannerTurnResponse {
        view_hint: None,
        view_node_id: None,
        session_id,
        status: status.into(),
        assistant_message: message,
        pending_plan: None,
        tree_nodes: None,
        draft_tree_nodes,
        selected_draft_node_id,
        execution_lines: lines,
        execution_errors: errors,
        trace_events: trace,
    })
}

#[cfg(test)]
pub async fn confirm_planner_plan(
    planner_service: Arc<Mutex<PlannerService>>,
    state: &AppState,
    session_id: String,
) -> Result<PlannerTurnResponse, AppError> {
    submit_planner_turn(
        planner_service,
        state,
        session_id,
        "confirm".to_string(),
        None,
        None,
    )
    .await
}
