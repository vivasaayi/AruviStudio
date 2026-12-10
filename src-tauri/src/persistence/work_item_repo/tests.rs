use super::*;
use crate::domain::product::HierarchyNodeType;
use crate::error::AppError;
use crate::persistence::{db as db_service, product_repo};
use sqlx::SqlitePool;

mod read_queries;

#[tokio::test]
async fn legacy_reorder_rejects_invalid_ids_and_cross_product_without_writes() {
    let pool = create_test_pool("legacy_order_validation").await;
    create_test_product(&pool, "order-one").await;
    create_test_product(&pool, "order-two").await;
    for (id, product) in [
        ("first", "order-one"),
        ("second", "order-one"),
        ("other", "order-two"),
    ] {
        create_work_item(&pool, test_work_item_input(id, product, id))
            .await
            .unwrap();
    }
    let read = || async {
        sqlx::query_as::<_, (String, i64, String)>(
            "SELECT id,sort_order,updated_at FROM work_items ORDER BY id",
        )
        .fetch_all(&pool)
        .await
        .unwrap()
    };
    let original = read().await;
    for ids in [
        vec!["first", "first"],
        vec!["first", "missing"],
        vec!["first", "other"],
        vec!["first", " "],
    ] {
        let ids = ids.into_iter().map(str::to_owned).collect::<Vec<_>>();
        assert!(matches!(
            reorder_work_items(&pool, &ids).await,
            Err(AppError::Validation(_))
        ));
        assert_eq!(read().await, original);
    }
    reorder_work_items(&pool, &["second".into(), "first".into()])
        .await
        .unwrap();
    let changed = read().await;
    assert_eq!(changed.iter().find(|row| row.0 == "second").unwrap().1, 0);
    assert_eq!(changed.iter().find(|row| row.0 == "first").unwrap().1, 1);
    assert_eq!(
        changed.iter().find(|row| row.0 == "other"),
        original.iter().find(|row| row.0 == "other")
    );
}

#[tokio::test]
async fn concurrent_creation_resolves_parent_scope_under_write_lock() {
    let pool = create_test_pool("create_parent_scope_lock").await;
    create_test_product(&pool, "scope-product").await;
    create_test_product_area(&pool, "old-area", "scope-product", "Old area").await;
    create_test_product_area(&pool, "new-area", "scope-product", "New area").await;
    let mut parent = test_work_item_input("scope-parent", "scope-product", "Parent");
    parent.product_area_id = Some("old-area");
    create_work_item(&pool, parent).await.unwrap();

    let mut writer = pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    sqlx::query("UPDATE work_items SET product_area_id='new-area', source_node_id='new-area', source_node_type='product_area' WHERE id='scope-parent'")
        .execute(&mut *writer).await.unwrap();
    let (started, ready) = tokio::sync::oneshot::channel();
    let child_pool = pool.clone();
    let child = tokio::spawn(async move {
        let mut input = test_work_item_input("scope-child", "scope-product", "Child");
        input.parent_work_item_id = Some("scope-parent");
        started.send(()).unwrap();
        create_work_item(&child_pool, input).await
    });
    ready.await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert!(!child.is_finished(), "creation must wait for the writer");
    writer.commit().await.unwrap();
    let child = child.await.unwrap().unwrap();
    assert_eq!(child.product_area_id.as_deref(), Some("new-area"));
    assert_eq!(child.source_node_id.as_deref(), Some("new-area"));
    assert_eq!(child.parent_work_item_id.as_deref(), Some("scope-parent"));
}

#[tokio::test]
async fn concurrent_sibling_creation_assigns_distinct_sort_orders() {
    let pool = create_test_pool("create_sibling_order_lock").await;
    create_test_product(&pool, "order-product").await;
    create_work_item(
        &pool,
        test_work_item_input("order-parent", "order-product", "Parent"),
    )
    .await
    .unwrap();
    let gate = std::sync::Arc::new(tokio::sync::Barrier::new(16));
    let mut tasks = Vec::new();
    for n in 0..16 {
        let pool = pool.clone();
        let gate = gate.clone();
        tasks.push(tokio::spawn(async move {
            let id = format!("order-child-{n}");
            let mut input = test_work_item_input(&id, "order-product", "Child");
            input.parent_work_item_id = Some("order-parent");
            gate.wait().await;
            create_work_item(&pool, input).await.unwrap().sort_order
        }));
    }
    let mut orders = Vec::new();
    for task in tasks {
        orders.push(task.await.unwrap());
    }
    orders.sort_unstable();
    assert_eq!(orders, (0..16).collect::<Vec<_>>());
}

fn make_temp_dir(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "aruvi_work_item_repo_{}_{}",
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

async fn create_test_product(pool: &SqlitePool, product_id: &str) {
    product_repo::create_product(
        pool,
        product_repo::CreateProductInput {
            id: product_id,
            name: "Test Product",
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

fn test_work_item_input<'a>(
    id: &'a str,
    product_id: &'a str,
    title: &'a str,
) -> CreateWorkItemInput<'a> {
    CreateWorkItemInput {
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
    }
}

fn status_patch<'a>(id: &'a str, status: &'a str) -> UpdateWorkItemPatch<'a> {
    UpdateWorkItemPatch {
        id,
        status: Some(status),
        title: None,
        description: None,
        problem_statement: None,
        acceptance_criteria: None,
        constraints: None,
    }
}

async fn create_test_product_area(pool: &SqlitePool, id: &str, product_id: &str, name: &str) {
    product_repo::create_product_area(
        pool,
        product_repo::CreateProductAreaInput {
            id,
            product_id,
            name,
            description: "",
            purpose: "",
            node_kind: Some("product_area"),
            explanation: "",
            examples: "",
            implementation_notes: "",
            test_guidance: "",
        },
    )
    .await
    .expect("product_area should be created");
}

async fn create_test_capability(
    pool: &SqlitePool,
    id: &str,
    product_area_id: &str,
    parent_capability_id: Option<&str>,
    name: &str,
    node_kind: Option<&str>,
) {
    product_repo::create_capability(
        pool,
        product_repo::CreateCapabilityInput {
            id,
            product_area_id,
            parent_capability_id,
            name,
            description: "",
            acceptance_criteria: "",
            priority: "medium",
            risk: "low",
            technical_notes: "",
            node_kind,
            explanation: "",
            examples: "",
            implementation_notes: "",
            test_guidance: "",
        },
    )
    .await
    .expect("capability should be created");
}

async fn explain_query_plan_details(
    pool: &SqlitePool,
    sql: &str,
    bindings: &[&str],
) -> Vec<String> {
    let mut query = sqlx::query_as::<_, (i64, i64, i64, String)>(sql);
    for binding in bindings {
        query = query.bind(*binding);
    }

    query
        .fetch_all(pool)
        .await
        .expect("query plan should load")
        .into_iter()
        .map(|(_, _, _, detail)| detail)
        .collect()
}

async fn assert_query_plan_uses_index(
    pool: &SqlitePool,
    sql: &str,
    bindings: &[&str],
    index_name: &str,
) {
    let details = explain_query_plan_details(pool, sql, bindings).await;
    assert!(
        details.iter().any(|detail| detail.contains(index_name)),
        "expected query plan to use {index_name}; details: {details:#?}"
    );
}

#[tokio::test]
async fn get_sub_work_items_page_returns_child_tasks_for_story() {
    let pool = create_test_pool("sub_work_items").await;
    create_test_product(&pool, "product-sub-work").await;

    create_work_item(
        &pool,
        CreateWorkItemInput {
            priority: "high",
            ..test_work_item_input(
                "story-with-two-tasks",
                "product-sub-work",
                "Story with two tasks",
            )
        },
    )
    .await
    .expect("story should be created");

    for (index, title) in ["First task", "Second task"].iter().enumerate() {
        let task_id = format!("story-child-task-{index}");
        let mut input = test_work_item_input(&task_id, "product-sub-work", title);
        input.parent_work_item_id = Some("story-with-two-tasks");
        input.work_item_type = "task";
        create_work_item(&pool, input)
            .await
            .expect("task should be created");
    }

    let tasks = get_sub_work_items_page(&pool, "story-with-two-tasks", Some(20), Some(0))
        .await
        .expect("child tasks should load");

    assert_eq!(tasks.len(), 2);
    assert_eq!(tasks[0].title, "First task");
    assert_eq!(tasks[1].title, "Second task");
    assert!(tasks
        .iter()
        .all(|task| task.parent_work_item_id.as_deref() == Some("story-with-two-tasks")));
}

#[tokio::test]
async fn create_work_item_resolves_capability_scope_and_story_type() {
    let pool = create_test_pool("normalize_scope").await;
    create_test_product(&pool, "product-normalize").await;
    create_test_product_area(
        &pool,
        "product_area-normalize",
        "product-normalize",
        "Operations",
    )
    .await;
    create_test_capability(
        &pool,
        "capability-normalize",
        "product_area-normalize",
        None,
        "Checkout",
        Some("capability"),
    )
    .await;

    let work_item = create_work_item(
        &pool,
        CreateWorkItemInput {
            capability_id: Some("capability-normalize"),
            ..test_work_item_input(
                "work-item-normalize",
                "product-normalize",
                "Normalized story",
            )
        },
    )
    .await
    .expect("work item should be created");

    assert_eq!(
        work_item.product_area_id.as_deref(),
        Some("product_area-normalize")
    );
    assert_eq!(
        work_item.capability_id.as_deref(),
        Some("capability-normalize")
    );
    assert_eq!(
        work_item.source_node_id.as_deref(),
        Some("capability-normalize")
    );
    assert!(matches!(
        work_item.source_node_type,
        Some(HierarchyNodeType::Capability)
    ));
    assert!(matches!(
        work_item.work_item_type,
        crate::domain::work_item::WorkItemType::Story
    ));
}

#[tokio::test]
async fn create_child_work_item_inherits_parent_source_scope() {
    let pool = create_test_pool("inherit_scope").await;
    create_test_product(&pool, "product-inherit").await;
    create_test_product_area(&pool, "product_area-inherit", "product-inherit", "Platform").await;
    create_test_capability(
        &pool,
        "capability-inherit",
        "product_area-inherit",
        None,
        "Runtime",
        Some("capability"),
    )
    .await;

    create_work_item(
        &pool,
        CreateWorkItemInput {
            capability_id: Some("capability-inherit"),
            priority: "high",
            ..test_work_item_input("parent-story", "product-inherit", "Parent story")
        },
    )
    .await
    .expect("parent work item should be created");

    let child = create_work_item(
        &pool,
        CreateWorkItemInput {
            parent_work_item_id: Some("parent-story"),
            work_item_type: "task",
            complexity: "low",
            ..test_work_item_input("child-task", "product-inherit", "Child task")
        },
    )
    .await
    .expect("child work item should be created");

    assert_eq!(child.parent_work_item_id.as_deref(), Some("parent-story"));
    assert_eq!(
        child.product_area_id.as_deref(),
        Some("product_area-inherit")
    );
    assert_eq!(child.capability_id.as_deref(), Some("capability-inherit"));
    assert_eq!(child.source_node_id.as_deref(), Some("capability-inherit"));
    assert!(matches!(
        child.source_node_type,
        Some(HierarchyNodeType::Capability)
    ));
}

#[tokio::test]
async fn child_rejects_cross_product_parent_and_conflicting_scope() {
    let pool = create_test_pool("child_scope_validation").await;
    create_test_product(&pool, "product-a").await;
    create_test_product(&pool, "product-b").await;
    create_test_product_area(&pool, "area-a", "product-a", "Area A").await;
    create_test_product_area(&pool, "area-other", "product-a", "Other area").await;
    create_work_item(
        &pool,
        CreateWorkItemInput {
            product_area_id: Some("area-a"),
            ..test_work_item_input("parent-a", "product-a", "Parent")
        },
    )
    .await
    .unwrap();
    let cross_product = create_work_item(
        &pool,
        CreateWorkItemInput {
            parent_work_item_id: Some("parent-a"),
            work_item_type: "task",
            ..test_work_item_input("cross-product", "product-b", "Child")
        },
    )
    .await;
    assert!(
        matches!(cross_product, Err(AppError::Validation(message)) if message.contains("selected product"))
    );
    let conflicting_scope = create_work_item(
        &pool,
        CreateWorkItemInput {
            parent_work_item_id: Some("parent-a"),
            product_area_id: Some("area-other"),
            work_item_type: "task",
            ..test_work_item_input("conflicting-scope", "product-a", "Child")
        },
    )
    .await;
    assert!(
        matches!(conflicting_scope, Err(AppError::Validation(message)) if message.contains("parent's hierarchy scope"))
    );
}

#[tokio::test]
async fn create_work_item_rejects_source_node_id_without_type() {
    let pool = create_test_pool("source_type_validation").await;
    create_test_product(&pool, "product-source-validation").await;

    let error = create_work_item(
        &pool,
        CreateWorkItemInput {
            source_node_id: Some("product_area-missing-type"),
            ..test_work_item_input(
                "work-item-invalid-source",
                "product-source-validation",
                "Invalid source",
            )
        },
    )
    .await
    .expect_err("missing source node type should fail validation");

    assert!(
        matches!(error, AppError::Validation(message) if message == "source_node_type is required when source_node_id is provided.")
    );
}
