//! Advisory inspection using the same selection functions as workflow execution.
use crate::domain::{
    work_item::{WorkItemStatus, WorkItemType},
    workflow::WorkflowStage,
};
use crate::error::AppError;
use crate::persistence::{agent_repo, model_repo, repository_repo, work_item_repo, workflow_repo};
use crate::services::{
    agent_model_selection, agent_service::AgentService, workflow_coordinator_policy,
};
use serde::Serialize;
use sqlx::SqlitePool;

#[derive(Debug, Serialize)]
pub struct WorkflowReadiness {
    pub mode: &'static str,
    pub blockers: Vec<String>,
    pub warnings: Vec<String>,
    pub checks: Vec<String>,
    pub suggested_steps: Vec<String>,
}

pub async fn inspect(db: &SqlitePool, id: &str) -> Result<WorkflowReadiness, AppError> {
    let item = work_item_repo::get_work_item(db, id).await?;
    let active = workflow_repo::find_active_workflow_for_work_item(db, id).await?;
    let workspace = repository_repo::resolve_repository_for_work_item(db, id).await?;
    let mut report = WorkflowReadiness {
        mode: if active.is_some() { "resume" } else { "start" },
        blockers: Vec::new(),
        warnings: Vec::new(),
        checks: Vec::new(),
        suggested_steps: suggested_execution_steps(
            &item.work_item_type,
            workspace.as_ref().map(|repo| repo.name.as_str()),
        ),
    };
    if item.status != WorkItemStatus::Approved {
        report
            .blockers
            .push("Work item must be approved before starting workflow.".into());
    } else {
        report.checks.push("Work item is approved.".into());
    }
    if let Some(repo) = workspace {
        report.checks.push(format!(
            "Workspace: {} (branch {}).",
            repo.name,
            item.branch_name.as_deref().unwrap_or(&repo.default_branch)
        ));
    } else {
        report
            .warnings
            .push("No workspace resolved; later coding or delivery stages may need one.".into());
    }
    if let Some(run) = active {
        report.warnings.push(format!("An active workflow exists at {}. Start may resume or recover it; new-run agent and model selection are not assessed.", run.current_stage));
    } else {
        let team = agent_repo::resolve_team_for_work_item(db, &item).await?;
        if let Some(ref team) = team {
            report.checks.push(format!("Team: {}.", team.name));
        }
        match AgentService::find_agent_for_stage(db, "requirement_analysis", team.as_ref()).await {
            Ok((agent, role)) => {
                report.checks.push(format!(
                    "Requirement analysis agent: {} ({role}).",
                    agent.name
                ));
                match agent_model_selection::find_model_for_agent(db, &agent.id).await {
                    Ok(model) => {
                        let provider = model_repo::get_provider(db, &model.provider_id).await?;
                        let bindings = agent_repo::get_agent_model_bindings(db, &agent.id).await?;
                        report.checks.push(format!(
                            "Model: {} / {} ({}).",
                            provider.name,
                            model.name,
                            if bindings.is_empty() {
                                "shared fallback"
                            } else {
                                "agent binding"
                            }
                        ));
                    }
                    Err(AppError::Validation(message) | AppError::NotFound(message)) => {
                        report.blockers.push(message)
                    }
                    Err(error) => return Err(error),
                }
            }
            Err(AppError::Validation(message) | AppError::NotFound(message)) => {
                report.blockers.push(message)
            }
            Err(error) => return Err(error),
        }
        if workflow_coordinator_policy::requires_coordinator_review(
            db,
            &WorkflowStage::RequirementAnalysis,
        )
        .await?
            && workflow_coordinator_policy::resolve_active_coordinator(
                db,
                None,
                team.as_ref().map(|t| t.id.as_str()),
            )
            .await?
            .is_none()
        {
            report.warnings.push("No active coordinator is available for the configured review; review may be bypassed.".into());
        }
    }
    report.warnings.push("Advisory snapshot only: settings can change, and provider connectivity, credentials, filesystem access and later stages are not checked.".into());
    Ok(report)
}

fn suggested_execution_steps(kind: &WorkItemType, workspace_name: Option<&str>) -> Vec<String> {
    if matches!(kind, WorkItemType::Setup) {
        return vec![
            "Create the local workspace folder for this product.".into(),
            "Register the workspace inside AruviStudio.".into(),
            "Enable version history and create the default branch.".into(),
            "Create baseline files such as README, .gitignore, and tests/ scaffold.".into(),
            format!(
                "Attach the workspace to the current product or product area scope{}.",
                workspace_name
                    .filter(|name| !name.is_empty())
                    .map(|name| format!(" ({name})"))
                    .unwrap_or_default()
            ),
            "Verify downstream stories and tasks can inherit the workspace automatically.".into(),
        ];
    }
    let mut steps = vec![
        "Confirm requirements, constraints, and acceptance criteria are complete.".into(),
        "Resolve the workspace and working branch for this delivery story.".into(),
        "Implement the scoped change in code.".into(),
        "Produce verification artifacts for review.".into(),
    ];
    if matches!(kind, WorkItemType::Story) {
        steps.push(
            "Run or generate unit, integration, and UI validation coverage as required.".into(),
        );
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggested_steps_follow_work_item_type_and_workspace() {
        let setup = suggested_execution_steps(&WorkItemType::Setup, Some("Example workspace"));
        assert_eq!(setup.len(), 6);
        assert!(setup[4].contains("(Example workspace)"));
        assert!(!suggested_execution_steps(&WorkItemType::Setup, None)[4].contains("()"));
        assert!(!suggested_execution_steps(&WorkItemType::Setup, Some(""))[4].contains("()"));
        let story = suggested_execution_steps(&WorkItemType::Story, None);
        let task = suggested_execution_steps(&WorkItemType::Task, None);
        assert_eq!(story.len(), 5);
        assert!(story[4].contains("unit, integration, and UI"));
        assert_eq!(task.len(), 4);
    }
}
