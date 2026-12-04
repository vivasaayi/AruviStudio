//! Advisory inspection using the same selection functions as workflow execution.
use crate::domain::{work_item::WorkItemStatus, workflow::WorkflowStage};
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
}

pub async fn inspect(db: &SqlitePool, id: &str) -> Result<WorkflowReadiness, AppError> {
    let item = work_item_repo::get_work_item(db, id).await?;
    let active = workflow_repo::find_active_workflow_for_work_item(db, id).await?;
    let mut report = WorkflowReadiness {
        mode: if active.is_some() { "resume" } else { "start" },
        blockers: Vec::new(),
        warnings: Vec::new(),
        checks: Vec::new(),
    };
    if item.status != WorkItemStatus::Approved {
        report
            .blockers
            .push("Work item must be approved before starting workflow.".into());
    } else {
        report.checks.push("Work item is approved.".into());
    }
    if let Some(repo) = repository_repo::resolve_repository_for_work_item(db, id).await? {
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
