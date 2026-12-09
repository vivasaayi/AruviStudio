use crate::error::AppError;
use crate::services::local_model_management::{
    install_managed_local_model, upsert_local_runtime_registration,
    InstallManagedLocalModelCommand, LocalModelRegistrationResult, LocalRuntimeRegistrationInput,
    RegisterLocalRuntimeModelCommand,
};
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn browse_for_local_model_file() -> Result<Option<String>, AppError> {
    let output = std::process::Command::new("osascript")
        .arg("-e")
        .arg(r#"POSIX path of (choose file with prompt "Select local model file")"#)
        .output()
        .map_err(|error| AppError::Validation(format!("Failed to open model picker: {error}")))?;

    if !output.status.success() {
        return Ok(None);
    }

    let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if selected.is_empty() {
        Ok(None)
    } else {
        Ok(Some(selected))
    }
}

#[tauri::command]
pub async fn register_local_runtime_model_command(
    state: State<'_, AppState>,
    request: RegisterLocalRuntimeModelCommand,
) -> Result<LocalModelRegistrationResult, AppError> {
    upsert_local_runtime_registration(
        state.inner(),
        LocalRuntimeRegistrationInput {
            provider_name: &request.provider_name,
            model_name: &request.model_name,
            model_path: &request.model_path,
            capability_tags: request.capability_tags.as_deref(),
            notes: request.notes.as_deref(),
            context_window: request.context_window,
            downloaded: false,
        },
    )
    .await
}

#[tauri::command]
pub async fn install_managed_local_model_command(
    state: State<'_, AppState>,
    request: InstallManagedLocalModelCommand,
) -> Result<LocalModelRegistrationResult, AppError> {
    install_managed_local_model(state.inner(), request).await
}
