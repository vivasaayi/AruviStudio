# Web and MCP parity audit

The current goal is web-first retirement of the desktop application. See the
[retirement checklist](web-retirement-checklist.md) for the acceptance gates,
server-workspace migration gap and current priority. The desktop is a feature
reference; further native-window testing is not a gate on its own.

Desktop backlog drag ordering now calls the same guarded contiguous-interval
operation as web and MCP, using the page's absolute offset and displayed sort
values. Status or hierarchy filters disable drag, and stale orders return an
error and refresh rather than applying a partial legacy reorder. Mock-runtime
browser tests cover a stale response, filtering and second-page offset. Native
desktop-feature tests verify the IPC argument names, successful movement, stale
retry rejection and isolation of another product; deployment validation remains
open. The legacy MCP/IPC reorder action remains available for compatibility;
it rejects empty, duplicate, missing and cross-product IDs atomically, but has
no displayed-order snapshot and therefore cannot detect stale same-product input.

Changing example-catalog visibility or repairing examples now retains unsaved
product, hierarchy and reference forms instead of automatically refreshing them.
A disposable browser fixture checked an existing hierarchy draft for both actions,
an edit made while the setting update was pending, and separate product and
reference drafts. The setting still takes
effect; refresh the product view after saving the draft. This is source-served
browser coverage, not native-window or deployed-image acceptance.

Planner voice matching recognizes canonically equivalent Unicode names and
rejects ambiguous existing or staged names. A disposable native-server browser
and MCP fixture checked decomposed accents and duplicate rejection. This is a
specific text-transcript scenario; physical microphone and native-window
behavior remain unverified.

The new product-area form retains newer input when a save completes, warns on
reload or product-scope changes, and ignores a late response after switching
away and back. A disposable browser/MCP fixture verified these cases and
product creation while a new area draft changes; the full isolated web/MCP
browser suite passed 83 tests with two skipped after the archive and unavailable
product follow-up. Both clean images passed, and exact-image browser fixtures
rechecked creation and archive races and Book preview on the deployed worktree.
The deployed image also passed a disposable real Aruvici-candidate relay and
build fixture, including browser cancellation, retry and artifact verification;
the deployed CI service itself remains unverified.

On 2026-12-08, a current native backend and development frontend used a copied
fixture to open and save a Book area and capability. This exposed a stale open
chapter after capability edits; product-scoped chapter query invalidation now
updates it, and a native recheck showed the changed name immediately. Browser
fixtures also cover delayed loading, explicit refresh and retry. This is one
desktop workflow, not full native/web parity; see the latest checkpoint in
`model-client-goal.md` for the remaining deployment checks.

**Current evidence:** The later checkpoints in [model-client-goal.md](model-client-goal.md)
supersede the historical results in this document. They include real Model Host
browser coding and speech generation, a browser repository-analysis flow with MCP
confirmation, an MCP speech generation/transcription round trip, and a two-server
planner concurrency fixture. These are specific scenarios, not proof of full parity.
Physical desktop interaction and audio devices, live third-party providers, and a
real Aruvici connection remain unverified.

The current worktree deployment has passed authenticated mobile/MCP and PDF
restart checks, phone and desktop layout, published-port MCP origin checks,
real local coding, and synthetic speech and browser voice. On the development
branch, the web work-item Planner shortcut and MCP can stage an existing item
by ID, update it after confirmation, and preserve a parent-child hierarchy.
Native and packaged browser/MCP and real Model Host fixtures passed; the newer
work-item changes are deployed to the Mac worktree, not staging. Desktop Product Book shortcuts now use the same ID binding in mocked-Tauri
browser tests. Explicit voice selection of an existing catalog node has native
browser/MCP transcript coverage; native-window and physical audio validation remain. This is not a
claim that desktop-to-web parity or staging acceptance is complete.

The previously generated macOS bundle lacked the microphone purpose string
required for microphone access. The new `src-tauri/Info.plist` supplies it, and
an isolated unsigned debug bundle was checked for the merged value. The hardened
runtime's audio-input entitlement is also configured and was verified in a
separate ad-hoc-signed debug bundle. A physical permission prompt and microphone
capture still need native-window validation.

An isolated startup fixture reconstructed a populated migration-42 database and
verified product hierarchy, story, model and agent binding through the current
native and Linux servers across restart. The browser product API rejected
unauthenticated access and returned the preserved product with a token. This is
synthetic historical data and does not establish all desktop database upgrades.

A disposable real-model coding workflow now also links an enabled and a disabled
skill to the coding agent through MCP. Its recorded coding requests included the
enabled instruction but not the disabled one, and the generated file followed
the enabled instruction before browser review and delivery. This is one model
sample and does not establish team-skill or general instruction-following behavior.

Manual browser recording now discards unfinished audio on navigation or page
hide and closes a late microphone permission result; a disposable native-server
browser fixture verified the navigation case. Hardware capture remains unverified.
Manual recording also resumes a suspended audio context and closes it and the
microphone when navigation interrupts that resume. Simulated browser coverage
passed on disposable native and Linux servers, and the deployed branch recorded
synthetic audio and transcribed it through the real local Model Host. Physical
microphone behavior remains unverified.
Desktop Planner, Direct Chat and Voice Chat now cancel pending microphone
startup when stopped or unmounted; delayed permission and audio-resume cases
were checked in mocked-Tauri browser tests. Continuous browser voice also
reports a context that remains suspended and releases an interrupted capture;
its simulated-device checks passed against native and Linux servers. The updated
branch also passed manual and continuous browser voice with synthetic audio and
the real local Model Host. These results do not establish physical-device or
native-window behavior.
Desktop Planner now allows its own completed transcription to proceed while
blocking competing planner actions. A mocked-Tauri test verified normal
automatic submission and that a late transcription after navigation does not
create a planner turn; the prior lifecycle sent the late turn when automatic
submission was enabled. Actual hardware remains unverified.
Continuous voice now accepts a short detected buffer, including a simulated
200 ms answer, and discards simulated silence. Its RMS threshold can also detect
noise; physical capture and broader noise handling remain unverified.

Stage review now includes an optional connected diagram and focused-stage view;
a disposable native-server browser fixture checked its connections, selection,
focus and mobile containment. Its explanatory topology is shared with desktop
through one repository resource; full native-window comparison remains open.

Desktop IDE buffers now capture their workspace root and file content through
Rust. Guarded saves reject a changed root or content; reviewed patches carry the
captured root through preview, open-file alias checks and application. SQLite
locking coordinates workspace changes between cooperating Studio processes.
Older IPC commands remain compatible and do not require the new guards. External
filesystem writers can still race the content check, and physical native-window
acceptance remains open.

**Earlier revalidation:** Docker capacity was increased and the worktree database
passed a read-only SQLite `quick_check`. The current worktree image built and started
successfully. The Rust library suite passed 145 tests with one live-provider test
ignored; the frontend suite passed 90 tests. The deployed-browser smoke test, 16
remote UI tests, simulated CI test and 17 isolated workflow tests passed, including
the previously failing hierarchy deletion cases. Real providers, real CI integration
and complete desktop feature parity remain unverified. Historical notes below
describe results and limitations at the time they were recorded.

Browser-origin MCP requests previously failed because the server compared the
browser's published port to the container's internal port. It now compares Origin
with the request Host and still restricts allowed hostnames and requires the MCP
token. A host-Chrome test sent an authenticated MCP ping through the dynamically
published port and verified that missing credentials, another port, and a null
origin are rejected. The same test verifies that an untrusted host and duplicate
Origin headers are rejected. Reverse-proxy deployments and public hostnames require separate
configuration and validation; forwarded host headers are not trusted by this check.
Explicit `ARUVI_MCP_ALLOWED_ORIGINS` entries now support exact public origins
when a proxy preserves Host, and require an MCP token even on localhost. A
disposable fixture tested matching and rejected proxy headers; the actual VPS
proxy remains unvalidated. See [the deployment guide](headless-server.md).

On the dedicated `codex/aruvi-web-docker` branch, the worktree image rebuilt and the
deployed smoke, 17 remote UI, simulated CI and 17 isolated workflow tests passed.
The remote UI tests include a delayed simulated planner response to check that scope
and draft selection remain locked during a turn. Host Chrome also checked all 13
sections at phone and desktop widths, and 14 mocked Tauri browser tests passed.

The later multi-process planner checkpoint in `model-client-goal.md` supersedes
older concurrency notes below: cooperating Unix Studio processes sharing a
SQLite database now use a per-session advisory lock and reload persisted state.
The fixture covers two Linux containers; Windows and mixed old/new versions are
not covered.

This is a working inventory, not a claim of tested parity. The desktop routes in
`src/App.tsx` are the baseline. The web UI is `src-tauri/src/services/remote_app.html`;
MCP handlers are under `src-tauri/src/mcp/tools`. An MCP action being present does
not establish that all desktop behavior is available or works in a container.

The desktop IDE can use Copilot without an open file; the browser now supports a
separate general conversation as well. A disposable native-server/browser fixture
verified buffered and streamed simulated-provider replies and switching between
general and file conversations. With a workspace selected, both can request a
patch without an open file. The browser fixture also checks streamed and buffered
proposals, stale review rejection, and application with an open file; the
provider is simulated and multi-file application can partially succeed.

The browser workspace tree can download a saved server file, including binary
files up to 8 MiB; the separate open-copy action includes unsaved editor edits.
MCP exposes `aruvi_repositories` / `read_repository_binary` and
`repositories.files.read_binary`, returning base64 bytes. The browser supplies
the displayed workspace root, and MCP callers may do the same; a SQLite write
lock coordinates that check with workspace updates by cooperating processes.
Unix reads use descriptor-relative no-follow opens and reject hard links and
non-regular files. Non-Unix reads use a canonical-path check with weaker race
protection. External writers may modify file contents while a download is read;
it is not an immutable snapshot. Native disposable server/browser and MCP tests
covered a binary download, both MCP names, authorization, stale root and the
8 MiB boundary; a Rust test covered traversal, links and oversized files. The
Linux candidate browser suite verified the same full-size download, filtering,
authorization and over-limit rejection. Physical desktop acceptance remains open.

The desktop IDE supports ⌘/Ctrl+S. The browser file editor now supports the
same shortcut while the editor is focused, using its existing conflict-checked
save operation. A disposable browser fixture saved a file with the shortcut
and read it back through MCP. The container also offers an opt-in Monaco code
editor, with the plain text editor as a fallback. Browser checks cover JavaScript
language detection, per-file edits and undo, guarded saves and read-only files;
native dialogs and full IDE behavior remain open. The image serves the editor
assets from its own filesystem; separately run native servers require explicit
asset configuration and packaged-native delivery is unverified.
An isolated browser test also sends an unsaved Monaco buffer to a simulated
Copilot provider and confirms through MCP that the saved file is unchanged.
A disposable Studio fixture additionally used the real local
`qwen25-coder-7b-q4` model to discuss an unsaved Monaco buffer, confirmed the
saved file was unchanged, then reviewed and applied a model-proposed patch.
That is one successful scenario, not a general model reliability guarantee.
Browser Copilot can now select an enabled registered model independently of the
Connection model, or explicitly use the Connection model. The choice lasts for
the page session; refresh retrieves current models and retains an unavailable
selection without silently falling back. A disposable browser test exercised
independent routing, disabling and re-enabling a selected model with a simulated
provider. Live-provider behavior and full IDE parity remain open. Browser and MCP can also request patch proposals with an unsaved buffer. A
simulated-provider native browser fixture confirmed unsaved text reaches the
model without being saved, rejects a patch that only matches unsaved lines,
blocks application to a dirty target, and applies an unrelated patch while
preserving the buffer. Saved-file hashes and workspace guards remain in force;
a disposable MCP fixture also received a valid proposal using unsaved context
from the real local `qwen25-coder-7b-q4` model without changing the saved file.
A headless browser also received an unsaved-context patch from that model and
verified both the editor buffer and saved file remained intact. This is one
model scenario; packaged-image validation remains open.

### Audit findings before merge

Workflow readiness now uses a shared backend advisory report for desktop,
browser and MCP. It calls the workflow engine's team, stage-agent and model
selection functions, including shared-model fallback. Workspace absence is a
warning for later stages; existing runs are reported as possible resumes rather
than evaluated as new runs. A database-backed fixture checked team precedence,
team-first routing, shared fallback, unavailable providers and an active run,
and compared authenticated HTTP with MCP. Desktop browser interaction passed with mocked IPC, and a disposable native
server and browser passed readiness display, refresh, HTTP authentication and
MCP agreement. Clean ARM64/AMD64 image fixtures passed for `ac33ea6`; a later
deployed worktree browser checked HTTP/MCP equality, refresh and the Start gate.
See the suggested-steps and previous-worktree checkpoints in
`model-client-goal.md` for the revisions and scope. Reads are not an atomic snapshot; the report does not test
provider reachability, credentials, filesystem access, team capacity or later
stages and does not guarantee execution will succeed. Desktop and browser disable Start for reported blockers or an unavailable report
and refresh periodically; a disposable native-server/browser test covered
blockers, refresh, failure and recovery. Approve-and-start and other callers
still rely on backend validation.

When no workspace resolves, browser Work detail now offers workspace creation
for the selected item, matching desktop's direct action. Shared creation
atomically commits database changes, rejects active affected work, and accepts an
optional optimistic snapshot through MCP; the browser supplies one. Focused
native browser/MCP and database tests passed. On 2026-12-04, a disposable
container fixture using the deployed `cca80c6` image passed browser/MCP workspace
creation and rejection of a concurrently attached default. Slow filesystem initialization
holds a database write reservation, and a failed initialization may leave its
new folder for inspection.

The browser Work detail now shows the workspace actually resolved for the
selected item, including its name, server path, effective branch and whether a
remote is configured. The authenticated delivery endpoint uses the same
repository resolver as desktop and MCP and returns a reduced summary without
the remote URL or auth profile. An isolated browser/MCP fixture checked an
inherited workspace, an explicit override, a conflicting MCP change and return
to the inherited workspace. The delivery response combines separate database
reads, so it is not a consistent snapshot during concurrent workspace changes;
refresh before acting. See the goal checkpoint for validation and deployment.

Desktop's suggested work-item execution steps are now returned by the shared
Rust readiness report and displayed in the browser and desktop as general
guidance; MCP receives the same list. Setup, story and task variants and
HTTP/MCP equality have focused test coverage, and clean-image browser fixtures
passed. The suggestions are not a guarantee of actual workflow stages.

Work detail now lists direct child work on demand in pages of 50, navigates to
children or their parent, and can select a work item as the parent for a new
draft. The list also shows each child's priority, complexity and description,
and offers direct edit and guarded delete actions; the goal checkpoint records
the current validation status. This supplies a
browser equivalent to the desktop story's task list;
it does not yet establish complete story-screen parity. The goal checkpoint
records validation and pagination limits.

#### Story detail action comparison — 2026-12-05

The desktop `ProductManagementStoryDetailPane` presents the selected story's
status, type, priority, complexity, problem, description, acceptance criteria
and constraints, plus edit/open controls and a task list. The browser Work
detail shows those fields and supports editing the selected item. Its child
work card opens a child, opens its parent, selects the item as the parent of
new work, and offers child edit and confirmed deletion. MCP exposes work-item
reads and edits, `create_task`, and work-item deletion. Browser creation uses
the general work form and child list loading is explicit and paginated, while
the desktop pane shows its supplied task list directly.

The `browser places work in hierarchy and under a parent` fixture exercises
browser creation, parent and child navigation, editing, cancellation and
stale-guarded deletion, with MCP changes and readback. `browser pages a
story's child work` loads 101 children over three pages. These checks establish
the covered actions in the browser/API/MCP fixture on clean ARM64 image
`a0bbb617088fb896cebb572cf035f399c455b113`, not native-window behavior,
equivalence of every failure mode, or a consistent snapshot across page loads.

Selected work-item details also show type, priority and complexity. The Work
view can filter top-level work directly attached to an area or capability;
the product tree also links directly to that filtered view. MCP supports the
same top-level query. The goal checkpoint records validation
status and pagination limits.

The desktop product overview opens Planner with a prepared prompt for improving
a product, area, capability or work item, adding hierarchy children, or adding
stories. Browser product, tree and work views now prepare corresponding requests
with the product selected, and ask before replacing an unsent Planner draft.
They clear the unrelated selected Planner draft node; the hierarchy context is
included in the prompt. An unavailable product requires an explicit new scope.
Browser hierarchy shortcuts now stage the selected area or capability by its
catalog ID and snapshot before preparing a prompt. MCP and a desktop command
can stage the same context. Confirming a bound design updates those nodes in
place and rejects stale snapshots; unbound proposed nodes are still created.
Browser and desktop shortcuts now stage existing product, hierarchy and work
items by ID. Representative real-model updates and child creation passed after
confirmation; see the goal checkpoint for scope and deployment evidence. The
desktop shortcut has automated coverage but still needs native-window validation,
and broader real-model acceptance remains open.

Refreshing the backlog retains an off-page selection after checking its product
and status against the server. The goal checkpoint records the current test and
deployment status for this behavior.

Browser hierarchy creation now supports the desktop's product-area description
and capability/feature description, acceptance criteria and technical notes.
The server forwards them to the catalog service; older clients can omit them.
A disposable browser verified creation and MCP reads at phone and desktop
widths. A later change moves the browser's scope checks into its write
transaction; see the goal checkpoint for validation and limits.

The browser product tree now offers move-up and move-down controls for product
areas and for capability or feature siblings. Its authenticated reorder call
checks the complete displayed order and product scope, then updates the group
atomically; the guarded MCP actions provide the same operation. For sibling
groups above 1,000, the browser and MCP use a bounded adjacent-move request:
the server verifies the expected neighbor under a write lock and renumbers the
scoped group atomically. Changes elsewhere in the group are permitted when the
two items remain adjacent; unlike the smaller-group operation, this does not
compare the complete displayed order. A native-server browser test moved an
item in a 1,001-area group and rejected a stale request after an MCP move; a
backend fixture covered scope, rollback, concurrent moves, tied positions and
nested features. Older desktop and MCP reorder actions retain their previous
last-write behavior. Clean-image and deployed validation of this change remain
open; see the goal checkpoint.

Web work-item review now displays the same scoped findings available to desktop
and MCP, including severity, category, status and blocking state. A disposable
native server checked nonempty task isolation, authorization and MCP agreement;
native and clean-image browser fixtures checked safe rendering of untrusted
text. The worktree database contained no findings at acceptance. The list is
unbounded and delivery sections are not read as a single snapshot; the goal
checkpoint records the remaining validation limits.

The current browser source displays approval history from the authenticated
delivery endpoint. A disposable browser verified persisted approval and
rejection records and rendered untrusted notes as text. Clean-image and
deployed checks remain pending; delivery data is not a single snapshot.
The current Rust source also records manual plan and test-review gate decisions
atomically with their workflow transitions; previously those decisions appeared
only in stage history. Existing historical decisions are not backfilled. See
the goal checkpoint for focused tests and outstanding image validation.

Browser work creation now lists child work items as possible parents, matching
the backend and MCP's support for deeper nesting. A disposable native fixture
and ARM64/AMD64 clean-image browser suites created a nested child and verified
its inherited scope and MCP export. Parent labels mark child items but do not
show full ancestry; paged results are not a stable snapshot. The goal checkpoint
records the branch validation and remaining acceptance gaps.

Work now offers the desktop's stuck-run recovery action. Browser, desktop and
MCP record an operator failure and history atomically; the browser and MCP can
reject a changed stage or status. Legacy partially recorded failures can be
reconciled. The browser warns that the override does not stop an executor or
undo external effects. Disposable browser and MCP fixtures cover the action,
and hosted and branch validation are recorded in the goal checkpoint. A stage
and status are not a unique revision, and physical desktop acceptance remains
open.

Shared agent workspace writes now reject symlinked path components and existing
hard-linked destinations on Unix before modifying a file; tool-loop and legacy
agent writes use the same guard. Native Rust regression coverage and hosted
Linux workflow checks passed. The checked-path fallback on non-Unix and races
with external filesystem writers have weaker guarantees; this is not an agent
sandbox. The goal checkpoint records the worktree deployment and test limits.

MCP reviewed-patch reads, previews and application can now bind to the
captured workspace root. First-class preview and reviewed application require
that root; legacy actions remain compatible without it. Hosted clean-image and
disposable branch fixtures verified stale-root and stale-content rejection and
successful application. The lock coordinates Studio processes, while external
filesystem writers can still race. See the goal checkpoint for deployment and
test evidence.

The branch now exposes desktop work-item scope summaries and the complete
repository attachment inventory through MCP. Hosted and disposable local
fixtures verified discovery, filtering and nonempty attachments; the live
branch also checked a scoped summary and compared the two MCP naming styles.
See the goal checkpoint for limits and deployment evidence.

The current source adds MCP direct capability lookup, product-wide capability
listing and product-tree summary actions corresponding to the desktop Rust
queries. Definitions, dispatch and HTTP discovery passed hosted checks, and the
new actions passed a disposable hierarchy check on the branch deployment; see
the current goal checkpoint for details.

#### CI artifact delivery and service dependency

The desktop CI run panel can reveal a verified artifact in Finder. The browser
now downloads artifacts using authenticated bounded chunks and checks the
complete SHA-256 before offering the file. Its standard download requires a
secure browser context (HTTPS or localhost) and buffers at most 256 MiB. A
separate streaming save uses the File System Access API where supported and
commits the selected file only after incremental SHA-256 verification. It
vendors MIT-licensed js-sha256 1.1.0 with its license in `services/vendor`.
MCP exposes `artifact_metadata`
and `artifact_chunk` as well as `artifact_readiness`; the metadata may include
the service's server-side path. The Aruvici checkout's private socket protocol provides
`artifact` metadata and bounded `artifact_chunk` reads by numeric ID; the newer
protocol adds a larger base64 chunk operation. Studio's CI relay permits these
methods. The
receiver must check offsets, size and SHA-256 across the completed download;
readiness alone does not protect against a file changing during transfer.
An isolated native Studio and Aruvici protocol-branch fixture reconstructed a
76,800-byte binary through MCP in multiple chunks, checked its digest and size,
and rejected a negative offset. Chrome downloaded the same artifact from the
native Studio server and rejected a modified file; unauthenticated chunk access
was rejected. The streaming path passed the same multichunk check using a
simulated save picker and aborted the write after a digest mismatch. A synthetic
268,435,457-byte browser test also completed in 4,097 writes, with both chunk
responses and the save picker simulated. An actual picker and a large artifact
from a deployed CI service remain untested. A real 268,435,457-byte file in a
disposable native debug-service fixture did not finish within five minutes;
after buffering and socket-mode fixes and an optional 512 KiB base64 protocol,
the same-sized file streamed through the native debug service in 513 writes and
passed its digest check. The picker was simulated and staging remains untested.
An expanded disposable fixture also streamed that real file through Docker
Studio and the host relay. One run passed, but two earlier runs stopped safely
with a transient relay connection failure. Studio now makes bounded retries
before any request bytes are sent; its rebuilt native server passed the large
relay transfer. The clean `51ca5189` ARM64 image subsequently passed the real
large-file transfer through Docker and the relay; the same application code is
now deployed in the worktree. The intermittent networking cause remains unknown.

The `promotion_readiness` operation used by Studio was merged into Aruvici
`main` in [#1](https://github.com/vivasaayi/aruvici/pull/1). Its full locked
Rust suite passed on macOS on 2026-12-10, including eleven CI API tests and the
private-socket service test. A simulated CI service or the presence of a socket
does not establish compatibility with an actually deployed Aruvici version;
service connectivity and staging CI parity remain unverified.

#### IDE action comparison — 2026-12-04

This source comparison covers `IDEPage`, its Copilot panel and the browser
workspace controls. Automated fixtures exercise the scenarios cited below; it
is not native-window acceptance or proof that all editor behavior is identical.

| Desktop IDE action | Browser and MCP equivalent | Remaining distinction or evidence |
| --- | --- | --- |
| Select product and an attached workspace; create one or attach a folder | Workspace registration, attachment and creation controls; `aruvi_repositories` registration, attachment, resolution and creation actions | Browser and MCP paths are on the server, and the desktop folder picker has no browser equivalent. A browser/MCP fixture checks creation and competing attachment rejection. |
| Reveal the selected workspace in Finder | No browser or MCP Finder action | Finder belongs to the desktop machine. Browser users can browse or download server files; this does not reveal the server folder in a local file manager. |
| Refresh and filter the workspace tree; expand folders and open files | Workspace tree and filter; MCP `list_repository_tree` and file reads | Browser/MCP workspace fixture covers file reads and guarded writes. Tree and local filesystem behavior depend on the server's mounted workspace. |
| Edit multiple files, switch and close tabs, save with the button or keyboard | Browser plain-text editor and optional Monaco editor, in-memory tabs and guarded save; MCP file read/write accepts an optional content baseline | A packaged Chrome fixture covers tabs, guarded saves and cancellation of a dirty inactive tab's close and reload prompts. Native browser/MCP checks reject a stale content baseline; legacy MCP writes without one remain last-write-wins, and independent file writers can race. Tabs and unsaved edits do not persist after a confirmed reload; other browsers and native-window behavior still require comparison. |
| Select provider and model; configure temperature, token budget, instructions and active-file context | Browser Copilot model and settings; MCP general and file Copilot actions | Browser chooses a registered model or the Connection model; desktop shows separate provider and model selectors. MCP requests supply their own parameters. Provider capability and actual model behavior vary. |
| Ask, clear conversation, propose a patch, review and apply | Browser chat, reset, proposal and review; MCP Copilot and reviewed-patch operations | Browser also offers streaming and cancellation; MCP Copilot is buffered. The backend batch operation checks all reviewed targets and duplicate aliases before writing, and both the browser and MCP can invoke it. Writes remain sequential: an external change or filesystem error after preflight can leave earlier files and the failed file changed. The result reports applied paths and the failed path; a lost response requires inspecting all targets. Native browser/MCP and forced-write-failure tests cover these cases; the clean image passed the disposable browser/MCP workspace fixture. The deployed worktree has not run the destructive multi-file fixture. |

#### Agent management action comparison — 2026-12-04

This source inventory compares the desktop agent-management page, its five tabs,
the web Agents, Teams, Skills, Models and Routing sections, and the
`aruvi_agents` MCP handler. It does not replace native-window acceptance or
prove every field and error path through all three interfaces.

| Desktop action | Browser and MCP counterpart | Remaining distinction |
| --- | --- | --- |
| Create, edit, enable, disable and delete an agent; choose its skills | Agents editor, Skills links, and `aruvi_agents` definition and skill-link actions | Browser profile edits use a displayed snapshot; desktop and generic MCP edits do not have the same conflict check. |
| Select an agent's primary model | Models binding form and `set_primary_agent_model_binding` | The browser places this in Models instead of the agent editor. |
| Bind all active enabled agents, or enabled coding/developer agents, to a model | Browser bulk binding and MCP `set_agent_group_model_binding` choose an enabled model and provider explicitly. The MCP action accepts `group` (`active` or `coding`), `model_id`, and optional `expected_agent_ids`. | The browser confirms a displayed target list and submits it as an expected snapshot; the server compares the list and replaces all bindings in one SQLite transaction. Native and clean-image browser/MCP fixtures and a forced database failure checked stale targets and rollback. The deployed worktree rejected a stale MCP request without changing its existing bindings. A lost response leaves the caller uncertain whether the transaction committed, so the browser refreshes the bindings. Desktop chooses a model by name, its coding shortcut does not filter disabled models, and its parallel writes can partially succeed. |
| Create, edit and delete teams; add or remove members | Teams controls and `aruvi_agents` team and membership actions | Browser and desktop arrange the team roster differently; browser team updates use a snapshot guard. |
| Assign and remove team ownership for product, area or capability | Teams scope controls and `aruvi_agents` team-assignment actions | Browser also exposes nested feature scopes. |
| Create, edit, enable, disable and delete skills; link skills to agents and teams | Skills controls and `aruvi_agents` skill and link actions | Browser edits use snapshot guards. Model use of an instruction still depends on execution and the model. |
| Set or reset workflow-stage routing policies | Routing controls and `aruvi_agents` stage-policy actions | Browser changes are conflict checked; coordinator availability and system-only push stages still affect execution. |

The browser Agents section also has expandable team groups, unassigned agents,
and links to the matching agent and team editors. An isolated browser test with
current HTML and a native server checked membership, unassigned agents and both
navigation paths. This view reads agents, teams and memberships separately, so
concurrent changes can require refresh. Clean-image and deployed validation of
this addition remain pending; desktop native-window parity is not established.

#### Direct chat action comparison — 2026-12-04

| Desktop action | Browser and MCP counterpart | Remaining distinction |
| --- | --- | --- |
| Choose a provider and model | Chat can select an enabled registered provider/model independently, or use the shared Connection fields; `aruvi_models` chat actions accept provider and model | Browser selection lasts for the page session. Registered selections are checked on each request; changes between that check and inference are not atomic. Ad-hoc and MCP requests retain their existing behavior. |
| Set a system prompt, temperature and response token limit | Browser Chat settings; `aruvi_models` chat completion accepts messages and sampling parameters | Browser settings last for the page session. The browser validates temperature 0–2 and a positive integer token limit; provider limits vary. |
| Send with a button or keyboard shortcut, stop a streamed reply and clear chat | Browser Chat send, Ctrl/Command+Enter, streaming stop and chat-only clear; MCP provides buffered completion | Chat clear preserves an unsent browser draft. Browser and desktop use the same default prompt and response token limit and retain completed Chat turns for the page session. Long conversations can exceed provider context or HTTP request limits. |
| Record a message and speak replies | Browser Chat records directly into the unsent draft using the saved Voice transcription settings; Voice also supports transcript review. Chat can opt in to device speech for completed replies. `aruvi_speech` exposes transcription and synthesis | Synthetic microphone tests cover recording, draft preservation, and cancellation on navigation; synthetic Piper audio was transcribed by real Model Host Whisper. Physical microphone capture, audible playback, and native-window comparison remain open. |

The isolated 64-test workflow fixture passed, including buffered and streamed
requests to a simulated provider, settings validation, conversation reset and
automatic voice submission. A separate synthetic Piper-to-Whisper browser check
inserted a real transcription into an existing chat draft without sending it.
The initial checks supplied the new HTML to an existing container backend;
the full workflow fixture subsequently passed against a clean image. The
deployed image also sent custom settings to the actual local 15B coding model
and received buffered and streamed code responses. The browser change does not
add server-side session persistence or establish cloud-provider behavior.

#### Workspace list action comparison — 2026-12-04

This source comparison covers the desktop Workspaces page, not all IDE and Git
operations. Existing isolated browser/MCP fixtures cover the operations cited
below; they do not establish native file-picker or all filesystem behavior.

| Desktop action | Browser and MCP counterpart | Remaining distinction |
| --- | --- | --- |
| Choose a product and folder and register or reuse a workspace | Browser Workspaces registers a server path, then attaches the selected registered workspace; `aruvi_repositories` exposes registration and attachment | Desktop offers a native folder picker and performs the two steps in one flow. Browser registration requires an accessible Git working repository on the server, not a folder on the browser device. An existing normalized registered path is reused. |
| List product workspaces and their default, path and branch | Browser Workspaces lists attachments and registered repository details; MCP exposes repository and attachment lists | Browser additionally shows area attachments. The list reflects server-visible paths and permissions. |
| Make a workspace the product default or detach it | Browser attachment controls and MCP default/detach actions | Detaching does not delete the workspace files. Browser scope selection includes product areas. |
| Refresh after changes | Browser Refresh and MCP list actions | Both are subject to concurrent changes; a displayed list is not a transactionally frozen snapshot. |

The browser also creates new Git workspaces for product or area scopes, subject
to server path and existing-folder checks. A desktop native picker and local
machine paths are deliberately different from browser/server paths; those
native interactions still need physical-window acceptance.

#### Work backlog and review action comparison — 2026-12-04

This compares the desktop backlog, selected-work detail and workflow review
controls with the browser Work section and MCP handlers. Existing fixtures
exercise representative scenarios; this source inventory is not a claim that
every desktop state or native interaction has been verified.

| Desktop action | Browser and MCP counterpart | Remaining distinction |
| --- | --- | --- |
| Browse a product backlog, filter status, select a story and open details | Browser Work list, status and hierarchy filters; `aruvi_work_items` list/get | Desktop pages and virtualizes the backlog; browser loads pages incrementally. Both can see concurrent data changes between reads. |
| Create or edit a story, add a child task and delete an item | Browser work forms and child list; `aruvi_work_items` creation, update and deletion | Browser applies additional scope and stale-value checks. File and related-record effects follow the shared backend's rules. |
| Approve or reject one or several backlog items | Browser individual and selected-item decisions; `aruvi_checkpoints` individual and batch actions | Browser batch selection is limited to 100 loaded items. Approval can trigger execution according to the configured policy. |
| Drag to reorder backlog items | Browser drag and move controls; guarded `aruvi_work_items` move and legacy reorder actions | Browser disables reorder with filters and limits a move to 1,000 loaded items; the guarded and legacy operations have different conflict checks. |
| Start or restart a workflow and mark a stuck run failed | Browser Start / Retry and mark-failed controls; `aruvi_workflows` start/restart and mark-failed actions | Marking a run failed updates its record and does not stop a running process or undo external effects. Browser start uses the selected work item's current readiness. |
| Review workflow stages, approve or reject gates, inspect calls, tests, findings and artifacts | Browser delivery review and gate controls; `aruvi_workflows`, `aruvi_checkpoints` and work-item artifact actions | These views are assembled from separate reads and are not one frozen snapshot. Native-window review remains unverified. |
| Choose or create a work-item workspace, launch an external CLI and inspect its history | Browser workspace and External coding CLI controls; work-item and external-CLI MCP actions | Paths are server-side. Remote CLI launch requires explicit server configuration and uses its isolated execution environment. |

The desktop and web layouts and navigation differ. This inventory does not
replace the detailed workflow, CLI and artifact evidence below or establish a
live Aruvici deployment.

#### Product Management story detail comparison — 2026-12-05

The desktop `ProductManagementStoryDetailPane` displays the selected story's
status, type, priority, complexity, title, problem, description, acceptance
criteria and constraints; it can edit or open the story, create a task, and
edit or delete each displayed task. The browser Work detail displays those
fields and offers edit, navigation and parent selection for new work. Its child
list is loaded on demand in pages rather than displayed immediately, and offers
child navigation, editing and guarded deletion. MCP supplies work-item and child
operations. These controls are in Work rather than the desktop Product
Management pane; empty-field presentation and pagination differ.

On the current `692cd78e` ARM64 image, isolated browser/MCP fixtures covered
scoped parent and child creation, nested navigation, task edit, cancelled and
confirmed deletion, stale responses, and a 101-child paginated story. A separate
mocked-Tauri desktop test displayed both fixture tasks. The desktop test does
not exercise real IPC, native-window interaction or every story action, and
the browser tests are representative cases, not proof of complete parity.

#### Product Book action comparison — 2026-12-04

This maps the desktop Product Overview document and export controls to browser
Products, Work and Planner actions. See `product-book-migration.md` for output
semantics, renderer limits and remaining visual validation.

| Desktop action | Browser and MCP counterpart | Remaining distinction |
| --- | --- | --- |
| Select a product, inspect its document, expand hierarchy and load delivery items | Browser product summary/tree, sandboxed Docs or Book HTML preview and Work view; scoped catalog and work-item MCP reads | Preview controls open the product or hierarchy editor, prepare scoped Planner requests, and open or improve work items. Editing opens existing forms outside the preview; native-window comparison remains open. |
| Edit product, product area or capability details | Browser product and hierarchy editors; catalog MCP updates | Browser hierarchy edits include chapter explanation, examples, implementation notes and test guidance, with supplied-field snapshot checks. The hierarchy-draft browser/MCP fixture passed on clean ARM64 and AMD64 images in run `47565288976`; native-window comparison remains open. The invalid canonical kind-conversion path has no browser control. |
| Archive a product after confirming its name | Browser Products archive form and `aruvi_catalog.archive_product` | The browser requires the product name and acknowledgement, and its authenticated endpoint atomically checks the reviewed product snapshot. An archive retains the product's data; it does not stop an already-running workflow. The legacy desktop/MCP operation remains last-write-wins. |
| Improve a product, area, capability or work item, or plan children and stories | Browser product/tree and Work Planner shortcuts, with MCP Planner staging and confirmation | Browser actions are outside the preview. The ID-bound actions and snapshots have representative fixtures; broader model and native-window behavior remains open. |
| Open a delivery item and inspect or edit its work | Browser Product Book preview opens the Work view or its guarded editor; work-item MCP reads/updates | Editing is in the Work view rather than inline in the preview. The direct edit action checks product scope and discarding unsaved work; a native-server browser fixture also checked navigation while loading. |
| Export Docs HTML, Book HTML, EPUB or PDF with trim selection | Browser authenticated download and scoped catalog MCP export | Desktop can write and reveal a native file; browser downloads use browser-controlled storage. EPUB/PDF and rendering limits remain as documented. |

These are source-level mappings with the specific fixture evidence recorded in
the goal checkpoint. They do not establish full visual or native-window parity.

The MCP conversion tool and Planner prompt previously suggested that a node
could freely switch between capability and feature. Canonical parents allow
only one of those child kinds, so an in-place switch under the same parent is
rejected; reparenting children does not change that rule. Tool discovery and the
Planner prompt now state this constraint and retain conversion for compatible
legacy repairs. Existing Rust tests cover the canonical rejection and preserve
children on failed conversion. This guidance change does not add a browser
conversion control or implement a general hierarchy move.

#### Product references

The browser can load references on demand for a product, area, capability or
feature. The authenticated endpoint validates the scope against the selected
product and the node kind, and pages 50 items at a time. The browser renders
text safely and links only credential-free HTTP(S) URLs. A disposable browser
and MCP fixture covered product and capability scopes, a wrong product and
wrong kind, unauthorized access, unsafe URLs and 52-item pagination. Pagination
uses an offset and does not provide a stable snapshot if references change while
paging. The browser can also create and delete references at those scopes;
creation verifies product ownership in the insert, and deletion compares the
full displayed reference and scope. An isolated browser/MCP fixture verified
create, delete, unauthorized and cross-product requests and stale deletion.

#### Product details

Browser Products now edits the desktop product fields: name, description,
vision, goals, tags, lifecycle, health, owner, investment, roadmap and evidence.
The browser sends its loaded product snapshot; the server compares and writes
under an immediate SQLite transaction, rejecting stale edits and preserving the
browser draft. A disposable browser/MCP test covers a concurrent edit, refresh
and retry, all fields, authentication, identity and validation. Existing desktop
and generic MCP product updates do not use the browser snapshot guard and remain
last-write-wins for the same field. Their partial updates now change only supplied
fields in a single SQL statement, so concurrent changes to different fields are
not overwritten by an earlier read. The
browser uses comma-separated goals and tags, matching the desktop form. Other
product actions still need comparison.

#### Product hierarchy details

The shared semantic chapter template is available through the desktop command,
Planner's `apply_capability_template` operation and MCP's `aruvi_catalog`
action of the same name. It creates one chapter, four child nodes and two work
items. The shared operation now uses one SQLite write transaction; a database
test injects a failure on the second work item and verifies that the earlier
inserts roll back, then verifies a successful retry. A disposable container MCP
test checks the created hierarchy and linked work items. This is not a direct
browser template form or native-window acceptance.

The legacy desktop and MCP area/capability reorder operations now commit each
sibling order in one SQLite transaction. Injected late errors roll back earlier
updates, and a disposable MCP fixture verified successful ordering. These
legacy requests still do not compare a displayed snapshot or reject IDs outside
their scope; browser and guarded MCP reorder use the stronger checked operation.

The browser now also supports the desktop product-area purpose field during
creation and editing, with expected-value conflict checks. The desktop
capability/feature editor exposes acceptance criteria and technical
notes in addition to name and description. The browser tree editor now exposes
those two fields, with product scoping and expected-value checks; older clients
can still update only name and description without clearing the new fields. A
disposable browser/MCP test saved both fields, rejected a stale MCP edit and a
cross-product update, and rejected an update missing its expected value. Current canonical hierarchy rules allow only a capability under a product area
and only a feature under a capability, so the existing conversion action cannot
change a valid node between those kinds without violating its parent rule. The
shared conversion operation now runs under an immediate transaction, but its
child-reparent path is unreachable for a valid canonical tree and remains
unverified; no browser conversion control is offered. Other product-management
actions still need comparison.

#### Portfolio strategy and dependencies

The desktop Portfolio includes a strategy hierarchy, product-to-strategy links
and product dependencies. Browser Products now provides strategy node creation,
editing and deletion, product linking and unlinking, and dependency creation and
deletion. Optional capability references are selected by product and hierarchy name;
the dependency list can still display IDs for those references. The `aruvi_catalog` MCP namespace now exposes list, create, update and
delete actions for strategy nodes; list/link/unlink for product-strategy links;
and list/create/delete for product dependencies. These use the existing desktop
repository and its hierarchy and dependency validation. Primary-link replacement
is now transactional so a rejected replacement cannot remove the old primary.
A disposable database test exercised the MCP dispatch lifecycle and rejected
invalid hierarchy, self-dependency and an invalid primary replacement. Dependency
writes reject capabilities that belong to the wrong side's product. Strategy edits
reject cycles and incompatible existing children. Browser strategy edits require the displayed node snapshot and reject stale
changes. Strategy creation and updates validate under SQLite write transactions;
legacy desktop/MCP updates that omit a snapshot remain last-write-wins, and
browser strategy deletion compares the confirmed subtree and its links under a write lock. Browser link and unlink operations compare the product's complete link set under the same lock, including changes to the primary link. Legacy desktop/MCP link actions can still omit the optional snapshot.
Native-window acceptance and broader comparison remain open. This is not complete portfolio parity.
The browser portfolio now also offers an all-products or strategy-scope view,
including products linked to descendant nodes, desktop summary counts, unlinked
product names, and each product's description, status, lifecycle, health and
strategy labels.
Selecting a displayed product loads its summary. A disposable native-server
browser test covered parent and child scopes, selection and removing a selected
scope. Clean-image and deployed-worktree validation are recorded in the goal
checkpoint. The clean `4de55d79` image's browser/MCP fixture exercised the added
summary fields, strategy changes and safe text rendering; that image is deployed
in the worktree.
The current source also renders strategy nodes in hierarchy order with individual
and global expand/collapse controls. A native-server browser/MCP fixture checked
three levels, preservation of unsaved edit fields while toggling, refresh and a
phone viewport. Root and domain nodes also have add-child shortcuts that select
the correct kind and parent while preserving other creation fields. Native and
mixed-source packaged-backend browser fixtures exercised those shortcuts and
direct node selection of the product scope. Clean ARM64/AMD64 image suites and
the deployed `ee560e4` browser/MCP scenario also passed; native-window
validation remains open.

#### Settings and outbound contact comparison — 2026-11-14

This is a source comparison of the desktop Settings page, browser Routing and
Voice sections, and the MCP handlers; it is not native-window or live Twilio
acceptance. The generic MCP setting actions can read and write arbitrary keys,
but that alone does not provide the desktop form's validation, conflict handling,
or evidence that a setting affects runtime behavior.

| Desktop action | Browser | MCP | Follow-up |
| --- | --- | --- | --- |
| Hide examples; seed/repair catalog | Routing controls and authenticated catalog APIs | `aruvi_settings` and catalog actions | Existing isolated browser tests cover catalog settings; confirm native comparison. |
| Set planner provider and model | Routing defaults form; environment values can override | `aruvi_settings` | Existing browser form uses a revision check; desktop/MCP setting writes are last-write-wins. |
| Set outbound channel preference, ambiguity escalation and call quiet hours | Routing contact policy form updates the four server settings atomically | `aruvi_settings` can update the underlying keys | The isolated browser test covers invalid times, authentication and rollback after a concurrent MCP edit; live outbound routing and native comparison remain open. Quiet hours use the server's local timezone. |
| Send WhatsApp, start a voice call or route planner contact | Routing offers planner contact and direct WhatsApp/voice actions; direct actions explicitly bypass planner policy | `aruvi_channels` exposes all three operations | Browser actions use simulated responses in tests; live outbound delivery remains unverified. |
| Configure Twilio and default contact details | Routing edits contact defaults and Twilio settings; the auth token is write-only in the browser form, with conflict checks and environment override indicators | Generic `aruvi_settings` operations | The existing settings database stores the token and generic desktop/MCP settings can read it. Live Twilio remains unverified. |
| Set transcription provider/model/locale | Voice server-default controls; browser can also choose per-session values | `aruvi_settings` and `aruvi_speech` | An explicit nonblank request wins. Browser API, desktop and MCP then use `ARUVI_SPEECH_PROVIDER_ID`, `ARUVI_SPEECH_MODEL_NAME` and `ARUVI_SPEECH_LOCALE` when present, followed by saved settings. A present but blank environment value suppresses the corresponding saved default. If the environment provider differs from the saved provider and no environment model is provided, the saved model is not carried across. An explicit different provider likewise does not inherit the configured model. Desktop and MCP now honor environment overrides that previously applied only to the browser. |
| Set native voice, microphone, automatic speech and transcript review | Browser Voice has device-specific recording, review and speech controls | `aruvi_speech` supports speech operations | Native OS voice and microphone preferences are not the same as browser device settings; physical capture and playback remain unverified. |
| Configure mobile/MCP bind address, port and tokens; view bridge status | Activity shows the browser-visible MCP endpoint and server configuration summary, edits saved server bind host/port, and rotates or clears saved bridge tokens | `aruvi_settings` exposes status and generic setting operations | Authenticated browser forms reject stale edits. Token values are write-only in these forms; generic settings operations still expose stored values. Changes to saved tokens apply immediately unless overridden by environment variables. Configured server bind may differ from the published browser address, and bind changes require restart. |
| Inspect database health and override its path | Routing database panel | `aruvi_settings` database actions | Both server paths and restart/environment precedence need to remain explicit. |
| Set Docker host and maximum workflow retries | No corresponding controls found | Generic `aruvi_settings` can store values | Repository search found these keys only in the desktop settings form and loader, with no backend readers. Do not present them as working execution controls until behavior is implemented and verified. |

The browser Twilio form does not return stored or environment-provided tokens.
It uses a process-local keyed token revision to reject stale saves; a restart or
another process requires refresh. It refuses to display legacy malformed or
credential-bearing webhook URLs. Existing plaintext database storage and generic
settings access remain unchanged, and clearing a saved token does not revoke it
or change an environment override. Browser fixtures cover token replacement,
clearing, stale edits and unsafe legacy URLs, not live Twilio delivery.

Browser contact defaults use the same desktop settings and reject stale writes
after an MCP edit; applying them to a contact is explicit. Refreshing defaults
replaces unsaved edits in the defaults form, but does not replace an unsent
contact draft. The isolated workflow test covers authentication and rollback.

The browser planner-contact form calls an authenticated server endpoint, requires
explicit confirmation and displays the selected channel, status and reason. It
can allow calls during quiet hours explicitly; routing may otherwise fall back
between configured channels. Provider failures report uncertain delivery without
returning provider details. Isolated browser coverage intercepts the outbound
request, verifies cancellation and blocked-result display, and checks authentication,
invalid inputs and unconfigured service handling. A separate browser-to-server test confirmed the real policy blocks a voice
fallback during quiet hours with outbound HTTPS disabled. It does not test an
actual Twilio send or the provider-error path. Direct browser sends and calls
have separate simulated coverage and explicitly bypass planner policy.

The four outbound policy keys are consumed by `channel_contact_policy.rs`. The
browser form writes those keys and validates complete time ranges; it does not
exercise an actual outbound delivery. This is distinct from the two execution
fields whose stored values currently have no identified consumer. Existing MCP
access is not evidence of complete browser parity or live channel
delivery. The rest of the desktop settings and the full IDE/CI comparison remain
open.

An isolated MCP-only lifecycle test now creates and updates a product, creates an
area, capability and work item, attaches a Git repository, configures model bindings,
approves both workflow gates, and reaches `done`. It verifies the generated file was
pushed to a disposable local Git remote and that the browser displays the product.
The model service is simulated; this is not proof of real-provider behavior. On the
running worktree MCP discovery and product listing succeeded, but no repository was
registered and the default LM Studio endpoint was unavailable.

- Planner draft editing and repository analysis have browser controls backed by
  Rust services also used by desktop and MCP. Cooperating Unix processes coordinate
  planner session mutations; the limitations are recorded in the planner checkpoint.
- Real Model Host coding and a speech fixture have been exercised. Physical
  microphone and audible playback, live third-party providers and a real Aruvici
  connection remain unverified; automated CI tests use a simulated service.
- The desktop IDE, native file reveal, local model runtime management, channel
  routing and remaining settings need action-by-action comparison or a documented
  browser alternative. Passing section navigation does not establish full parity.
- Integration and staging were subsequently deployed and tested, including
  authenticated product and MCP access, browser smoke checks, restart persistence
  and real model requests. The exact revisions, checks and remaining limitations
  are recorded in the [model-client goal checkpoint](model-client-goal.md#guarded-product-plan-reset-deployment--2026-12-10).
  This does not establish complete parity, production promotion or release acceptance.
  The worktree build uses its own image, loopback port and persistent worktree volumes.

#### Model and provider action comparison — 2026-12-04

This source comparison identifies the routes for the desktop model screen; it
does not establish native-window or live cloud-provider acceptance.

| Desktop action | Browser | MCP and evidence |
| --- | --- | --- |
| Create, edit, enable, disable, test or delete a provider | Models provider form and cards | `aruvi_models` provider actions. Browser workflow fixtures exercise editing, deletion and simulated connectivity; credential detachment does not revoke a key. |
| Create, edit or delete a model; discover available models with pagination | Models form, discovery and next-page controls | `aruvi_models` model-definition and discovery actions. The packaged real Model Host fixture discovered and registered a 7B model and checked MCP listings. |
| Set provider streaming-usage and transcription-language options | Provider card controls | `aruvi_models` provider-setting actions; endpoint support is provider-specific. |
| Install a managed Whisper preset, register an existing file, or use it for speech | Models managed-speech controls and Voice settings | `aruvi_models` install/register actions. Desktop uses a native file picker; browser and MCP paths refer to the server filesystem. |
| Start a Model Host, DeepSeek or LM Studio provider draft | Models quick-start controls | MCP can create a configured provider directly. On the current packaged worktree image, a disposable fixture used the real Model Host to discover, register, list through MCP and complete browser coding chat; it cancelled a stream after partial output and completed a later chat. It used the configured management credential, not an inference-only token. |

These checks do not prove arbitrary provider/model capabilities, physical audio,
native file-dialog behavior or live OpenAI, Anthropic and DeepSeek calls. The
current worktree has no configured provider for those three services.

| Desktop area | Current remote UI | Relevant MCP | Initial assessment |
| --- | --- | --- | --- |
| Portfolio, product overview, products | Create products, product areas, capabilities and features; edit and delete hierarchy nodes; list, summary and on-demand hierarchy tree; download Product Book Docs HTML, Book HTML, EPUB and PDF. The sandboxed HTML preview has chapter and work-item navigation. | `aruvi_catalog`, `aruvi_work_items` | Partial: preview actions passed clean-image fixtures and their image is deployed to the worktree; additional work-item interactions and inline edit forms remain open. Browser, MCP and desktop PDF export share the guarded renderer. Native packaging, image, reader and deployment limitations are tracked in [Product Book migration](product-book-migration.md). |
| Work items and delivery | Create work with problem, outcome, acceptance criteria, constraints, type, priority, complexity and hierarchy placement; edit the desktop form's task details and status, approve/start, configure a test command, inspect test results, delivery and gates | `aruvi_work_items`, `aruvi_workflows`, `aruvi_checkpoints` | Partial: navigation and workflow actions need comparison; changing status does not run a workflow, and test commands execute inside the server container. |
| Backlog decisions and ordering | Browser supports individual and multi-select approve and reject actions, status filtering, and stale and active-execution checks. It supports drag and move buttons for the unfiltered product backlog. | `aruvi_checkpoints` supports individual and batch decisions; `aruvi_work_items` exposes a guarded move and the legacy reorder action. | The browser move validates the displayed contiguous interval and commits atomically, including when further pages exist. Filtered reordering is disabled, and a move spans at most 1,000 loaded items. Legacy reorder rejects invalid and cross-product IDs atomically but cannot detect stale same-product inputs. Approving follows the configured automatic-start policy. |
| Work item external CLI | Browser can launch an explicitly enabled server CLI and inspect recent runs and events | `aruvi_work_items` launch, list runs and list events | Partial: a disposable native server and headless browser exercised a fake CLI, MCP history, environment isolation, output truncation and active-run guards. The container image does not install the CLIs; actual provider installation, authentication and live execution remain unverified. The CLI runs as the server user and is not sandboxed. |
| Planner | Sessions, turns, draft editing, repository analysis, confirmation and clear | `aruvi_planner` | Partial: native interaction, physical voice and other desktop behaviors need comparison. |
| Repositories and IDE | Create, register and attach workspaces for products or areas; browse, filter and edit text files in separate in-memory tabs, inspect Git status and diff, ask Copilot about saved or unsaved content, configure generation and file-context settings, review multi-file patch proposals, and change defaults or detach for products and product areas | `aruvi_repositories`, `aruvi_models` | Partial: desktop, browser and MCP workspace creation reject existing paths and preserve prior attachments; browser file Copilot supports streaming, while MCP remains buffered. Both can request patch proposals with unsaved context; previews check saved content and applying rejects dirty target files. Isolated browser checks cover separate unsaved tabs and protection of patch targets; tabs do not survive reload. A streamed proposal passed in the browser with a real local model and a two-file proposal passed through MCP. Native dialogs and other IDE behavior require comparison and implementation. |
| Agents and teams | Manage agent definitions, team profiles, rosters, product/area/capability scope assignments, skill definitions and links, prompt templates, and workflow-stage routing; inspect and replace individual agent model bindings from Models | `aruvi_agents`, `aruvi_agent_work` | Template references using the explicit `template:` prefix are applied by shared execution; legacy references remain inactive. The desktop editor accepts references but template management is in the browser and MCP. A desktop bulk-binding operation was not found in the current agent commands. |
| Models and providers | Add, edit (including model context, tags and notes; OpenAI-compatible, reasoning profile and Anthropic protocol), enable/disable and remove providers and models; set the transcription language field format; install checksum-pinned Whisper presets or register an existing server-side file, test providers, detach API credentials and select a browser model | `aruvi_models` | Partial: desktop fields have browser equivalents, and quick starts fill the Model Host, DeepSeek and LM Studio drafts. The packaged Model Host quick-start flow has been exercised against the real host, including discovery, registration, MCP listing, browser coding chat, stream cancellation and a subsequent chat. Live third-party providers and native-window interaction remain unverified; custom files may be unverified. Detaching disables fallback keys but does not revoke provider credentials. MCP and browser local paths refer to the server filesystem. |

| Chat and voice | Chat with optional streaming and cancellation; voice with browser-specific transcription provider, model and locale, transcript review and device speech controls. A continuous voice-chat session listens for pauses, submits recognized turns without review and waits for device speech before listening again. | `aruvi_models`, `aruvi_speech` | Partial: a disposable Studio server and simulated provider exercised a full continuous turn, and synthetic Piper audio reached real Model Host Whisper and a local coding model through the deployed browser session. Noise handling, physical microphone and device speech playback, desktop comparison and broader provider/model validation remain open. |
| Model calls | Calls grouped by session, filters over loaded calls, older-page loading, selected details and on-demand snapshots in Activity | `aruvi_models` list, detail and snapshot read | Browser, desktop and MCP support cursor pagination. Browser and desktop pause auto-refresh while viewing older calls and filter only loaded calls. Authenticated browser API and MCP pages agreed on existing 7B-model records; a live headless browser loaded older records and refreshed. Desktop browser and Tauri mock-runtime checks passed; native-window acceptance remains outstanding. |
| CI | Inspect service, targets, revisions, runs and live logs; manage target assignments; queue, cancel or retry builds; request artifact readiness, download verified artifacts and record feedback | `aruvi_ci` | Partial: browser downloads and MCP chunk reads passed isolated service fixtures. A real large artifact through a deployed CI service, its browser save picker and the deployed host service integration remain unverified. |
| Settings | Bridge status, bind and token controls; database source and migration health; example catalog settings; transcription, planner, contact, Twilio and workflow controls | `aruvi_settings` and catalog actions | Partial: the detailed settings comparison below records behavior and validation. Environment variables can override saved settings; native-window comparison and live external-channel use remain unverified. |

The browser Work list loads 100 items at a time and offers a load-more action
when more are available. A failed later-page request leaves the current items
in place for retry; refreshing starts over, and a late response from a previous
product is ignored. An isolated browser test used 101 actual work items,
including a failed page and a delayed response after a product switch. Paging
uses offsets rather than a snapshot: concurrent inserts, deletions or reorders
can move items between pages, so refresh when the list changes.

Work item workspace and branch overrides are now available in the browser and
`aruvi_work_items` MCP action as well as desktop, through a shared backend guard.
An isolated workflow wrote to a selected override instead of the product's
default workspace; the model was simulated. The operation selects a registered
server workspace without checking out a branch, and rejects changes during a
running or paused workflow. Browser edits and optional MCP baselines reject
stale assignments; desktop and MCP calls without a baseline remain last-write-wins.
A separate real 7B Model Host workflow also wrote, independently checked and
delivered a generated file from an override workspace while leaving the product
default untouched, after earlier truncated-response failures. See the model
client goal checkpoint for the model budget and scope of that evidence.

The browser can now delete a work item with confirmation, like desktop and MCP.
The shared backend rejects deletion during an active workflow for that item or a
direct child; the browser also rejects stale details. Related records follow the
database's deletion rules, direct children are detached, and files are retained.

The external CLI action was identified in a later source comparison of the
desktop Work tab. Remote launches now require an operator opt-in and dedicated
CLI home and receive a cleared, minimal environment. A disposable native
server test used a fake CLI through the browser and MCP, confirmed server
secrets were not inherited, checked bounded output, workspace override and
active-run guards, and verified missing-executable failure and history after a
restart. Desktop continues to inherit its own process environment. A read-only
check of the previous running worktree app found `codex`, `claude`,
`cursor-agent` and `copilot` unavailable. Real CLI provisioning, provider
authentication, other failure and restart scenarios, and container deployment remain
open; see the [server guide](headless-server.md) for the execution limits.

The browser can now edit and disable an existing local Whisper provider. Its
file path is treated as a server path instead of an HTTP URL; a newly selected
path must resolve to an existing regular file, while an unchanged missing path
can still be disabled. The update retains the existing stale-write check and
checks that the provider type has not changed. The isolated workflow fixture
exercises disable/re-enable, a valid replacement file, a missing file and a
stale edit. This does not validate model contents or physical audio.

The Work view now opens workflow text artifacts as well as test results. Its
authenticated endpoint checks that the artifact belongs to the selected work
item, resolves it under the server artifact directory, and limits the read to
2 MiB of UTF-8 text. An isolated workflow compared a generated coding artifact
through browser and MCP; a Rust test covered authentication, incorrect work
items, outside paths, a symlink escape, invalid text and oversized files. The
filesystem checks do not eliminate races with independent filesystem writers.
Desktop, browser and MCP text reads now share artifact-directory confinement.
The full-text operation has a 2 MiB limit; a separate 64 KiB paged reader lets
all three clients inspect larger UTF-8 artifacts. Subsequent pages require the
version returned with the first page and reject detected changes. The browser's
test-result endpoint retains its 256 KiB limit and work-item/type checks. On Unix, descriptor-relative opens
reject a symlink inserted into a path after canonicalization; other platforms
still use a canonicalized path followed by an ordinary open. Historical records
whose files live outside the current artifact directory, and non-UTF-8
artifacts, can no longer be read through desktop or MCP; move or recover those
files separately. The page version is based on file metadata, not a content
hash; it detects ordinary changes but is not an immutable snapshot against a
malicious or non-cooperating writer. Hard links, changes to file contents while reading, and
concurrent changes to the artifact directory itself are not eliminated by
these checks. This is not a claim of complete artifact-format parity.

### Workspace update

Browser Workspaces and `aruvi_repositories.update_repository` can update the
name, server path, remote URL and default branch using an expected repository
snapshot. The existing desktop command uses the same backend without a snapshot.
A changed browser path must identify an accessible Git working repository, as
required by browser registration; desktop and MCP retain their prior path rules.
The update checks duplicate paths and commits the workspace and inherited
work-item branch updates in one SQLite transaction. Changes to path, branch or
remote are rejected when an associated workflow is running or paused, or a CLI
run is active; the attachment check is conservative. Registration and local
workspace creation use the same database write lock for duplicate checks.
Cooperating processes using the same SQLite database participate; direct writes,
older binaries and external filesystem changes do not. Open browser buffers
and reviewed patches carry their opened root and reject a changed path; MCP
writes can opt into the same guard. Older callers without it and desktop buffers
are not protected against path redirection. The browser preserves an editing
draft on a conflict and asks before changing a workspace with open files.

Native browser/MCP fixtures covered path conflicts, a registration race,
active and paused workflows, an active CLI run, a forced branch-update rollback,
inherited versus custom branches, stale browser drafts and stale open-file
saves. A derived Linux candidate passed the 45-test browser suite (one skipped)
and 53 workflow tests; its deployed branch browser edit was verified through MCP
and rejected a stale snapshot. Physical desktop acceptance remains open.

### Product plan reset

Desktop and browser both offer a product-plan reset with name and destructive
action confirmation; delivery work can optionally be deleted. Both send the
displayed name to the backend, which checks it under the same SQLite write
transaction as the reset. The MCP `aruvi_catalog` `reset_product_plan`
action now also accepts optional `expected_name` (or `expectedName`) for that
check. Older MCP and desktop calls that omit it retain the legacy unguarded
behavior; MCP clients must supply the displayed name to detect a rename.
The MCP test checks stale-name rejection without deletion, a guarded reset,
isolation of another product, and compatibility with a legacy call. A Tauri
mock-runtime IPC test checks desktop argument names, stale rejection and legacy
calls; a mocked desktop browser test checks the confirmation form forwards the
displayed name. This does not protect against changes that do not rename the
product or establish native-window interaction or complete catalog parity.

### Catalog bulk import

Browser Products and MCP can submit up to 1 MiB of inline UTF-8 JSON or CSV to
the existing asynchronous importer, while desktop and MCP retain their
server-file path option. The browser shows recent job status and errors. Import
updates records with matching IDs and commits in batches; an error can leave
prior batches applied. Native and Linux browser/MCP fixtures passed, and a browser-created branch
fixture was verified and archived through MCP. Physical desktop comparison
remains open.

### Settings action inventory

| Desktop action | Browser and MCP assessment |
| --- | --- |
| Hide seeded products and repair example catalog | Browser Routing exposes the preference and seed/repair action; MCP `aruvi_settings` reads/sets the same preference and `aruvi_catalog` seeds examples. Browser updates reject stale values. |
| Docker daemon and workflow retry settings | Desktop saves `docker_host` and `max_workflow_retries`, and MCP generic setting operations can read and update them. A source search found no backend reads of either key. New workflow runs instead receive a hard-coded maximum of three, and the test stage invokes the configured command in the server environment; `docker_service.rs` is a stub. The desktop descriptions now explicitly say these settings are not used or enforced and identify the server user as the command executor. Browser equivalents should not imply otherwise. Retry behavior and a deliberate execution-isolation design remain open. |
| Product workflow test command | Browser Work edits the product policy and indicates that commands execute as the server user. It submits the loaded effective policy as an expected snapshot; the backend compares and writes under a SQLite write transaction, including changes to an inherited default. A conflict preserves the browser draft and offers an explicit reload. Older API clients without a snapshot remain last-write-wins; generic MCP settings can still update the stored values. This check does not sandbox command execution. |
| Planner defaults, speech defaults and workflow approval switches | Browser Routing and Voice expose relevant server settings; MCP generic settings operations also exist. Device-local speech controls are browser-specific and are not proof of physical audio parity. |
| MCP/mobile bind, token and bridge status | Browser Activity can edit the saved bind host/port and replace or clear saved mobile/MCP tokens, with stale-write protection. Disposable native and Docker browser fixtures covered conflicts, rotation, restart, clearing and environment recovery. Token values are not returned by these browser-specific endpoints; generic desktop/MCP setting operations retain their existing access. Environment variables may override stored values, bind changes require restart, and clearing an active mobile token removes browser access. |
| Twilio and planner contact | Browser Routing provides configuration, contact defaults, planner routing and direct outbound actions; MCP has channel operations. Simulated and policy-blocked cases are covered; live Twilio delivery and provider-error handling remain open. |
| Database path, override and migration health | Browser Routing and MCP expose path, override and migration health through the same Rust service as desktop. The mobile token authorizes these operations. Paths refer to the Studio host/container filesystem, changes take effect on restart, and `ARUVI_DB_PATH` takes precedence. Browser writes compare the loaded override and preserve drafts on conflict; MCP can opt into the same check. Existing desktop and older API/MCP clients remain last-write-wins. Cooperating Unix processes serialize writes and replace the override file atomically; older binaries and direct file writes do not participate. Saving does not validate the new database. A disposable native server and persistent headless browser verified cross-client conflict, reload, override and clear across restarts, isolated persisted products, environment precedence and unauthorized rejection. A reconstructed migration-52 database upgraded through server startup while retaining a product and legacy channel binding. Delayed browser refresh and save responses preserve an unsaved path draft. This does not prove upgrades from all historical databases. |

Workflow test commands run in a separate process group on Unix. After the main
command exits, times out, or its execution future is cancelled, Studio signals
the group to stop remaining members. On macOS and Linux it waits to reap the
leader until after the signal, avoiding group-ID reuse in the normal exit path.
A command can start a new session or process group, so this cleanup is not a
sandbox and cannot guarantee that every descendant is stopped.

Workflow starts now reserve the selected team slot and work item in the same
SQLite insert that creates and assigns the run. A full or disabled team, an
active external CLI run, or an already active workflow prevents the insert;
concurrent starts cannot both reserve the final slot. A repository fixture
checks concurrent contention, absence of a rejected run, slot reuse and
duplicate work-item rejection. Assignment of an existing active run also
checks capacity atomically, including concurrent assignments; retaining the
same team and releasing a slot remain possible. The fixture verifies both
contention and slot reuse. This does not implement automatic workflow-stage
retries or command isolation.

Main workflow transitions and failure recording commit lifecycle, stage and
history together and reject stale sources. Outside Git delivery, the legacy
generic manual advance moves the recorded stage without executing the skipped
stage's work; it is not a workflow executor. The current source rejects generic
advance at approval gates and requires an explicit decision. Manual advancement records the Git
stage before delivery and completes only after a successful push. Cooperating
processes on Unix with a shared file-backed database serialize Git delivery per
run; in-memory and non-Unix databases have only in-process coordination. A stale
failure cannot mark a later stage failed. The native tests exercised concurrent
advances against a local Git remote and the cross-process delivery lock; the
deployed candidate also passed five two-container decision races and a forced
two-container MCP Git-delivery race against a local bare remote. The prior image
failed the new delivery test by bypassing its held lock. Database
atomicity does not include Git or other external effects: a crash after a push
can lead to retrying the same recorded commit. Agent writes and coordinator
pending-stage updates remain outside that transaction. See the current checkpoint
in [model-client-goal.md](model-client-goal.md) for validation and limitations.

### Planner action inventory

This comparison is based on the desktop planner, the remote HTML/API and MCP
handlers. An available handler is not evidence of a successful real-model workflow.

| Desktop action | Browser and MCP status |
| --- | --- |
| Create or update a planner session and choose provider/model | Browser connection settings create/update a session; `aruvi_planner` provides both operations. |
| Submit a planner turn with selected draft node and product | Browser presents a product selector and sends its selected node and product; MCP accepts both. Simulated browser tests cover scope and node selection. A disposable browser fixture sent a product-scoped turn to the real 7B Model Host, inspected the staged draft and review packet, verified the catalog remained unchanged, and confirmed through MCP. The model required a format retry; A subsequent disposable real-model browser fixture selected the drafted area, added a capability beneath it, and verified the confirmed hierarchy through MCP; an earlier attempt did not produce the expected visible capability. Other models and general model reliability remain unverified. |
| Select and inspect the staged draft tree | Browser renders/selects nodes, shows their path, summary, source, confidence and evidence, and requests suggested prompts, name-matched recent plan actions and structural validation from shared Rust services. MCP exposes these services; desktop uses the shared suggestions and action-matching commands, and shared validation with a local validation fallback. The clients now send ancestor names so the matcher can exclude actions with explicitly conflicting product or area scope. Missing scope remains ambiguous, names or ancestors changed since the plan was created can suppress matches, and same-named nodes in the same scope can still be conflated. Recent actions are limited to the current page session. |
| Rename a draft node, add a child or delete a draft node | Browser and `aruvi_planner` expose these operations. An isolated Docker browser test exercised the authenticated API and verified the actual product remained unchanged. A two-server Linux fixture covers cooperating processes sharing a database; see the planner coordination checkpoint for platform and filesystem limitations. |
| Analyze a registered repository into a design draft | Browser and `aruvi_planner` can analyze a registered workspace into the selected product draft. Simulated tests cover authentication, staging and scan-failure recovery. A disposable browser test also analyzed a synthetic workspace with the real 7B Model Host, then confirmed the staged design through MCP; broader repositories and models remain unverified. |
| Confirm or clear a staged design | Browser and MCP expose both. A disposable two-server fixture covered concurrent draft edits, confirmation without duplicate application, and a stale server confirming after another server cleared the draft. These checks require cooperating Unix processes sharing a database and do not cover every failure or client race. |
| Export and reveal a design-review packet | Browser can download the current staged packet or a captured earlier proposal; MCP can retrieve a staged packet or render a supplied snapshot. Desktop retains native file/reveal. The proposal export keeps the clicked message's plan, draft and original product scope, while catalog context is collected at export time and labeled accordingly. Message snapshots are in-memory, not a persisted audit record. Apply and clear controls explicitly refer to current Planner state. The bounded renderer uses Rust with an offline diagram and complete text hierarchy. A native-server browser test checked older proposals after a product selection and catalog change; clean-image and native-window checks remain open. |
| Voice transcription, voice planner commands and native speech | Browser has transcription, device speech controls and a Planner destination; MCP exposes speech and voice turns. Simulated browser tests cover view switching, draft selection, and global and targeted expand/collapse while preserving the selected node. Real Model Host speech passed through MCP and browser recording with a synthetic microphone. Native service tests cover mixed-case node types and a single speech-added final period for named commands; physical microphone, audible playback and native-window behavior remain unverified. |
| WhatsApp or phone contact routing | Browser Routing supports planner contact with channel preference and an explicit quiet-hours override; MCP has channel operations. Simulated and policy-blocked cases are covered; live delivery and provider-error handling remain unverified. |

On the deployed `e65d30d5` image, an isolated browser/MCP fixture also
requested an existing product area whose name existed only in another product.
The server rejected the request, the transcript remained editable, and the
previously selected node remained selected. This uses a typed transcript rather
than microphone input; the Mac's current audio inventory lists an output device
but no input device.

For each desktop action, parity requires a real backend operation, an appropriate
browser or MCP entry point, and tests for success, failure, authorization and
persistence. Native-only behavior such as revealing a file in Finder needs an
explicit browser alternative or a documented platform limitation. Planner session
locking covers cooperating Unix processes under the conditions documented in the
planner coordination checkpoint; direct database writers, mixed versions and Windows
are outside that guarantee.

The 14 host desktop Playwright tests use mocked Tauri calls and cover a deterministic
planner flow, repository analysis and voice commands. They do not prove these actions
work through the running web server or with a real model provider.

A host Chrome test served the working-tree remote HTML with simulated HTTP responses
and verified selected-product and explicitly unscoped planner turns, including clearing
a stale draft-node selection after changing product. If product loading fails, the
user must retry or explicitly choose an unscoped turn. This does not establish
end-to-end behavior with a real model provider.
The same simulated-response test holds a planner turn open and verifies that product
and draft-node controls cannot be changed until it finishes, and that the submitted
node matches the selection made before the request.

### CI action inventory

The desktop CI page and product build panel call the Aruvici bridge in
`src-tauri/src/commands/ci_commands.rs`. The Docker image does not include Aruvici or expose
its socket. On the inspected Mac, `aruvici` was not on `PATH` and the expected
user-data socket was absent. A later disposable native Studio and Aruvici check
passed MCP health, empty target/run listings and browser API health; its Docker
Desktop socket-mount probe returned `ENOTSUP`. This does not validate a real
target, build, or a working Docker-to-host CI transport.

An additional disposable native protocol audit used Studio `f90987b` and Aruvici
`5851f2594bbbd83193e259a566004088ac28c52e` with one planning-only fixture target.
The real target response omitted the repository path that Studio requires for
safe product/repository binding, so binding failed closed. The service also
returned unsupported-method errors for Studio's retry and artifact-readiness
requests. `bash scripts/test native-ci-service STUDIO_BINARY ARUVICI_BINARY
--audit-protocol` reproduces these read-only protocol checks. A separate
loopback TCP reachability probe from the Docker image succeeded, but network
reachability alone does not fix the protocol or shared-repository identity
requirements. A complete bridge must authenticate requests, reconcile trusted
shared paths, and resolve the API mismatch before enabling build dispatch.
An isolated candidate branch in Aruvici now implements the missing metadata,
retry and integrity operations and has passed the native protocol fixture; it
is not deployed. A disposable minimal Rust/OCI build has also passed through
native Studio MCP, with result reads via the browser API. Real product builds,
native browser interaction, and Docker-to-host transport remain open.
An opt-in, token-authenticated host-loopback relay now lets a Docker Studio
fixture read status from a real disposable Aruvici service on Mac Docker Desktop.
The relay is plaintext on the trusted local host connection and is not deployed;
an explicit trusted root mapping and read-only worktree mount now support a
container-initiated disposable CI build. The operator must ensure the two roots
represent the same files; live-service deployment and broader product builds
remain open.

A headless Chrome browser also inspected the completed disposable real-service
build through the Docker Studio relay, including its stages, Rust-test log and
OCI artifact verification. A follow-up fixture selected and queued a different
commit in the browser and verified the real build passed. This exposed and fixed
a selector that hid valid mapped host/container targets; the backend validates
target identity when assigning or queueing. A later fixture used both MCP and
a real browser to cancel an active Rust test and retry the same revision through
the authenticated relay. The cancelled run published no package, and the retry
passed. This uses a disposable service and synthetic repository rather than a
deployed product CI.

The current branch's Linux container and a newly built native Studio server
repeated the real-service relay fixture with Aruvici protocol candidate
`33e5a08`. Container-queued and browser-queued disposable Rust/OCI builds,
browser inspection and artifact verification passed. The fixture now checks
the required scanner, formatter, linter and Buildx before starting. This is not
the deployed Aruvici service, a production product build or staging acceptance.

| Desktop action | Dependency or constraint for web parity |
| --- | --- |
| Show service health, configured targets, pipeline readiness and recent runs | Authenticated browser and MCP reads now use the existing bounded JSON bridge. An explicitly configured trusted service still needs end-to-end validation. |
| Expand a run, inspect stages, read logs, cancel or retry | Browser and MCP operations send the desktop protocol to Aruvici. The browser polls active-run logs, loads terminal-run chunks on request and asks for confirmation for cancel/retry. |
| Copy run diagnostics | Browser copies the same selected run fields as the desktop. A disposable simulated-service browser test verified the copied JSON and clipboard rejection feedback; MCP exposes the run details for clients to copy. |
| Assign or remove a target for a product repository; enable automatic Preview | Browser and MCP reuse desktop attachment and target-repository checks; attachment existence is rechecked atomically during assignment. Target policy approval remains an independent Aruvici operation; assignment does not imply approval. |
| Choose a registered repository branch or commit and queue a target | Browser and MCP list local branches and the latest 100 reachable commits. They resolve the supplied revision to an immutable Git SHA and validate the binding, matching repository and pipeline readiness before dispatch. Repository paths must refer to the same files from both services. |
| Queue Preview or artifact-only release builds | Preserve the desktop restrictions on target and revision selection; queueing a build must not install, promote or deploy it. |
| Inspect artifact metadata and promotion readiness; record feedback | Run details show artifact metadata and authenticated browser/MCP operations request readiness from Aruvici, which owns the path, size and hash checks. Browser/MCP feedback is stored in Studio after checking the service reports a passed run and a valid commit. |
| Open the installed Preview app or reveal an artifact in Finder | These invoke macOS applications on the desktop host. A Linux container cannot perform the same action locally; an explicit host integration or a suitable browser-oriented alternative is required. |

Workflow delivery already attempts automatic Preview dispatch for matching bindings,
but in this Compose deployment the service is unreachable. Failures are retained in
`ci_dispatches` and do not prove a build ran. The Docker Desktop networking, socket
transport, shared repository paths, access controls, and a real service need an
end-to-end design and validation; mounting an arbitrary host control socket would
grant substantial authority and is not configured by default.

The socket path may be configured with `ARUVI_CI_SOCKET`. A disposable container
test used a simulated service on a shared Unix socket and verified authenticated
browser and MCP reads; a separate deployed-container browser test verified the
offline state, authorization and safe rendering. This does not validate the real
Aruvici service, macOS socket transport, or CI build execution. The Rust library
suite passed 140 tests with one live-provider test ignored, and the 17-test isolated
workflow suite passed after this change. A subsequent simulated-service test exercised
run details, chunked logs, browser-confirmed cancel and retry, MCP log access and
unauthorized action rejection. These service responses were simulated, including the
outcome of cancellation and retry.

A simulated-service browser test also assigned a target and queued a branch, observing
the resolved full commit SHA. It verified that an unattached workspace, mismatched
target, missing assignment and unapproved pipeline cannot be used. This does not prove
real-service policy enforcement, network transport or artifact production.

The simulated-service browser test subsequently selected both a branch and a historical
commit and requested artifact readiness; MCP readiness and unauthorized requests were
also checked. Artifact verification was simulated and no real artifact was inspected.

A simulated service test exercised live log polling and browser feedback, checked the
recorded commit through MCP, and rejected feedback for a failed run. The Rust suite
passed 140 tests with one live-provider test ignored. Real CI execution, artifacts and
the macOS service connection remain unverified.

The shared environment adapter now provides worktree, staging and production Compose
definitions and product scripts. Two disposable worktree stacks were started together;
their project names, dynamically assigned ports, tokens, authorization and product
data were distinct. One stack was destroyed while the other remained healthy, and its
browser navigation smoke test passed. The existing local Compose deployment was kept.
The staging and production adapters have not yet been deployed or validated with a
clean default-branch image; the current checkout contains uncommitted changes.
The remote UI, CI and workflow fixture scripts now use the worktree's image and Compose
network, with disposable in-memory data, per-run socket volumes and no host test ports.
The 13-test remote suite, CI suite and all 17 workflow tests passed under that lifecycle.

Model-call request and response snapshots are available on demand in Activity and via
MCP. A simulated agent workflow exercised authenticated API, MCP and browser reads;
unauthorized and invalid-kind requests were rejected. The Rust suite passed 141 tests
with one live-provider test ignored, including confinement, symlink and size-limit
checks. These checks do not prove behavior with a real model provider.

Activity now groups loaded calls using the desktop session/workflow/agent/source keys,
shows token totals, and filters by desktop, mobile, workflow, planner or failure. The
browser test covered grouping, totals, filters, detail selection and safe rendering;
the full worktree UI command passed 32 tests after the change. Activity now refreshes
every five seconds while selected; a browser test verified that an open snapshot and
active filter survive the refresh as new calls arrive.

The browser work-creation form now exposes the existing API's type, priority,
complexity, problem statement and constraints fields. An isolated browser test
created a high-priority, very-high-complexity bug and verified every submitted field
through the API. The full worktree UI command passed 33 tests afterward; hierarchy
placement and the remaining edit and navigation differences are still open.

Hierarchy and parent placement are implemented in the working tree, including checks
that parents belong to the product and children inherit their parent's scope. A browser
test passed the new placement flow, but the same run exposed two hierarchy-deletion
regressions. The working tree now restores SQLite foreign-key enforcement when pooled
connections are released, makes legacy repair transactional on one connection, and
explicitly clears deleted hierarchy links. The Rust suite passed 144 tests, including
new connection, rollback and parent-scope tests. The fixed image and complete browser
regression suite have **not** been rebuilt or rerun: shared Docker storage is full.
The running worktree app therefore does not contain all of these latest fixes.

With Docker storage exhausted, the worktree container still reports healthy and
`/health` and `/remote` return 200, but an MCP ping returned HTTP 503 with a SQLite
disk I/O error, before authentication could be evaluated. The health endpoint is
therefore not evidence that the database or application workflows are usable. Restore
Docker capacity, inspect database integrity, and revalidate the deployment before
performing further writes or claiming it is operational.
The working-tree `/health` now attempts a settings-table read and returns 503 if it
fails, with a Rust test for a closed pool. This change and test have not been built
or run. A successful read still does not prove that storage has room for writes or
that end-to-end workflows work.

The current MCP origin check compares a browser's origin port to the server's bind
port. A Docker worktree publishes a different host port, so browser-to-MCP requests
may be rejected even when they originate from the app itself. This is a source-code
finding, not a verified runtime result: the disk I/O error prevented the origin check
from completing. Any browser feature using MCP needs a secure external-origin design
and an integration test against the published Docker port.

While Docker storage was full, the host frontend build and terminology check passed,
as did 90 frontend tests across 24 files (Node 26 on this Mac). These checks do not
exercise the Docker server or replace the pending browser regression run.

The 14 mocked desktop Playwright tests also passed on host Chrome with a separately
selected local Vite port. The repository test configuration now supports an explicit
browser executable, port, server-reuse setting and lightweight mode. These tests do
not exercise the Tauri backend or the Docker database fixes.

With Docker storage still full, a read-only host Chrome check visited all 13 sections
of the currently running worktree app at 390×844 and 1280×900. It found no page errors
or document-level horizontal overflow. The check does not exercise every control or
validate the newer database fixes that are absent from that running image.

## Validation gates

- Inventory individual desktop actions and their browser and MCP counterparts, including failure behavior and authorization.
- Verify the deployed container, authentication, persistent data, restart and actual browser navigation.
- Exercise representative create, edit, workflow and agent paths against real services and repositories.
- Run the project checks and record results; existing mocked desktop E2E tests alone do not prove web parity.
- Track every missing or intentionally platform-specific behavior and resolve it before declaring parity.

## Initial evidence

- The desktop frontend build and frontend unit suite passed in a Linux ARM64 Node 22 container. These tests do not exercise the remote UI or real backend.
- The ARM64 Docker image built and ran on Docker Desktop. `/health` and `/remote` returned 200, unauthenticated mobile and MCP requests returned 401, authenticated MCP listed tools and read the catalog, and a newly created product survived a container restart before being archived.
- `e2e-remote/remote.spec.js` passed against the live container in Chromium: it connects, visits the six current tabs and checks unauthenticated API rejection. It does not validate every action, every UI state, or agent execution.
- A live Chromium test created a product hierarchy through MCP, verified that the browser does not fetch the tree until requested, exercised retry after a simulated server error, expanded nested nodes, and archived the test product. The terminology check also passed.
- The remote Chromium suite also verifies the authenticated model-call list endpoint and exercises the Activity list and detail rendering with simulated call data; a real provider call and snapshot inspection remain unverified.
- The browser can create a product through the authenticated mobile API; a live Chromium test creates one and confirms it appears in the product list and overview. The test archives its product afterward.
- A live browser test configured a disposable provider and model, checked connectivity to a simulated OpenAI-compatible server, selected the model, and received a simulated chat reply through the container. Targeted Rust tests verified provider API authentication and credential redaction, and private fallback-file permissions. An isolated container with a temporary filesystem also stored a synthetic key with mode `0600` and redacted it from the API response. A real provider and agent workflow remain unverified.
- A live browser test registered and attached two disposable Git repositories, switched the default through both browser and MCP, verified missing-target rollback and authorization, detached the default and verified fallback, then detached the remaining repository through MCP. The browser also verified product-area overrides, default switching and fallback within an area and back to the product, as well as rejection of an area belonging to another product. Targeted Rust tests covered authorization, invalid paths, duplicate registration across mobile/MCP, and desktop duplicate handling. A separate marker test verified the repository volume survives a container restart. No agent execution was exercised by these tests.
- In a separate disposable container, browser-created tasks reached plan approval, executed the coding agent against a simulated model provider, wrote a file to a temporary Git repository, and exercised passing, failing, and skipped test commands. Failures stopped the workflow; skipped tests required manual review even with automatic approval enabled. Tests verified output truncation and that the command did not inherit the mobile token. Test output is available in an authenticated, path-confined artifact. The command runs as the server user, not in a separate sandbox, and each product can configure or disable its command, with an optional legacy global fallback. The isolated browser/API suite verified product overrides and explicit disablement against a conflicting global command, along with inheritance and invalid settings. Model responses were simulated; real-provider behavior and Git push remain unverified. Model-binding replacement is transactional and a targeted API test verified that a failed replacement preserves the previous binding.
- The mocked desktop browser suite passed 14 tests after updating workspace assertions for the current product-based attachment screen. The latest Rust `--lib` and `--tests` runs each passed 119 tests with one live-provider test ignored; `--tests` also ran three binary targets with zero tests. The Rust runs used reduced debug information. These checks do not establish remote feature parity.
- Dependency versions were updated within existing major ranges; `npm audit --audit-level=low` reported zero vulnerabilities on 2026-11-12. The frontend build, unit suite, and mocked desktop browser suite passed with the updated lockfile. Recheck at release time.
- The remote work HTTP test in `src-tauri/src/services/webhook_service/tests.rs` covers authorization, task creation, a seeded workflow and delivery, but does not validate an actual agent execution.
- Desktop CI commands connect to a private Aruvici Unix socket and include a macOS Preview app launcher. Neither a socket nor that app is supplied by the Docker configuration; container parity will require an explicit integration and appropriate platform behavior.

- A live browser test edited task details and checked persistence and validation. It then changed the task through MCP while the browser editor was open; the stale save returned a conflict, preserved the server change and kept the unsaved browser text available.

- The workspace browser lists a bounded tree, reads UTF-8 text files up to 2 MiB and displays Git status and bounded staged/working-tree diffs. A browser/API test verified contents, authentication, traversal and symlink escape rejection, oversized-file rejection, and exclusion of `node_modules`. The tree excludes hidden paths and common generated directories and uses a depth limit of eight and a cap of 10,000 entries. The editor supports existing UTF-8 files up to 2 MiB, preserves consistent CRLF line endings, and opens mixed-line-ending files read-only. It compares the file contents before saving and serializes browser saves, but cannot prevent a non-cooperating external process from writing between the comparison and filesystem write. Browser tests covered saves, stale-content conflicts, unsaved-change protection and line endings. The open UTF-8 buffer can be downloaded with unsaved edits, retaining CRLF and the original mixed endings for read-only files. This is a browser copy, which can differ from later disk changes; it does not reveal the server folder. Saved binary-file downloads were added later as described above.

- A disposable Git fixture verified the browser diff contains staged and working-tree changes; MCP checks exercised truncation across multibyte boundaries without a panic.

- A live browser test created a product area, capability and feature and verified their nested structure through the authenticated API. It also checked authentication and rejected an area belonging to a different product.

- A live browser test edited a feature and verified its saved description. It also changed a product area through MCP while the browser editor was open: the stale update was rejected and the browser retained the unsaved input.
- Browser, desktop and MCP hierarchy deletion now use a shared transaction that removes descendants, detaches retained delivery work, moves scoped references to the product, and removes scoped team assignments and product-area repository attachments. Browser/MCP tests checked unrelated areas remain intact, confirmation and stale-name rejection, and the resulting delivery and reference records. An isolated database test forced a mid-delete failure and verified rollback. The product-plan reset now uses the same hierarchy reconciliation inside its transaction; preserving delivery also retains the historical agent-work ledger, whose feature identifiers are external to the hierarchy.

- The latest Rust library suite passed 120 tests, with one live-provider test ignored. The isolated simulated-provider workflow suite passed four tests after the deletion changes.

- Product-plan reset is available in the browser with product-name and hierarchy confirmation, and via MCP. Browser tests covered retaining versus deleting delivery work; a database test verified scoped-record reconciliation, preservation of unrelated products and ledger data, stale-name rejection, and rollback after an injected failure. The latest Rust library suite passed 121 tests with one live-provider test ignored.

- A simulated-provider browser test edited and disabled/re-enabled a provider, edited and deleted a model, rejected stale concurrent edits, verified agent-binding removal, and required models to be removed before deleting a provider. Browser provider settings edits leave API keys unchanged; a separate key-replacement control stores a new managed reference. Deleting a provider or rotating a key may leave older credentials in the keychain or fallback configuration and this must be addressed before claiming credential-lifecycle parity.

- Synthetic credential tests verified both the existing managed-key path and browser rotation against authenticated simulated endpoints without exposing keys in API responses. A disposable persistent volume retained a rotated key across a container restart, with fallback configuration mode 0600. Credential file writes use atomic replacement, reject malformed existing JSON, and serialize cooperating processes on Unix with a private lock file; non-Unix builds retain process-local locking. New explicit `ref:` values preserve their marker, and missing explicit or managed references do not fall back to unrelated provider/global keys. Comprehensive keychain and legacy-key cleanup, non-cooperating writers, and older non-managed references already stored without their marker remain open.

- A two-process Rust test verified both writers retain their configuration changes, and an isolated browser/API test resolved an explicit hyphenated reference without sending its name as a key. The latest Rust library suite passed 127 tests with one live-provider test ignored; the isolated suite passed five tests.

- Provider settings include an explicit cleanup of unreferenced fallback-file entries matching the provider’s canonical rotation-reference format. It checks references held by all current providers, including explicit shared `ref:` values. A manually named entry can match that format, so review the confirmation before cleanup. This does not revoke provider keys, clean the system keychain, delete legacy provider-level entries, or automatically clean up after rotation or provider deletion. Non-cooperating writers and older references stored without their `ref:` marker remain limitations.

- After the fallback cleanup change, the Rust library suite passed 128 tests with one live-provider test ignored. The deployed-container remote UI suite passed 12 tests, and five isolated workflow and credential tests passed, including preservation of an actively shared rotation reference.

- The browser Voice screen can select a transcription provider and model and set a locale without changing server-wide speech settings. Empty values use server defaults. Transcript review is enabled by default; recording is bounded to 30 seconds and 600,000 samples, whichever is shorter. An isolated Chromium test used synthetic microphone samples and a simulated OpenAI-compatible transcription service to verify WAV upload, the selected settings, authentication, review and automatic send, capped recording, and track cleanup after audio setup failure. Actual microphone permissions and hardware, device speech playback, local Whisper, and real-provider transcription remain unverified.

- The browser Teams screen creates, edits, enables/disables and deletes teams, and adds or removes roster members with titles and lead status. Updates and deletions compare current team fields to the displayed values. An isolated browser test verified authorization, invalid member rejection, MCP/browser edit conflicts, roster changes, and membership cleanup after deletion. It did not validate team scope assignments, skill links, routing, or actual team-directed workflow execution. The deployed remote browser suite passed 12 tests, and the isolated workflow/voice/team suite passed seven tests.

- Team capacity validation was aligned with the desktop’s positive integer behavior; the final isolated browser test created and edited a team with capacity 103 and rejected zero. The preceding Rust library run passed 128 tests with one live-provider test ignored; it ran before that capacity-only correction.

- The Teams screen can assign and remove product, area, capability and nested feature scopes. Browser assignment verifies the selected scope belongs to its product in the same SQL statement as insertion; stale removals are rejected. Routing favors the most specific enabled team and uses insertion order to break equal-timestamp ties. The Rust suite passed 129 tests with one live-provider test ignored, including specificity, disabled-team fallback and tie-breaking. Eight isolated browser/API tests passed, including a simulated workflow assigned to its product team; the deployed remote suite passed 12 tests. MCP and desktop assignments also reject nonexistent teams or scopes using an atomic existence check. Real-provider team execution remains unverified.

- The browser Skills screen creates, edits, enables/disables and deletes skill definitions and manages links to agents (including proficiency) and teams. Optimistic checks reject stale edits and deletions; duplicate links are rejected and deleting a skill removes its links. Agent prompts now exclude disabled skills and include enabled linked instructions once, with a combined limit of 4,000 characters or the smaller context budget. A simulated provider captured a coding prompt containing the active team skill instruction and excluding a disabled skill. Two Rust tests cover deduplication, Unicode-safe bounds and coding prompt inclusion. The final isolated browser suite passed nine tests; the broader remote suite passed 12 tests before the final explanatory text was added, and the Rust library suite passed 131 tests with one live-provider test ignored. Real-provider behavior remains unverified.

- The Agents screen creates, edits, disables and deletes definitions, including tool lists, skill tags, execution boundaries and employment status. Edits and deletions compare structured snapshots under a database write lock; recorded runs prevent deletion. An isolated workflow used a browser-created agent for coding, and UI/API tests verified conflicts, validation, link cleanup and history protection. Exact repository tool names now grant only that tool; known legacy aliases expand to groups, unknown nonempty entries grant no tools, and an empty list retains the existing defaults including writing. Invalid types or unknown execution boundary fields now stop execution rather than silently replacing limits with defaults; the existing Docker database had nine agents and no incompatible boundaries when checked. The editor and [headless documentation](headless-server.md) explain these behaviors. At that checkpoint prompt template references were stored metadata and were not used by the prompt builder; the later template checkpoint above supersedes that behavior. The final Rust library suite passed 133 tests with one live-provider test ignored; 11 isolated tests passed, including rejection of an invalid boundary imported through MCP.

- The Routing screen edits and resets per-stage role preferences, fallbacks and coordinator review with stale-write protection. It makes clear that review runs only when an active coordinator is available and that push stages are system operations whose role lists do not select an agent. Empty role lists use stage defaults. A malformed stored role list now returns an error instead of silently using defaults; an invalid policy can be removed with the MCP `aruvi_agents` `delete_workflow_stage_policy` action. In an isolated workflow, a custom coding role selected the intended team agent and completed coding against a simulated provider. Twelve isolated tests passed, including MCP/browser conflicts and reset; the Rust library suite passed 134 tests with one live-provider test ignored. Real-provider execution and an actual Git push remain unverified.

- Coordinator selection now revalidates the previously assigned coordinator against active status, role and current team membership, falling back to another eligible team coordinator when available. Recovery no longer closes a coordinator-review run merely because its original reviewer is unavailable if the assigned team has a replacement; it still closes reviews with no eligible reviewer. A database test covered disabled, removed and cross-team reviewers and recovery; an isolated browser workflow used a simulated provider to verify that subsequent reviews moved to a replacement after the original coordinator was disabled. The final Rust library suite passed 135 tests with one live-provider test ignored, and 13 isolated browser/workflow tests passed. The broader 12-test remote suite passed before the recovery-only adjustment. Coordinator review still bypasses when no active coordinator is available, and real-provider review remains unverified.

- Git delivery now records generated paths and content hashes, checks the original commit and configured branch, and commits only recorded files. An isolated browser workflow pushed a generated file to a local bare remote while preserving unrelated tracked and untracked user changes. Separate tests verified that staged user changes and edits to generated files stop delivery, and that a corrected file or an unavailable remote can be retried from the browser. Destination checks reject dirty files, symlinks and hard links. Seventeen isolated browser/workflow tests and 12 deployed-container browser tests passed; the Rust suite passed 139 tests with one live-provider test ignored. Authenticated network pushes and real-provider execution remain unverified; multi-file synchronization is not atomic and external processes can race filesystem or Git checks. Interrupted manifest or commit recording can require manual reconciliation. Older in-flight workflows without a manifest fail delivery rather than claiming success.
