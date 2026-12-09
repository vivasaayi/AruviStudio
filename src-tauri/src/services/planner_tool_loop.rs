use crate::domain::product::Product;
use crate::error::AppError;
use crate::persistence::{product_repo, work_item_repo};
use crate::providers::types::ChatMessage;
use crate::services::planner_action_parser::parse_agent_turn;
use crate::services::planner_catalog::find_product;
use crate::services::planner_model::{
    planner_system_prompt, run_completion, PlannerModelCallContext,
};
use crate::services::planner_service::{PlannerDraftPlan, PlannerPlan, PlannerTraceEvent};
use crate::services::planner_session::PlannerConversationEntry;
use serde_json::{json, Value};
use sqlx::SqlitePool;
use std::path::Path;

const PLANNER_TOOL_WORK_ITEM_LIMIT: i64 = 200;

fn push_trace(
    trace: &mut Vec<PlannerTraceEvent>,
    stage: impl Into<String>,
    title: impl Into<String>,
    detail: impl Into<String>,
) {
    let step = trace.len() + 1;
    trace.push(PlannerTraceEvent {
        step,
        stage: stage.into(),
        title: title.into(),
        detail: detail.into(),
    });
}

async fn get_product_tree_tool(
    db: &SqlitePool,
    product_name: Option<&str>,
    selected_product: Option<&Product>,
) -> Result<Value, AppError> {
    let product_id = match resolve_tool_product_id(db, product_name, selected_product).await? {
        Some(id) => id,
        None => find_product(db, None).await?.id,
    };
    let tree = product_repo::get_product_tree(db, &product_id).await?;
    Ok(serde_json::to_value(tree)?)
}

async fn resolve_tool_product_id(
    db: &SqlitePool,
    product_name: Option<&str>,
    selected_product: Option<&Product>,
) -> Result<Option<String>, AppError> {
    if let Some(product) = selected_product {
        if product_name
            .is_some_and(|name| name.trim().to_lowercase() != product.name.trim().to_lowercase())
        {
            return Err(AppError::Validation(
                "Planner tool request is outside the selected product.".into(),
            ));
        }
        return Ok(Some(product.id.clone()));
    }
    match product_name {
        Some(name) => Ok(Some(find_product(db, Some(name)).await?.id)),
        None => Ok(None),
    }
}

fn resolve_work_item_page(limit: Option<i64>, offset: Option<i64>) -> (i64, i64) {
    (
        limit
            .unwrap_or(PLANNER_TOOL_WORK_ITEM_LIMIT)
            .clamp(1, PLANNER_TOOL_WORK_ITEM_LIMIT),
        offset.unwrap_or(0).max(0),
    )
}

pub(crate) async fn list_work_items_tool(
    db: &SqlitePool,
    product_name: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
    offset: Option<i64>,
    selected_product: Option<&Product>,
) -> Result<Value, AppError> {
    let product_id = resolve_tool_product_id(db, product_name, selected_product).await?;
    let (page_limit, page_offset) = resolve_work_item_page(limit, offset);
    let mut work_items = work_item_repo::list_work_items_page(
        db,
        work_item_repo::WorkItemListQuery {
            product_id: product_id.as_deref(),
            status,
            limit: Some(page_limit + 1),
            offset: Some(page_offset),
            ..Default::default()
        },
    )
    .await?;
    let has_more = work_items.len() > page_limit as usize;
    work_items.truncate(page_limit as usize);
    Ok(json!({
        "workItems": work_items,
        "pagination": {
            "limit": page_limit,
            "offset": page_offset,
            "returned": work_items.len(),
            "hasMore": has_more,
            "nextOffset": if has_more { Some(page_offset + page_limit) } else { None },
        },
    }))
}

pub(crate) struct PlannerToolLoopInput<'a> {
    pub(crate) db: &'a SqlitePool,
    pub(crate) artifact_base_path: &'a Path,
    pub(crate) session_id: &'a str,
    pub(crate) provider_id: &'a str,
    pub(crate) model_name: &'a str,
    pub(crate) conversation: &'a [PlannerConversationEntry],
    pub(crate) pending_plan: Option<&'a PlannerPlan>,
    pub(crate) draft_plan: Option<&'a PlannerDraftPlan>,
    pub(crate) selected_draft_node_id: Option<&'a str>,
    pub(crate) selected_product: Option<&'a Product>,
    pub(crate) user_input: &'a str,
}

pub(crate) async fn run_tool_loop(
    input: PlannerToolLoopInput<'_>,
    trace: &mut Vec<PlannerTraceEvent>,
) -> Result<PlannerPlan, AppError> {
    let mut messages = vec![ChatMessage {
        role: "system".to_string(),
        content: planner_system_prompt(),
    }];

    let history = input
        .conversation
        .iter()
        .rev()
        .take(8)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|entry| format!("{}: {}", entry.role.to_uppercase(), entry.content))
        .collect::<Vec<_>>()
        .join("\n");

    let user_context = format!(
        "Recent conversation:\n{}\n\nSelected product:\n{}\n\nCurrent pending proposal:\n{}\n\nCurrent staged design tree:\n{}\n\nSelected design node:\n{}\n\nLatest user request:\n{}",
        if history.is_empty() {
            "No prior conversation."
        } else {
            &history
        },
        input
            .selected_product
            .map(serde_json::to_string_pretty)
            .transpose()?
            .unwrap_or_else(|| "No product selected. Ask the user to select or create a product before planning.".to_string()),
        input
            .pending_plan
            .map(serde_json::to_string_pretty)
            .transpose()?
            .unwrap_or_else(|| "No pending proposal.".to_string()),
        input
            .draft_plan
            .map(serde_json::to_string_pretty)
            .transpose()?
            .unwrap_or_else(|| "No staged design yet.".to_string()),
        input
            .selected_draft_node_id
            .and_then(|node_id| input.draft_plan.and_then(|draft| draft.nodes.iter().find(|node| node.id == node_id)))
            .map(serde_json::to_string_pretty)
            .transpose()?
            .unwrap_or_else(|| "No design node selected.".to_string()),
        input.user_input
    );
    push_trace(
        trace,
        "input",
        "Planner turn context",
        format!(
            "provider={}\nmodel={}\n\n{}",
            input.provider_id, input.model_name, user_context
        ),
    );

    messages.push(ChatMessage {
        role: "user".to_string(),
        content: user_context,
    });

    let mut format_retries = 0;
    let mut draft_retries = 0;
    for step in 0..6 {
        let completion = run_completion(
            input.db,
            input.artifact_base_path,
            input.provider_id,
            input.model_name,
            messages.clone(),
            PlannerModelCallContext {
                source_kind: "desktop_planner",
                source_id: Some(input.session_id),
                source_label: "Desktop Planner",
                session_id: Some(input.session_id),
                product_id: input.selected_product.map(|product| product.id.as_str()),
            },
        )
        .await?;
        push_trace(
            trace,
            "model",
            format!("Model completion {}", step + 1),
            completion.clone(),
        );
        let parsed = match parse_agent_turn(&completion) {
            Ok(parsed) => parsed,
            Err(error) if format_retries < 2 => {
                format_retries += 1;
                push_trace(
                    trace,
                    "format_retry",
                    "Invalid planner response",
                    error.to_string(),
                );
                messages.push(ChatMessage {
                    role: "assistant".to_string(),
                    content: completion,
                });
                messages.push(ChatMessage {
                    role: "user".to_string(),
                    content: format!("Validation error: {}. Your previous answer did not follow the required JSON envelope or action schema. Return one JSON object with type final, assistant_response (string), needs_confirmation (boolean), clarification_question (string or null), and actions (array). Put each requested design action inside actions, not at the top level. Use only the action types in the system instructions. There is no create_feature action: use create_capability with details.nodeKind=capability for a capability under a product area, or details.nodeKind=feature for a feature under a capability. Preserve the user's requested hierarchy. Do not continue any invented conversation or request in your previous answer. The actual latest user request is the following JSON string: {}. Do not use Markdown.", error, serde_json::to_string(input.user_input)?),
                });
                continue;
            }
            Err(error) => return Err(error),
        };
        match parsed {
            Ok(tool_call) => {
                push_trace(
                    trace,
                    "tool_call",
                    format!("Requested tool {}", tool_call.tool),
                    serde_json::to_string_pretty(&tool_call)?,
                );
                let args = tool_call.arguments.clone().unwrap_or_else(|| json!({}));
                let tool_result = match tool_call.tool.as_str() {
                    "get_product_tree" => {
                        get_product_tree_tool(
                            input.db,
                            args.get("productName").and_then(Value::as_str),
                            input.selected_product,
                        )
                        .await
                    }
                    "list_work_items" => {
                        list_work_items_tool(
                            input.db,
                            args.get("productName").and_then(Value::as_str),
                            args.get("status").and_then(Value::as_str),
                            args.get("limit").and_then(Value::as_i64),
                            args.get("offset").and_then(Value::as_i64),
                            input.selected_product,
                        )
                        .await
                    }
                    _ => Err(AppError::Validation(format!(
                        "Unsupported planner tool {}",
                        tool_call.tool
                    ))),
                };
                let tool_result = match tool_result {
                    Ok(result) => result,
                    Err(error) => json!({
                        "error": error.to_string(),
                        "tool": tool_call.tool,
                        "note": "Tool execution failed. If this refers to a proposed entity that is not created yet, continue planning using the pending proposal."
                    }),
                };
                push_trace(
                    trace,
                    "tool_result",
                    format!("Tool result {}", tool_call.tool),
                    serde_json::to_string_pretty(&tool_result)?,
                );
                messages.push(ChatMessage {
                    role: "assistant".to_string(),
                    content: serde_json::to_string(&tool_call)?,
                });
                messages.push(ChatMessage {
                    role: "user".to_string(),
                    content: format!(
                        "Tool result for {}:\n{}",
                        tool_call.tool,
                        serde_json::to_string_pretty(&tool_result)?
                    ),
                });
            }
            Err(plan) => {
                // Validate against a clone using the same product scoping as the
                // caller. Nothing is persisted or externally executed here.
                if input.draft_plan.is_some() {
                    let mut scoped = plan.clone();
                    if let Some(product) = input.selected_product {
                        crate::services::planner_turn_policy::scope_plan_to_selected_product(
                            &mut scoped,
                            product,
                        )?;
                    }
                    if crate::services::planner_turn_policy::has_draft_mutations(&scoped) {
                        if let Err(error) =
                            crate::services::planner_draft_apply::apply_actions_to_draft(
                                input.draft_plan.cloned(),
                                input.selected_draft_node_id,
                                &scoped.actions,
                            )
                        {
                            if !matches!(error, AppError::Validation(_))
                                || draft_retries >= 2
                                || step == 5
                            {
                                return Err(error);
                            }
                            draft_retries += 1;
                            push_trace(
                                trace,
                                "draft_retry",
                                "Invalid staged design actions",
                                error.to_string(),
                            );
                            messages.push(ChatMessage {
                                role: "assistant".into(),
                                content: completion,
                            });
                            messages.push(ChatMessage {
                                role: "user".into(),
                                content: format!("The proposed actions cannot be applied to the current staged design: {}. No actions were applied. Return a complete corrected final JSON object. Product areas belong directly under the selected product and do not need a parent product area. Put each new product area or capability name in its action's top-level name field, not only inside details. For children, refer only to existing parents or include necessary requested parent creation actions before their children. If the user's intent is unclear, ask for clarification rather than inventing it.", error),
                            });
                            continue;
                        }
                    }
                }
                push_trace(
                    trace,
                    "plan",
                    "Parsed planner plan",
                    serde_json::to_string_pretty(&plan)?,
                );
                return Ok(plan);
            }
        }
    }

    Err(AppError::Validation(
        "Planner exceeded tool-step limit before returning a final plan".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::{db as db_service, product_repo};

    fn make_temp_dir(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "aruvi_planner_tool_loop_{}_{}",
            name,
            uuid::Uuid::new_v4()
        ))
    }

    async fn create_test_pool(name: &str) -> SqlitePool {
        let temp_root = make_temp_dir(name);
        std::fs::create_dir_all(&temp_root).expect("temp dir should be created");
        let db_path = temp_root.join("test.db");
        let database_url = format!("sqlite://{}", db_path.display());
        db_service::create_pool(&database_url)
            .await
            .expect("test database should be created")
    }

    async fn create_test_product(pool: &SqlitePool, product_id: &str, name: &str) {
        product_repo::create_product(
            pool,
            product_repo::CreateProductInput {
                id: product_id,
                name,
                description: "",
                vision: "",
                goals: "[]",
                tags: "[]",
                lifecycle: Some("active"),
                health: Some("healthy"),
                owner_label: None,
                investment_status: Some("invest"),
                roadmap: None,
                evidence: None,
            },
        )
        .await
        .expect("product should be created");
    }

    async fn create_test_work_item(pool: &SqlitePool, id: &str, product_id: &str, title: &str) {
        work_item_repo::create_work_item(
            pool,
            work_item_repo::CreateWorkItemInput {
                id,
                product_id,
                product_area_id: None,
                capability_id: None,
                source_node_id: None,
                source_node_type: None,
                parent_work_item_id: None,
                title,
                problem_statement: "",
                description: "",
                acceptance_criteria: "",
                constraints: "",
                work_item_type: "story",
                priority: "medium",
                complexity: "medium",
            },
        )
        .await
        .expect("work item should be created");
    }

    #[tokio::test]
    async fn selected_product_limits_tool_reads_even_with_missing_or_duplicate_names() {
        let pool = create_test_pool("selected_product_tool_scope").await;
        create_test_product(&pool, "scope-a", "Same name").await;
        create_test_product(&pool, "scope-b", "Same name").await;
        create_test_product(&pool, "scope-other", "Other product").await;
        create_test_work_item(&pool, "scope-a-item", "scope-a", "First story").await;
        create_test_work_item(&pool, "scope-b-item", "scope-b", "Second story").await;
        let selected = product_repo::get_product(&pool, "scope-b").await.unwrap();
        for name in [None, Some("same NAME")] {
            let tree = get_product_tree_tool(&pool, name, Some(&selected))
                .await
                .unwrap();
            assert_eq!(tree["product"]["id"], "scope-b");
            let work = list_work_items_tool(&pool, name, None, None, None, Some(&selected))
                .await
                .unwrap();
            let ids: Vec<_> = work["workItems"]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| item["id"].as_str().unwrap())
                .collect();
            assert_eq!(ids, vec!["scope-b-item"]);
        }
        assert!(
            get_product_tree_tool(&pool, Some("Other product"), Some(&selected))
                .await
                .is_err()
        );
        assert!(list_work_items_tool(
            &pool,
            Some("Other product"),
            None,
            None,
            None,
            Some(&selected)
        )
        .await
        .is_err());
        assert!(find_product(&pool, Some("Same name")).await.is_err());
        let unscoped = list_work_items_tool(&pool, None, None, None, None, None)
            .await
            .unwrap();
        assert_eq!(unscoped["workItems"].as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn scoped_plan_rejects_cross_product_actions_and_fills_null_target() {
        let pool = create_test_pool("selected_product_plan_scope").await;
        create_test_product(&pool, "plan-a", "Selected product").await;
        let product = product_repo::get_product(&pool, "plan-a").await.unwrap();
        let plan = |action| PlannerPlan {
            proposal_id: None,
            assistant_response: "Ready".into(),
            needs_confirmation: false,
            clarification_question: None,
            actions: vec![action],
        };
        for action in [
            json!({"type":"report_tree","target":{"productName":"Other product"}}),
            json!({"type":"report_status","productName":"Other product"}),
            json!({"type":"report_tree","target":{"productName":5}}),
        ] {
            let mut proposed = plan(action);
            let error = crate::services::planner_turn_policy::scope_plan_to_selected_product(
                &mut proposed,
                &product,
            )
            .unwrap_err();
            assert!(error.to_string().contains("outside the selected product"));
        }
        let mut proposed = plan(json!({"type":"report_tree","target":{"productName":null}}));
        crate::services::planner_turn_policy::scope_plan_to_selected_product(
            &mut proposed,
            &product,
        )
        .unwrap();
        assert_eq!(
            proposed.actions[0]["target"]["productName"],
            "Selected product"
        );
    }

    #[tokio::test]
    async fn model_tool_loop_never_sends_other_product_work_to_scoped_provider() {
        use crate::persistence::model_repo;
        use axum::{extract::State, routing::post, Json, Router};
        use std::sync::{
            atomic::{AtomicBool, AtomicUsize, Ordering},
            Arc, Mutex,
        };
        #[derive(Clone)]
        struct Fixture {
            count: Arc<AtomicUsize>,
            requests: Arc<Mutex<Vec<Value>>>,
            wrong_action: Arc<AtomicBool>,
        }
        async fn complete(
            State(fixture): State<Fixture>,
            Json(request): Json<Value>,
        ) -> Json<Value> {
            let count = fixture.count.fetch_add(1, Ordering::SeqCst);
            fixture.requests.lock().unwrap().push(request);
            let reply = if fixture.wrong_action.load(Ordering::SeqCst) {
                json!({"type":"final","assistant_response":"Ready", "needs_confirmation":false,"clarification_question":null,"actions":[{"type":"report_tree","target":{"productName":"Other product"}}]})
            } else {
                match count {
                    0 => json!({"type":"tool_call","tool":"list_work_items","arguments":{}}),
                    1 => {
                        json!({"type":"tool_call","tool":"get_product_tree","arguments":{"productName":"Other product"}})
                    }
                    _ => {
                        json!({"type":"final","assistant_response":"Reviewed", "needs_confirmation":false,"clarification_question":null,"actions":[]})
                    }
                }
            };
            Json(
                json!({"choices":[{"message":{"content":reply.to_string()},"finish_reason":"stop"}]}),
            )
        }
        let fixture = Fixture {
            count: Arc::new(AtomicUsize::new(0)),
            requests: Arc::new(Mutex::new(Vec::new())),
            wrong_action: Arc::new(AtomicBool::new(false)),
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server_fixture = fixture.clone();
        let server = tokio::spawn(async move {
            axum::serve(
                listener,
                Router::new()
                    .route("/v1/chat/completions", post(complete))
                    .with_state(server_fixture),
            )
            .await
            .unwrap()
        });
        let pool = create_test_pool("model_tool_scope").await;
        create_test_product(&pool, "tool-a", "Selected product").await;
        create_test_product(&pool, "tool-b", "Other product").await;
        create_test_work_item(&pool, "tool-a-item", "tool-a", "Selected private story").await;
        create_test_work_item(&pool, "tool-b-item", "tool-b", "Other private story").await;
        model_repo::create_provider(
            &pool,
            "scope-provider",
            "Fixture",
            "openai_compatible",
            &format!("http://{address}/v1"),
            None,
        )
        .await
        .unwrap();
        model_repo::create_model_definition(
            &pool,
            "scope-model",
            "scope-provider",
            "fixture",
            None,
            None,
            None,
        )
        .await
        .unwrap();
        let selected = product_repo::get_product(&pool, "tool-a").await.unwrap();
        let artifacts = make_temp_dir("model_tool_scope_artifacts");
        std::fs::create_dir_all(&artifacts).unwrap();
        let input = PlannerToolLoopInput {
            db: &pool,
            artifact_base_path: &artifacts,
            session_id: "fixture",
            provider_id: "scope-provider",
            model_name: "fixture",
            conversation: &[],
            pending_plan: None,
            draft_plan: None,
            selected_draft_node_id: None,
            selected_product: Some(&selected),
            user_input: "Review the selected product",
        };
        run_tool_loop(input, &mut Vec::new()).await.unwrap();
        {
            let requests = fixture.requests.lock().unwrap();
            assert_eq!(requests.len(), 3);
            let after_work = requests[1].to_string();
            assert!(after_work.contains("Selected private story"));
            assert!(!after_work.contains("Other private story"));
            assert!(requests[2]
                .to_string()
                .contains("outside the selected product"));
            assert!(!requests[2].to_string().contains("Other private story"));
        }
        fixture.wrong_action.store(true, Ordering::SeqCst);
        let draft = crate::services::planner_turn_policy::seed_draft_with_product(None, &selected);
        let input = PlannerToolLoopInput {
            db: &pool,
            artifact_base_path: &artifacts,
            session_id: "fixture",
            provider_id: "scope-provider",
            model_name: "fixture",
            conversation: &[],
            pending_plan: None,
            draft_plan: Some(&draft),
            selected_draft_node_id: Some(&selected.id),
            selected_product: Some(&selected),
            user_input: "Review the selected product",
        };
        let error = run_tool_loop(input, &mut Vec::new()).await.unwrap_err();
        assert!(error.to_string().contains("outside the selected product"));
        server.abort();
    }

    #[tokio::test]
    async fn list_work_items_tool_returns_pagination_metadata() {
        let pool = create_test_pool("list_work_items_pagination").await;
        create_test_product(&pool, "product-planner-tool", "Planner Product").await;
        for index in 0..3 {
            create_test_work_item(
                &pool,
                &format!("work-item-{index}"),
                "product-planner-tool",
                &format!("Planner story {index}"),
            )
            .await;
        }

        let result =
            list_work_items_tool(&pool, Some("Planner Product"), None, Some(2), Some(0), None)
                .await
                .expect("tool should return work items");

        assert_eq!(
            result
                .get("workItems")
                .and_then(serde_json::Value::as_array)
                .map(Vec::len),
            Some(2)
        );
        assert_eq!(
            result
                .pointer("/pagination/limit")
                .and_then(serde_json::Value::as_i64),
            Some(2)
        );
        assert_eq!(
            result
                .pointer("/pagination/offset")
                .and_then(serde_json::Value::as_i64),
            Some(0)
        );
        assert_eq!(
            result
                .pointer("/pagination/hasMore")
                .and_then(serde_json::Value::as_bool),
            Some(true)
        );
        assert_eq!(
            result
                .pointer("/pagination/nextOffset")
                .and_then(serde_json::Value::as_i64),
            Some(2)
        );
    }
    #[tokio::test]
    async fn repairs_missing_parent_without_mutating_draft_and_bounds_retries() {
        use crate::persistence::model_repo;
        use crate::services::planner_types::PlannerDraftNode;
        use axum::{extract::State, routing::post, Json, Router};
        use std::sync::{
            atomic::{AtomicBool, AtomicUsize, Ordering},
            Arc,
        };
        #[derive(Clone)]
        struct Fixture {
            count: Arc<AtomicUsize>,
            always_invalid: Arc<AtomicBool>,
        }
        async fn complete(
            State(fixture): State<Fixture>,
            Json(request): Json<Value>,
        ) -> Json<Value> {
            let count = fixture.count.fetch_add(1, Ordering::SeqCst);
            if count > 0 {
                assert!(request["messages"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|message| message["content"]
                        .as_str()
                        .unwrap_or("")
                        .contains("No actions were applied")));
                let repair = request["messages"].as_array().unwrap().last().unwrap()["content"]
                    .as_str()
                    .unwrap();
                assert!(repair.contains("do not need a parent product area"));
                assert!(repair.contains("top-level name field"));
            }
            let actions = if count == 0 || fixture.always_invalid.load(Ordering::SeqCst) {
                json!([{ "type": "create_capability", "name": "Stock", "target": { "productName": "Shop", "productAreaName": "Inventory" } }])
            } else {
                json!([{ "type": "create_product_area", "name": "Inventory", "target": { "productName": "Shop" } },
                       { "type": "create_capability", "name": "Stock", "target": { "productName": "Shop", "productAreaName": "Inventory" } }])
            };
            let content = json!({"type":"final", "assistant_response":"Draft prepared", "needs_confirmation":true, "clarification_question":null, "actions":actions}).to_string();
            Json(json!({"choices":[{"message":{"content":content},"finish_reason":"stop"}]}))
        }
        let fixture = Fixture {
            count: Arc::new(AtomicUsize::new(0)),
            always_invalid: Arc::new(AtomicBool::new(false)),
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server_fixture = fixture.clone();
        let server = tokio::spawn(async move {
            axum::serve(
                listener,
                Router::new()
                    .route("/v1/chat/completions", post(complete))
                    .with_state(server_fixture),
            )
            .await
            .unwrap()
        });
        let pool = create_test_pool("draft_repair").await;
        model_repo::create_provider(
            &pool,
            "draft-provider",
            "Fixture",
            "openai_compatible",
            &format!("http://{address}/v1"),
            None,
        )
        .await
        .unwrap();
        model_repo::create_model_definition(
            &pool,
            "draft-fixture-model",
            "draft-provider",
            "fixture",
            None,
            None,
            None,
        )
        .await
        .unwrap();
        let artifacts = make_temp_dir("draft_repair_artifacts");
        std::fs::create_dir_all(&artifacts).unwrap();
        let draft = PlannerDraftPlan {
            nodes: vec![PlannerDraftNode {
                id: "product".into(),
                parent_id: None,
                node_type: "product".into(),
                name: "Shop".into(),
                summary: None,
                details: json!({}),
            }],
        };
        let original = serde_json::to_value(&draft).unwrap();
        let input = || PlannerToolLoopInput {
            db: &pool,
            artifact_base_path: &artifacts,
            session_id: "fixture",
            provider_id: "draft-provider",
            model_name: "fixture",
            conversation: &[],
            pending_plan: None,
            draft_plan: Some(&draft),
            selected_draft_node_id: Some("product"),
            selected_product: None,
            user_input: "Add stock tracking to inventory",
        };
        let mut trace = Vec::new();
        let plan = run_tool_loop(input(), &mut trace).await.unwrap();
        assert_eq!(plan.actions.len(), 2);
        assert_eq!(fixture.count.load(Ordering::SeqCst), 2);
        assert!(trace.iter().any(|event| event.stage == "draft_retry"));
        assert_eq!(serde_json::to_value(&draft).unwrap(), original);
        fixture.count.store(0, Ordering::SeqCst);
        fixture.always_invalid.store(true, Ordering::SeqCst);
        let error = run_tool_loop(input(), &mut Vec::new()).await.unwrap_err();
        assert!(error.to_string().contains("Draft product area is required"));
        assert_eq!(fixture.count.load(Ordering::SeqCst), 3);
        assert_eq!(serde_json::to_value(&draft).unwrap(), original);
        server.abort();
    }

    #[tokio::test]
    async fn repairs_invalid_model_envelope_and_bounds_retries() {
        use crate::persistence::model_repo;
        use axum::{extract::State, routing::post, Json, Router};
        use std::sync::{
            atomic::{AtomicBool, AtomicUsize, Ordering},
            Arc,
        };

        #[derive(Clone)]
        struct Fixture {
            count: Arc<AtomicUsize>,
            always_invalid: Arc<AtomicBool>,
            unsupported_action: Arc<AtomicBool>,
        }
        async fn complete(
            State(fixture): State<Fixture>,
            Json(request): Json<Value>,
        ) -> Json<Value> {
            let count = fixture.count.fetch_add(1, Ordering::SeqCst);
            if count > 0 {
                assert!(request["messages"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|message| message["content"]
                        .as_str()
                        .unwrap_or("")
                        .contains("previous answer did not follow")));
                let repair = request["messages"].as_array().unwrap().last().unwrap()["content"]
                    .as_str()
                    .unwrap();
                assert!(repair.contains("Do not continue any invented conversation"));
                assert!(repair.contains("\"Add inventory\""));
                if fixture.unsupported_action.load(Ordering::SeqCst) {
                    assert!(repair.contains("unsupported type create_feature"));
                    assert!(repair.contains("no create_feature action"));
                    assert!(repair.contains("details.nodeKind=capability"));
                }
            }
            let content = if count == 0 && fixture.unsupported_action.load(Ordering::SeqCst) {
                r#"{"type":"final","assistant_response":"Draft prepared","needs_confirmation":false,"clarification_question":null,"actions":[{"type":"create_feature","name":"Stock"}]}"#
            } else if count == 0 || fixture.always_invalid.load(Ordering::SeqCst) {
                r#"{"type":"create_product_area","actions":[]}"#
            } else if fixture.unsupported_action.load(Ordering::SeqCst) {
                r#"{"type":"final","assistant_response":"Draft prepared","needs_confirmation":false,"clarification_question":null,"actions":[{"type":"create_capability","name":"Stock","details":{"nodeKind":"capability"}}]}"#
            } else {
                r#"{"type":"final","assistant_response":"Draft prepared","needs_confirmation":false,"clarification_question":null,"actions":[{"type":"create_product_area","name":"Inventory"}]}"#
            };
            Json(
                json!({"id":"fixture", "model":"fixture", "choices":[{"message":{"role":"assistant","content":content},"finish_reason":"stop"}]}),
            )
        }
        let fixture = Fixture {
            count: Arc::new(AtomicUsize::new(0)),
            always_invalid: Arc::new(AtomicBool::new(false)),
            unsupported_action: Arc::new(AtomicBool::new(false)),
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server_fixture = fixture.clone();
        let server = tokio::spawn(async move {
            axum::serve(
                listener,
                Router::new()
                    .route("/v1/chat/completions", post(complete))
                    .with_state(server_fixture),
            )
            .await
            .unwrap()
        });
        let pool = create_test_pool("format_repair").await;
        model_repo::create_provider(
            &pool,
            "format-provider",
            "Fixture",
            "openai_compatible",
            &format!("http://{address}/v1"),
            None,
        )
        .await
        .unwrap();
        model_repo::create_model_definition(
            &pool,
            "format-fixture-model",
            "format-provider",
            "fixture",
            None,
            None,
            None,
        )
        .await
        .unwrap();
        let artifacts = make_temp_dir("format_artifacts");
        std::fs::create_dir_all(&artifacts).unwrap();
        let input = || PlannerToolLoopInput {
            db: &pool,
            artifact_base_path: &artifacts,
            session_id: "fixture",
            provider_id: "format-provider",
            model_name: "fixture",
            conversation: &[],
            pending_plan: None,
            draft_plan: None,
            selected_draft_node_id: None,
            selected_product: None,
            user_input: "Add inventory",
        };
        let mut trace = Vec::new();
        let plan = run_tool_loop(input(), &mut trace).await.unwrap();
        assert_eq!(plan.actions[0]["name"], "Inventory");
        assert_eq!(fixture.count.load(Ordering::SeqCst), 2);
        assert!(trace.iter().any(|event| event.stage == "format_retry"));
        fixture.count.store(0, Ordering::SeqCst);
        fixture.unsupported_action.store(true, Ordering::SeqCst);
        let mut unsupported_trace = Vec::new();
        let repaired = run_tool_loop(input(), &mut unsupported_trace)
            .await
            .unwrap();
        assert_eq!(repaired.actions[0]["type"], "create_capability");
        assert_eq!(fixture.count.load(Ordering::SeqCst), 2);
        assert!(unsupported_trace
            .iter()
            .any(|event| event.stage == "format_retry"));
        fixture.unsupported_action.store(false, Ordering::SeqCst);
        fixture.count.store(0, Ordering::SeqCst);
        fixture.always_invalid.store(true, Ordering::SeqCst);
        assert!(run_tool_loop(input(), &mut Vec::new()).await.is_err());
        assert_eq!(fixture.count.load(Ordering::SeqCst), 3);
        server.abort();
    }
}
