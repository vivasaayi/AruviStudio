use super::*;
use crate::persistence::{agent_repo, db as db_service, product_repo, work_item_repo};

fn make_temp_dir(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "aruvi_workflow_repo_{}_{}",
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

async fn create_test_work_item(pool: &SqlitePool, product_id: &str, work_item_id: &str) {
    product_repo::create_product(
        pool,
        product_repo::CreateProductInput {
            id: product_id,
            name: "Workflow Product",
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

    work_item_repo::create_work_item(
        pool,
        work_item_repo::CreateWorkItemInput {
            id: work_item_id,
            product_id,
            product_area_id: None,
            capability_id: None,
            source_node_id: None,
            source_node_type: None,
            parent_work_item_id: None,
            title: "Workflow work item",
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

async fn create_test_agent(pool: &SqlitePool, id: &str, name: &str, role: &str) {
    agent_repo::create_agent_definition(
        pool,
        agent_repo::CreateAgentDefinitionInput {
            id,
            name,
            role,
            description: "",
            prompt_template_ref: "",
            allowed_tools: "[]",
            skill_tags: "[]",
            boundaries: "{}",
            enabled: true,
            employment_status: "active",
        },
    )
    .await
    .expect("agent should be created");
}

#[tokio::test]
async fn assigned_start_reserves_capacity_atomically_without_phantom_runs() {
    let pool = create_test_pool("assigned_capacity").await;
    create_test_work_item(&pool, "capacity-product-a", "capacity-item-a").await;
    create_test_work_item(&pool, "capacity-product-b", "capacity-item-b").await;
    sqlx::query("INSERT INTO agent_teams (id,name,max_concurrent_workflows) VALUES ('capacity-team','Capacity',1)")
        .execute(&pool).await.unwrap();

    let (a, b) = tokio::join!(
        create_assigned_workflow_run(
            &pool,
            "capacity-run-a",
            "capacity-item-a",
            Some("capacity-team"),
            None
        ),
        create_assigned_workflow_run(
            &pool,
            "capacity-run-b",
            "capacity-item-b",
            Some("capacity-team"),
            None
        )
    );
    assert_ne!(
        a.is_ok(),
        b.is_ok(),
        "exactly one start may reserve the slot"
    );
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM workflow_runs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 1, "a rejected start must not leave a run behind");
    let (winner, other_item, other_run) = if a.is_ok() {
        ("capacity-run-a", "capacity-item-b", "capacity-run-b")
    } else {
        ("capacity-run-b", "capacity-item-a", "capacity-run-a")
    };
    sqlx::query("UPDATE workflow_runs SET status='failed', current_stage='failed' WHERE id=?")
        .bind(winner)
        .execute(&pool)
        .await
        .unwrap();
    let next =
        create_assigned_workflow_run(&pool, other_run, other_item, Some("capacity-team"), None)
            .await
            .unwrap();
    assert_eq!(next.assigned_team_id.as_deref(), Some("capacity-team"));
    assert!(
        create_assigned_workflow_run(&pool, "duplicate", other_item, None, None)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn assigning_active_runs_reserves_team_capacity_atomically() {
    let pool = create_test_pool("reassignment_capacity").await;
    create_test_work_item(&pool, "reassign-product-a", "reassign-item-a").await;
    create_test_work_item(&pool, "reassign-product-b", "reassign-item-b").await;
    sqlx::query("INSERT INTO agent_teams (id,name,max_concurrent_workflows) VALUES ('reassign-team','Capacity',1)")
        .execute(&pool).await.unwrap();
    create_workflow_run(&pool, "reassign-run-a", "reassign-item-a")
        .await
        .unwrap();
    create_workflow_run(&pool, "reassign-run-b", "reassign-item-b")
        .await
        .unwrap();
    let (a, b) = tokio::join!(
        set_workflow_assignment(&pool, "reassign-run-a", Some("reassign-team"), None),
        set_workflow_assignment(&pool, "reassign-run-b", Some("reassign-team"), None)
    );
    assert_ne!(a.is_ok(), b.is_ok());
    let (winner, loser) = if a.is_ok() {
        ("reassign-run-a", "reassign-run-b")
    } else {
        ("reassign-run-b", "reassign-run-a")
    };
    assert!(get_workflow_run(&pool, loser)
        .await
        .unwrap()
        .assigned_team_id
        .is_none());
    set_workflow_assignment(&pool, winner, Some("reassign-team"), None)
        .await
        .unwrap();
    set_workflow_assignment(&pool, winner, None, None)
        .await
        .unwrap();
    set_workflow_assignment(&pool, loser, Some("reassign-team"), None)
        .await
        .unwrap();
    assert!(
        set_workflow_assignment(&pool, winner, Some("reassign-team"), None)
            .await
            .is_err()
    );
    assert!(set_workflow_assignment(&pool, "missing-run", None, None)
        .await
        .is_err());
}

#[tokio::test]
async fn workflow_transition_is_atomic_and_rejects_stale_writers() {
    let pool = create_test_pool("atomic_transition").await;
    create_test_work_item(&pool, "transition-product", "transition-item").await;
    create_workflow_run(&pool, "transition-run", "transition-item")
        .await
        .unwrap();
    sqlx::query("CREATE TRIGGER fail_transition_history BEFORE INSERT ON workflow_stage_history BEGIN SELECT RAISE(ABORT, 'injected history failure'); END")
        .execute(&pool).await.unwrap();
    assert!(commit_workflow_transition(
        &pool,
        "transition-run",
        "draft",
        "planning",
        TransitionLifecycle {
            status: "running",
            error_message: None,
            mark_ended: false
        },
        "automatic",
        "fixture",
    )
    .await
    .is_err());
    let unchanged = get_workflow_run(&pool, "transition-run").await.unwrap();
    assert_eq!(
        (unchanged.current_stage.as_str(), unchanged.status.as_str()),
        ("draft", "running")
    );
    assert!(get_workflow_history(&pool, "transition-run")
        .await
        .unwrap()
        .is_empty());
    sqlx::query("DROP TRIGGER fail_transition_history")
        .execute(&pool)
        .await
        .unwrap();
    let (first, second) = tokio::join!(
        commit_workflow_transition(
            &pool,
            "transition-run",
            "draft",
            "planning",
            TransitionLifecycle {
                status: "running",
                error_message: None,
                mark_ended: false
            },
            "automatic",
            "first",
        ),
        commit_workflow_transition(
            &pool,
            "transition-run",
            "draft",
            "cancelled",
            TransitionLifecycle {
                status: "cancelled",
                error_message: Some("cancelled"),
                mark_ended: true
            },
            "user_rejection",
            "second",
        )
    );
    assert_ne!(first.is_ok(), second.is_ok());
    let run = get_workflow_run(&pool, "transition-run").await.unwrap();
    let history = get_workflow_history(&pool, "transition-run").await.unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].from_stage, "draft");
    assert_eq!(history[0].to_stage, run.current_stage);
    if run.current_stage == "cancelled" {
        assert_eq!(run.status, "cancelled");
        assert!(run.ended_at.is_some());
    } else {
        assert_eq!(run.status, "running");
        assert!(run.ended_at.is_none());
    }
}

#[tokio::test]
async fn manual_gate_decisions_commit_with_transition_and_reject_stale_writers() {
    let pool = create_test_pool("manual_gate_decisions").await;
    create_test_work_item(&pool, "gate-product", "gate-item").await;
    create_workflow_run(&pool, "gate-run", "gate-item")
        .await
        .unwrap();
    sqlx::query(
        "UPDATE workflow_runs SET current_stage='pending_plan_approval' WHERE id='gate-run'",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("CREATE TRIGGER fail_gate_approval BEFORE INSERT ON approvals BEGIN SELECT RAISE(ABORT, 'injected approval failure'); END").execute(&pool).await.unwrap();
    assert!(commit_workflow_transition(
        &pool,
        "gate-run",
        "pending_plan_approval",
        "coding",
        TransitionLifecycle {
            status: "running",
            error_message: None,
            mark_ended: false
        },
        "user_approval",
        "Approved plan",
    )
    .await
    .is_err());
    assert!(commit_workflow_transition(
        &pool,
        "gate-run",
        "pending_plan_approval",
        "coding",
        TransitionLifecycle {
            status: "running",
            error_message: None,
            mark_ended: false
        },
        "automatic",
        "Automatic approval",
    )
    .await
    .is_err());
    assert_eq!(
        get_workflow_run(&pool, "gate-run")
            .await
            .unwrap()
            .current_stage,
        "pending_plan_approval"
    );
    assert!(get_workflow_history(&pool, "gate-run")
        .await
        .unwrap()
        .is_empty());
    sqlx::query("DROP TRIGGER fail_gate_approval")
        .execute(&pool)
        .await
        .unwrap();
    let (approved, rejected) = tokio::join!(
        commit_workflow_transition(
            &pool,
            "gate-run",
            "pending_plan_approval",
            "coding",
            TransitionLifecycle {
                status: "running",
                error_message: None,
                mark_ended: false
            },
            "user_approval",
            "Approved plan",
        ),
        commit_workflow_transition(
            &pool,
            "gate-run",
            "pending_plan_approval",
            "requirement_analysis",
            TransitionLifecycle {
                status: "running",
                error_message: None,
                mark_ended: false
            },
            "user_rejection",
            "Revise plan",
        )
    );
    assert_ne!(approved.is_ok(), rejected.is_ok());
    let approvals = crate::persistence::approval_repo::list_approvals(&pool, "gate-item")
        .await
        .unwrap();
    assert_eq!(approvals.len(), 1);
    assert_eq!(approvals[0].approval_type.to_string(), "plan_approval");
    assert_eq!(
        approvals[0].status.to_string(),
        if approved.is_ok() {
            "approved"
        } else {
            "rejected"
        }
    );
    assert!(approvals[0].acted_at.is_some());
    assert_eq!(
        get_workflow_history(&pool, "gate-run").await.unwrap().len(),
        1
    );
    sqlx::query("UPDATE workflow_runs SET current_stage='pending_test_review' WHERE id='gate-run'")
        .execute(&pool)
        .await
        .unwrap();
    commit_workflow_transition(
        &pool,
        "gate-run",
        "pending_test_review",
        "coding",
        TransitionLifecycle {
            status: "running",
            error_message: None,
            mark_ended: false,
        },
        "user_rejection",
        "Revise tests",
    )
    .await
    .unwrap();
    let approvals = crate::persistence::approval_repo::list_approvals(&pool, "gate-item")
        .await
        .unwrap();
    assert!(approvals
        .iter()
        .any(|a| a.approval_type.to_string() == "test_review"
            && a.status.to_string() == "rejected"
            && a.notes == "Revise tests"));
    assert_eq!(approvals.len(), 2);
    sqlx::query("UPDATE workflow_runs SET current_stage='pending_test_review' WHERE id='gate-run'")
        .execute(&pool)
        .await
        .unwrap();
    commit_workflow_transition(
        &pool,
        "gate-run",
        "pending_test_review",
        "push_preparation",
        TransitionLifecycle {
            status: "running",
            error_message: None,
            mark_ended: false,
        },
        "user_approval",
        "Accept tests",
    )
    .await
    .unwrap();
    let approvals = crate::persistence::approval_repo::list_approvals(&pool, "gate-item")
        .await
        .unwrap();
    assert!(approvals
        .iter()
        .any(|a| a.approval_type.to_string() == "test_review"
            && a.status.to_string() == "approved"
            && a.notes == "Accept tests"));
    sqlx::query(
        "UPDATE workflow_runs SET current_stage='pending_plan_approval' WHERE id='gate-run'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let (first, second) = tokio::join!(
        commit_workflow_transition(
            &pool,
            "gate-run",
            "pending_plan_approval",
            "coding",
            TransitionLifecycle {
                status: "running",
                error_message: None,
                mark_ended: false
            },
            "automatic",
            "Automatic plan",
        ),
        commit_workflow_transition(
            &pool,
            "gate-run",
            "pending_plan_approval",
            "coding",
            TransitionLifecycle {
                status: "running",
                error_message: None,
                mark_ended: false
            },
            "automatic",
            "Automatic plan",
        )
    );
    assert_ne!(first.is_ok(), second.is_ok());
    let approvals = crate::persistence::approval_repo::list_approvals(&pool, "gate-item")
        .await
        .unwrap();
    assert_eq!(approvals.len(), 4);
    assert_eq!(
        approvals
            .iter()
            .filter(|a| a.notes == "Automatic plan" && a.status.to_string() == "approved")
            .count(),
        1
    );
    sqlx::query("UPDATE workflow_runs SET current_stage='pending_test_review' WHERE id='gate-run'")
        .execute(&pool)
        .await
        .unwrap();
    commit_workflow_transition(
        &pool,
        "gate-run",
        "pending_test_review",
        "push_preparation",
        TransitionLifecycle {
            status: "running",
            error_message: None,
            mark_ended: false,
        },
        "automatic",
        "Automatic test review",
    )
    .await
    .unwrap();
    let approvals = crate::persistence::approval_repo::list_approvals(&pool, "gate-item")
        .await
        .unwrap();
    assert_eq!(
        approvals
            .iter()
            .filter(|a| a.approval_type.to_string() == "test_review"
                && a.notes == "Automatic test review")
            .count(),
        1
    );
}

#[cfg(unix)]
#[tokio::test]
async fn workflow_transition_process_child() {
    let Ok(directory) = std::env::var("ARUVI_TEST_TRANSITION_DIR") else {
        return;
    };
    let name = std::env::var("ARUVI_TEST_TRANSITION_WRITER").unwrap();
    let db_url = std::env::var("ARUVI_TEST_TRANSITION_DB").unwrap();
    let path = std::path::PathBuf::from(directory);
    let pool = db_service::create_pool(&db_url).await.unwrap();
    std::fs::write(path.join(format!("{name}.ready")), "").unwrap();
    let started = std::time::Instant::now();
    while !path.join("start").exists() {
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    let result = if std::env::var_os("ARUVI_TEST_TRANSITION_GATE").is_some() {
        let (to, trigger) = if name == "first" {
            ("coding", "user_approval")
        } else {
            ("requirement_analysis", "user_rejection")
        };
        commit_workflow_transition(
            &pool,
            "shared-run",
            "pending_plan_approval",
            to,
            TransitionLifecycle {
                status: "running",
                error_message: None,
                mark_ended: false,
            },
            trigger,
            &name,
        )
        .await
    } else {
        commit_workflow_transition(
            &pool,
            "shared-run",
            "draft",
            "planning",
            TransitionLifecycle {
                status: "running",
                error_message: None,
                mark_ended: false,
            },
            "automatic",
            &name,
        )
        .await
    };
    let outcome = match result {
        Ok(()) => "won",
        Err(AppError::Validation(_)) => "conflict",
        Err(error) => panic!("unexpected transition error: {error}"),
    };
    std::fs::write(path.join(format!("{name}.result")), outcome).unwrap();
}

#[cfg(unix)]
#[tokio::test]
async fn workflow_transition_coordinates_across_processes() {
    use std::process::{Command, Stdio};
    let directory = tempfile::tempdir().unwrap();
    let db_url = format!("sqlite://{}", directory.path().join("shared.db").display());
    let pool = db_service::create_pool(&db_url).await.unwrap();
    create_test_work_item(&pool, "shared-product", "shared-item").await;
    create_workflow_run(&pool, "shared-run", "shared-item")
        .await
        .unwrap();
    let spawn = |name: &str| {
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "persistence::workflow_repo::tests::workflow_transition_process_child",
            ])
            .env("ARUVI_TEST_TRANSITION_DIR", directory.path())
            .env("ARUVI_TEST_TRANSITION_DB", &db_url)
            .env("ARUVI_TEST_TRANSITION_WRITER", name)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    };
    let mut first = spawn("first");
    let mut second = spawn("second");
    let started = std::time::Instant::now();
    while !(directory.path().join("first.ready").exists()
        && directory.path().join("second.ready").exists())
    {
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    std::fs::write(directory.path().join("start"), "").unwrap();
    assert!(first.wait().unwrap().success());
    assert!(second.wait().unwrap().success());
    let outcomes = [
        std::fs::read_to_string(directory.path().join("first.result")).unwrap(),
        std::fs::read_to_string(directory.path().join("second.result")).unwrap(),
    ];
    assert_eq!(
        outcomes.iter().filter(|outcome| *outcome == "won").count(),
        1
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|outcome| *outcome == "conflict")
            .count(),
        1
    );
    let run = get_workflow_run(&pool, "shared-run").await.unwrap();
    let history = get_workflow_history(&pool, "shared-run").await.unwrap();
    assert_eq!(run.current_stage, "planning");
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].to_stage, "planning");
}

#[cfg(unix)]
#[tokio::test]
async fn manual_gate_decisions_coordinate_across_processes() {
    use std::process::{Command, Stdio};
    let directory = tempfile::tempdir().unwrap();
    let db_url = format!("sqlite://{}", directory.path().join("shared.db").display());
    let pool = db_service::create_pool(&db_url).await.unwrap();
    create_test_work_item(&pool, "shared-product", "shared-item").await;
    create_workflow_run(&pool, "shared-run", "shared-item")
        .await
        .unwrap();
    sqlx::query(
        "UPDATE workflow_runs SET current_stage='pending_plan_approval' WHERE id='shared-run'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let spawn = |name: &str| {
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "persistence::workflow_repo::tests::workflow_transition_process_child",
            ])
            .env("ARUVI_TEST_TRANSITION_DIR", directory.path())
            .env("ARUVI_TEST_TRANSITION_DB", &db_url)
            .env("ARUVI_TEST_TRANSITION_WRITER", name)
            .env("ARUVI_TEST_TRANSITION_GATE", "1")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    };
    let mut first = spawn("first");
    let mut second = spawn("second");
    let started = std::time::Instant::now();
    while !(directory.path().join("first.ready").exists()
        && directory.path().join("second.ready").exists())
    {
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    std::fs::write(directory.path().join("start"), "").unwrap();
    assert!(first.wait().unwrap().success());
    assert!(second.wait().unwrap().success());
    let first_result = std::fs::read_to_string(directory.path().join("first.result")).unwrap();
    let second_result = std::fs::read_to_string(directory.path().join("second.result")).unwrap();
    assert!(matches!(
        (first_result.as_str(), second_result.as_str()),
        ("won", "conflict") | ("conflict", "won")
    ));
    let approvals = crate::persistence::approval_repo::list_approvals(&pool, "shared-item")
        .await
        .unwrap();
    let history = get_workflow_history(&pool, "shared-run").await.unwrap();
    let run = get_workflow_run(&pool, "shared-run").await.unwrap();
    assert_eq!(approvals.len(), 1);
    assert_eq!(history.len(), 1);
    assert_eq!(approvals[0].approval_type.to_string(), "plan_approval");
    assert_eq!(
        approvals[0].status.to_string(),
        if first_result == "won" {
            "approved"
        } else {
            "rejected"
        }
    );
    assert_eq!(history[0].to_stage, run.current_stage);
}

#[tokio::test]
async fn workflow_failure_records_state_and_history_atomically() {
    use crate::domain::workflow::WorkflowStage;
    use crate::services::workflow_failure::mark_workflow_failed;
    let pool = create_test_pool("atomic_failure").await;
    create_test_work_item(&pool, "failure-product", "failure-item").await;
    create_workflow_run(&pool, "failure-run", "failure-item")
        .await
        .unwrap();
    sqlx::query("CREATE TRIGGER fail_failure_history BEFORE INSERT ON workflow_stage_history BEGIN SELECT RAISE(ABORT, 'injected history failure'); END")
        .execute(&pool).await.unwrap();
    let cause = AppError::Validation("fixture failure".into());
    assert!(
        mark_workflow_failed(&pool, "failure-run", &WorkflowStage::Draft, &cause)
            .await
            .is_err()
    );
    let unchanged = get_workflow_run(&pool, "failure-run").await.unwrap();
    assert_eq!(
        (unchanged.current_stage.as_str(), unchanged.status.as_str()),
        ("draft", "running")
    );
    assert!(unchanged.error_message.is_none() && unchanged.ended_at.is_none());
    sqlx::query("DROP TRIGGER fail_failure_history")
        .execute(&pool)
        .await
        .unwrap();
    mark_workflow_failed(&pool, "failure-run", &WorkflowStage::Draft, &cause)
        .await
        .unwrap();
    mark_workflow_failed(&pool, "failure-run", &WorkflowStage::Draft, &cause)
        .await
        .unwrap();
    let failed = get_workflow_run(&pool, "failure-run").await.unwrap();
    assert_eq!(
        (failed.current_stage.as_str(), failed.status.as_str()),
        ("failed", "failed")
    );
    assert!(failed.error_message.unwrap().contains("fixture failure") && failed.ended_at.is_some());
    assert_eq!(
        get_workflow_history(&pool, "failure-run")
            .await
            .unwrap()
            .len(),
        1
    );
    create_workflow_run(&pool, "terminal-run", "failure-item")
        .await
        .unwrap();
    update_workflow_stage(&pool, "terminal-run", "done")
        .await
        .unwrap();
    assert!(
        mark_workflow_failed(&pool, "terminal-run", &WorkflowStage::Draft, &cause)
            .await
            .is_err()
    );
    assert_eq!(
        get_workflow_run(&pool, "terminal-run")
            .await
            .unwrap()
            .current_stage,
        "done"
    );
    create_workflow_run(&pool, "advanced-run", "failure-item")
        .await
        .unwrap();
    update_workflow_stage(&pool, "advanced-run", "git_push")
        .await
        .unwrap();
    assert!(mark_workflow_failed(
        &pool,
        "advanced-run",
        &WorkflowStage::PushPreparation,
        &cause
    )
    .await
    .is_err());
    let advanced = get_workflow_run(&pool, "advanced-run").await.unwrap();
    assert_eq!(
        (advanced.current_stage.as_str(), advanced.status.as_str()),
        ("git_push", "running")
    );
    assert!(get_workflow_history(&pool, "advanced-run")
        .await
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn create_and_update_workflow_run_persists_lifecycle_assignment_and_pending_stage() {
    let pool = create_test_pool("workflow_lifecycle").await;
    create_test_work_item(&pool, "product-workflow-lifecycle", "work-item-lifecycle").await;
    create_test_agent(&pool, "coordinator-active", "Coordinator", "coordinator").await;

    let workflow = create_workflow_run(&pool, "workflow-lifecycle", "work-item-lifecycle")
        .await
        .expect("workflow run should be created");

    assert_eq!(workflow.status, "running");
    assert_eq!(workflow.current_stage, "draft");
    assert_eq!(workflow.retry_count, 0);
    assert_eq!(workflow.max_retries, 3);
    assert!(workflow.ended_at.is_none());

    update_workflow_stage(&pool, "workflow-lifecycle", "planning")
        .await
        .expect("stage should update");
    set_workflow_assignment(
        &pool,
        "workflow-lifecycle",
        None,
        Some("coordinator-active"),
    )
    .await
    .expect("assignment should update");
    set_pending_stage_name(&pool, "workflow-lifecycle", Some("coding"))
        .await
        .expect("pending stage should update");
    update_workflow_lifecycle(
        &pool,
        "workflow-lifecycle",
        "failed",
        Some("planner failed"),
        true,
    )
    .await
    .expect("lifecycle should update");

    let updated = get_workflow_run(&pool, "workflow-lifecycle")
        .await
        .expect("workflow run should load");

    assert_eq!(updated.current_stage, "planning");
    assert_eq!(
        updated.coordinator_agent_id.as_deref(),
        Some("coordinator-active")
    );
    assert_eq!(updated.pending_stage_name.as_deref(), Some("coding"));
    assert_eq!(updated.status, "failed");
    assert_eq!(updated.error_message.as_deref(), Some("planner failed"));
    assert!(updated.ended_at.is_some());
}

#[tokio::test]
async fn find_active_workflow_returns_latest_non_terminal_running_workflow() {
    let pool = create_test_pool("workflow_active").await;
    create_test_work_item(&pool, "product-workflow-active", "work-item-active").await;

    sqlx::query(
        "INSERT INTO workflow_runs (
            id, work_item_id, workflow_version, status, current_stage, retry_count, max_retries,
            started_at, updated_at
         ) VALUES (
            ?, ?, 'v1', 'running', 'done', 0, 3, datetime('now', '-10 minutes'), datetime('now', '-10 minutes')
         )",
    )
    .bind("workflow-terminal-stage")
    .bind("work-item-active")
    .execute(&pool)
    .await
    .expect("terminal-stage workflow should be inserted");
    sqlx::query(
        "INSERT INTO workflow_runs (
            id, work_item_id, workflow_version, status, current_stage, retry_count, max_retries,
            started_at, updated_at
         ) VALUES (
            ?, ?, 'v1', 'paused', 'coding', 0, 3, datetime('now', '-5 minutes'), datetime('now', '-5 minutes')
         )",
    )
    .bind("workflow-paused")
    .bind("work-item-active")
    .execute(&pool)
    .await
    .expect("paused workflow should be inserted");
    sqlx::query(
        "INSERT INTO workflow_runs (
            id, work_item_id, workflow_version, status, current_stage, retry_count, max_retries,
            started_at, updated_at
         ) VALUES (
            ?, ?, 'v1', 'running', 'planning', 0, 3, datetime('now', '-1 minutes'), datetime('now', '-1 minutes')
         )",
    )
    .bind("workflow-active-latest")
    .bind("work-item-active")
    .execute(&pool)
    .await
    .expect("active workflow should be inserted");

    let active = find_active_workflow_for_work_item(&pool, "work-item-active")
        .await
        .expect("active workflow lookup should succeed")
        .expect("an active workflow should be returned");
    let latest = get_latest_workflow_run_for_work_item(&pool, "work-item-active")
        .await
        .expect("latest workflow lookup should succeed")
        .expect("a latest workflow should be returned");

    assert_eq!(active.id, "workflow-active-latest");
    assert_eq!(active.current_stage, "planning");
    assert_eq!(latest.id, "workflow-active-latest");
}

#[tokio::test]
async fn latest_workflow_uses_insertion_order_when_timestamps_tie() {
    let pool = create_test_pool("latest_run_tie").await;
    create_test_work_item(&pool, "latest-product", "latest-item").await;
    create_workflow_run(&pool, "older-run", "latest-item")
        .await
        .unwrap();
    create_workflow_run(&pool, "newer-run", "latest-item")
        .await
        .unwrap();
    sqlx::query("UPDATE workflow_runs SET started_at='2026-01-01 00:00:00', updated_at=CASE id WHEN 'older-run' THEN '2026-01-02 00:00:00' ELSE '2026-01-01 00:00:00' END WHERE work_item_id='latest-item'").execute(&pool).await.unwrap();
    let latest = get_latest_workflow_run_for_work_item(&pool, "latest-item")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(latest.id, "newer-run");
}

#[tokio::test]
async fn close_orphaned_coordinator_reviews_only_closes_invalid_running_reviews() {
    let pool = create_test_pool("workflow_orphans").await;
    create_test_work_item(&pool, "product-workflow-orphans", "work-item-orphans").await;
    create_test_agent(
        &pool,
        "coordinator-valid",
        "Valid Coordinator",
        "coordinator",
    )
    .await;
    create_test_agent(&pool, "developer-invalid", "Developer", "developer").await;

    for (id, coordinator_agent_id, status, stage) in [
        (
            "workflow-orphan-null",
            None,
            "running",
            "coordinator_review",
        ),
        (
            "workflow-orphan-role",
            Some("developer-invalid"),
            "running",
            "coordinator_review",
        ),
        (
            "workflow-valid-review",
            Some("coordinator-valid"),
            "running",
            "coordinator_review",
        ),
        (
            "workflow-nonreview",
            Some("developer-invalid"),
            "running",
            "planning",
        ),
        (
            "workflow-paused-review",
            None,
            "paused",
            "coordinator_review",
        ),
    ] {
        sqlx::query(
            "INSERT INTO workflow_runs (
                id, work_item_id, workflow_version, status, current_stage, coordinator_agent_id,
                retry_count, max_retries, started_at, updated_at
             ) VALUES (
                ?, ?, 'v1', ?, ?, ?, 0, 3, datetime('now'), datetime('now')
             )",
        )
        .bind(id)
        .bind("work-item-orphans")
        .bind(status)
        .bind(stage)
        .bind(coordinator_agent_id)
        .execute(&pool)
        .await
        .expect("workflow run should be inserted");
    }

    create_test_agent(
        &pool,
        "coordinator-disabled",
        "Disabled Coordinator",
        "manager",
    )
    .await;
    create_test_agent(
        &pool,
        "coordinator-outsider",
        "Outside Coordinator",
        "manager",
    )
    .await;
    sqlx::query("UPDATE agent_definitions SET enabled=0 WHERE id='coordinator-disabled'")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO agent_teams (id,name) VALUES ('replacement-team','Replacement'),('empty-team','Empty')").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO agent_team_memberships (id,team_id,agent_id) VALUES ('replacement-member','replacement-team','coordinator-valid')").execute(&pool).await.unwrap();
    for (id, team_id, coordinator_id) in [
        (
            "workflow-replace-disabled",
            "replacement-team",
            Some("coordinator-disabled"),
        ),
        ("workflow-replace-null", "replacement-team", None),
        (
            "workflow-replace-nonmember",
            "replacement-team",
            Some("coordinator-outsider"),
        ),
        (
            "workflow-outside-team",
            "empty-team",
            Some("coordinator-valid"),
        ),
    ] {
        sqlx::query("INSERT INTO workflow_runs (id,work_item_id,status,current_stage,assigned_team_id,coordinator_agent_id) VALUES (?,?,'running','coordinator_review',?,?)")
            .bind(id).bind("work-item-orphans").bind(team_id).bind(coordinator_id).execute(&pool).await.unwrap();
    }

    let affected = close_orphaned_coordinator_reviews(&pool)
        .await
        .expect("orphan cleanup should succeed");

    assert_eq!(affected, 3);
    for id in [
        "workflow-replace-disabled",
        "workflow-replace-null",
        "workflow-replace-nonmember",
    ] {
        assert_eq!(get_workflow_run(&pool, id).await.unwrap().status, "running");
    }
    assert_eq!(
        get_workflow_run(&pool, "workflow-outside-team")
            .await
            .unwrap()
            .status,
        "failed"
    );

    let null_review = get_workflow_run(&pool, "workflow-orphan-null")
        .await
        .expect("null-review workflow should load");
    let invalid_role_review = get_workflow_run(&pool, "workflow-orphan-role")
        .await
        .expect("invalid-role workflow should load");
    let valid_review = get_workflow_run(&pool, "workflow-valid-review")
        .await
        .expect("valid review workflow should load");
    let non_review = get_workflow_run(&pool, "workflow-nonreview")
        .await
        .expect("non-review workflow should load");
    let paused_review = get_workflow_run(&pool, "workflow-paused-review")
        .await
        .expect("paused review workflow should load");

    assert_eq!(null_review.status, "failed");
    assert_eq!(
        null_review.error_message.as_deref(),
        Some("Auto-closed orphaned coordinator review run")
    );
    assert!(null_review.ended_at.is_some());
    assert_eq!(invalid_role_review.status, "failed");
    assert_eq!(valid_review.status, "running");
    assert_eq!(non_review.status, "running");
    assert_eq!(paused_review.status, "paused");
}
