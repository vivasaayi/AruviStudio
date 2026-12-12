# Web-first desktop retirement checklist

The target is a web application and MCP service backed by the shared Rust
server. Native-window testing is no longer a prerequisite in itself; the
desktop remains a reference for identifying user-facing behavior until web
coverage and a migration path are established. Browser-specific presentation,
device APIs and server-side paths will differ from native macOS behavior.
Do not remove desktop code or declare complete parity based only on a route,
an MCP tool name, or a passing navigation test.

The current action map and cutover blockers are in [web-action-signoff.md](web-action-signoff.md).
The detailed action comparison and its historical fixture evidence are in
[web-parity-audit.md](web-parity-audit.md); the model and deployment checkpoints
are in [model-client-goal.md](model-client-goal.md). The headless dependency
guard currently confirms that the server graph excludes Tauri. This establishes
runtime independence, not feature completeness.

## Web validation — 2026-12-11

An isolated temporary database and workspace ran the Mac integration image
`sha256:b089f1f2da234303c937d568870cd3e0f32fa0bb557578e66a1611e40fb7636b`
with the browser/MCP remote suite: 91 passed and four were skipped. The skips
were the opt-in large Product Book fixture, token-rotation fixture, and two
Planner confirmation cases requiring their dedicated workflow setup. The PDF
outage check also passed. This was the exact image in a disposable container,
not a mutation of the integration database. A subsequent dedicated fixture
passed both Planner confirmation cases through browser and MCP; the other two
opt-in cases were not run in this check.

A separate isolated workflow/provider browser suite passed all 73 selected
tests using simulated services. Explicit test arguments caused its optional
full-workflow delivery postchecks to be skipped; this result does not claim
those postchecks ran.

A second disposable container using that image and the local
`qwen25-coder-7b-q4` Model Host completed a real coding workflow: browser plan
and test approvals, generated JavaScript, syntax and behavioral assertions,
and delivery of the verified file to a disposable bare Git remote. This is one
real-model sample, not a guarantee for other prompts, models or providers.

## Onboarding deployment and validation — 2026-12-11

[PR #37](https://github.com/vivasaayi/AruviStudio/pull/37) merged as
`a4016376a94ae2e1e3810c9c1688a26fc9a4f085`. Both Linux branch-image jobs,
the two PR checks, and both Linux jobs for the merged revision passed.
The initial branch build exposed duplicate form labels during browser
acceptance. Distinct labels fixed the ambiguity.

Mac integration runs ARM64 image
`sha256:15a514c9379069543151dc96da83c0f977214a3d8603f3407c197fe1e931735f`.
VPS staging runs AMD64 image
`sha256:c5b666e2c6661af053836981ec579687710e49fd421b3ac0324d86cf43656fd8`.
The archives, source labels, platforms, OCI blob checksums and imported layer
identities were verified. The AMD64 archive was checked again after transfer.
Both environments have checked predeployment SQLite backups and previous
images retained for rollback.

On both hosts, a disposable copy of the exact deployed image passed a
private HTTPS clone against an authenticated Git server, wrong-token cleanup,
and a local Git import with staged, unstaged and untracked changes. The
imported files and workspace records survived restart and were available
through MCP. A separate import against each live deployment preserved the
same Git states and passed MCP readback. The synthetic fixture workspaces
were then removed. The live browser showed both onboarding forms and all
13 sections at 390 and 1280 pixels with no document overflow or page errors.

The live services passed product, mobile and MCP authorization, origin,
PDF and persistence checks after restart. Real MCP model requests passed
on each deployment with `qwen-05b-comparison` in integration and
`qwen25-coder-7b-q4` in staging. A separate test against a disposable real
Aruvici service verified CI reads, artifact integrity, browser downloads, and
guarded retry. The worker was locked for that test.

The exact integration image also completed a disposable MCP product-to-delivery
workflow with the real local 7B model. Browser plan and test approvals passed,
the generated file passed syntax and behavioral assertions, and the verified
file reached a disposable Git remote. The deployed integration browser
recorded synthetic Piper audio and transcribed it through real Model Host
Whisper with zero errors in the nine-word fixture. The Mac reported no
microphone input. Physical recording and audible playback remain unverified.

## Catalog deployment and rollback rehearsal — 2026-12-12

[PR #39](https://github.com/vivasaayi/AruviStudio/pull/39) merged as
`094c5a592ba8da7f6900272f895040fd874432ae` after both Linux acceptance jobs
and both PR checks passed. The merged application CI and the ARM64/AMD64
image run `48933952970` passed. Both archives, source labels and OCI blobs
were verified. The AMD64 artifact was rechecked on the VPS.

Mac integration runs image
`sha256:9920d5c68ff1db3b1bcac6e2f68e048a93630e682b20f639e51743cd588c6680`.
VPS staging runs image
`sha256:fe5552cc1d5ae05616f0f012779bfd15e1426119f915d4b3f16955c899a35f0b`.
Both have checked SQLite backups and retained rollback tags. The live services
passed product and PDF checks, mobile and MCP authorization, origin protection,
and persistence after restart. The browser covered 13 sections at phone and
desktop widths, plus the new catalog filters, sorting and authenticated work
totals. Private HTTPS clone and dirty Git folder import passed on disposable
copies of the exact deployed images.

The migration rehearsal used disposable data. A synthetic schema-42 snapshot
upgraded to schema 53 on the exact integration image and preserved the
recorded product, area, capability, work and model identities. The SQLite
integrity and foreign-key checks passed. The original backup was restored
byte for byte before the preceding integration image started and opened the
data through authenticated browser API and MCP. A separate synthetic
schema-53 test verified a repository mount and path remap through MCP and
restored the original snapshot on rollback. These rehearsals ran with
networking disabled. The real desktop database or approved backup is still
needed for the actual cutover rehearsal, including its repository and artifact
paths and credential needs.

## Current feature map

| Desktop capability | Web / Rust / MCP status | Open issue |
| --- | --- | --- |
| Product catalog, hierarchy and Product Book | Browser forms and exports use Rust services also exposed through catalog MCP; the isolated suite exercised creation, editing, ordering and conflicts. | Complete action-level and export/reader coverage. |
| Planner and design drafts | Browser and MCP use server-side sessions, draft operations and confirmation. | Validate all desktop actions and failure cases; live-model output remains variable. |
| Work items and delivery | Browser and MCP provide work, approvals, workflow review and delivery. A real local-model sample passed both browser gates. | Broaden real-world workflow and recovery coverage. |
| Workspace and IDE | Browser and MCP use server repositories, file operations, Git views and Copilot. | Both onboarding paths are deployed. Linked worktrees, tracked symlinks and submodules are outside the supported folder-import format. |
| Models, chat and speech | Provider setup, local-host access, chat and speech have browser and MCP paths backed by Rust. | Physical browser audio and live external-provider behavior need validation. |
| Agents, teams, skills and routing | Browser management and MCP actions are available. | Complete field and execution parity; live outbound channels are unverified. |
| CI and artifacts | Browser and MCP can inspect CI and retrieve verified artifacts. | A deployed Aruvici service and real staged product pipeline remain unverified. |
| Native platform controls | Browser downloads and device APIs cover some use cases. | Finder reveal, desktop folder picking and local OS voice choices are not direct equivalents. |

## Retirement gates

- [ ] For each desktop action, establish its browser workflow, shared Rust
  operation and, where relevant, MCP equivalent. Record missing behavior and
  intentional differences, then test success, errors, authorization and
  persistence for each consequential workflow.
- [x] Deploy and validate private HTTPS clone and standalone local Git folder
  import on the accepted images. The onboarding runbook describes the
  supported inputs and how to attach an imported workspace.
- [ ] Validate browser Planner, product management, Product Book, work and
  delivery, workspace editing, model setup, chat, voice, agents, settings and CI
  using representative real journeys and failure cases, beyond route smoke
  tests. Validate browser microphone and playback on supported devices when
  available, and live external providers where configured.
- [x] Validate the Model Host and MCP product-to-delivery cycle, including a
  real coding model and browser review gates; retain isolated simulated-provider
  tests for unavailable services and failure paths.
- [ ] Verify data migration, backup, rollback, authentication, origin protection,
  deployment and restart persistence for the accepted web revision. Complete
  dependency/security review and document residual findings.
- [ ] Recheck integration and staging on the accepted revision and resolve or
  explicitly accept remaining platform differences before removing desktop
  code or preparing a release.

The desktop Docker-host and maximum-retry settings are saved but do not control
execution in the current backend. They must not be counted as working web
features merely because the desktop form exists. Native Finder reveal has no
direct server-side equivalent; browser file browsing and downloads address some,
but not all, of that workflow.
