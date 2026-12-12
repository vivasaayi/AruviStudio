# Web action audit and desktop retirement decision

This audit uses the desktop routes as the feature inventory and evaluates the
browser, its Rust HTTP backend and the shared MCP operations. The detailed
source comparisons and fixture results are recorded in
[web-parity-audit.md](web-parity-audit.md). The deployed baseline is
`a4016376`. The catalog change in this branch needs its own image acceptance.

| Desktop actions | Web path and evidence | Remaining difference or decision |
| --- | --- | --- |
| Product create, edit, inspect, archive and reset | Products and catalog MCP. The fixtures cover edits, authorization, scope, conflicts and guarded reset. | Archive retains data. Reset can optionally delete delivery work and needs the displayed name. |
| Product search, status/source/tag selection and catalog sorting | Products now filters by text, status, source and tag. Sort includes name, recently updated, progress and work count. Progress and work totals use the same Rust query as desktop and MCP. | List filters stay local to the browser and preserve the selected product and other views. Work totals are read separately and refreshed on demand. |
| Product area, capability, feature and story management | Products tree and Work. Browser and MCP fixtures cover create, update, delete, ordering, stale edits, hierarchy scope, references and child work. | Canonical hierarchy type rules reject kind conversion under the same parent. Legacy repair remains an MCP operation. |
| Portfolio strategy, links and dependency controls | Products portfolio panel and catalog MCP. Tests cover nested strategy, linking, defaults, dependency scope and stale edits. | Strategy and dependencies share a web panel. |
| Product Book view, chapter actions and export | Products preview and Docs HTML, Book HTML, PDF and EPUB export. Browser/MCP suites cover large exports, scope, links and navigation. | Browser downloads replace Finder reveal. Editors open alongside the preview. External EPUB reader and print-layout signoff remains a separate output-quality check. |
| Planner product scope, model, sessions, draft selection, analysis and confirmation | Planner and Planner MCP. Existing checks include real 7B analysis, scoped draft edits, guarded confirmation, trace and review downloads. | Turn results are model dependent. Browser trace and draft controls use web navigation. |
| Planner spoken commands and review | Voice can route to Planner and review before submitting. Browser/MCP fixtures exercise selection and confirmed actions. | Physical audio verification remains open. |
| Backlog list/filter, edit, children, approve/reject, reorder and start | Work and MCP. Browser cases cover bulk decisions, guarded reordering, draft retention, children and workflow readiness. | Filtered reorder is disabled, and the browser bounds a move to its loaded interval. |
| Delivery stages, recovery, gates, test results, artifacts, findings and call ledger | Work and Activity, with Work Items, Workflows and Checkpoints MCP. A real 7B workflow passed browser approvals and Git delivery. | Product test commands run on the server. Live external CLI authentication and execution are deployment-specific. |
| Register, create, attach, default and detach workspaces | Workspaces and repository MCP. The deployed images passed private HTTPS clone, standalone Git folder import and restart checks. | Server paths replace host folder selection. Linked worktrees, tracked symlinks and submodules need an operator-provisioned checkout. Private push needs server Git credentials. |
| Browse, filter, edit, save, inspect Git and use Copilot | Workspaces and repository MCP. Fixtures cover tabs, guarded saves, diffs, downloads, model context and patch review. | Finder reveal becomes browser browsing and download. MCP Copilot returns buffered results. |
| Manage agents, teams, skills, model bindings and stage routing | Agents, Teams, Skills, Models and Routing, with Agent MCP. Browser fixtures cover changes, scoped assignments, bulk bindings and concurrency. | Desktop groups the controls differently. Live third-party model behavior is a separate check. |
| Model and provider setup, discovery, connectivity, credentials and speech models | Models and Voice, with Models and Speech MCP. Simulated provider protocols and real Model Host coding, synthesis and transcription have passing evidence. | Server-side model file provisioning replaces the native picker. Live cloud-provider credentials are needed for live calls. |
| Text chat, tuning, stream cancellation, reset and voice conversations | Chat and Voice, with Models and Speech MCP. Tests cover buffered and streamed replies, cancellation, synthetic capture and real transcription. | Browser voice and output-device selection follow the browser and OS. |
| Browse model calls, filter, page, inspect summaries and snapshots | Activity and Models MCP. Tests cover paging, selecting calls and rendering details. | Filtering concerns loaded pages. |
| CI health, targets, revisions, queue/cancel/retry, logs, verify and retrieve artifacts | CI and CI MCP. Browser fixtures and a disposable real Aruvici service passed socket reads, artifact integrity and guarded retry. | Browser verified download replaces Finder reveal. A deployed Aruvici connection and live product pipeline still need acceptance. |
| Catalog settings, bridge bind/tokens, database and workflow settings | Routing, Activity and Voice, with Settings MCP. Fixtures cover stale edits, token changes, restart and database override. | Docker host and global maximum retries are desktop settings without an active runtime consumer. They do not need a replacement control unless the execution behavior is added. |
| Twilio setup, planner contact, outbound WhatsApp and voice calls | Routing and Channels MCP. Simulated and policy-blocked cases passed. | Live delivery needs configured Twilio credentials and a test recipient. |

## Retirement blockers

- **Promote the catalog parity fix.** It needs clean ARM64 and AMD64 checks and
  acceptance in integration and staging. The onboarding revision is already
  deployed in both environments.
- **Rehearse the actual cutover.** Synthetic legacy database migrations and
  isolated imports have passed. An approved backup of the real desktop data
  still needs rehearsal for database upgrade, registered path remapping,
  repository credentials, and rollback before switching users.
- **Validate required live integrations.** The Mac lists no microphone input.
  Physical browser recording and audible playback need an available device.
  A deployed Aruvici endpoint and approved project pipeline still need a live
  run. Cloud model, Twilio and external coding CLI checks need configured
  credentials and services if those paths are required for the cutover.
- **Resolve or accept the recorded security findings.** The Studio lockfile
  still has RustSec findings documented in [model-client-goal.md](model-client-goal.md).
  The security review must record the disposition before release acceptance.

Finder reveal, native file pickers and macOS voice names have web workflows
through downloads, server workspaces and browser device controls. The folder
import limitations need an operator migration path for affected projects. The
iOS companion lifecycle issue applies if mobile companion retirement or release
is in scope. Desktop code removal follows acceptance of these cutover gates.
