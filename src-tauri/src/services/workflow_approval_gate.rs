use crate::error::AppError;
use crate::persistence::settings_repo;
use sqlx::SqlitePool;

pub(crate) const AUTO_APPROVE_PLAN_KEY: &str = "workflow.auto_approve_plan";
pub(crate) const AUTO_APPROVE_TEST_REVIEW_KEY: &str = "workflow.auto_approve_test_review";

pub(crate) async fn is_auto_plan_approval_enabled(db: &SqlitePool) -> Result<bool, AppError> {
    settings_repo::get_bool_setting(db, AUTO_APPROVE_PLAN_KEY, true).await
}

pub(crate) async fn is_auto_test_review_enabled(db: &SqlitePool) -> Result<bool, AppError> {
    settings_repo::get_bool_setting(db, AUTO_APPROVE_TEST_REVIEW_KEY, true).await
}
