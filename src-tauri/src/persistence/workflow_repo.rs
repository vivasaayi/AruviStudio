use crate::domain::workflow::{WorkflowRun, WorkflowStageHistory};
use crate::error::AppError;
use sqlx::SqlitePool;

pub async fn create_workflow_run(
    pool: &SqlitePool,
    id: &str,
    work_item_id: &str,
) -> Result<WorkflowRun, AppError> {
    sqlx::query_as::<_, WorkflowRun>("INSERT INTO workflow_runs (id,work_item_id,workflow_version,status,current_stage,retry_count,max_retries,started_at,updated_at) SELECT ?,?,?,'running','draft',?,?,datetime('now'),datetime('now') WHERE NOT EXISTS (SELECT 1 FROM external_cli_runs WHERE work_item_id=? AND status='running') RETURNING id,work_item_id,workflow_version,status,current_stage,assigned_team_id,coordinator_agent_id,pending_stage_name,retry_count,max_retries,error_message,started_at,ended_at,updated_at")
        .bind(id).bind(work_item_id).bind("v1").bind(0).bind(3).bind(work_item_id)
        .fetch_optional(pool).await?
        .ok_or_else(|| AppError::Validation("An external CLI run is active for this work item".into()))
}

/// Reserve a work item and team slot in the same SQLite write as run creation.
pub async fn create_assigned_workflow_run(
    pool: &SqlitePool,
    id: &str,
    work_item_id: &str,
    team_id: Option<&str>,
    coordinator_id: Option<&str>,
) -> Result<WorkflowRun, AppError> {
    sqlx::query_as::<_, WorkflowRun>(
        "INSERT INTO workflow_runs (id,work_item_id,workflow_version,status,current_stage,retry_count,max_retries,assigned_team_id,coordinator_agent_id,started_at,updated_at)
         SELECT ?,?,'v1','running','draft',0,3,?,?,datetime('now'),datetime('now')
         WHERE NOT EXISTS (SELECT 1 FROM external_cli_runs WHERE work_item_id=? AND status='running')
           AND NOT EXISTS (SELECT 1 FROM workflow_runs WHERE work_item_id=? AND status='running' AND current_stage NOT IN ('done','failed','cancelled'))
           AND (? IS NULL OR EXISTS (SELECT 1 FROM agent_teams t WHERE t.id=? AND t.enabled=1 AND
               (SELECT COUNT(*) FROM workflow_runs r WHERE r.assigned_team_id=t.id AND r.status='running' AND r.current_stage NOT IN ('done','failed','cancelled')) < t.max_concurrent_workflows))
         RETURNING id,work_item_id,workflow_version,status,current_stage,assigned_team_id,coordinator_agent_id,pending_stage_name,retry_count,max_retries,error_message,started_at,ended_at,updated_at"
    )
    .bind(id).bind(work_item_id).bind(team_id).bind(coordinator_id)
    .bind(work_item_id).bind(work_item_id).bind(team_id).bind(team_id)
    .fetch_optional(pool).await?
    .ok_or_else(|| AppError::Validation("Workflow could not start: the work item is active or the assigned team is unavailable or at capacity; refresh and try again".into()))
}

pub async fn get_workflow_run(pool: &SqlitePool, id: &str) -> Result<WorkflowRun, AppError> {
    sqlx::query_as::<_, WorkflowRun>("SELECT id,work_item_id,workflow_version,status,current_stage,assigned_team_id,coordinator_agent_id,pending_stage_name,retry_count,max_retries,error_message,started_at,ended_at,updated_at FROM workflow_runs WHERE id=?")
        .bind(id)
        .fetch_one(pool).await.map_err(|e| e.into())
}

pub async fn get_latest_workflow_run_for_work_item(
    pool: &SqlitePool,
    work_item_id: &str,
) -> Result<Option<WorkflowRun>, AppError> {
    sqlx::query_as::<_, WorkflowRun>(
        "SELECT id,work_item_id,workflow_version,status,current_stage,assigned_team_id,coordinator_agent_id,pending_stage_name,retry_count,max_retries,error_message,started_at,ended_at,updated_at
         FROM workflow_runs
         WHERE work_item_id=?
         ORDER BY rowid DESC
         LIMIT 1",
    )
    .bind(work_item_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.into())
}

pub async fn find_active_workflow_for_work_item(
    pool: &SqlitePool,
    work_item_id: &str,
) -> Result<Option<WorkflowRun>, AppError> {
    sqlx::query_as::<_, WorkflowRun>(
        "SELECT id,work_item_id,workflow_version,status,current_stage,assigned_team_id,coordinator_agent_id,pending_stage_name,retry_count,max_retries,error_message,started_at,ended_at,updated_at
         FROM workflow_runs
         WHERE work_item_id=?
           AND status='running'
           AND current_stage NOT IN ('done','failed','cancelled')
         ORDER BY updated_at DESC
         LIMIT 1",
    )
    .bind(work_item_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.into())
}

pub async fn close_orphaned_coordinator_reviews(pool: &SqlitePool) -> Result<u64, AppError> {
    let result = sqlx::query(
        "UPDATE workflow_runs
         SET status='failed',
             error_message='Auto-closed orphaned coordinator review run',
             ended_at=datetime('now'),
             updated_at=datetime('now')
         WHERE status='running'
           AND current_stage='coordinator_review'
           AND NOT EXISTS (
               SELECT 1 FROM agent_definitions preferred
               WHERE preferred.id=workflow_runs.coordinator_agent_id
                 AND preferred.enabled=1 AND preferred.employment_status='active'
                 AND lower(preferred.role) IN ('manager','team_lead','coordinator')
                 AND (workflow_runs.assigned_team_id IS NULL OR EXISTS (
                     SELECT 1 FROM agent_team_memberships membership
                     WHERE membership.team_id=workflow_runs.assigned_team_id AND membership.agent_id=preferred.id
                 ))
           )
           AND NOT EXISTS (
               SELECT 1 FROM agent_team_memberships membership
               JOIN agent_definitions candidate ON candidate.id=membership.agent_id
               WHERE membership.team_id=workflow_runs.assigned_team_id
                 AND candidate.enabled=1 AND candidate.employment_status='active'
                 AND lower(candidate.role) IN ('manager','team_lead','coordinator')
           )",
    )
    .execute(pool)
    .await?;
    Ok(result.rows_affected())
}

pub async fn update_workflow_stage(
    pool: &SqlitePool,
    id: &str,
    stage: &str,
) -> Result<(), AppError> {
    sqlx::query("UPDATE workflow_runs SET current_stage=?,updated_at=datetime('now') WHERE id=?")
        .bind(stage)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Commit the stage, lifecycle and history together, only from the observed stage.
pub struct TransitionLifecycle<'a> {
    pub status: &'a str,
    pub error_message: Option<&'a str>,
    pub mark_ended: bool,
}

pub async fn commit_workflow_transition(
    pool: &SqlitePool,
    id: &str,
    from: &str,
    to: &str,
    lifecycle: TransitionLifecycle<'_>,
    trigger: &str,
    notes: &str,
) -> Result<(), AppError> {
    let TransitionLifecycle {
        status,
        error_message,
        mark_ended,
    } = lifecycle;
    let mut tx = pool.begin().await?;
    let result = sqlx::query("UPDATE workflow_runs SET current_stage=?,status=?,error_message=?,ended_at=CASE WHEN ? THEN datetime('now') ELSE ended_at END,updated_at=datetime('now') WHERE id=? AND current_stage=? AND status='running'")
        .bind(to).bind(status).bind(error_message).bind(mark_ended).bind(id).bind(from)
        .execute(&mut *tx).await?;
    if result.rows_affected() != 1 {
        return Err(AppError::Validation(
            "Workflow changed or is no longer running; refresh before continuing".into(),
        ));
    }
    sqlx::query("INSERT INTO workflow_stage_history (id,workflow_run_id,from_stage,to_stage,trigger,notes,transitioned_at) VALUES (?,?,?,?,?,?,datetime('now'))")
        .bind(uuid::Uuid::new_v4().to_string()).bind(id).bind(from).bind(to).bind(trigger).bind(notes)
        .execute(&mut *tx).await?;
    let approval_type = match from {
        "pending_plan_approval" => Some("plan_approval"),
        "pending_test_review" => Some("test_review"),
        _ => None,
    };
    let approval_status = match trigger {
        "user_approval" => Some("approved"),
        "user_rejection" => Some("rejected"),
        "automatic"
            if matches!(
                (from, to),
                ("pending_plan_approval", "coding") | ("pending_test_review", "push_preparation")
            ) =>
        {
            Some("approved")
        }
        _ => None,
    };
    if let (Some(approval_type), Some(approval_status)) = (approval_type, approval_status) {
        sqlx::query("INSERT INTO approvals (id,work_item_id,workflow_run_id,approval_type,status,notes,acted_at) SELECT ?,work_item_id,id,?,?,?,? FROM workflow_runs WHERE id=?")
            .bind(uuid::Uuid::new_v4().to_string()).bind(approval_type).bind(approval_status)
            .bind(notes).bind(chrono::Utc::now().to_rfc3339()).bind(id)
            .execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn update_workflow_lifecycle(
    pool: &SqlitePool,
    id: &str,
    status: &str,
    error_message: Option<&str>,
    mark_ended: bool,
) -> Result<(), AppError> {
    let ended_at = if mark_ended { Some("now") } else { None };
    sqlx::query(
        "UPDATE workflow_runs
         SET status=?,
             error_message=?,
             ended_at=CASE WHEN ? IS NOT NULL THEN datetime('now') ELSE ended_at END,
             updated_at=datetime('now')
         WHERE id=?",
    )
    .bind(status)
    .bind(error_message)
    .bind(ended_at)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn set_workflow_assignment(
    pool: &SqlitePool,
    id: &str,
    assigned_team_id: Option<&str>,
    coordinator_agent_id: Option<&str>,
) -> Result<(), AppError> {
    let result = sqlx::query("UPDATE workflow_runs SET assigned_team_id=?, coordinator_agent_id=?, updated_at=datetime('now') WHERE id=? AND (status<>'running' OR current_stage IN ('done','failed','cancelled') OR ? IS NULL OR assigned_team_id=? OR EXISTS (SELECT 1 FROM agent_teams t WHERE t.id=? AND t.enabled=1 AND (SELECT COUNT(*) FROM workflow_runs r WHERE r.assigned_team_id=t.id AND r.status='running' AND r.current_stage NOT IN ('done','failed','cancelled')) < t.max_concurrent_workflows))")
        .bind(assigned_team_id)
        .bind(coordinator_agent_id)
        .bind(id)
        .bind(assigned_team_id)
        .bind(assigned_team_id)
        .bind(assigned_team_id)
        .execute(pool)
        .await?;
    if result.rows_affected() != 1 {
        return Err(AppError::Validation(
            "Workflow assignment failed: run not found or the team is unavailable or at capacity"
                .into(),
        ));
    }
    Ok(())
}

pub async fn set_pending_stage_name(
    pool: &SqlitePool,
    id: &str,
    pending_stage_name: Option<&str>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE workflow_runs SET pending_stage_name=?, updated_at=datetime('now') WHERE id=?",
    )
    .bind(pending_stage_name)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn record_stage_transition(
    pool: &SqlitePool,
    id: &str,
    workflow_run_id: &str,
    from: &str,
    to: &str,
    trigger: &str,
    notes: &str,
) -> Result<WorkflowStageHistory, AppError> {
    sqlx::query_as::<_, WorkflowStageHistory>("INSERT INTO workflow_stage_history (id,workflow_run_id,from_stage,to_stage,trigger,notes,transitioned_at) VALUES (?,?,?,?,?,?,datetime('now')) RETURNING id,workflow_run_id,from_stage,to_stage,trigger,notes,transitioned_at")
        .bind(id).bind(workflow_run_id).bind(from).bind(to).bind(trigger).bind(notes)
        .fetch_one(pool).await.map_err(|e| e.into())
}

pub async fn get_workflow_history(
    pool: &SqlitePool,
    workflow_run_id: &str,
) -> Result<Vec<WorkflowStageHistory>, AppError> {
    sqlx::query_as::<_, WorkflowStageHistory>("SELECT id,workflow_run_id,from_stage,to_stage,trigger,notes,transitioned_at FROM workflow_stage_history WHERE workflow_run_id=? ORDER BY transitioned_at ASC")
        .bind(workflow_run_id)
        .fetch_all(pool).await.map_err(|e| e.into())
}

#[cfg(test)]
mod tests;
