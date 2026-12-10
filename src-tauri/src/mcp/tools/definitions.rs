use serde::Serialize;
use serde_json::{json, Map, Value};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolDefinition {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub description: String,
    pub input_schema: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_schema: Option<Value>,
}

pub(super) fn legacy_tool_definitions() -> Vec<ToolDefinition> {
    vec![
        action_tool("aruvi_ci", "Inspect Aruvici targets, revisions, runs and artifacts, manage target assignments, feedback and builds. Artifact chunks are bounded binary byte arrays; verify total size and SHA-256 after downloading.", &["get_status", "list_targets", "list_runs", "get_run", "get_logs", "cancel_run", "retry_run", "artifact_readiness", "artifact_metadata", "artifact_chunk", "list_branches", "list_commits", "list_bindings", "save_binding", "delete_binding", "queue_build", "list_feedback", "create_feedback"]),
        action_tool(
            "aruvi_catalog",
            "Manage products, product areas, capabilities, features, and attached delivery stories/tasks. reset_product_plan accepts optional expected_name to reject a renamed product; without it the legacy reset is unguarded. convert_capability_kind must satisfy the existing parent's allowed child kind; a canonical node cannot change kind in place. Reparenting children does not bypass hierarchy rules.",
            &[
                "list_strategy_nodes", "create_strategy_node", "update_strategy_node", "delete_strategy_node",
                "list_product_strategy_links", "link_product_to_strategy", "unlink_product_from_strategy",
                "list_product_dependencies", "create_product_dependency", "delete_product_dependency",
                "create_product",
                "get_product",
                "list_products",
                "seed_example_products",
                "update_product",
                "archive_product",
                "reset_product_plan",
                "create_product_area",
                "list_product_areas",
                "update_product_area",
                "delete_product_area",
                "reorder_product_areas",
                "reorder_hierarchy_checked",
                "move_hierarchy_adjacent",
                "create_capability",
                "list_capabilities",
                "list_product_capabilities",
                "get_capability",
                "update_capability",
                "delete_capability",
                "reorder_capabilities",
                "apply_capability_template",
                "convert_capability_kind",
                "get_product_tree",
                "summarize_product_tree",
                "get_product_book_source",
                "render_product_book",
                "export_product_book",
                "list_references",
                "create_reference",
                "delete_reference",
                "get_bulk_import_schema",
                "submit_bulk_import",
                "submit_inline_bulk_import",
                "get_bulk_import_status",
                "list_bulk_import_jobs",
            ],
        ),
        action_tool(
            "aruvi_work_items",
            "Manage delivery stories and tasks for Builder execution. Stories attach directly to product features.",
            &[
                "create_story",
                "create_task",
                "create_work_item",
                "get_work_item",
                "inspect_workflow_readiness",
                "list_work_items",
                "list_product_export_work_items",
                "summarize_work_items_by_product",
                "summarize_work_items_by_scope",
                "update_work_item",
                "assign_work_item_workspace",
                "delete_work_item",
                "run_external_cli",
                "list_external_cli_runs",
                "list_external_cli_events",
                "get_sub_work_items",
                "reorder_work_items",
                "move_work_item",
            ],
        ),
        action_tool(
            "aruvi_repositories",
            "Register repositories, attach them to product or product-area scope, create workspaces, and edit files. For write_repository_file, expected_root and expected_content optionally reject workspace or file changes. apply_reviewed_repository_patches takes repository_id, expected_root, and patches with path, patch, base_sha256 and expected_exists. It checks all targets before writing, then returns applied paths, nullable error and failed_path. Writes are sequential; an error can leave earlier files and the failed file changed. A lost response requires inspecting all targets.",
            &[
                "register_repository",
                "update_repository",
                "list_repositories",
                "delete_repository",
                "attach_repository",
                "list_repository_attachments",
                "list_all_repository_attachments",
                "set_default_repository",
                "detach_repository",
                "resolve_repository_for_work_item",
                "resolve_repository_for_scope",
                "create_local_workspace",
                "list_repository_tree",
                "read_repository_file",
                "read_repository_binary",
                "write_repository_file",
                "get_repository_file_sha256",
                "apply_repository_patch",
                "preview_repository_patch",
                "apply_reviewed_repository_patch",
                "apply_reviewed_repository_patches",
                "get_git_status",
                "get_git_diff",
                "list_git_changed_files",
                "get_git_current_branch",
            ],
        ),
        action_tool(
            "aruvi_planner",
            "Drive planner sessions, draft trees, repository analysis, and plan confirmation. For a reviewed pending operation, pass confirmation_kind: operation and expected_proposal_id from pending_plan.proposal_id to reject a replaced or consumed proposal. Voice command 'confirm pending action' also requires expected_proposal_id. Omitting the identifier from direct confirmation preserves unguarded legacy behavior.",
            &[
                "create_planner_session",
                "stage_catalog_node",
                "update_planner_session",
                "clear_planner_pending",
                "validate_planner_draft",
                "suggest_planner_prompts",
                "match_planner_actions",
                "export_planner_review_packet",
                "render_planner_packet_snapshot",
                "submit_planner_turn",
                "submit_planner_voice_turn",
                "confirm_planner_plan",
                "rename_planner_draft_node",
                "add_planner_draft_child",
                "delete_planner_draft_node",
                "analyze_repository_for_planner",
            ],
        ),
        action_tool(
            "aruvi_workflows",
            "Control workflow execution and inspect workflow/agent run state. Outside Git delivery, advance_workflow moves the recorded stage without running the skipped stage's work; it is not a workflow executor. At an approval gate it is rejected; use handle_workflow_user_action with approve or reject. For gate actions, provide expected_stage and expected_status together to reject an outdated decision. For mark_workflow_run_failed, provide both values to reject a stale run; this records an override but does not stop an executor.",
            &[
                "start_work_item_workflow",
                "get_workflow_run",
                "get_latest_workflow_run_for_work_item",
                "get_workflow_history",
                "handle_workflow_user_action",
                "advance_workflow",
                "retry_git_delivery",
                "list_agent_runs_for_workflow",
                "list_agent_model_calls_for_workflow",
                "mark_workflow_run_failed",
                "restart_workflow_run",
            ],
        ),
        action_tool(
            "aruvi_checkpoints",
            "Handle approvals, artifacts, findings, and logs for checkpointing and review. approve_work_item_plan, reject_work_item_plan and approve_work_item_test_review create standalone records and do not advance workflow gates; use aruvi_workflows.handle_workflow_user_action for a gate decision.",
            &[
                "approve_work_item",
                "reject_work_item",
                "approve_work_items",
                "reject_work_items",
                "approve_work_item_plan",
                "reject_work_item_plan",
                "approve_work_item_test_review",
                "get_work_item_approvals",
                "list_work_item_artifacts",
                "read_artifact_content",
                "read_artifact_page",
                "list_work_item_findings",
                "get_logs",
            ],
        ),
        action_tool(
            "aruvi_agents",
            "Manage agents, teams, skills, model bindings, and workflow stage routing policies. set_agent_group_model_binding accepts model_id and group (active or coding), with optional expected_agent_ids for target-change protection; it atomically replaces all matching agents' bindings.",
            &[
                "list_agent_definitions",
                "list_prompt_templates",
                "create_prompt_template",
                "update_prompt_template",
                "delete_prompt_template",
                "list_agent_model_bindings",
                "inspect_agent_model",
                "set_primary_agent_model_binding",
                "set_agent_group_model_binding",
                "create_agent_definition",
                "update_agent_definition",
                "delete_agent_definition",
                "list_agent_teams",
                "create_agent_team",
                "update_agent_team",
                "delete_agent_team",
                "list_team_memberships",
                "add_team_member",
                "remove_team_member",
                "list_team_assignments",
                "assign_team_scope",
                "remove_team_assignment",
                "list_skills",
                "create_skill",
                "update_skill",
                "delete_skill",
                "list_agent_skill_links",
                "link_skill_to_agent",
                "unlink_skill_from_agent",
                "list_team_skill_links",
                "link_skill_to_team",
                "unlink_skill_from_team",
                "list_workflow_stage_policies",
                "upsert_workflow_stage_policy",
                "delete_workflow_stage_policy",
            ],
        ),
        action_tool(
            "aruvi_agent_work",
            "Coordinate large multi-agent roadmap runs through MCP: runs, feature rows, atomic claims, leases, conflict locks, events, batches, and commit checkpoints.",
            &[
                "upsert_run",
                "get_run",
                "list_runs",
                "get_run_summary",
                "upsert_item",
                "list_items",
                "claim_next_item",
                "heartbeat_item",
                "update_item_status",
                "requeue_item",
                "requeue_expired_items",
                "release_item_locks",
                "list_active_locks",
                "list_conflict_zones",
                "inspect_conflict_zone",
                "reserve_conflict_zone",
                "release_conflict_zone",
                "complete_batch",
                "upsert_dependency",
                "delete_dependency",
                "list_dependencies",
                "list_ready_items",
                "append_evidence",
                "list_evidence",
                "get_run_health",
                "list_agent_activity",
                "append_event",
                "list_events",
                "link_commit",
                "import_legacy_checkpoint",
                "materialize_catalog",
                "link_catalog_work_items",
                "get_feature_context",
                "export_feature_context",
            ],
        ),
        action_tool(
            "aruvi_models",
            "Manage providers and models, run chat completion, and inspect model calls and snapshots. list_model_calls accepts an optional limit (default 200, bounded to 1–500), source_kind, and paired before_created_at and before_id from the last result for the next page. get_model_call and read_model_call_snapshot take a call id. Provider creation and updates accept completion_profile: standard (default) or openai_reasoning (OpenAI-compatible protocol only; uses max_completion_tokens and omits temperature).",
            &[
                "create_provider",
                "list_providers",
                "update_provider",
                "get_provider_credential_state",
                "detach_provider_credential",
                "delete_provider",
                "create_model_definition",
                "list_model_definitions",
                "update_model_definition",
                "delete_model_definition",
                "test_provider_connectivity",
                "discover_provider_models",
                "get_provider_transport_capabilities",
                "get_provider_stream_usage",
                "set_provider_stream_usage",
                "get_provider_transcription_language_mode",
                "set_provider_transcription_language_mode",
                "register_local_runtime_model",
                "install_managed_local_model",
                "run_model_chat_completion",
                "run_file_copilot",
                "run_general_copilot",
                "list_model_calls",
                "get_model_call",
                "read_model_call_snapshot",
            ],
        ),
        action_tool(
            "aruvi_settings",
            "Inspect and update operational settings, mobile and MCP bridge status, and database configuration.",
            &[
                "get_setting",
                "set_setting",
                "get_mobile_bridge_status",
                "get_mcp_bridge_status",
                "get_database_health",
                "get_active_database_path",
                "get_database_path_override",
                "set_database_path_override",
                "clear_database_path_override",
            ],
        ),
        action_tool(
            "aruvi_channels",
            "Use Twilio-backed outbound channels and planner contact routing.",
            &[
                "send_twilio_whatsapp_message",
                "start_twilio_voice_call",
                "route_planner_contact",
            ],
        ),
        action_tool(
            "aruvi_speech",
            "Transcribe audio, generate remote WAV speech, and trigger native speech output. For DeepSeek voice use model_name deepseek-voice-transcription or model deepseek-voice-synthesis with a configured DeepSeek provider; transcription detects language, and synthesis supports voices stella and tide without speed control.",
            &["transcribe_audio", "generate_speech", "speak_text_natively"],
        ),
    ]
}

pub(super) fn action_tool(name: &str, description: &str, actions: &[&str]) -> ToolDefinition {
    ToolDefinition {
        name: name.to_string(),
        title: None,
        description: description.to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": actions,
                    "description": "The operation to perform with this tool."
                },
                "arguments": {
                    "type": "object",
                    "description": "Action-specific arguments. Use snake_case or camelCase keys."
                }
            },
            "required": ["action"],
            "additionalProperties": false
        }),
        output_schema: None,
    }
}

pub(super) fn first_class_tool(
    name: &str,
    title: &str,
    description: &str,
    input_schema: Value,
) -> ToolDefinition {
    ToolDefinition {
        name: name.to_string(),
        title: Some(title.to_string()),
        description: description.to_string(),
        input_schema,
        output_schema: None,
    }
}

pub(super) fn empty_object_schema() -> Value {
    json!({
        "type": "object",
        "properties": {},
        "additionalProperties": false
    })
}

pub(super) fn object_schema(properties: Vec<(&str, Value)>, required: &[&str]) -> Value {
    let mut property_map = Map::new();
    for (name, schema) in properties {
        property_map.insert(name.to_string(), schema);
    }

    let mut schema = Map::new();
    schema.insert("type".to_string(), json!("object"));
    schema.insert("properties".to_string(), Value::Object(property_map));
    schema.insert("additionalProperties".to_string(), json!(false));
    if !required.is_empty() {
        schema.insert("required".to_string(), json!(required));
    }

    Value::Object(schema)
}

pub(super) fn string_property(description: &str) -> Value {
    json!({
        "type": "string",
        "description": description
    })
}

pub(super) fn string_array_property(description: &str) -> Value {
    json!({
        "type": "array",
        "description": description,
        "items": {
            "type": "string"
        }
    })
}

pub(super) fn boolean_property(description: &str) -> Value {
    json!({
        "type": "boolean",
        "description": description
    })
}

pub(super) fn integer_property(description: &str) -> Value {
    json!({
        "type": "integer",
        "description": description
    })
}

pub(super) fn json_object_property(description: &str) -> Value {
    json!({
        "type": "object",
        "description": description,
        "additionalProperties": true
    })
}

pub(super) fn enum_property(description: &str, values: &[&str]) -> Value {
    json!({
        "type": "string",
        "description": description,
        "enum": values
    })
}
