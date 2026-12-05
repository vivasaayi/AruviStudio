//! Git revisions for registered CI repositories, shared by desktop and MCP.
use crate::persistence::repository_repo;
use crate::state::AppState;
use git2::{BranchType, Repository as GitRepository, Sort};
use serde::Serialize;

/// A local, immutable Git revision that can be safely handed to Aruvici.
/// The path is never accepted from the UI: it is loaded from a registered
/// AruviStudio repository record.
#[derive(Debug, Serialize)]
pub struct CiGitCommit {
    pub sha: String,
    pub summary: String,
    pub committed_at: i64,
}

#[derive(Debug, Serialize)]
pub struct CiGitBranch {
    pub name: String,
    pub commit: CiGitCommit,
}

fn open_registered_git_repository(path: &str) -> Result<GitRepository, String> {
    GitRepository::open(path).map_err(|error| {
        format!("registered repository is not available as a Git repository: {error}")
    })
}

fn commit_details(repository: &GitRepository, oid: git2::Oid) -> Result<CiGitCommit, String> {
    let commit = repository
        .find_commit(oid)
        .map_err(|error| error.to_string())?;
    Ok(CiGitCommit {
        sha: commit.id().to_string(),
        summary: commit
            .summary()
            .ok()
            .flatten()
            .unwrap_or("(no commit message)")
            .to_owned(),
        committed_at: commit.time().seconds(),
    })
}

pub(crate) async fn registered_repository_path(
    state: &AppState,
    repository_id: &str,
) -> Result<String, String> {
    repository_repo::get_repository(&state.db, repository_id)
        .await
        .map(|repository| repository.local_path)
        .map_err(|error| format!("registered repository was not found: {error}"))
}

pub(crate) async fn list_repository_branches(
    state: &AppState,
    repository_id: &str,
) -> Result<Vec<CiGitBranch>, String> {
    let path = registered_repository_path(state, repository_id).await?;
    let repository = open_registered_git_repository(&path)?;
    let mut branches = Vec::new();
    for branch in repository
        .branches(Some(BranchType::Local))
        .map_err(|error| error.to_string())?
    {
        let (branch, _) = branch.map_err(|error| error.to_string())?;
        let Some(name) = branch.name().map_err(|error| error.to_string())? else {
            continue;
        };
        let Some(target) = branch.get().target() else {
            continue;
        };
        branches.push(CiGitBranch {
            name: name.to_owned(),
            commit: commit_details(&repository, target)?,
        });
    }
    branches.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(branches)
}

pub(crate) async fn list_repository_commits(
    state: &AppState,
    repository_id: &str,
) -> Result<Vec<CiGitCommit>, String> {
    let path = registered_repository_path(state, repository_id).await?;
    let repository = open_registered_git_repository(&path)?;
    let mut walk = repository.revwalk().map_err(|error| error.to_string())?;
    walk.set_sorting(Sort::TIME | Sort::TOPOLOGICAL)
        .map_err(|error| error.to_string())?;
    for reference in repository.references().map_err(|error| error.to_string())? {
        let reference = reference.map_err(|error| error.to_string())?;
        if let Some(target) = reference.target() {
            walk.push(target).map_err(|error| error.to_string())?;
        }
    }
    walk.take(100)
        .map(|oid| {
            oid.map_err(|error| error.to_string())
                .and_then(|oid| commit_details(&repository, oid))
        })
        .collect()
}

pub(crate) async fn resolve_ci_revision(
    state: &AppState,
    repository_id: &str,
    branch: Option<String>,
    commit: Option<String>,
) -> Result<String, String> {
    if branch.is_some() == commit.is_some() {
        return Err("select either a branch or one specific commit".into());
    }
    let path = registered_repository_path(state, repository_id).await?;
    let repository = open_registered_git_repository(&path)?;
    let oid = if let Some(branch) = branch {
        let branch = repository
            .find_branch(&branch, BranchType::Local)
            .map_err(|_| "selected branch is no longer available locally".to_string())?;
        branch
            .get()
            .target()
            .ok_or("selected branch has no commit")?
    } else {
        let commit = commit.expect("validated above");
        if !matches!(commit.len(), 40 | 64) || !commit.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err("selected commit must be a full Git SHA".into());
        }
        git2::Oid::from_str(&commit)
            .map_err(|_| "selected commit is not a valid Git SHA".to_string())?
    };
    repository.find_commit(oid).map_err(|_| {
        "selected commit is not available in the registered local repository".to_string()
    })?;
    Ok(oid.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn registered_revisions_are_listed_and_validated() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("repository");
        let sha = {
            let repository = GitRepository::init(&path).unwrap();
            let tree_id = repository.index().unwrap().write_tree().unwrap();
            let tree = repository.find_tree(tree_id).unwrap();
            let signature = git2::Signature::now("CI fixture", "ci@example.invalid").unwrap();
            let oid = repository
                .commit(
                    Some("HEAD"),
                    &signature,
                    &signature,
                    "first commit",
                    &tree,
                    &[],
                )
                .unwrap();
            repository
                .branch("ci-fixture", &repository.find_commit(oid).unwrap(), false)
                .unwrap();
            oid.to_string()
        };
        let pool = crate::persistence::db::create_pool(&format!(
            "sqlite:{}",
            dir.path().join("test.db").display()
        ))
        .await
        .unwrap();
        let state = AppState::new(pool, dir.path().to_path_buf()).await.unwrap();
        repository_repo::create_repository(
            &state.db,
            "fixture",
            "Fixture",
            path.to_str().unwrap(),
            "",
            "main",
        )
        .await
        .unwrap();
        let branches = list_repository_branches(&state, "fixture").await.unwrap();
        assert!(branches
            .iter()
            .any(|branch| branch.name == "ci-fixture" && branch.commit.sha == sha));
        let commits = list_repository_commits(&state, "fixture").await.unwrap();
        assert!(commits
            .iter()
            .any(|commit| commit.sha == sha && commit.summary == "first commit"));
        assert_eq!(
            resolve_ci_revision(&state, "fixture", Some("ci-fixture".into()), None)
                .await
                .unwrap(),
            sha
        );
        assert_eq!(
            resolve_ci_revision(&state, "fixture", None, Some(sha.clone()))
                .await
                .unwrap(),
            sha
        );
        assert!(resolve_ci_revision(&state, "fixture", None, None)
            .await
            .is_err());
        assert!(
            resolve_ci_revision(&state, "fixture", Some("ci-fixture".into()), Some(sha))
                .await
                .is_err()
        );
        assert!(
            resolve_ci_revision(&state, "fixture", None, Some("bad".into()))
                .await
                .is_err()
        );
        assert!(
            resolve_ci_revision(&state, "fixture", Some("missing".into()), None)
                .await
                .is_err()
        );
        assert!(list_repository_branches(&state, "unregistered")
            .await
            .is_err());
    }
}
