use crate::error::AppError;
use crate::services::planner_draft::find_draft_node_by_id;
use crate::services::planner_draft_voice::{
    canonical_case_name, parse_voice_node_reference, resolve_voice_draft_node_reference,
    summarize_selected_draft_node,
};
use crate::services::planner_response::{build_session_state_response, push_trace};
use crate::services::planner_session::{
    get_or_load_session, lock_planner_session, persist_draft_state, persist_session_exchange,
    PlannerConversationEntry, PlannerService,
};
use crate::services::planner_text_turn::submit_planner_turn_locked;
use crate::services::planner_turn_policy::{ensure_draft_product_scope, normalize};
use futures_util::TryStreamExt;

fn exact_voice_command_text(normalized: &str) -> &str {
    normalized
        .strip_suffix('.')
        .unwrap_or(normalized)
        .trim_end()
}

async fn find_existing_voice_nodes(
    conn: &mut sqlx::SqliteConnection,
    product_id: &str,
    kind: &str,
    name: &str,
) -> Result<Vec<String>, AppError> {
    let sql = match kind {
        "product" => "SELECT id, name FROM products WHERE id=?",
        "product_area" => "SELECT id, name FROM product_areas WHERE product_id=?",
        "capability" => "SELECT c.id, c.name FROM capabilities c JOIN product_areas a ON a.id=c.product_area_id WHERE a.product_id=? AND c.node_kind='capability'",
        "feature" => "SELECT c.id, c.name FROM capabilities c JOIN product_areas a ON a.id=c.product_area_id WHERE a.product_id=? AND c.node_kind='feature'",
        "story" => "SELECT id, title FROM work_items WHERE product_id=? AND work_item_type='story'",
        "task" => "SELECT id, title FROM work_items WHERE product_id=? AND work_item_type='task'",
        _ => "SELECT id, title FROM work_items WHERE product_id=?",
    };
    // SQLite NOCASE handles ASCII only. Match Unicode lowercase and canonical
    // equivalents while streaming rows and preserving accent distinctions.
    // Preserve SQLite trim()'s space-only behavior.
    let wanted = canonical_case_name(name.trim_matches(' '));
    let mut rows = sqlx::query_as::<_, (String, String)>(sql)
        .bind(product_id)
        .fetch(conn);
    let mut matches = Vec::new();
    while let Some((id, candidate)) = rows.try_next().await? {
        if canonical_case_name(candidate.trim_matches(' ')) == wanted {
            matches.push(id);
            if matches.len() == 2 {
                break;
            }
        }
    }
    Ok(matches)
}
use crate::services::planner_types::PlannerTurnResponse;
use crate::state::AppState;
use std::sync::Arc;
use tokio::sync::Mutex;

pub async fn submit_planner_voice_turn(
    planner_service: Arc<Mutex<PlannerService>>,
    state: &AppState,
    session_id: String,
    transcript: String,
    selected_draft_node_id: Option<String>,
    selected_product_id: Option<String>,
) -> Result<PlannerTurnResponse, AppError> {
    submit_planner_voice_turn_guarded(
        planner_service,
        state,
        session_id,
        transcript,
        selected_draft_node_id,
        selected_product_id,
        None,
    )
    .await
}

pub async fn submit_planner_voice_turn_guarded(
    planner_service: Arc<Mutex<PlannerService>>,
    state: &AppState,
    session_id: String,
    transcript: String,
    selected_draft_node_id: Option<String>,
    selected_product_id: Option<String>,
    expected_proposal_id: Option<String>,
) -> Result<PlannerTurnResponse, AppError> {
    let spoken = transcript.trim().to_string();
    if spoken.is_empty() {
        return Err(AppError::Validation(
            "Voice transcript cannot be empty".to_string(),
        ));
    }

    let _session_guard = lock_planner_session(&planner_service, &state.db, &session_id).await?;
    let mut trace = vec![];
    let mut session = get_or_load_session(&planner_service, &state.db, &session_id).await?;
    let normalized_transcript = normalize(Some(&spoken));
    let normalized_command = exact_voice_command_text(&normalized_transcript);
    let clear_requested = matches!(
        normalized_command,
        "clear draft"
            | "clear the draft"
            | "clear proposal"
            | "dismiss proposal"
            | "dismiss draft"
            | "cancel draft"
    );
    if !clear_requested {
        if let Some(product_id) = selected_product_id.as_deref() {
            let product =
                crate::persistence::product_repo::get_product(&state.db, product_id).await?;
            ensure_draft_product_scope(&state.db, session.draft_plan.as_ref(), &product).await?;
        }
    }
    if matches!(
        normalized_command,
        "confirm operation"
            | "confirm action"
            | "confirm pending action"
            | "approve pending action"
    ) {
        let expected = expected_proposal_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .ok_or_else(|| {
                AppError::Validation(
                    "Review the pending action before confirming it by voice.".into(),
                )
            })?;
        if session
            .pending_plan
            .as_ref()
            .and_then(|plan| plan.proposal_id.as_deref())
            != Some(expected)
        {
            return Err(AppError::Validation(
                "The pending proposal changed. Refresh and review it before confirming.".into(),
            ));
        }
        return submit_planner_turn_locked(
            planner_service,
            state,
            session_id,
            "confirm operation".into(),
            None,
            selected_product_id,
            expected_proposal_id,
        )
        .await;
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

    if selected_draft_node_id != session.selected_draft_node_id {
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
        let mut service = planner_service.lock().await;
        service.save_session(&session_id, session.clone());
    }

    // Speech recognition commonly adds a terminal period. Strip one only for
    // exact commands; questions and named-node references retain their text.
    push_trace(
        &mut trace,
        "voice",
        "Routing planner voice transcript",
        format!(
            "transcript={}\nselected_draft_node_id={:?}",
            spoken, session.selected_draft_node_id
        ),
    );

    if matches!(
        normalized_command,
        "yes"
            | "confirm"
            | "go ahead"
            | "apply"
            | "apply design"
            | "apply the design"
            | "approve"
            | "approve design"
            | "approve the design"
            | "commit"
            | "commit draft"
            | "commit the draft"
            | "confirm draft"
            | "confirm proposal"
            | "commit plan"
    ) {
        push_trace(
            &mut trace,
            "voice",
            "Matched apply-design voice command",
            spoken.clone(),
        );
        return submit_planner_turn_locked(
            planner_service,
            state,
            session_id,
            "confirm design".to_string(),
            None,
            None,
            None,
        )
        .await;
    }

    if clear_requested {
        push_trace(
            &mut trace,
            "voice",
            "Matched clear voice command",
            spoken.clone(),
        );
        let had_state = session.pending_plan.is_some() || session.draft_plan.is_some();
        session.pending_plan = None;
        session.draft_plan = None;
        session.selected_draft_node_id = None;
        let assistant_message = if had_state {
            "Cleared the current staged design.".to_string()
        } else {
            "There is no active design to clear.".to_string()
        };
        persist_session_exchange(
            &state.db,
            &session_id,
            session.pending_plan.as_ref(),
            session.draft_plan.as_ref(),
            session.selected_draft_node_id.as_deref(),
            &spoken,
            &assistant_message,
        )
        .await?;
        session.conversation.push(PlannerConversationEntry {
            role: "user".to_string(),
            content: spoken,
        });
        session.conversation.push(PlannerConversationEntry {
            role: "assistant".to_string(),
            content: assistant_message.clone(),
        });
        {
            let mut service = planner_service.lock().await;
            service.save_session(&session_id, session.clone());
        }
        return Ok(build_session_state_response(
            session_id,
            "execution",
            assistant_message.clone(),
            &session,
            vec![assistant_message],
            vec![],
            trace,
        ));
    }

    let view_hint = match normalized_command {
        "view trace" | "show trace" | "open trace" => Some("trace"),
        "expand draft" | "expand the draft" | "expand tree" | "expand all"
        | "open all branches" | "expand design" | "expand the design" => Some("expand_draft"),
        "collapse draft" | "collapse the draft" | "collapse tree" | "collapse all"
        | "close draft" | "close tree" | "close all" => Some("collapse_draft"),
        "view conversation" | "open conversation" | "show conversation" | "back to chat"
        | "view chat" => Some("conversation"),
        _ => None,
    };
    if let Some(view) = view_hint {
        let assistant_message = match view {
            "trace" => "Showing the planner trace.",
            "expand_draft" if session.draft_plan.is_none() => "There is no staged design tree yet.",
            "collapse_draft" if session.draft_plan.is_none() => {
                "There is no staged design tree yet."
            }
            "expand_draft" => "Expanded the staged design tree.",
            "collapse_draft" => "Collapsed the staged design tree.",
            _ => "Showing the planner conversation.",
        }
        .to_string();
        persist_session_exchange(
            &state.db,
            &session_id,
            session.pending_plan.as_ref(),
            session.draft_plan.as_ref(),
            session.selected_draft_node_id.as_deref(),
            &spoken,
            &assistant_message,
        )
        .await?;
        session.conversation.push(PlannerConversationEntry {
            role: "user".to_string(),
            content: spoken,
        });
        session.conversation.push(PlannerConversationEntry {
            role: "assistant".to_string(),
            content: assistant_message.clone(),
        });
        planner_service
            .lock()
            .await
            .save_session(&session_id, session.clone());
        let mut response = build_session_state_response(
            session_id,
            "session_update",
            assistant_message,
            &session,
            vec![],
            vec![],
            trace,
        );
        response.view_hint = Some(view.to_string());
        return Ok(response);
    }

    let is_draft_view_command = matches!(
        normalized_command,
        "view draft"
            | "open draft"
            | "show draft"
            | "show draft tree"
            | "view draft tree"
            | "view design"
            | "open design"
            | "show design"
            | "show design tree"
            | "view design tree"
            | "open workspace"
            | "show workspace"
            | "expand draft"
            | "expand the draft"
            | "expand design"
            | "expand the design"
            | "expand tree"
    );
    let is_draft_selection_command = [
        "select ",
        "choose ",
        "highlight ",
        "open ",
        "expand ",
        "collapse ",
        "close ",
    ]
    .iter()
    .any(|prefix| normalized_transcript.starts_with(prefix));

    // Explicitly selecting an existing catalog item is distinct from selecting
    // a node already in the staged design. Match only exact, unique names in
    // the selected product, then snapshot and record the exchange atomically.
    let existing_prefix = ["select existing ", "choose existing "]
        .iter()
        .find(|prefix| normalized_transcript.starts_with(**prefix));
    if let Some(prefix) = existing_prefix {
        let product_id = selected_product_id.as_deref().ok_or_else(|| {
            AppError::Validation(
                "Select a product before selecting an existing catalog item.".into(),
            )
        })?;
        let reference_text = spoken[prefix.len()..].trim();
        let (kind, reference) = parse_voice_node_reference(reference_text);
        let kind = kind.filter(|kind| matches!(*kind, "product" | "product_area" | "capability" | "feature" | "work_item" | "story" | "task"))
            .ok_or_else(|| AppError::Validation("Specify product, product area, capability, feature, story, task or work item when selecting an existing item.".into()))?;
        let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
        let mut matches = find_existing_voice_nodes(&mut tx, product_id, kind, &reference).await?;
        if matches.is_empty() && reference.ends_with('.') {
            matches = find_existing_voice_nodes(
                &mut tx,
                product_id,
                kind,
                exact_voice_command_text(&reference),
            )
            .await?;
        }
        if matches.is_empty() {
            return Err(AppError::Validation(
                "No matching existing item was found in the selected product.".into(),
            ));
        }
        if matches.len() != 1 {
            return Err(AppError::Validation(
                "Multiple existing items match; select the intended item in the product view."
                    .into(),
            ));
        }
        let node_id = matches.remove(0);
        let stage_kind = if matches!(kind, "story" | "task") {
            "work_item"
        } else {
            kind
        };
        let draft = crate::services::planner_catalog_binding::build_staged_catalog_draft(
            &mut tx,
            session.draft_plan.clone(),
            product_id,
            stage_kind,
            &node_id,
        )
        .await?;
        let name = draft
            .nodes
            .iter()
            .find(|node| node.id == node_id)
            .map(|node| node.name.clone())
            .ok_or_else(|| AppError::Validation("The selected item could not be staged.".into()))?;
        let assistant_message = format!(
            "Staged existing {} {} for review.",
            kind.replace('_', " "),
            name
        );
        let result = sqlx::query("UPDATE planner_sessions SET draft_plan_json=?, selected_draft_node_id=?, updated_at=datetime('now') WHERE id=?")
            .bind(serde_json::to_string(&draft)?).bind(&node_id).bind(&session_id).execute(&mut *tx).await?;
        if result.rows_affected() != 1 {
            return Err(AppError::NotFound("Planner session not found".into()));
        }
        for (role, content) in [
            ("user", spoken.as_str()),
            ("assistant", assistant_message.as_str()),
        ] {
            sqlx::query("INSERT INTO planner_conversation_entries (id, session_id, role, content) VALUES (?, ?, ?, ?)")
                .bind(uuid::Uuid::new_v4().to_string()).bind(&session_id).bind(role).bind(content).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        session.draft_plan = Some(draft);
        session.selected_draft_node_id = Some(node_id);
        session.conversation.push(PlannerConversationEntry {
            role: "user".into(),
            content: spoken,
        });
        session.conversation.push(PlannerConversationEntry {
            role: "assistant".into(),
            content: assistant_message.clone(),
        });
        planner_service
            .lock()
            .await
            .save_session(&session_id, session.clone());
        let mut response = build_session_state_response(
            session_id,
            "session_update",
            assistant_message,
            &session,
            vec![],
            vec![],
            trace,
        );
        response.view_hint = Some("draft".into());
        return Ok(response);
    }

    if session.draft_plan.is_none() && (is_draft_view_command || is_draft_selection_command) {
        let assistant_message = "There is no staged design tree yet.".to_string();
        persist_session_exchange(
            &state.db,
            &session_id,
            session.pending_plan.as_ref(),
            session.draft_plan.as_ref(),
            session.selected_draft_node_id.as_deref(),
            &spoken,
            &assistant_message,
        )
        .await?;
        session.conversation.push(PlannerConversationEntry {
            role: "user".to_string(),
            content: spoken,
        });
        session.conversation.push(PlannerConversationEntry {
            role: "assistant".to_string(),
            content: assistant_message.clone(),
        });
        {
            let mut service = planner_service.lock().await;
            service.save_session(&session_id, session.clone());
        }
        return Ok(build_session_state_response(
            session_id,
            "session_update",
            assistant_message.clone(),
            &session,
            vec![assistant_message],
            vec![],
            trace,
        ));
    }

    if let Some(draft_plan) = session.draft_plan.clone() {
        if is_draft_view_command {
            let target =
                find_draft_node_by_id(&draft_plan, session.selected_draft_node_id.as_deref())
                    .or_else(|| {
                        draft_plan
                            .nodes
                            .iter()
                            .find(|node| node.node_type == "product")
                    });
            let assistant_message = target
                .map(|node| summarize_selected_draft_node(&draft_plan, node))
                .unwrap_or_else(|| "There is no staged design tree yet.".to_string());
            persist_session_exchange(
                &state.db,
                &session_id,
                session.pending_plan.as_ref(),
                session.draft_plan.as_ref(),
                session.selected_draft_node_id.as_deref(),
                &spoken,
                &assistant_message,
            )
            .await?;
            session.conversation.push(PlannerConversationEntry {
                role: "user".to_string(),
                content: spoken,
            });
            session.conversation.push(PlannerConversationEntry {
                role: "assistant".to_string(),
                content: assistant_message.clone(),
            });
            {
                let mut service = planner_service.lock().await;
                service.save_session(&session_id, session.clone());
            }
            let mut response = build_session_state_response(
                session_id,
                "session_update",
                assistant_message.clone(),
                &session,
                vec![assistant_message],
                vec![],
                trace,
            );
            response.view_hint = Some("draft".to_string());
            return Ok(response);
        }

        let command_matchers = [
            "select ",
            "choose ",
            "highlight ",
            "open ",
            "expand ",
            "collapse ",
            "close ",
        ];
        let matched_remainder = command_matchers.iter().find_map(|prefix| {
            normalized_transcript
                .strip_prefix(prefix)
                .map(|_| spoken[prefix.len()..].trim().to_string())
        });

        if let Some(reference_text) = matched_remainder {
            push_trace(
                &mut trace,
                "voice",
                "Matched design selection voice command",
                reference_text.clone(),
            );
            let (explicit_type, reference) = parse_voice_node_reference(&reference_text);
            let resolved = resolve_voice_draft_node_reference(
                &draft_plan,
                session.selected_draft_node_id.as_deref(),
                &reference,
                explicit_type,
            );
            // Prefer an exact spoken name, including punctuation. A single trailing
            // period may instead be added by speech transcription, so retry only
            // when the original reference did not match any node.
            let resolved = match resolved {
                Ok(None) if reference.ends_with('.') => resolve_voice_draft_node_reference(
                    &draft_plan,
                    session.selected_draft_node_id.as_deref(),
                    exact_voice_command_text(&reference),
                    explicit_type,
                ),
                other => other,
            };
            let target_node = match resolved {
                Ok(Some(node)) => node,
                Ok(None) => {
                    let assistant_message = format!(
                        "I could not find a design node matching \"{}\".",
                        reference_text
                    );
                    persist_session_exchange(
                        &state.db,
                        &session_id,
                        session.pending_plan.as_ref(),
                        session.draft_plan.as_ref(),
                        session.selected_draft_node_id.as_deref(),
                        &spoken,
                        &assistant_message,
                    )
                    .await?;
                    session.conversation.push(PlannerConversationEntry {
                        role: "user".to_string(),
                        content: spoken,
                    });
                    session.conversation.push(PlannerConversationEntry {
                        role: "assistant".to_string(),
                        content: assistant_message.clone(),
                    });
                    {
                        let mut service = planner_service.lock().await;
                        service.save_session(&session_id, session.clone());
                    }
                    return Ok(build_session_state_response(
                        session_id,
                        "session_update",
                        assistant_message.clone(),
                        &session,
                        vec![assistant_message],
                        vec![],
                        trace,
                    ));
                }
                Err(error) => {
                    let assistant_message = error.to_string();
                    persist_session_exchange(
                        &state.db,
                        &session_id,
                        session.pending_plan.as_ref(),
                        session.draft_plan.as_ref(),
                        session.selected_draft_node_id.as_deref(),
                        &spoken,
                        &assistant_message,
                    )
                    .await?;
                    session.conversation.push(PlannerConversationEntry {
                        role: "user".to_string(),
                        content: spoken,
                    });
                    session.conversation.push(PlannerConversationEntry {
                        role: "assistant".to_string(),
                        content: assistant_message.clone(),
                    });
                    {
                        let mut service = planner_service.lock().await;
                        service.save_session(&session_id, session.clone());
                    }
                    return Ok(build_session_state_response(
                        session_id,
                        "session_update",
                        assistant_message.clone(),
                        &session,
                        vec![],
                        vec![assistant_message],
                        trace,
                    ));
                }
            };

            let tree_action = if normalized_transcript.starts_with("expand ") {
                Some("expand_node")
            } else if normalized_transcript.starts_with("collapse ")
                || normalized_transcript.starts_with("close ")
            {
                Some("collapse_node")
            } else {
                None
            };
            if let Some(action) = tree_action {
                let assistant_message = format!(
                    "{} {}.",
                    if action == "expand_node" {
                        "Expanded"
                    } else {
                        "Collapsed"
                    },
                    target_node.name
                );
                persist_session_exchange(
                    &state.db,
                    &session_id,
                    session.pending_plan.as_ref(),
                    session.draft_plan.as_ref(),
                    session.selected_draft_node_id.as_deref(),
                    &spoken,
                    &assistant_message,
                )
                .await?;
                session.conversation.push(PlannerConversationEntry {
                    role: "user".to_string(),
                    content: spoken,
                });
                session.conversation.push(PlannerConversationEntry {
                    role: "assistant".to_string(),
                    content: assistant_message.clone(),
                });
                planner_service
                    .lock()
                    .await
                    .save_session(&session_id, session.clone());
                let mut response = build_session_state_response(
                    session_id,
                    "session_update",
                    assistant_message,
                    &session,
                    vec![],
                    vec![],
                    trace,
                );
                response.view_hint = Some(action.to_string());
                response.view_node_id = Some(target_node.id);
                return Ok(response);
            }

            session.selected_draft_node_id = Some(target_node.id.clone());
            let mut assistant_message = summarize_selected_draft_node(&draft_plan, &target_node);
            if session.pending_plan.is_some() {
                assistant_message.push_str(" The current draft proposal is still staged; say confirm when you want to commit it.");
            }
            persist_session_exchange(
                &state.db,
                &session_id,
                session.pending_plan.as_ref(),
                session.draft_plan.as_ref(),
                session.selected_draft_node_id.as_deref(),
                &spoken,
                &assistant_message,
            )
            .await?;
            session.conversation.push(PlannerConversationEntry {
                role: "user".to_string(),
                content: spoken,
            });
            session.conversation.push(PlannerConversationEntry {
                role: "assistant".to_string(),
                content: assistant_message.clone(),
            });
            {
                let mut service = planner_service.lock().await;
                service.save_session(&session_id, session.clone());
            }
            let mut response = build_session_state_response(
                session_id,
                "session_update",
                assistant_message.clone(),
                &session,
                vec![assistant_message],
                vec![],
                trace,
            );
            response.view_hint = Some("draft".to_string());
            return Ok(response);
        }
    }

    push_trace(
        &mut trace,
        "voice",
        "No deterministic voice command matched",
        "Falling back to the planner turn pipeline.",
    );
    submit_planner_turn_locked(
        planner_service,
        state,
        session_id,
        spoken,
        session.selected_draft_node_id.clone(),
        selected_product_id,
        None,
    )
    .await
}

#[cfg(test)]
mod command_text_tests {
    use super::exact_voice_command_text;

    #[test]
    fn ignores_one_final_period_without_treating_questions_as_commands() {
        assert_eq!(exact_voice_command_text("confirm."), "confirm");
        assert_eq!(exact_voice_command_text("confirm?"), "confirm?");
        assert_eq!(exact_voice_command_text("confirm.."), "confirm.");
    }
}
