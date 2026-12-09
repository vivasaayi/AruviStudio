use super::tool_loop_contract::{
    build_coding_tool_prompt, failed_tool_observation, has_multiple_actions,
    parse_tool_loop_response, parser_error_observation, resolve_allowed_tools,
    write_tool_trace_snapshot, ToolLoopResponse, ToolLoopTraceEntry,
};
use super::AgentService;
use crate::domain::agent::{AgentDefinition, AgentRun};
use crate::domain::model::ModelDefinition;
use crate::error::AppError;
use crate::execution::workspace::WorkItemWorkspace;
use crate::persistence::{artifact_repo, work_item_repo, workflow_repo};
use crate::services::agent_execution_limits::{self, AgentExecutionBoundaries};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
struct ReplacementGuard {
    last: HashMap<String, (u64, u64, String)>,
    changed: HashSet<String>,
    fresh_lines: HashMap<String, (u64, u64)>,
}

impl ReplacementGuard {
    fn signature(tool: &str, args: &serde_json::Value) -> Option<(String, (u64, u64, String))> {
        if !tool.trim().eq_ignore_ascii_case("repo.replace_range") {
            return None;
        }
        let path = agent_execution_limits::normalize_relative_path(args.get("path")?.as_str()?)?;
        Some((
            path,
            (
                args.get("start_line")?.as_u64()?,
                args.get("end_line")?.as_u64()?,
                args.get("content")?
                    .as_str()?
                    .trim_end_matches(['\r', '\n'])
                    .to_owned(),
            ),
        ))
    }
    fn check(&self, tool: &str, args: &serde_json::Value, can_read: bool) -> Result<(), AppError> {
        if let Some((path, signature)) = Self::signature(tool, args) {
            if self.last.get(&path) == Some(&signature)
                && args
                    .get("allow_repeat")
                    .and_then(serde_json::Value::as_bool)
                    != Some(true)
            {
                return Err(AppError::Validation(format!("This replacement already succeeded for {path}; choose the correct range or finish the task. Set allow_repeat=true only if repeating it is intentional.")));
            }
            if can_read
                && self.changed.contains(&path)
                && !self
                    .fresh_lines
                    .get(&path)
                    .is_some_and(|(start, end)| *start <= signature.0 && *end >= signature.1)
            {
                return Err(AppError::Validation(format!("The file {path} changed after your last edit. Read its current lines {} through {} before replacing them; earlier line numbers may have shifted.", signature.0, signature.1)));
            }
        }
        Ok(())
    }
    fn record_success(&mut self, tool: &str, args: &serde_json::Value, result: &serde_json::Value) {
        if let Some((path, signature)) = Self::signature(tool, args) {
            self.changed.insert(path.clone());
            self.fresh_lines.remove(&path);
            self.last.insert(path, signature);
        } else if let Some(path) = args
            .get("path")
            .and_then(serde_json::Value::as_str)
            .and_then(agent_execution_limits::normalize_relative_path)
        {
            if tool.trim().eq_ignore_ascii_case("repo.read_file") {
                self.fresh_lines.remove(&path);
                // A truncated or offset read cannot prove that the model saw
                // all requested lines; require a complete line-range read.
                if result.get("truncated").and_then(serde_json::Value::as_bool) == Some(false)
                    && result
                        .get("offset_chars")
                        .and_then(serde_json::Value::as_u64)
                        == Some(0)
                {
                    let start = result
                        .get("selection_start_line")
                        .and_then(serde_json::Value::as_u64)
                        .unwrap_or(1);
                    let end = result
                        .get("selection_end_line")
                        .and_then(serde_json::Value::as_u64)
                        .or_else(|| {
                            result
                                .get("file_total_lines")
                                .and_then(serde_json::Value::as_u64)
                        });
                    if let Some(end) = end.filter(|end| *end >= start) {
                        self.fresh_lines.insert(path, (start, end));
                    }
                }
            } else if ["repo.write_file", "repo.apply_patch"]
                .iter()
                .any(|name| tool.trim().eq_ignore_ascii_case(name))
            {
                self.last.remove(&path);
                self.fresh_lines.remove(&path);
                self.changed.insert(path);
            }
        }
    }
}

use tracing::{info, warn};

pub(super) struct CodingPrompt<'a> {
    pub base: &'a str,
    pub recap: &'a str,
}

impl AgentService {
    pub(super) async fn execute_coding_with_tools(
        &self,
        agent_run: &AgentRun,
        model_def: &ModelDefinition,
        prompt: CodingPrompt<'_>,
        stage_agent: &AgentDefinition,
        boundaries: &AgentExecutionBoundaries,
        response_token_budget: i64,
    ) -> Result<String, AppError> {
        let CodingPrompt {
            base: base_prompt,
            recap: coding_recap,
        } = prompt;
        let workflow_run =
            workflow_repo::get_workflow_run(&self.db, &agent_run.workflow_run_id).await?;
        let work_item = work_item_repo::get_work_item(&self.db, &workflow_run.work_item_id).await?;
        let Some(repo_id) = work_item.active_repo_id.as_deref() else {
            warn!(agent_run_id = %agent_run.id, work_item_id = %work_item.id, "No active repository found for coding tool loop; returning model output only");
            return self
                .execute_agent_run(
                    agent_run,
                    model_def,
                    base_prompt,
                    response_token_budget,
                    false,
                )
                .await
                .map(|output| output.content);
        };
        let repo = crate::persistence::repository_repo::get_repository(&self.db, repo_id).await?;
        let delivery_base =
            crate::services::workflow_delivery_manifest::repository_head(&repo.local_path);
        let previous_files = crate::services::workflow_delivery_manifest::previous_files(
            &self.db,
            &agent_run.workflow_run_id,
            &repo.id,
            &delivery_base,
        )
        .await?;
        let workspace = WorkItemWorkspace::create(
            &work_item,
            &agent_run.workflow_run_id,
            &repo,
            &self.workspace_base_path,
        )
        .await?;

        let mut synchronization_started = false;
        let execution_result: Result<String, AppError> = async {
            let allowed_tools = resolve_allowed_tools(&stage_agent.allowed_tools);
            let max_steps = agent_execution_limits::max_tool_steps(boundaries);
            let mut replacement_guard = ReplacementGuard::default();
            let mut tool_observations: Vec<String> = Vec::new();
            let mut trace: Vec<ToolLoopTraceEntry> = Vec::new();
            let mut changed_files: HashSet<String> = HashSet::new();
            let mut final_summary: Option<String> = None;
            let artifact_dir = self.artifact_base_path.join(&agent_run.id);
            tokio::fs::create_dir_all(&artifact_dir).await?;
            let trace_path = artifact_dir.join("tool_trace.json");
            write_tool_trace_snapshot(&trace_path, &trace).await?;
            let trace_artifact_id = uuid::Uuid::new_v4().to_string();
            artifact_repo::create_artifact(
                &self.db,
                artifact_repo::CreateArtifactInput {
                    id: &trace_artifact_id,
                    work_item_id: &work_item.id,
                    workflow_run_id: Some(&agent_run.workflow_run_id),
                    agent_run_id: Some(&agent_run.id),
                    artifact_type: "coding_tool_trace",
                    summary: "Tool loop trace for coding stage (live)",
                    storage_path: &trace_path.to_string_lossy(),
                },
            )
            .await?;

            for step in 1..=max_steps {
                trace.push(ToolLoopTraceEntry {
                    step,
                    kind: "model_call_started".to_string(),
                    payload: format!("step={} max_steps={}", step, max_steps),
                });
                write_tool_trace_snapshot(&trace_path, &trace).await?;
                let step_prompt = build_coding_tool_prompt(
                    base_prompt,
                    coding_recap,
                    &allowed_tools,
                    &tool_observations,
                    step,
                    max_steps,
                    !changed_files.is_empty(),
                );
                let model_output = self
                    .execute_agent_run(
                        agent_run,
                        model_def,
                        &step_prompt,
                        response_token_budget,
                        boundaries.json_object_output.unwrap_or(false),
                    )
                    .await?
                    .content;
                trace.push(ToolLoopTraceEntry {
                    step,
                    kind: "model_output".to_string(),
                    payload: agent_execution_limits::compact_trace_payload(&model_output),
                });
                write_tool_trace_snapshot(&trace_path, &trace).await?;

                match parse_tool_loop_response(&model_output) {
                    Some(ToolLoopResponse::ToolCall {
                        tool,
                        arguments,
                        reason,
                    }) => {
                        let execution = match replacement_guard.check(&tool, &arguments, allowed_tools.contains("repo.read_file")) {
                            Err(error) => Err(error),
                            Ok(()) => self
                            .execute_tool_call_in_workspace(
                                &workspace,
                                &tool,
                                &arguments,
                                &allowed_tools,
                                boundaries,
                                &mut changed_files,
                            )
                            .await,
                        };
                        match execution {
                            Ok(result) => {
                                replacement_guard.record_success(&tool, &arguments, &result);
                                let rendered = serde_json::to_string_pretty(&result)
                                    .unwrap_or_else(|_| "{}".to_string());
                                tool_observations.push(
                                    agent_execution_limits::compact_tool_observation(
                                        step,
                                        &tool,
                                        reason,
                                        "tool_result",
                                        &rendered,
                                        &arguments,
                                    ),
                                );
                                trace.push(ToolLoopTraceEntry {
                                    step,
                                    kind: "tool_result".to_string(),
                                    payload: agent_execution_limits::compact_trace_payload(&rendered),
                                });
                                write_tool_trace_snapshot(&trace_path, &trace).await?;
                            }
                            Err(error) => {
                                let rendered = error.to_string();
                                tool_observations.push(failed_tool_observation(
                                    step,
                                    &tool,
                                    reason.as_deref(),
                                    &error,
                                    &allowed_tools,
                                ));
                                trace.push(ToolLoopTraceEntry {
                                    step,
                                    kind: "tool_error".to_string(),
                                    payload: agent_execution_limits::compact_trace_payload(&rendered),
                                });
                                write_tool_trace_snapshot(&trace_path, &trace).await?;
                            }
                        }
                    }
                    Some(ToolLoopResponse::Final {
                        summary,
                        result,
                        no_changes_needed,
                    }) => {
                        if changed_files.is_empty()
                            && (!no_changes_needed
                                || summary
                                    .as_deref()
                                    .is_none_or(|value| value.trim().is_empty()))
                        {
                            let observation = format!(
                                "tool_error step={} tool=final error=No files were changed; use a write tool or explicitly report no_changes_needed with a reason",
                                step
                            );
                            tool_observations.push(observation.clone());
                            trace.push(ToolLoopTraceEntry {
                                step,
                                kind: "tool_error".to_string(),
                                payload: observation,
                            });
                            write_tool_trace_snapshot(&trace_path, &trace).await?;
                            continue;
                        }
                        let resolved = summary
                            .or(result)
                            .unwrap_or_else(|| "Coding stage completed by tool loop.".to_string());
                        final_summary = Some(resolved);
                        trace.push(ToolLoopTraceEntry {
                            step,
                            kind: "final".to_string(),
                            payload: final_summary.clone().unwrap_or_default(),
                        });
                        write_tool_trace_snapshot(&trace_path, &trace).await?;
                        break;
                    }
                    None => {
                        let ambiguous = has_multiple_actions(&model_output);
                        if step == 1 && !ambiguous {
                            // Backward-compatible fallback for legacy "File: ..." output.
                            let legacy_changed = self
                                .parse_and_apply_changes(&workspace, &model_output, boundaries)
                                .await?;
                            if !legacy_changed.is_empty() {
                                for path in legacy_changed {
                                    changed_files.insert(path);
                                }
                                final_summary = Some(
                                    "Applied legacy coding response format (File blocks)".to_string(),
                                );
                                trace.push(ToolLoopTraceEntry {
                                    step,
                                    kind: "legacy_fallback".to_string(),
                                    payload: "Used legacy File-block parser".to_string(),
                                });
                                write_tool_trace_snapshot(&trace_path, &trace).await?;
                                break;
                            }
                        }
                        let observation =
                            parser_error_observation(step, &model_output, ambiguous, &allowed_tools);
                        tool_observations.push(observation.clone());
                        trace.push(ToolLoopTraceEntry {
                            step,
                            kind: "tool_error".to_string(),
                            payload: observation,
                        });
                        write_tool_trace_snapshot(&trace_path, &trace).await?;
                    }
                }
            }

            if final_summary.is_none() && !changed_files.is_empty() {
                if let Some(summary) = self
                    .try_force_tool_loop_finalization(
                        agent_run,
                        model_def,
                        coding_recap,
                        &tool_observations,
                        response_token_budget,
                        boundaries.json_object_output.unwrap_or(false),
                    )
                    .await?
                {
                    trace.push(ToolLoopTraceEntry {
                        step: max_steps + 1,
                        kind: "forced_final".to_string(),
                        payload: summary.clone(),
                    });
                    write_tool_trace_snapshot(&trace_path, &trace).await?;
                    final_summary = Some(summary);
                }
            }

            let changed_files_list = changed_files.into_iter().collect::<Vec<_>>();
            write_tool_trace_snapshot(&trace_path, &trace).await?;

            if final_summary.is_none() {
                if !changed_files_list.is_empty() {
                    warn!(
                        agent_run_id = %agent_run.id,
                        changed_files = changed_files_list.len(),
                        max_steps = max_steps,
                        "Coding tool loop reached max steps without final response; continuing with collected edits"
                    );
                    final_summary = Some(format!(
                        "Applied changes after reaching max steps ({max_steps}) without final response."
                    ));
                } else {
                    return Err(AppError::Validation(format!(
                        "Coding tool loop did not reach a final response within {} steps",
                        max_steps
                    )));
                }
            }

            if !changed_files_list.is_empty() {
                if crate::services::workflow_delivery_manifest::repository_head(&repo.local_path)
                    != delivery_base
                {
                    return Err(AppError::Validation(
                        "Repository HEAD changed during coding; review before retrying".to_string(),
                    ));
                }
                synchronization_started = true;
                workspace
                    .sync_files_back(&repo.local_path, &changed_files_list, &previous_files)
                    .await?;
                crate::services::workflow_delivery_manifest::record(
                    &self.db,
                    &agent_run.workflow_run_id,
                    &repo.id,
                    &repo.local_path,
                    &workspace.repo_path,
                    &changed_files_list,
                    delivery_base,
                )
                .await?;

                let applied_files_path = artifact_dir.join("applied_files.txt");
                tokio::fs::write(&applied_files_path, changed_files_list.join("\n")).await?;

                let artifact_id = uuid::Uuid::new_v4().to_string();
                artifact_repo::create_artifact(
                    &self.db,
                    artifact_repo::CreateArtifactInput {
                        id: &artifact_id,
                        work_item_id: &work_item.id,
                        workflow_run_id: Some(&agent_run.workflow_run_id),
                        agent_run_id: Some(&agent_run.id),
                        artifact_type: "coding_applied_files",
                        summary: &format!("Applied {} files to repository", changed_files_list.len()),
                        storage_path: &applied_files_path.to_string_lossy(),
                    },
                )
                .await?;
            } else {
                warn!(agent_run_id = %agent_run.id, "Coding tool loop completed with no changed files");
            }

            let summary = final_summary.unwrap_or_default();
            let summary = if changed_files_list.is_empty() {
                format!("No files changed. The model reported that no changes were needed; verify this claim.\n{summary}")
            } else {
                summary
            };
            Ok(format!(
                "{}\nChanged files: {}",
                summary,
                if changed_files_list.is_empty() {
                    "none".to_string()
                } else {
                    changed_files_list.join(", ")
                }
            ))
        }.await;

        if agent_execution_limits::should_keep_workspace(boundaries)
            || (execution_result.is_err() && synchronization_started)
        {
            info!(agent_run_id = %agent_run.id, workspace_path = %workspace.base_path.display(), "Retaining workspace for inspection");
        } else if let Err(cleanup_error) = workspace.cleanup().await {
            if execution_result.is_ok() {
                return Err(cleanup_error);
            }
            warn!(agent_run_id = %agent_run.id, error = %cleanup_error, "Failed to clean up workspace after an unsuccessful run");
        }
        execution_result
    }
}

#[cfg(test)]
mod replacement_guard_tests {
    use super::ReplacementGuard;
    use serde_json::json;

    #[test]
    fn repeated_replacement_requires_explicit_override_and_a_fresh_read() {
        let mut guard = ReplacementGuard::default();
        let edit =
            json!({"path":"src/math.js", "start_line":2, "end_line":2, "content":"new code\n"});
        assert!(guard.check("repo.replace_range", &edit, true).is_ok());
        guard.record_success("repo.replace_range", &edit, &json!({}));
        let repeated =
            json!({"path":"src/math.js", "start_line":2, "end_line":2, "content":"new code"});
        let different = json!({"path":"src/math.js", "start_line":2, "end_line":2, "content":"replacement with exports"});
        assert!(guard.check("repo.replace_range", &repeated, true).is_err());
        assert!(guard.check("repo.replace_range", &different, true).is_err());
        guard.record_success(
            "repo.read_file",
            &json!({"path":"another.js"}),
            &json!({"truncated":false,"offset_chars":0,"file_total_lines":20}),
        );
        assert!(guard.check("repo.replace_range", &different, true).is_err());
        guard.record_success("repo.read_file", &json!({"path":"src/math.js"}), &json!({"truncated":true,"offset_chars":0,"selection_start_line":1,"selection_end_line":2}));
        assert!(guard.check("repo.replace_range", &different, true).is_err());
        guard.record_success("repo.read_file", &json!({"path":"src/math.js"}), &json!({"truncated":false,"offset_chars":3,"selection_start_line":1,"selection_end_line":2}));
        assert!(guard.check("repo.replace_range", &different, true).is_err());
        guard.record_success("repo.read_file", &json!({"path":"src/math.js"}), &json!({"truncated":false,"offset_chars":0,"selection_start_line":3,"selection_end_line":5}));
        assert!(guard.check("repo.replace_range", &different, true).is_err());
        guard.record_success("repo.read_file", &json!({"path":"src/math.js"}), &json!({"truncated":false,"offset_chars":0,"selection_start_line":1,"selection_end_line":5}));
        assert!(guard.check("repo.replace_range", &different, true).is_ok());
        assert!(guard.check("repo.replace_range", &repeated, true).is_err());
        let intentional = json!({"path":"src/math.js", "start_line":2, "end_line":2, "content":"new code", "allow_repeat":true});
        assert!(guard
            .check("repo.replace_range", &intentional, true)
            .is_ok());
        guard.record_success("repo.replace_range", &intentional, &json!({}));
        assert!(guard
            .check("repo.replace_range", &intentional, true)
            .is_err());
    }

    #[test]
    fn write_only_configuration_keeps_legacy_distinct_edit_behavior() {
        let mut guard = ReplacementGuard::default();
        let edit = json!({"path":"src/math.js", "start_line":2, "end_line":2, "content":"first"});
        guard.record_success("repo.replace_range", &edit, &json!({}));
        assert!(guard.check("repo.replace_range", &edit, false).is_err());
        let different =
            json!({"path":"src/math.js", "start_line":3, "end_line":3, "content":"second"});
        assert!(guard.check("repo.replace_range", &different, false).is_ok());
        assert!(guard.check("repo.replace_range", &different, true).is_err());
    }

    #[test]
    fn full_writes_and_patches_invalidate_only_the_changed_path() {
        let mut guard = ReplacementGuard::default();
        for tool in ["repo.write_file", "repo.apply_patch"] {
            let changed = json!({"path":"src/math.js"});
            guard.record_success(tool, &changed, &json!({}));
            let edit =
                json!({"path":"src/math.js", "start_line":1, "end_line":2, "content":"updated"});
            let other =
                json!({"path":"src/other.js", "start_line":1, "end_line":2, "content":"updated"});
            assert!(guard.check("repo.replace_range", &edit, true).is_err());
            assert!(guard.check("repo.replace_range", &other, true).is_ok());
            guard.record_success("repo.read_file", &changed, &json!({"truncated":false,"offset_chars":0,"selection_start_line":null,"selection_end_line":null,"file_total_lines":5}));
            assert!(guard.check("repo.replace_range", &edit, true).is_ok());
        }
    }
}
