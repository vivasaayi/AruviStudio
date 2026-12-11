# Web repository onboarding: implementation checkpoint

The web server currently registers an existing Git worktree on its own filesystem
or creates an empty workspace. The worktree, integration and staging Compose
stacks each mount a persistent `repositories` volume at `/repositories`; they
do not mount the Mac's home directory or its Git credentials. A browser path is
not a server path. Existing desktop database paths must not be assumed valid in
the container.

Two distinct onboarding operations are needed for the complete migration:

1. **Remote repository:** clone a user-selected remote into a new directory in
   the persistent server workspace and register it. Private remotes require a
   deliberately configured server-side authentication mechanism; the existing
   `auth_profile` database field is not evidence that one is implemented.
2. **Local working tree:** import or attach the actual existing tree when it has
   uncommitted or untracked changes. Cloning the remote alone loses those changes.
   Git worktrees may have a `.git` file pointing outside the selected directory,
   and submodules, symlinks, large files and ignored files need explicit behavior.

Implementation must use an isolated destination, never overwrite an existing
workspace, and record enough state to recover from an interrupted transfer or a
database registration failure. Network authentication secrets must not appear in
URLs, logs or ordinary repository records. An archive or directory importer must
bound compressed and expanded sizes and file count, reject traversal and unsafe
links, and avoid executing imported hooks or configuration. It must tell the
user which files and Git state will be included and preserve the intended data
without silently claiming an incomplete import succeeded. Remote operations need
bounded execution, explicit network and credential policy, and sanitized errors.

Acceptance should create a disposable source repository with staged, unstaged,
untracked and ignored files; exercise the supported transfer in a browser;
register and attach it to a product; inspect and edit a file; and verify Git
state and persistence after a container restart. Separate checks should cover
private authentication, failed transfers, unauthorized requests, collisions,
unsafe paths and links, oversized inputs and cleanup. Integration and staging
must use their own repositories volumes and must not change production data.

The implementation adds both operations under Workspaces and shares the
existing Rust workspace registry. A fresh standalone repository receives the
selected Git metadata during folder import. Read-only clone credentials are
used only during transfer. See [the server runbook](headless-server.md) for
supported inputs and private push setup.

## Transfer probe — 2026-12-11

An isolated source repository contained one file with both staged and unstaged
changes and one untracked file. Copying its contents, including `.git`, into a
disposable Docker named volume and assigning them to the container's `aruvi`
user retained the same Git porcelain status. The disposable container and
volume were removed. This was an operator-side copy, not a browser upload; it
did not cover linked worktrees, ignored files, submodules, symlinks, auth,
registration, restart persistence or failure recovery. In a separate probe,
`docker cp` reported success to a tmpfs mount but the copied files were not
visible inside the running container. An importer must verify its actual target.

## Browser acceptance

A disposable headless Studio instance and an HTTPS Git fixture that requires
authentication passed private clone and failed-credential cleanup. Chrome
imported a folder with staged, unstaged, untracked and ignored files. Git
status and staged contents matched the source, and the original hook was
excluded. The browser attached the imported repository to a product and
saved an edit, and MCP read the updated file. Both records and workspace
files were available after a server restart. To repeat this check with a
built headless server and installed Playwright browser, run
`node scripts/test-web-workspace-onboarding.mjs /path/to/aruvi-studio-server`.
Hosted Linux images, deployed private Git and the remaining web retirement
gates are tracked separately.
