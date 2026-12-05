use crate::domain::agent::AgentModelBinding;
use crate::error::AppError;
use sqlx::SqlitePool;

/// Replace a group's bindings in one write transaction. An optional list of
/// target IDs protects a client that displayed and confirmed an earlier list.
pub async fn replace_group_agent_model_bindings(
    pool: &SqlitePool,
    model_id: &str,
    group: &str,
    expected_ids: Option<Vec<String>>,
) -> Result<Vec<AgentModelBinding>, AppError> {
    if !matches!(group, "coding" | "active") {
        return Err(AppError::Validation(
            "Agent group must be coding or active".into(),
        ));
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let model: Option<(String, String, bool, bool)> = sqlx::query_as(
        "SELECT p.provider_type,m.name,m.enabled,p.enabled FROM model_definitions m JOIN model_providers p ON p.id=m.provider_id WHERE m.id=?",
    ).bind(model_id).fetch_optional(&mut *tx).await?;
    let (provider_type, name, enabled, provider_enabled) =
        model.ok_or_else(|| AppError::Validation("Model is no longer available".into()))?;
    if !enabled || !provider_enabled {
        return Err(AppError::Validation(
            "Model and provider must be enabled".into(),
        ));
    }
    if provider_type == "local_runtime"
        || crate::services::speech_service::is_voice_only_selector(&name)
    {
        return Err(AppError::Validation(
            "Speech-only models cannot be used for agent text completion".into(),
        ));
    }
    let ids: Vec<String> = sqlx::query_scalar(if group == "active" {
        "SELECT id FROM agent_definitions WHERE enabled=1 AND employment_status='active' ORDER BY id"
    } else {
        "SELECT id FROM agent_definitions WHERE enabled=1 AND (instr(lower(role),'coding')>0 OR instr(lower(role),'developer')>0) ORDER BY id"
    }).fetch_all(&mut *tx).await?;
    if ids.is_empty() {
        return Err(AppError::Validation(
            "No enabled agents match this group".into(),
        ));
    }
    if ids.len() > 10_000 {
        return Err(AppError::Validation(
            "Agent group exceeds the 10000-agent limit".into(),
        ));
    }
    if let Some(mut expected) = expected_ids {
        expected.sort();
        if expected != ids {
            return Err(AppError::Validation(
                "Agent group changed; refresh and confirm again".into(),
            ));
        }
    }
    let mut bindings = Vec::with_capacity(ids.len());
    for agent_id in ids {
        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query("DELETE FROM agent_model_bindings WHERE agent_id=?")
            .bind(&agent_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO agent_model_bindings (id,agent_id,model_id,priority) VALUES (?,?,?,1)",
        )
        .bind(&id)
        .bind(&agent_id)
        .bind(model_id)
        .execute(&mut *tx)
        .await?;
        bindings.push(sqlx::query_as::<_, AgentModelBinding>("SELECT id,agent_id,model_id,priority,created_at FROM agent_model_bindings WHERE id=?")
            .bind(&id).fetch_one(&mut *tx).await?);
    }
    tx.commit().await?;
    Ok(bindings)
}

pub async fn get_agent_model_bindings(
    pool: &SqlitePool,
    agent_id: &str,
) -> Result<Vec<AgentModelBinding>, AppError> {
    sqlx::query_as::<_, AgentModelBinding>(
        "SELECT id,agent_id,model_id,priority,created_at FROM agent_model_bindings WHERE agent_id=? ORDER BY priority ASC",
    )
    .bind(agent_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.into())
}

pub async fn list_agent_model_bindings(
    pool: &SqlitePool,
) -> Result<Vec<AgentModelBinding>, AppError> {
    sqlx::query_as::<_, AgentModelBinding>(
        "SELECT id,agent_id,model_id,priority,created_at FROM agent_model_bindings ORDER BY agent_id ASC, priority ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.into())
}

#[cfg(test)]
pub async fn delete_agent_model_bindings_for_agent(
    pool: &SqlitePool,
    agent_id: &str,
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM agent_model_bindings WHERE agent_id=?")
        .bind(agent_id)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
pub async fn create_agent_model_binding(
    pool: &SqlitePool,
    id: &str,
    agent_id: &str,
    model_id: &str,
    priority: i32,
) -> Result<AgentModelBinding, AppError> {
    sqlx::query(
        "INSERT INTO agent_model_bindings (id,agent_id,model_id,priority) VALUES (?,?,?,?)",
    )
    .bind(id)
    .bind(agent_id)
    .bind(model_id)
    .bind(priority)
    .execute(pool)
    .await?;
    sqlx::query_as::<_, AgentModelBinding>(
        "SELECT id,agent_id,model_id,priority,created_at FROM agent_model_bindings WHERE id=?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .map_err(|e| e.into())
}

pub async fn replace_primary_agent_model_binding(
    pool: &SqlitePool,
    id: &str,
    agent_id: &str,
    model_id: &str,
) -> Result<AgentModelBinding, AppError> {
    let mut tx = pool.begin().await?;
    let model_info: Option<(String, String)> = sqlx::query_as("SELECT p.provider_type,m.name FROM model_definitions m JOIN model_providers p ON p.id=m.provider_id WHERE m.id=?")
        .bind(model_id).fetch_optional(&mut *tx).await?;
    if model_info
        .as_ref()
        .is_some_and(|(provider_type, _)| provider_type == "local_runtime")
    {
        return Err(AppError::Validation(
            "Local Whisper models cannot be used for agent text completion".into(),
        ));
    }
    if model_info
        .as_ref()
        .is_some_and(|(_, name)| crate::services::speech_service::is_voice_only_selector(name))
    {
        return Err(AppError::Validation(
            "Voice-only selectors cannot be used for agent text completion".into(),
        ));
    }
    sqlx::query("DELETE FROM agent_model_bindings WHERE agent_id=?")
        .bind(agent_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO agent_model_bindings (id,agent_id,model_id,priority) VALUES (?,?,?,1)",
    )
    .bind(id)
    .bind(agent_id)
    .bind(model_id)
    .execute(&mut *tx)
    .await?;
    let binding = sqlx::query_as::<_, AgentModelBinding>(
        "SELECT id,agent_id,model_id,priority,created_at FROM agent_model_bindings WHERE id=?",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(binding)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn group_binding_checks_targets_after_another_connection_commits() {
        let dir = tempfile::tempdir().unwrap();
        let options = sqlx::sqlite::SqliteConnectOptions::new()
            .filename(dir.path().join("group.db"))
            .create_if_missing(true)
            .busy_timeout(std::time::Duration::from_secs(5));
        let first = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options.clone())
            .await
            .unwrap();
        let second = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .unwrap();
        for statement in [
            "CREATE TABLE model_providers (id TEXT PRIMARY KEY,provider_type TEXT,enabled INTEGER)",
            "CREATE TABLE model_definitions (id TEXT PRIMARY KEY,provider_id TEXT,name TEXT,enabled INTEGER)",
            "CREATE TABLE agent_definitions (id TEXT PRIMARY KEY,role TEXT,enabled INTEGER,employment_status TEXT)",
            "CREATE TABLE agent_model_bindings (id TEXT PRIMARY KEY,agent_id TEXT,model_id TEXT,priority INTEGER,created_at TEXT DEFAULT (datetime('now')))",
            "INSERT INTO model_providers VALUES ('p','openai_compatible',1)",
            "INSERT INTO model_definitions VALUES ('old','p','old',1),('new','p','new',1)",
            "INSERT INTO agent_definitions VALUES ('a','developer',1,'active'),('b','coding',1,'active')",
            "INSERT INTO agent_model_bindings (id,agent_id,model_id,priority) VALUES ('old-a','a','old',1),('old-b','b','old',1)",
        ] { sqlx::query(statement).execute(&first).await.unwrap(); }
        let mut writer = first.begin_with("BEGIN IMMEDIATE").await.unwrap();
        sqlx::query("UPDATE agent_definitions SET enabled=0 WHERE id='b'")
            .execute(&mut *writer)
            .await
            .unwrap();
        let mut request = tokio::spawn(async move {
            replace_group_agent_model_bindings(
                &second,
                "new",
                "active",
                Some(vec!["a".into(), "b".into()]),
            )
            .await
        });
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(100), &mut request)
                .await
                .is_err()
        );
        writer.commit().await.unwrap();
        let error = request.await.unwrap().unwrap_err();
        assert!(error.to_string().contains("Agent group changed"));
        let models: Vec<String> =
            sqlx::query_scalar("SELECT model_id FROM agent_model_bindings ORDER BY agent_id")
                .fetch_all(&first)
                .await
                .unwrap();
        assert_eq!(models, vec!["old", "old"]);
        first.close().await;
    }

    #[tokio::test]
    async fn group_binding_is_atomic_and_rejects_changed_targets() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        for statement in [
            "CREATE TABLE model_providers (id TEXT PRIMARY KEY,provider_type TEXT,enabled INTEGER)",
            "CREATE TABLE model_definitions (id TEXT PRIMARY KEY,provider_id TEXT,name TEXT,enabled INTEGER)",
            "CREATE TABLE agent_definitions (id TEXT PRIMARY KEY,role TEXT,enabled INTEGER,employment_status TEXT)",
            "CREATE TABLE agent_model_bindings (id TEXT PRIMARY KEY,agent_id TEXT,model_id TEXT,priority INTEGER,created_at TEXT DEFAULT (datetime('now')))",
            "INSERT INTO model_providers VALUES ('p','openai_compatible',1)",
            "INSERT INTO model_definitions VALUES ('old','p','old',1),('new','p','new',1)",
            "INSERT INTO agent_definitions VALUES ('a','developer',1,'active'),('b','coding',1,'active'),('c','developer',0,'active')",
            "INSERT INTO agent_model_bindings (id,agent_id,model_id,priority) VALUES ('old-a','a','old',1),('old-b','b','old',1)",
        ] { sqlx::query(statement).execute(&pool).await.unwrap(); }
        let expected = vec!["b".to_owned(), "a".to_owned()];
        assert!(
            replace_group_agent_model_bindings(&pool, "new", "active", Some(vec!["a".into()]))
                .await
                .is_err()
        );
        sqlx::query("CREATE TRIGGER fail_second BEFORE INSERT ON agent_model_bindings WHEN NEW.agent_id='b' BEGIN SELECT RAISE(ABORT,'fixture failure'); END")
            .execute(&pool).await.unwrap();
        assert!(
            replace_group_agent_model_bindings(&pool, "new", "active", Some(expected.clone()))
                .await
                .is_err()
        );
        let original: Vec<(String, String)> =
            sqlx::query_as("SELECT agent_id,model_id FROM agent_model_bindings ORDER BY agent_id")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(
            original,
            vec![("a".into(), "old".into()), ("b".into(), "old".into())]
        );
        sqlx::query("DROP TRIGGER fail_second")
            .execute(&pool)
            .await
            .unwrap();
        let changed = replace_group_agent_model_bindings(&pool, "new", "active", Some(expected))
            .await
            .unwrap();
        assert_eq!(changed.len(), 2);
        assert!(changed.iter().all(|binding| binding.model_id == "new"));
        sqlx::query("UPDATE model_definitions SET enabled=0 WHERE id='old'")
            .execute(&pool)
            .await
            .unwrap();
        assert!(
            replace_group_agent_model_bindings(&pool, "old", "coding", None)
                .await
                .is_err()
        );
        sqlx::query("UPDATE model_providers SET enabled=0 WHERE id='p'")
            .execute(&pool)
            .await
            .unwrap();
        assert!(
            replace_group_agent_model_bindings(&pool, "new", "coding", None)
                .await
                .is_err()
        );
        sqlx::query(
            "UPDATE model_providers SET enabled=1,provider_type='local_runtime' WHERE id='p'",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert!(
            replace_group_agent_model_bindings(&pool, "new", "coding", None)
                .await
                .is_err()
        );
        let final_models: Vec<String> =
            sqlx::query_scalar("SELECT model_id FROM agent_model_bindings ORDER BY agent_id")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(final_models, vec!["new", "new"]);
    }
}
