//! Import a copy into the server's managed workspace directory.
use crate::{domain::repository::Repository, error::AppError, state::AppState};
use axum::{
    body::{to_bytes, Body},
    extract::{Json, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use base64::Engine;
use serde::Deserialize;
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use super::{webhook_bridge::ensure_mobile_api_authorized, webhook_service::WebhookState};

const IMPORT_LIMIT: usize = 64 * 1024 * 1024;
const FILE_LIMIT: usize = 10_000;
static TRANSFERS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);

#[derive(Deserialize)]
pub(crate) struct ImportQuery {
    name: String,
}

#[derive(Deserialize)]
pub(crate) struct CloneRequest {
    name: String,
    url: String,
    username: Option<String>,
    token: Option<String>,
}

fn invalid(message: &str) -> AppError {
    AppError::Validation(message.into())
}

fn response(result: Result<Repository, AppError>) -> Response {
    match result {
        Ok(repository) => (StatusCode::CREATED, Json(repository)).into_response(),
        Err(AppError::Validation(message)) => (StatusCode::BAD_REQUEST, message).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not save workspace",
        )
            .into_response(),
    }
}

fn destination(name: &str) -> Result<tempfile::TempDir, AppError> {
    if name.trim().is_empty() || name.len() > 200 || name.chars().any(char::is_control) {
        return Err(invalid("Enter a workspace name of at most 200 bytes"));
    }
    let root = std::env::var_os("ARUVI_WORKSPACE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/repositories"));
    if !root.is_absolute() {
        return Err(invalid("Workspace root must be absolute"));
    }
    Ok(tempfile::Builder::new()
        .prefix("workspace-")
        .tempdir_in(root.canonicalize()?)?)
}

async fn register(
    state: &AppState,
    directory: tempfile::TempDir,
    name: String,
    remote: String,
    branch: String,
) -> Result<Repository, AppError> {
    let path = directory
        .path()
        .to_str()
        .ok_or_else(|| invalid("Workspace path must be valid UTF-8"))?;
    let repository = super::workspace_registry::register_repository_for_state(
        state,
        name.trim().to_owned(),
        path.to_owned(),
        remote,
        branch,
    )
    .await?;
    let _ = directory.keep();
    Ok(repository)
}

fn branch(path: &Path) -> Result<String, AppError> {
    let repository = git2::Repository::open(path)
        .map_err(|_| invalid("The transfer did not produce a Git working repository"))?;
    let branch = repository
        .head()
        .ok()
        .filter(|head| head.is_branch())
        .and_then(|head| head.shorthand().ok().map(str::to_owned))
        .ok_or_else(|| invalid("The repository needs a checked-out branch with a commit"))?;
    repository
        .statuses(None)
        .map_err(|_| invalid("Git could not read the imported index or working tree"))?;
    Ok(branch)
}

fn remote_url(raw: &str, hosts: &str) -> Result<reqwest::Url, AppError> {
    let url = reqwest::Url::parse(raw.trim())
        .map_err(|_| invalid("Enter an HTTPS Git repository URL"))?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.path() == "/"
        || !raw.trim().starts_with("https://")
        || raw.chars().any(char::is_control)
    {
        return Err(invalid(
            "Use a standard HTTPS repository URL without credentials, query or fragment",
        ));
    }
    let host = url.host_str().unwrap_or_default();
    let authority = match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    };
    if !hosts
        .split(',')
        .any(|entry| !entry.trim().is_empty() && authority.eq_ignore_ascii_case(entry.trim()))
    {
        return Err(invalid("This Git host is not enabled by the Studio server"));
    }
    Ok(url)
}

async fn clone_repository(state: AppState, request: CloneRequest) -> Result<Repository, AppError> {
    let hosts = std::env::var("ARUVI_WORKSPACE_GIT_HOSTS")
        .unwrap_or_else(|_| "github.com,gitlab.com,bitbucket.org".into());
    let url = remote_url(&request.url, &hosts)?;
    let username = request
        .username
        .as_deref()
        .filter(|value| !value.is_empty());
    let token = request.token.as_deref().filter(|value| !value.is_empty());
    if username.is_some() != token.is_some()
        || username.is_some_and(|name| name.contains(':') || name.len() > 256)
        || token.is_some_and(|secret| secret.len() > 4096)
    {
        return Err(invalid(
            "Provide both a Git username and access token, or leave both blank",
        ));
    }
    let directory = destination(&request.name)?;
    let config_home = tempfile::tempdir()?;
    let mut command = tokio::process::Command::new("/usr/bin/git");
    command
        .env_clear()
        .env("HOME", config_home.path())
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ALLOW_PROTOCOL", "https")
        .env("GIT_HTTP_LOW_SPEED_LIMIT", "1")
        .env("GIT_HTTP_LOW_SPEED_TIME", "20")
        .args([
            "-c",
            "http.followRedirects=false",
            "clone",
            "--template=",
            "--no-recurse-submodules",
            "--",
        ])
        .arg(url.as_str())
        .arg(directory.path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    if let Some(ca_file) = std::env::var_os("ARUVI_WORKSPACE_GIT_CA_FILE") {
        command.env("GIT_SSL_CAINFO", ca_file);
    }
    #[cfg(unix)]
    command.process_group(0);
    if let (Some(username), Some(token)) = (username, token) {
        let authorization =
            base64::engine::general_purpose::STANDARD.encode(format!("{username}:{token}"));
        command
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "http.extraHeader")
            .env(
                "GIT_CONFIG_VALUE_0",
                format!("Authorization: Basic {authorization}"),
            );
    }
    let mut process = command.spawn()?;
    let status = match tokio::time::timeout(Duration::from_secs(120), process.wait()).await {
        Ok(status) => status?,
        Err(_) => {
            #[cfg(unix)]
            if let Some(pid) = process.id() {
                // The clone has its own process group, including its remote helper.
                unsafe { libc::kill(-(pid as i32), libc::SIGKILL) };
            }
            let _ = process.kill().await;
            return Err(invalid("Git clone timed out"));
        }
    };
    if !status.success() {
        return Err(invalid(
            "Git clone failed. Check the URL, access token and repository permissions",
        ));
    }
    let checked_out = branch(directory.path())?;
    register(&state, directory, request.name, url.into(), checked_out).await
}

pub(crate) async fn clone_workspace(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(request): Json<CloneRequest>,
) -> Response {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let Ok(permit) = TRANSFERS.try_acquire() else {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "Workspace transfers are busy. Try again shortly",
        )
            .into_response();
    };
    // Finish or clean up even if the browser disconnects.
    response(
        tokio::spawn(async move {
            let _permit = permit;
            clone_repository(state.app_state, request).await
        })
        .await
        .unwrap_or_else(|_| Err(AppError::Internal("Clone task failed".into()))),
    )
}

#[derive(Deserialize)]
struct FileEntry {
    path: String,
    size: usize,
}

fn import_path(raw: &str) -> Result<bool, AppError> {
    if raw.len() > 4096 || raw.contains(['\\', ':']) || raw.chars().any(char::is_control) {
        return Err(invalid("Folder contains an unsupported path"));
    }
    let mut parts = raw.split('/');
    let root = parts.next().unwrap_or_default();
    if raw
        .split('/')
        .any(|part| part.is_empty() || part == "." || part == ".." || part.ends_with(['.', ' ']))
    {
        return Err(invalid("Folder contains an unsupported path"));
    }
    if raw
        .split('/')
        .skip(1)
        .any(|part| part.eq_ignore_ascii_case(".git"))
    {
        return Err(invalid("Nested Git repositories are not supported"));
    }
    if !root.eq_ignore_ascii_case(".git") {
        return Ok(true);
    }
    if root != ".git" {
        return Err(invalid("Folder contains an unsupported Git metadata path"));
    }
    let rest = parts.collect::<Vec<_>>();
    Ok(match rest.as_slice() {
        ["HEAD" | "index" | "packed-refs" | "shallow"] => true,
        ["refs", _, ..] => true,
        ["objects", "pack", file] => file.ends_with(".pack") || file.ends_with(".idx"),
        ["objects", prefix, object] => {
            prefix.len() == 2
                && object.len() == 38
                && prefix
                    .bytes()
                    .chain(object.bytes())
                    .all(|b| b.is_ascii_hexdigit())
        }
        _ => false,
    })
}

fn extract_folder(directory: &Path, body: &[u8]) -> Result<String, AppError> {
    let (length, body) = body
        .split_at_checked(4)
        .ok_or_else(|| invalid("Invalid folder upload"))?;
    let length = u32::from_be_bytes(length.try_into().expect("four bytes")) as usize;
    let (manifest, mut contents) = body
        .split_at_checked(length)
        .ok_or_else(|| invalid("Invalid folder manifest"))?;
    if length > 2 * 1024 * 1024 {
        return Err(invalid("Folder manifest exceeds 2 MiB"));
    }
    let entries: Vec<FileEntry> =
        serde_json::from_slice(manifest).map_err(|_| invalid("Invalid folder manifest"))?;
    if entries.len() > FILE_LIMIT {
        return Err(invalid("Folder exceeds 10,000 files"));
    }
    if !entries.iter().any(|entry| entry.path == ".git/HEAD") {
        return Err(invalid(
            "Select a standalone Git working folder with its .git directory",
        ));
    }

    let mut options = git2::RepositoryInitOptions::new();
    options.external_template(false);
    git2::Repository::init_opts(directory, &options)?;
    let mut seen = std::collections::HashSet::new();
    for entry in entries {
        let (data, remaining) = contents
            .split_at_checked(entry.size)
            .ok_or_else(|| invalid("Incomplete folder upload"))?;
        contents = remaining;
        if !import_path(&entry.path)? {
            continue;
        }
        if !seen.insert(entry.path.to_ascii_lowercase()) {
            return Err(invalid("Folder has duplicate or case-conflicting paths"));
        }
        let path = directory.join(&entry.path);
        std::fs::create_dir_all(path.parent().expect("workspace path has a parent"))?;
        let mut file_options = std::fs::OpenOptions::new();
        file_options.write(true);
        if entry.path == ".git/HEAD" {
            file_options.truncate(true);
        } else {
            file_options.create_new(true);
        }
        file_options.open(path)?.write_all(data)?;
    }
    if !contents.is_empty() {
        return Err(invalid("Folder upload has unexpected extra data"));
    }
    let repository = git2::Repository::open(directory)?;
    for entry in repository.index()?.iter() {
        if matches!(entry.mode, 0o120000 | 0o160000) {
            return Err(invalid(
                "Folder import does not support tracked symlinks or submodules",
            ));
        }
        #[cfg(unix)]
        if entry.mode == 0o100755 {
            use std::os::unix::fs::PermissionsExt;
            let path = std::str::from_utf8(&entry.path)
                .map_err(|_| invalid("Folder contains a non-UTF-8 Git index path"))?;
            if path
                .split('/')
                .next()
                .is_some_and(|part| part.eq_ignore_ascii_case(".git"))
                || !import_path(path)?
            {
                return Err(invalid("Folder contains an unsupported Git index path"));
            }
            let path = directory.join(path);
            if let Ok(metadata) = path.symlink_metadata() {
                if metadata.is_file() {
                    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))?;
                }
            }
        }
    }
    branch(directory)
}

pub(crate) async fn import_workspace(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Query(query): Query<ImportQuery>,
    body: Body,
) -> Response {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let Ok(permit) = TRANSFERS.try_acquire() else {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "Workspace transfers are busy. Try again shortly",
        )
            .into_response();
    };
    let body = match tokio::time::timeout(Duration::from_secs(120), to_bytes(body, IMPORT_LIMIT))
        .await
    {
        Ok(Ok(body)) => body,
        Ok(Err(_)) => {
            return (
                StatusCode::PAYLOAD_TOO_LARGE,
                "Folder transfer failed or exceeds 64 MiB",
            )
                .into_response()
        }
        Err(_) => return (StatusCode::REQUEST_TIMEOUT, "Folder upload timed out").into_response(),
    };
    response(
        tokio::spawn(async move {
            let _permit = permit;
            let directory = destination(&query.name)?;
            let (directory, branch) = tokio::task::spawn_blocking(move || {
                let branch = extract_folder(directory.path(), &body)?;
                Ok::<_, AppError>((directory, branch))
            })
            .await
            .map_err(|_| AppError::Internal("Folder import task failed".into()))??;
            register(
                &state.app_state,
                directory,
                query.name,
                String::new(),
                branch,
            )
            .await
        })
        .await
        .unwrap_or_else(|_| Err(AppError::Internal("Folder transfer failed".into()))),
    )
}
