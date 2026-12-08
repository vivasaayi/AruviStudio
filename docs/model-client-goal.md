# Shared model client and Aruvi Model Host integration

## Legacy Planner executor inventory (2026-12-08)

A source-reference scan found `executePlannerAction` and `executePlannerPlan`
only in `src/features/planner/lib/plannerExecution.ts`, with the module
re-exported by `plannerPageModel.tsx`; no callers appeared elsewhere in the
repository scan. This is a candidate for removal after the remaining parity
and native acceptance work, not proof that every action is equivalent. The
backend Planner execution service and its browser/MCP routes remain the
relevant paths for the current web workflow. Recheck references and run the
frontend and Planner suites before removing the legacy module.

A follow-up source comparison found all 21 action names from that frontend
executor in the backend `planner_execution` dispatch; the backend also has
additional product actions. The desktop confirmation hook invokes the Tauri
command, while browser and MCP confirmation routes all submit confirmation to
the shared Planner turn service. This establishes named dispatch and routing
coverage only: it does not prove identical fields, error semantics, native
interaction or behavior for every action. Existing action-specific tests and
the remaining parity audit are still required.

## Skill-context branch deployment (2026-12-08)

Hosted run `48093848633` passed the ARM64 clean image and its browser/MCP
fixtures at runtime revision `2875830b93424690bede0bf30d588ed4fb1b43d7`;
the AMD64 job remained in progress at this checkpoint. The archive SHA-256 is
`ff71d9b8944f2eb66425e3fc79f8da64cb11d41d0b5be9efb1cfe0ef4149f42d`.
All 24 OCI blob hashes and 11 imported layer identities were verified. An
isolated container using this image and the real 7B model preserved the full
long skill in every recorded coding request, passed the required comment,
syntax and isolated behavior checks, used its work-item workspace override and
delivered the reviewed file to a disposable Git origin. Earlier failed skill
samples remain evidence of model variability.

The worktree now runs image
`sha256:2b8748a22fbe3105aa2b6d5f874c9fa5dc699349800c327667182d8122485ee1`
at `http://127.0.0.1:55115/remote` (the port can change). Its predeployment
SQLite backup passed `quick_check` and is at
`/private/tmp/aruvi-deploy-2875830b/final-predeploy.db`, SHA-256
`4124a17db403c97f91e1638d358a6ea6393be7039458f2da5f4c4366c8ac92d9`;
the previous image is tagged `aruvi-studio-worktree-backup:pre-2875830b`.
Persistence, PDF, mobile/MCP authentication and browser-origin checks passed
across restart. Real 7B MCP coding and authenticated browser streaming chat
passed on the deployed image. A continuous browser voice fixture used synthetic
Piper audio, real Whisper and the local 7B model; its nine-word transcript had
zero word errors and its reply reached simulated browser speech. Physical audio
capture and playback were not exercised. The hosted application test run remains
in progress. Full parity, merged integration and VPS staging are not established.

## Coding skill context budget

The coding context now marks when the initial skill-instruction budget omits
text. Follow-up task recaps use remaining space for skill instructions instead
of always limiting them to 300 characters, within the existing 3,500-character
recap budget. If earlier task fields consume the available space, the recap
marks truncation and reserves room to show that skill instructions were
omitted. The coding recap also now includes the agent's natural-language
boundary instructions, which might otherwise be displaced by a longer skill
recap; path restrictions remain enforced by the backend. Focused tests cover
bounded Unicode text, a saturated recap and a follow-up prompt containing both
skill and boundary instructions. The full headless suite passed 403 tests with
eight ignored after the boundary adjustment. ARM64 image validation and
branch deployment are recorded above. This does not ensure that a model follows instructions,
and a finite context can still omit
long requirements; reviewers should inspect prompts and generated work.

A disposable native server built from `2875830b` (binary SHA-256
`be0a3fb24a861252a9d6fe301d4470cfbd1359a9ad4d1f2cbf7454a58e7ef89a`)
ran an existing-module workflow through MCP and the real local 7B model. Every
captured coding request, including follow-ups, contained the full longer-than-
300-character skill and the configured natural-language boundary. The generated
file passed syntax and isolated behavioral checks, the remote was unchanged
before review, and the reviewed file reached a disposable Git origin after
approval. This sample does not prove arbitrary skill compliance or replace the
prior failures. Its temporary Rust build output was cleaned. The clean container
image remains in validation.

Hosted application run `48086668120` passed on the previous runtime revision,
including the previously failing independent Docker consumer and Playwright.

## Real-model Planner and coding review on deployed image (2026-12-08)

On the deployed `b08c7a65` image, an isolated real 7B browser/MCP Planner
fixture staged an existing area, created and confirmed a capability, and used
three model calls with two format retries. A separate disposable existing-module
coding workflow used browser plan approval, a work-item workspace override,
a prompt template and enabled/disabled skills. It reached test review; the
syntax gate passed, the override was used, the default workspace and Git remote
were unchanged, and request snapshots confirmed the enabled skill and template
were included while the disabled skill was absent. The generated file omitted
the enabled skill's exact required comment, so the independent fixture review
failed before behavioral review, test approval or delivery. This is a real
model instruction-following failure; syntax success and prompt inclusion do not
prove the generated output satisfies a skill. The fixture's comment check is a
task-specific check, not a general skill-compliance validator.

A later disposable baseline on the previous `b08c7a65` image used an
instruction longer than 300 characters. The full text appeared in all captured
coding requests because the follow-up prompt also retained some original
context; this sample therefore does not establish truncation on that image.
The generated file again omitted the required comment despite a passing syntax
gate, and the fixture stopped before approval and delivery with the disposable
remote unchanged. Longer instructions are not guaranteed to survive when the
original prompt exceeds the retained context budget.

A source audit also found a distinct prompt-budget limitation: selected skill
instructions were bounded to at most 4,000 characters when the coding context was
built, and the repeated coding-task recap included at most 300 characters of
that field. The prior context builder could silently omit text or later skills
when its budget was exhausted. The follow-up change is documented above. The
short instruction in the failed fixture did appear in every recorded request,
so this truncation does not explain that particular failure. Longer or numerous
skill instructions need a design that exposes omissions and preserves the
requirements that must be reviewed; this remains open.

## Planner fix branch deployment (2026-12-08)

Hosted clean-image run `48085675431` passed ARM64 and AMD64, including
browser/MCP fixtures, at runtime revision `b08c7a65bb1a2cfec34ea32df199ac78d7678678`.
The ARM64 archive SHA-256 is
`ae4d6619c0df0e9dcdc14734267c7f4753c4d85ed4ce87a6f649cc9dfdb777d4`;
24 OCI blob hashes and all 11 imported layer identities were verified. The
worktree runs image `sha256:919a5eb3f86265cc74ea34a29f3410ec6ee50143447751477f327f179f863d24`
at `http://127.0.0.1:55109/remote` after acceptance restart (the port may change). A consistent
predeployment backup at `/private/tmp/aruvi-deploy-b08c7a65/final-predeploy.db`
passed `quick_check` and has SHA-256
`ef07b9fc99a1fe0ff717295dfabb9f09ce2b00fadf2fbf4461644042c9d5d46f`;
the previous image is tagged `aruvi-studio-worktree-backup:pre-b08c7a65`.
Product persistence, PDF, MCP/mobile authentication and origin protection
passed after restart. Real 7B model requests passed MCP general Copilot, coding
and token-limit checks and authenticated browser streaming chat. After the
restart, browser speech generated and decoded non-silent Piper audio, and an
MCP synthetic speech round trip passed through Piper and Whisper. Physical
microphone and speaker behavior remains unverified. The later
commit `2e7f7fe8` changes the independent consumer test and this checkpoint,
not application runtime source. The new hosted application run passed its
previously failing consumer step but remains in progress. Complete parity,
merged integration and staging remain open.

## Independent consumer CI test isolation (2026-12-08)

Hosted application run `48085675428` failed two Docker consumer tests: a
transport-kind assertion and a malformed-stream assertion. A port released
before connection could be reused by a parallel fixture, and the stream server
could close with request bytes unread. The tests now use unassignable port zero
for the refused connection and read the complete request before responding.
These are plausible race fixes, not proof of the hosted failure's exact cause.
All 33 consumer tests passed on macOS and in a network-isolated Linux Docker
build; a fresh hosted run remains required.

## Planner voice catalog-kind regression (2026-12-08)

A browser/MCP regression against deployed revision `94e29dc8` exposed an
ambiguity when a capability and its child feature have the same name: an
explicit capability lookup also matched the feature. The backend now limits
capability matches to capability rows, consistent with the existing feature
filter. The focused Rust regression and the disposable native browser/MCP
regression pass; the latter failed against the prior deployed image. The full
headless Rust suite passed 402 tests with eight ignored. The clean-image build and branch deployment are documented above. Full parity, merged Mac
integration and VPS staging remain open; the shared-client security change and
model-host choices are still pending.

## Patched-client branch deployment (2026-12-08)

Hosted clean-image run `48079114127` passed ARM64 and AMD64 for runtime
`94e29dc81147aec15dc588350b99523e4bdab432`, which pins client `cefeb7a8`.
The ARM64 archive SHA-256 was
`865b3380743b5a9106fb00de927acceb0ce90bd35e95b4f0619a8bcaad2662a7`;
its revision, 24 OCI blob hashes, config, imported manifest and 11 layers were
verified. The worktree now runs
`sha256:cf1fab9de495e7929b7318693d7d70fc19824374c314007af08e53f6e614e488`.
The database and consistent predeployment backup passed `quick_check`, with no
recorded active jobs. The backup is
`/private/tmp/aruvi-deploy-94e29dc8/final-predeploy.db`, SHA-256
`81c09a435d7f99a8fc2a6a596ea275f8faac832f35dc2c78aa5459eaf5927153`;
the previous image is tagged `aruvi-studio-worktree-backup:pre-94e29dc8`.

Restart acceptance passed persistence, PDF, mobile/MCP authentication and
published-origin protection. Phone and desktop layout checks covered 13
sections, real 7B MCP Copilot/coding checks passed, and a synthetic
Piper/Whisper round trip passed through MCP. A disposable real-model browser
Planner fixture on this image created and confirmed a selected-node draft and
verified two proposal snapshots. The current branch URL is
`http://127.0.0.1:55104/remote`; its port can change on recreation.
The local mocked-desktop browser suite passed all 91 tests, 143 frontend unit
tests passed, and terminology checks passed. These do not establish physical
native-window or audio acceptance. The hosted application test run was still
in progress when this checkpoint was written.

A separate real 7B two-file workflow on the exact image passed the syntax gate,
enabled/disabled skill check and workspace isolation check, but independent
behavior review rejected the model's incorrect module wiring. Test approval
and delivery were not performed, and the disposable origin was unchanged.
This does not negate earlier successful samples or prove general model quality.
The client security revision is still in draft PR #2; merged integration,
full parity and VPS staging remain open.

A separate existing-module workflow on the same image passed browser plan and
test approval, syntax and independent behavior checks, workspace override
isolation, and delivery of the reviewed file to a disposable Git origin. A
continuous browser-voice run used synthetic Piper audio, real Whisper and the
local coding model; its nine-word transcript had zero word errors and its reply
reached simulated browser speech. Physical audio was not exercised. These
successful samples do not erase the earlier two-file failure.

## Shared-client security pin update (in validation)

Studio and its independent consumer now pin the tested client security-PR
commit `cefeb7a8be69b1bcf0d7fbc9d02714fc1171c4e3`; the selective vendor and
both lockfiles were updated together. The client source is still in draft
[PR #2](https://github.com/vivasaayi/aruvi-model-client/pull/2), not merged to
its default branch. It raises the `serde_json` minimum to 1.0.157. Studio
already resolved 1.0.157, while the independent consumer had resolved 1.0.154.
Against RustSec database `35cac1c5054654c38bccc4e77818412dd03f1f3d` with
yanked checks disabled, the former consumer lockfile reported
RUSTSEC-2026-0649, -0650 and -0659; the updated consumer lockfile reported no
findings. The Studio lockfile still reported RUSTSEC-2023-0071 for RSA and 16
warnings. This is a lockfile scan, not a full reachability or security review.
Cargo's offline normal/build dependency graphs for headless Linux ARM64,
headless Linux AMD64, headless macOS ARM64 and default-feature macOS ARM64
did not select `rsa`. This does not remove the lockfile finding or prove other
feature combinations and targets are unaffected.

The pin guard passed; all 16 non-normalized vendor files matched the client
commit, and Cargo metadata confirmed normalized manifest dependency semantics.
The offline packaged client passed 67 tests; the independent consumer passed 33
tests on macOS and 33 in its Linux Docker fixture. Studio's offline headless
server and MCP checks passed. The updated independent client also passed real
7B Model Host discovery, completion, streaming, JSON mode and token-limit
checks, plus a separate synthetic Piper/Whisper round trip against the native
integration host. Clean-image and branch deployment checks passed as recorded
above; the client PR's integration into its default branch remains pending.
The pinned independent consumer also passed the real text and synthetic speech
probes from Linux ARM64 and emulated Linux AMD64 containers. The coding host
used `qwen25-coder-7b-q4`; the native integration host supplied
`qwen-05b-comparison`, `piper-ljspeech` and `whisper-tiny-metal`. AMD64 was
run under the Mac's container emulation, not on native AMD64 hardware.
The macOS default-feature Rust library suite was then rebuilt against this pin:
444 tests passed and nine were ignored, including tests requiring configured
PDF/browser or captured desktop fixtures. Its temporary Cargo output was
cleaned afterward. This is not native-window acceptance.
For the branch through `11a43ec5` relative to `origin/main` `1edb9dd`,
Gitleaks 8.30.1 scanned 990 commits with redaction and reported no leaks. Both
the full and production-only npm audits reported zero vulnerabilities, and the
SQLx SQLite vendor-provenance check passed. These checks do not replace the
remaining RustSec and release review.
A freshly built Tauri-free native Studio server with the patched pin also
completed an existing-module workflow through the official MCP SDK over HTTP
and the real local 7B model. The disposable origin remained unchanged before
test review; syntax and isolated behavior checks passed and the reviewed file
was delivered after approval. The native server was retained at
`/private/tmp/aruvi-preserved-native-cefeb/aruvi-studio-server`, SHA-256
`0ea56edf4e5cd5f90c1a54c0989eb3936da73cf4cb75ae1ae486aebb54371cf9`,
and its temporary Cargo target was cleaned. This is one native sample; the
subsequent container validation and deployment are recorded above.

## Repeated-edit guard branch deployment (2026-12-08)

Hosted clean-image run `48069685480` passed ARM64 and AMD64 for runtime
`e65d30d5a0205edddd0eadb656e22ec8215d60ce`. The ARM64 archive SHA-256 was
`5d35d22a3894b46305c2814388ee0dd037660dd4d24187ef7f3676b60a35ab55`;
the revision, all 24 OCI blob hashes, config, imported manifest and 11 layers
were verified. The worktree now runs image
`sha256:4ab3e2409b17104025cba2787229f971cf27b05c865cc59a632fa2e7ac16b318`.
The source database and consistent predeployment backup passed `quick_check`,
with no recorded active jobs. The backup is
`/private/tmp/aruvi-deploy-e65d30d5/final-predeploy.db`, SHA-256
`23eb0874a84a64db52869c2e2d9c6527147067a651d1993a1a5f51023383c01c`;
the previous image is tagged `aruvi-studio-worktree-backup:pre-e65d30d5`.

Restart acceptance passed product persistence, PDF, mobile/MCP authentication
and published-origin protection. The deployed UI passed phone and desktop
layout checks across 13 sections, and real local 7B MCP Copilot and coding
checks passed. The current URL is `http://127.0.0.1:55096/remote`; its port
can change on recreation.

A disposable Aruvici protocol-candidate service at `33e5a08` also ran against
this exact Studio image via the authenticated host relay. A headless browser
cancelled a running fixture test before publication, retried it, inspected the
verified OCI artifact and queued a distinct successful Rust/OCI build. MCP and
browser checks rejected invalid relay credentials and a deploy operation. This
uses a synthetic repository and an unmerged service candidate; it does not
validate a deployed Aruvici service, a real product pipeline or staging.

Before deployment, a disposable two-file workflow on this exact image stopped
at the test gate because the real 7B model produced the first file but omitted
`src/index.js`. The disposable remote remained unchanged. Prior native samples
for new, existing and linked modules passed, while another existing-module
sample failed behavior review. These samples demonstrate variable model quality,
not reliable task completion; review gates remain necessary. Full desktop
parity, physical audio, merged integration and VPS staging remain open.

A separate disposable existing-module workflow on this exact image passed:
browser approval of both gates, syntax and independent behavior checks,
work-item workspace override isolation, and delivery to a disposable Git
origin. Real Piper speech generation and Whisper transcription passed through
the deployed MCP service. A continuous browser-voice fixture used synthetic
Piper audio, real Whisper and the local coding model; the transcript had one
word error in nine and the reply reached simulated browser speech. Physical
microphone capture and audible playback were not exercised.

For the same runtime revision, hosted test run `48069685388` passed both the
headless binary check and an official TypeScript MCP SDK standalone-stdio
lifecycle/workflow using a simulated provider. Separately, a native server at
that revision used the official SDK over HTTP for a real 7B existing-module
workflow; both approval gates, syntax and isolated behavior checks, and delivery
of the reviewed file to a disposable Git origin passed. Those checks did not
establish real-model stdio or staging acceptance.

The native real-model fixture now supports `--transport stdio` with the official
SDK and a standalone MCP binary. A freshly built native binary passed the SDK
stdio product/area/work-item lifecycle and persistence test. Two real 7B
existing-module stdio workflows reached plan approval: the first failed the
independent behavioral review before delivery, while the second passed syntax
and behavior checks and delivered the reviewed file to its disposable Git
origin. The bridge and standalone process exited after each run. A later HTTP
regression through the updated bridge reached plan approval but the workflow
action returned a redacted MCP `tool_error`; its cause was not established and
the disposable origin remained unchanged. These samples do not establish
consistent model quality or staging acceptance.

The native fixture now reports bounded workflow test-artifact status and exit
information after an action error without printing provider response bodies. A
real-model control deliberately configured a missing test file; through both
official-SDK HTTP and stdio transports, the artifact identified that failure
and the disposable origin remained unchanged. A subsequent normal HTTP
new-module workflow passed syntax and behavior review and delivered the reviewed
file. The original redacted HTTP error's cause remains unknown; the new
diagnostics cannot retroactively recover its removed fixture data.

## Real coding model failures and repeated-edit guard (in validation)

Two disposable workflows using the current `e8604d53` image and the real local
`qwen25-coder-7b-q4` model failed their configured syntax gate: a multi-file
task produced invalid JavaScript, and an existing-module task repeated a
replacement after rereading the file and produced an unmatched brace. Both
stopped before delivery and left the disposable Git remote unchanged. The model
and its tool decisions are nondeterministic; these failures do not negate the
earlier successful sample or establish a general failure rate.

The coding tool's repeated-replacement guard now retains the last successful
replacement across reads. Repeating it requires `allow_repeat=true`, and when
reading is available the relevant current lines must still have been read.
The coding prompt also states that line replacement removes the inclusive
selected range and requires retained lines to be included in the new content;
the failed existing-module sample had removed the original export while trying
to insert a function.
This addresses the observed repeated-edit sequence, not every way a model can
produce invalid or incorrect code. Focused guard and simulated tool-loop tests
passed as part of the headless Rust suite (402 passed, eight ignored), and
strict headless Clippy passed. Clean-image validation and branch deployment
subsequently passed as recorded above; a real-model container sample failed its
test gate and remains a model-quality limitation.

A freshly built native server at `e65d30d5` subsequently completed a separate
real 7B-model MCP product-to-delivery fixture. Its generated JavaScript passed
syntax and isolated behavior checks, the disposable origin stayed unchanged
until test approval, and the reviewed file was delivered afterward. This is a
single new-module sample; it does not establish that the earlier multi-file or
existing-module failures are fixed, or validate the container image. A second
native run extended the existing math module, preserved its original function,
passed independent behavior checks for both functions and delivered the reviewed
file after approval. `--scenario extend-module` on the native fixture repeats
this task. The earlier failure remains part of the evidence; model behavior can
vary between runs.
After adding the native fixture's origin check for workflow errors, another
new-module run also passed. The error-path check itself was not exercised by
that successful run.
The same native server and model subsequently passed a separate two-file
scenario with `--scenario multi-file`: both files passed syntax checks, a
network-isolated review checked their behavior and import relationship, the
origin was unchanged before approval, and both reviewed files were delivered.
This single success does not erase the earlier failure or establish general
model reliability; clean-image and container revalidation remain pending.
A further existing-module run reached test review with the origin unchanged,
but failed the isolated behavioral assertions and stopped without test approval
or delivery. The fixture now distinguishes Git inspection errors from missing
files when checking the disposable origin; this run exercised the successful
inspection path, not a forced inspection error.

## Planner snapshot image and branch acceptance (2026-12-08)

Hosted clean-image run `48062301006` passed ARM64 and AMD64 for
`e8604d5336fc00f0d80194ffd4b3d36e412653c8`. The ARM64 archive checksum,
revision, all 24 OCI blob digests, imported manifest and 11 layers were
verified. The isolated worktree now runs image
`sha256:4bde4d023901510b549cf22733c4e6bbd6af99544565d00eb9a0b32d3f768563`.
Before deployment the database and a consistent backup passed `quick_check`,
with no recorded active jobs. The backup is
`/private/tmp/aruvi-deploy-e8604d53/final-predeploy.db`, SHA-256
`f5a15654dcdb38c4e51d1fa3ec03e2452c8d2acad17fcd4d7ba59e8cd8ad53e7`;
the previous image is tagged `aruvi-studio-worktree-backup:pre-e8604d53`.

Restart acceptance passed product persistence, PDF, MCP and mobile authorization
and published-origin protection. The deployed browser passed phone and desktop
layout checks across 13 sections; published-port MCP origin checks and real 7B
MCP Copilot and coding checks also passed. On the exact image a disposable
browser fixture verified export of an earlier Planner snapshot after a later
proposal. A separate Docker fixture used the real 7B model for two proposals,
verified both downloaded snapshots and confirmed the requested hierarchy through
MCP. The current branch URL is `http://127.0.0.1:55086/remote`; the port can
change when the container is recreated. Native-window and physical-audio
acceptance, complete desktop parity, integration and VPS staging remain open.

## Rust debug artifact cleanup (2026-12-08)

After the local checks finished and no Cargo or native Studio server process
was running, `cargo clean --profile dev` removed 7.6 GiB of rebuildable debug
artifacts from this checkout. The current native server was copied to
`/private/tmp/aruvi-preserved-native-e8604d53/aruvi-studio-server` (SHA-256
`c497262847980150fa3493520d567c1f3cf9e1b6c6d85ef94d863ba3479950cc`);
the older desktop binary was also retained in that directory. Neither running
container nor persistent data was removed. The Mac reported 40 GiB available
after cleanup. Cargo will rebuild debug artifacts when needed.

## Planner proposal snapshot parity (in validation)

The browser can now download the captured proposal and draft from an earlier
Planner message, even after later proposals or product selection changes. The
server renders that snapshot with current catalog context for the product
selected when the proposal request began, and the packet labels the context as
collected at export time. A missing product rejects the export rather than
silently switching scope. Snapshots live in the page session and are not an
immutable audit history. Existing staged-design export is unchanged.

Native endpoint tests cover authentication, missing and selected product scope,
hidden-example settings and safe HTML rendering. A disposable browser test creates two proposals,
changes the product name and selection, and confirms the first download retains
its earlier proposal and original scope with current catalog context. The
headless Rust suite passed 402 tests with eight ignored; strict Clippy passed.
The desktop-feature Rust suite passed 444 tests with nine ignored, and all 143
frontend unit tests passed. Clean-image, deployed and native-window validation
remain pending.

A disposable native Studio server and the real local 7B coding model then
created two successive Planner proposals. Browser downloads preserved each
proposal's own draft: the first contained the requested area without a capability,
and the second included the subsequently requested capability. The catalog remained unchanged
before confirmation, and MCP confirmation created the requested hierarchy.
The optional `--proposal-snapshots` mode of `scripts/test host-planner` now
provides the corresponding Docker fixture; its clean-image run is pending.

## Workspace guard and relay deployment (2026-12-08)

The worktree app and PDF service now use the hosted clean ARM64 image from
`4de55d79f833b5baabc9355d8edef87da33640ef`, Docker image ID
`sha256:52300fde707ff1f08da6d6ce5e344336ecbce7bbad4520dada66235e4be87d36`.
Hosted image run `48055726860` passed ARM64 and AMD64. The downloaded ARM64
archive SHA-256 was `7822e9c6499176851da8da763b256894d19389c2f37b8d417326730bdd595afc`;
all 24 OCI blobs, the revision, architecture, imported manifest, config and
11 layers were verified. The running database and consistent predeploy backup
passed `quick_check`, with no recorded active jobs. The backup is
`/private/tmp/aruvi-deploy-4de55d79/final-predeploy.db`, SHA-256
`a441e26b205753a0cb78f081910a9cc69cbe0c24f1e5d6ac852b8e618a9ac6b5`;
the preceding image is tagged `aruvi-studio-worktree-backup:pre-4de55d79`.

Restart acceptance passed persistence, PDF, MCP/mobile authentication and
published-origin protection. On the exact image, the portfolio and workspace
browser/MCP cases passed, the two-container content and root guard fixture
passed, and the PDF outage failed closed. The deployed app passed phone and
desktop layouts across 13 sections, browser-origin checks, and real 7B MCP
Copilot and coding assertions. Its dynamic URL was
`http://127.0.0.1:55081/remote`. A disposable fixture using this exact image
then passed a real 7B product-to-delivery workflow, browser plan and test
approvals, enabled/disabled skill filtering, workspace override isolation,
and generated-code syntax and behavior checks. The deployed app also passed
real browser streaming and a synthetic Piper-to-Whisper continuous voice turn.

The exact image subsequently streamed and verified a real 268,435,457-byte
artifact through Docker Studio and the authenticated host CI relay in 513
writes; tampered bytes were rejected. The save picker and Aruvici service were
disposable fixtures, and the intermittent networking issue's cause remains
unknown. Hosted application test runs `48055740142` and `48055726810` passed.
Native-window and physical-audio acceptance, merged integration and VPS staging
remain open.

## ARM64 container revalidation (2026-12-08)

Hosted clean-image run `48055014177` passed both architectures for
`51ca51892735f794c4893773f75cb6eed7c15813`. The ARM64 archive checksum and
all 24 OCI blob hashes, architecture and source revision were checked; Docker
imported manifest `sha256:f238a137b35afb9d0277be76b0b40f6d5a016509f4276f19441d1bcc5c2afa62`.
Two disposable Linux Studio containers sharing a database passed five concurrent
browser/MCP content-guard races and the workspace-root conflict checks. An
independent disposable Aruvici service and authenticated host relay streamed
and verified a real 268,435,457-byte artifact through this Docker Studio image
in 513 writes; the browser rejected tampered bytes. Its save picker was
simulated. The earlier intermittent relay failure's cause remains unknown, so
this successful run does not guarantee connectivity under all conditions.

The later test-only `4de55d79` image passed clean validation and is now running
in the worktree as recorded above. Native-window, physical audio, accepted
integration and VPS staging remain open.

## VPS staging preflight recheck (2026-12-08)

Read-only checks found the `dockerapps` Studio operations checkout clean at
`1edb9dd`, rootless Docker 29.9.2 and Compose 5.6.1 available, 154 GiB free,
and the reserved Studio Compose staging port 20280 unbound. The existing native
Studio health endpoints on 8787 and 8788 returned HTTP 200, and both Model Host
containers reported healthy; the staging Model Host health endpoint on 21680
returned HTTP 200. No VPS data, checkout, service or ingress was changed. The
checkout must still be updated to the exact merged revision after Mac
integration acceptance; this preflight is not a staging deployment.

Authenticated read-only discovery returned two installed VPS staging models:
`smol-test` (the Model Host's 135M text plumbing fixture) and `sd-v1-5` (image).
No dedicated coding or voice model was advertised. The staging host container
has a 6 GiB memory limit; the VPS reported 31 GiB total and 29 GiB available at
the time of the check. A staging coding-model choice and any change to that
shared host's model inventory or resource limit remain open. The small text
model can validate connectivity but does not establish coding-model quality.

## MCP guarded file writes (in validation)

`aruvi_repositories.write_repository_file` and its `repositories.files.write`
alias now accept an optional `expected_content` or `expectedContent` baseline.
The server reads and compares the file while holding the same workspace database
write lock used by guarded browser saves. A mismatch or missing file rejects
the write. The baseline is optional for compatibility; legacy writes without it
remain last-write-wins, and independent filesystem writers can race the check.

Native Rust and disposable HTTP MCP/browser tests passed for a stale MCP write
after a browser save, a successful current write, stale browser save rejection,
an empty baseline and the legacy behavior. The complete workspace browser flow
also passed against the rebuilt native backend, including the MCP conflict case.
Its disposable repository remains at `/private/tmp/aruvi-mcp-guard-pb85B0`
(18 MiB); automatic review rejected recursive cleanup. The complete headless
Rust library suite passed 401 tests with eight ignored, and strict headless
Clippy passed. Clean-image and worktree validation passed as recorded above.

An additional disposable fixture raced a browser save and MCP write against
the same baseline through two native server processes sharing a database. In
five races exactly one writer succeeded and its contents persisted. A matching
two-container fixture rejected the preceding `09b83143` image, which does not
implement the MCP content guard. The new image passed the same two-container
fixture as recorded above.

## CI relay connection resilience (in validation)

An expanded disposable fixture streamed a real 268,435,457-byte Aruvici
artifact through Docker Studio and its authenticated host relay. One run
completed with 513 verified writes; two earlier runs aborted safely after the
container reported the relay offline, while the relay and Aruvici processes
remained running and the relay was reachable from the Mac. The underlying
intermittent connection cause has not been established.

Studio now retries connection failures at most twice with short backoff before
writing any request. It never retries after sending request bytes, because a
queue or cancellation may already have taken effect. Focused Rust tests cover
recovery after failed connections and no replay after an accepted connection
closes without a response. A rebuilt native server streamed the same large
artifact through a real disposable relay, verified its digest and rejected
tampered bytes. The headless Rust library suite passed 399 tests with eight
ignored before the final additional no-replay test. Clean-image and disposable
Docker validation and worktree deployment passed as recorded above. The change
cannot guarantee recovery from
longer outages or resolve an unknown underlying Docker networking problem.

## Portfolio summary parity

The web portfolio summary now shows the desktop's strategy and domain counts,
unlinked product names, product description or vision, status, lifecycle, health
and strategy labels. The isolated browser/MCP portfolio fixture passed with
current HTML and the deployed backend image, including scoped counts, updates
and HTML-like text rendered as text. The complete isolated remote suite passed
83 tests with two skipped, and its PDF outage check passed. The clean image
and deployed branch validations are recorded above; native-window parity is not
established.

## Current-image scoped Model Host revalidation (2026-12-08)

A disposable native Model Host candidate `ffb4cfb`, with a private copy of
the real 7B coding model and a fresh inference-only credential, was tested
against the exact deployed Studio image `09b83143`. The credential discovered
the model and was denied access to the management API. Studio MCP completion
and general Copilot, browser API streaming and headless-browser streaming all
passed; generated JavaScript passed independent assertions in a network-isolated
container. The temporary host and data were removed. This does not deploy the
host candidate or change the management-capable credential used by the current
coding-validation host and foreground watcher.

An isolated native Studio bundle was also retried with its own fixture database
and loopback frontend. Its process started, but computer use again reported
`cgWindowNotFound`, so no native controls were observed; the fixture and frontend
were stopped. Native-window parity and physical audio remain unverified.

## Current-image model and workflow revalidation (2026-12-08)

On the deployed `09b83143` worktree image, authenticated browser streaming
returned a real local 7B coding-model response. A synthetic microphone test
sent Piper speech through real Model Host Whisper and a real coding model in a
continuous browser voice turn; the nine-word fixture had zero transcription
errors and the reply reached simulated browser speech. This does not test a
physical microphone or audible playback.

A separate disposable container using the exact image completed a real 7B
new-module workflow with browser plan and test approvals, enabled/disabled skill
filtering and a work-item workspace override. The generated file passed syntax
and independent behavior assertions, the product's default workspace remained
unchanged, and the disposable Git remote remained unchanged before approval.
The workflow completed delivery after review. This is one model sample, not a
guarantee of coding quality or proof of full desktop parity or staging.

## CI diagnostics deployment and client recheck (2026-12-08)

The worktree app and PDF renderer run the clean ARM64 image built from
`09b831436ea7b46974d93d2edc79b6c7a8b7ec18`, Docker image ID
`sha256:7c0d68354f5dcd1dcad25e5c14b6d7ad32031ae9836b6e38a187840d589f4bea`.
Hosted image run `48046380941` passed ARM64 and AMD64; both hosted application
test runs also passed. The downloaded ARM64 archive checksum, all 24 OCI blobs,
source revision, architecture and imported manifest and 11 layers were checked.
Before switching, the existing database passed `quick_check`, no recorded work
was active, and a consistent backup at
`/private/tmp/aruvi-deploy-09b83143/final-predeploy.db` passed `quick_check`
with SHA-256 `1ad02fe0c76602d05392477c91f1add3d2047a0130da2ac7941819e7bb6d7ee0`.
The prior image is retained as `aruvi-studio-worktree-backup:pre-09b83143`.

After deployment, restart acceptance passed persistence, MCP/mobile credentials,
published-origin protection and PDF rendering. The exact-image simulated CI
browser fixture passed the new diagnostics copy and clipboard rejection checks,
along with existing CI/MCP actions. The deployed app passed phone and desktop
layout checks across 13 sections, published-port MCP origin checks, and a real
7B general Copilot and coding request through MCP, including independent code
assertions and token-limit handling. The current dynamic URL is
`http://127.0.0.1:55063/remote`. These checks do not establish complete desktop
parity, physical audio, a deployed Aruvici service, merged integration or VPS
staging acceptance.

The standalone client's draft security PR now also corrects its sharing guide
to identify Studio's actual standalone pin. Its Linux and macOS checks passed.
Studio's pin guard confirmed the manifest, consumer, lockfiles and vendored copy
agree; a RustSec scan of the client lockfile found no advisory using the local
2026-12-08 database, with the existing crates.io index warning. The updated
client PR is not yet merged or consumed by Studio.

## CI diagnostics parity (2026-12-08)

The browser CI run panel now copies the same selected diagnostic fields as the
desktop panel and reports clipboard failures. The isolated CI browser fixture
passed with source HTML against the previously deployed backend image, checking
the copied JSON, denial feedback, CI operations and MCP reads. The updated HTML
still needs a clean image build and deployment before it is available in the
branch environment. This does not establish complete desktop parity or a
deployed Aruvici integration.

## Scoped host upgrade and rollback rehearsal (2026-12-08)

The running separate coding-validation host uses revision `583b730` and
registry version 3. The inference-scope candidate `ffb4cfb` is descended from
that revision but contains additional Model Host changes. A private SQLite
backup of the running host's registry and an independently checked copy of its
installed 7B coding model were used with synthetic credentials and separate
loopback host processes. The candidate denied the inference token on a
management route and completed real model inference; after it stopped, the
prior host binary reopened the same copied registry and also completed real
inference. Registry version and every copied model row were unchanged. The
running validation host and shared host were not changed. The second registered
model's file was not copied or tested, and this is not a real deployment or a
guarantee for active requests or every rollback condition.

The check is now repeatable via `bash scripts/test scoped-host-upgrade` with
explicit registry, model and binary paths. Its full real-model run passed, and
an unsafe model identifier was rejected before copying. The fixture clones or
copies model data into private temporary storage, uses synthetic credentials,
and removes its isolated processes and data. Before altering the actual host,
its environment configuration, artifact build, user host choice and safe
transition still need resolution. The candidate worktree's committed staging
port also differs from the current shared organization reservation; the
separate main checkout contains uncommitted environment-adoption changes that
were not modified.

## Current-image provider and workflow revalidation (2026-12-08)

The deployed `ac41759e` image passed the complete isolated 71-test workflow
suite and its delivery postchecks. These included simulated DeepSeek speech
transcription and synthesis through browser, API and MCP, OpenAI-compatible
speech, Anthropic streaming and error/usage handling, continuous voice, and a
product-to-delivery MCP workflow. This does not verify live third-party
credentials or physical audio.

An initial filtered provider run passed all four selected tests but the host
fixture then incorrectly demanded artifacts from unrelated workflow tests and
exited nonzero. The wrapper now always checks the independent safety invariants
and explicitly skips full-suite delivery postchecks when any extra Playwright
arguments are supplied. A repeated filtered run passed and printed that
limitation; a separate unfiltered run passed all 71 tests and all postchecks.

## Launchd watcher integration fixture (2026-12-08)

The actual LaunchAgent manager and watcher were exercised together using a
temporary home and checkout, a disposable Studio container with persistent
fixture data, and two simulated inference-scoped Model Hosts. The watcher
verified that each token was denied a management route, configured a provider,
followed a host-port and token change without replacing its provider ID, and
completed MCP inference before and after rotation. It revalidated the scope
after an actual launchd process restart, observed a Studio outage, and resumed
inference with the same provider ID after the Studio container restarted.
The temporary plist and logs were private and contained none of the synthetic
credentials, and the test removed its service, container and temporary data. Reproduce on macOS
with `bash scripts/test native-model-host-launchd-integration`; it uses the
worktree image by default, or `ARUVI_TEST_APP_IMAGE` to select a candidate.
This uses simulated hosts and a temporary launchd service. It does not install
the branch login agent or establish behavior across logout/login.
The same fixture passed again against the deployed `e8604d53` image: it
followed simulated scoped-host and token rotation, retained the provider ID,
recovered from watcher and persistent Studio restarts, and removed the service
without logging fixture credentials.

## Opt-in worktree watcher service (2026-12-08)

`scripts/native-model-host-watcher` can render, install, inspect and remove a
per-worktree macOS LaunchAgent for the existing recovery watcher. The caller
must explicitly select the Model Host checkout, installed model and credential
scope. The plist stores paths and configuration but no token; the watcher reads
the host's private environment at runtime. The agent uses private worktree logs,
refuses an existing service or file, checks ownership before removal, and keeps
its file if launchd state cannot safely be established. It does not start Docker
or Model Host, install a model or assign agent bindings.

Seven focused tests passed, including real launchd bootstrap and full
install/status/restart/remove using disposable paths and a synthetic watcher. Existing
watcher tests passed 24 cases, and its isolated Docker recovery fixture passed
against the current branch image. The portable unit cases also passed in a
Linux Python container; two real-launchd cases were skipped there. Rendering the actual branch configuration
and checking status confirmed no token in the plist and no installed service.
The full `scripts/test unit` command passed with the portable watcher tests
included; the dedicated live launchd run exercised the two additional cases.
Hosted test runs `48041588337` and `48041595465` and clean ARM64/AMD64 image
run `48041587564` passed for the watcher-service commit `8554c74e`.
No persistent branch LaunchAgent has been installed, and logout/login startup
has not been tested. The separate coding host itself is still not durable and
the current foreground watcher still uses its existing management-capable
credential; selecting the long-term host and deploying its inference-only
credential remain open.

## Current-image CI relay and native-window recheck (2026-12-08)

The current native headless Studio server and the Aruvici protocol candidate
`33e5a08` were rebuilt from their respective clean tracked sources. With the
deployed `ac41759e` image, a disposable CI service and repository passed MCP
health, targets and runs, browser API health, and the authenticated
Docker-to-host relay; invalid relay credentials and deploy requests were
rejected. The browser cancelled a real running Rust test before package
publication and retried it, and a second browser-queued Rust/OCI build
completed with artifact integrity verification. The fixture used a small
synthetic repository and temporary service, not the deployed Aruvici instance
or a production pipeline. Both local Rust builds exited successfully with the
previously recorded nonfatal `rust-objcopy` stripping warning.

An isolated native app bundle was prepared with a copied fixture database,
separate data directory and keychain service. Its process started, but
computer use returned `cgWindowNotFound` when selecting both the bundle path
and its running bundle identifier. No native controls were observed in this
attempt. The fixture process and its Vite server were stopped; the copied data
remains under `/private/tmp/aruvi-parity-native-HD5HBA`. This does not replace
native-window interaction or physical-audio acceptance.

## Current draft-protection deployment (2026-12-08)

Hosted clean-image run `48035177304` passed ARM64 and AMD64 for
`ac41759e75f8f9330cbab58ea76ccb6d115fe93b`. The ARM64 archive SHA-256 was
`bc81cb11ef6f2a3e1d03b7364eb271462b2892956f76a53411e284882e1c213e`.
All 24 OCI blobs, manifest, architecture, revision and 11 imported layers
were checked. The worktree app and PDF containers now use image
`sha256:aa3cd05adf619ce4a7aabae06f4c9c100bbd5361c7f6cdd0c2abad61bf0fffa5`.
Before switching, SQLite `quick_check` passed, no workflow, agent, CLI or
import jobs were active, and the consistent backup at
`/private/tmp/aruvi-deploy-ac41759e/final-predeploy.db` passed `quick_check`
with SHA-256
`841829d55a8d4f3aade34bd75f1d423b3fc841855df6a8edd2a77b43ac0600c1`.
The preceding image is tagged `aruvi-studio-worktree-backup:pre-ac41759e`.

Restart acceptance passed for persistence, MCP and mobile authentication,
origin protection and PDF rendering. Exact-image browser fixtures passed the
area creation and archive races, Book preview and the large Book browser/MCP
and PDF-content checks. Layout, real 7B MCP coding and browser streaming,
Piper/Whisper MCP and synthetic continuous browser voice passed on the
worktree. A disposable exact-image real-model Planner repository analysis was
confirmed through MCP. The full source web/MCP suite passed 83 tests with two
skipped. Hosted application test runs for this revision were still in progress
when recorded.

Two disposable JSON-mode coding workflows reached review with enabled-skill
filtering and isolated workspace checks. The first produced syntactically
valid code that failed the fixture's independent behavior assertions; the Git
remote remained unchanged. The second passed those assertions and both browser
approval gates. These samples expose model variability and do not establish
general code correctness. The current endpoint after restart was
`http://127.0.0.1:55040/remote`; the port can change. The coding-host watcher
remains a foreground process, physical audio and complete parity remain open,
and this is not merged integration or VPS staging acceptance.

## Product area draft protection (2026-12-08)

The browser's new product-area form previously cleared all three fields when a
creation request returned, even if the user had already started another area.
It now retains newer values, warns before leaving a draft for another product
or browser reload, and ignores an old creation response after a product-scope
round trip. Product creation also retains an area draft that changes while the
new product is being created. A disposable browser/MCP fixture covered these
cases, normal form clearing and actual created-area readback. The full isolated
web/MCP browser suite with the updated source and deployed backend passed 82
tests with two skipped; PDF outage isolation also passed. The frontend suite
passed 143 tests and the frontend build passed. Later clean-image and worktree
deployment results are recorded in the current checkpoint above.

A follow-up protects that same draft if product archiving finishes while the
user is typing, and prevents a missing selected product from silently moving
the draft to another product. Four targeted isolated browser cases passed,
including existing work-edit and archive protections. A subsequent full suite
passed 83 tests with two skipped; the clean-image and worktree checks are
recorded above.

## Scoped credential with the real coding model (2026-12-08)

An isolated Model Host candidate from the clean `codex/studio-inference-scope`
worktree at `ffb4cfb` used a fresh inference-only token and a temporary copy
of the installed `qwen25-coder-7b-q4` model. With Studio image `8c672ffa`, the
fixture denied that token on the host management API and passed model
discovery, Studio MCP coding and general Copilot, browser API streaming, and
headless-browser streaming. The generated JavaScript passed independent
assertions in a network-isolated, resource-limited container. The candidate
process, temporary data and model copy were removed afterward; the branch app
and PDF containers remained healthy. This is one disposable coding sample.
It does not deploy the candidate host or replace the management-capable
credential currently used by the running coding-validation host and watcher.

## Security-patched branch deployment (2026-12-08)

Hosted clean-image run `48026894658` passed ARM64 and AMD64 for
`8c672ffaeb6f34dfbe4e91279a9b5f01b678764c`; later Studio commits only update
documentation and the disposable workflow test's error reporting. Hosted test
runs `48026894861` and `48026905249` also passed for that revision.
The ARM64
archive SHA-256 was
`51c71475778d080b664452374a8928d20570db4bd394a8a48621f328ecd188a1`.
All 24 OCI blobs, the manifest digest, architecture, revision and 11 imported
filesystem layers were checked. Docker identifies the manifest as
`sha256:ddc0c8ded4d61f28b74bc6f1b17fdba8fdd4959444e799cdcfe38aea81a2371e`;
the archive's image configuration digest is
`sha256:f9301483b82f6192a53478e3a89dec687dff40baa583dd85dc61c6499870230b`.
The app and PDF services use that image. Immediately before switching, the
database passed `quick_check`, no workflow, agent or CLI runs were active,
and all five imports were complete. The consistent backup at
`/private/tmp/aruvi-deploy-8c672ffa/final-predeploy.db` passed `quick_check`
and has SHA-256
`145b85d9473ac30ea1865526dbe2546c2a761c5add38dc42eca40930cf95541b`.
The previous image is tagged `aruvi-studio-worktree-backup:pre-8c672ffa`.

The restarted deployment passed product persistence, MCP and mobile
authentication, published-origin protection, PDF, 13-section phone and
desktop layout, real 7B MCP coding and browser streaming, a real Piper/Whisper
MCP round trip, browser audio decoding, and continuous browser voice with
synthetic audio and simulated playback. The isolated exact-image large Book
browser/MCP export, preview interaction and PDF-content fixtures passed. The
large export fixture's first launch failed
because Playwright's expected local browser was missing; the successful retry
used the installed Chrome.
Two additional disposable browser Planner fixtures used the real 7B model to
analyze a repository and to add a capability beneath a selected draft area;
both confirmed the resulting design through MCP. The repository scenario used
one model call with no format or draft retries; the selected-node scenario used
three calls with no recorded format or draft retries. A third scenario added a
capability under an existing catalog area and confirmed it through MCP; it
used two calls and one format retry. These are small samples.

A disposable real-model workflow without JSON mode twice exhausted its
eight-step coding budget and left its Git remote unchanged; the second run
showed repeated invalid model tool actions. The browser fixture now includes
the server's error body when a workflow action fails. A further run with the
previously documented JSON-mode configuration passed browser plan and test
approvals, skill filtering, workspace isolation, syntax and independent
generated-code checks. The model required corrective tool-contract feedback
in that successful sample. This does not establish general model reliability.
Strict all-target Clippy also passed for desktop and headless features with the
updated dependency, with the previously documented local stripping warning.

The current endpoint was `http://127.0.0.1:55019/remote` after restart; its
port may change. The separate coding host and foreground configuration watcher
are not durable services. Physical audio, complete desktop/web parity, merged
Mac integration and isolated VPS staging remain unverified. The security
findings and scan limitations below still apply.

## Rust dependency security refresh (2026-12-08)

A fresh RustSec scan at advisory database commit
`c12b32d91533e8987f841fbe08cb8b77da0058fb` identified three new
`serde_json` advisories in the Studio lockfile: RUSTSEC-2026-0649,
RUSTSEC-2026-0650 and RUSTSEC-2026-0659. The Studio lockfile now selects
`serde_json` 1.0.157, which the same scan no longer flags for these issues.
The scan still reports RUSTSEC-2023-0071 for RSA and 16 maintenance or
soundness warnings; it could not update the local crates.io index. The
previously selected Linux production dependency tree excluded RSA, but the
lockfile finding remains open. The full npm audit reported zero vulnerabilities.
With the updated lockfile, Studio's headless library suite passed 398 tests
with eight ignored and its desktop-feature library suite passed 440 tests with
nine ignored. Both emitted the previously documented nonfatal local
`rust-objcopy`/`libLLVM.dylib` stripping warning. Normal and build dependency
trees did not select RSA for either the Linux ARM64 headless or macOS ARM64
desktop targets; this is not a binary inspection or a clean lockfile scan.
Clean-image and deployment acceptance of the update remain pending.

The standalone model client's lockfile and minimum `serde_json` dependency
were also updated in draft [PR #2](https://github.com/vivasaayi/aruvi-model-client/pull/2).
Its 67 unit tests passed locally and its current RustSec scan reported no
advisories (with the same crates.io index warning). Linux and macOS hosted
checks passed for both the lockfile and minimum-version changes. Consumers must update their client revision and resolve
their lockfiles to receive that constraint. Studio currently pins the earlier
client revision but independently selects the patched `serde_json` version.
An isolated downstream Cargo fixture using the client candidate rejected an
exact `serde_json` 1.0.149 requirement and resolved successfully with an exact
1.0.157 requirement; this checks dependency resolution, not all consumers.

## Current native Docs export (2026-12-08)

A locally built `081c0f04` desktop binary and current development frontend
ran in a separate ad-hoc-signed app bundle against a copied fixture database.
The native UI exported Docs HTML using the runtime-free renderer. AruviStudio
wrote its normal export file at
`~/Documents/AruviStudio/exports/desktop-parity-fixture-overview.html`; the file
was left in place. Its 15,993 bytes had SHA-256
`a83642b1c1a76158910da3c4a70ad38a9a87b5d477126e1a62b85ee284413897`
and included the fixture product and both edited hierarchy names. This checks
one native export and does not establish full desktop/web parity or deployed
container acceptance. The clean images for the later chapter-refresh candidate
are still pending. A separately built native headless server at the current
source passed the isolated browser Book preview, Docs unsafe-reference export,
and nested Docs/Book MCP and browser scoping checks. Strict all-target Clippy
also passed with desktop features enabled; the local reduced-debug build
repeated the `rust-objcopy` warning described below.

## Desktop chapter loading and refresh (2026-12-08)

A current `081c0f04` native desktop binary and current development frontend
were run in an isolated app bundle with a copied fixture database. A Book
chapter opened its populated area editor, and an area rename persisted in the
fixture. A capability rename persisted in management but its open chapter
remained stale. Source inspection also found that a delayed load could be
cancelled by its own state update, consistent with the earlier loading hang.
Chapter loads now use a
product- and area-scoped query invalidated by hierarchy changes and explicit
overview refresh. Delayed completion, refresh after a change and retry after
failure passed browser tests. With the updated development frontend and the
current native backend, a second capability rename appeared immediately in the
open chapter after save. This uses disposable data and is a narrow native sample,
not complete desktop parity. The full mocked-desktop browser suite passed 90
tests with one worker; the frontend build, 143 frontend unit tests and
terminology check also passed. Clean-image and deployed validation for this
frontend change remain pending. The desktop-feature Rust
library suite for `081c0f04` passed 440 tests with nine ignored.

## Docs rendering without a JavaScript runtime (2026-12-08)

The production Docs path now passes the typed snapshot directly to Rust
assembly without creating a QuickJS runtime or value containers. QuickJS
error types and test-only comparison paths remain. The bounded input and
output checks and cooperative deadline remain, but native allocations are
not a strict process-memory cap and individual operations may not be
interruptible. The public renderer matched the legacy path in three locales;
a captured desktop fixture with more than 2,000 work items matched the typed
production Docs output as well as the existing Book comparisons. The headless
library suite passed 398 tests with eight ignored, the non-test headless
library check and strict all-target headless Clippy passed. The local
reduced-debug toolchain repeated its `rust-objcopy`/`libLLVM.dylib` warning;
the checks exited successfully. Desktop-feature, clean-image, deployed UI/MCP,
integration and staging validation for this change remain pending.

## Typed Docs assembly arrays (2026-12-08)

Docs assembly no longer creates sorted-work or reference arrays in QuickJS
when the matching typed inputs are present. Legacy and mixed-input callers
retain their required arrays. An assembly comparison exercised all four typed
and value work/reference combinations against the legacy output, and the
headless Rust library suite passed 398 tests with eight ignored. The outer Docs
assembly still uses other QuickJS containers, and desktop-feature, clean-image
and deployed validation for this change remain pending. The local reduced-debug
build repeated the documented `rust-objcopy` warning; tests exited successfully.

## Typed Docs chapter inputs (2026-12-08)

Docs assembly now sends a typed chapter number, area, work and references
directly to the chapter renderer when the complete snapshot is available,
without allocating a JavaScript object or arrays for each chapter. Partial and
legacy inputs retain the value-container path. A fixture with hierarchy, work
and references compared typed output against that path; missing work and an
expired deadline were rejected. Additional comparisons passed for each mixed
typed/value work and reference combination. The reduced-debug test build
warned that `rust-objcopy` could not load `libLLVM.dylib` while stripping debug
information; the test itself exited successfully. The full headless Rust library suite passed
397 tests with eight ignored. The outer Docs assembly still creates QuickJS
containers; this change does not complete its migration, and desktop-feature,
clean-image and deployment validation remain pending. Scoped rebuildable Rust
development artifacts were cleaned after testing when Mac free space fell
below 2 GiB; no database or deployment data was removed.

## Current candidate deployment and VPS smoke (2026-12-07)

Hosted clean-image run `47982795876` passed ARM64 and AMD64 for
`1f2fce1befa3d8e9c46d781b8d61da06c0b38751`; the hosted test run
`47982795816` also passed. The ARM64 archive SHA-256 was
`4d90186bd2bb72c7cca111ac5f2f157c3d02ba3221d050cffe5d1643fa854b82`.
All 24 OCI blobs, source label, architecture and 11 imported layers were
verified. The worktree app
and PDF containers now use image
`sha256:9e8807d24f6b2af821a14ddde4977426010ce52bac8c8991c91477d16e0ba9c7`.
Immediately before switching, SQLite `quick_check` passed and no jobs were
running. The backup at `/private/tmp/aruvi-deploy-1f2fce1b/final-predeploy.db`
has SHA-256 `c49e28495d83a1e0eedc4cf30f7e326fa0a1099032d52d8abd40f292ac400264`;
the preceding image is tagged `aruvi-studio-worktree-backup:pre-1f2fce1b`.

Restart acceptance, product and PDF persistence, MCP and mobile authorization,
origin protection, 13-section phone/desktop layout, Book preview, real 7B MCP
and browser streaming, Piper/Whisper and browser WAV decoding passed. The large
Book browser/MCP download and PDF-content fixture also passed on this image. A
disposable exact-image workflow passed real model coding, skill filtering,
workspace isolation, browser approval gates and generated-code assertions.
Continuous browser voice passed with synthetic input, real speech/coding models
and simulated playback. The dynamic endpoint was `127.0.0.1:55009` after
restart. The worktree coding host and configuration watcher are not durable
services, and physical audio and complete desktop parity remain open.

The AMD64 archive SHA-256 was
`93805cd2580730eeb4b8fc663363010b7fe1ff10dc3caa9225af32427357a2c4`.
Its checksum, 24 OCI blobs, source revision and 11 layers were verified after
transfer and import on the VPS. A temporary rootless container with tmpfs data
and a loopback port passed health, MCP discovery, authentication and
foreign-origin rejection. The container, imported image and transferred archive
were removed; the existing Model Host staging and production services remained
healthy. This is not persistent staging, ingress, real-model or PDF acceptance.
The shared environment contract still requires an accepted merged revision on
Mac integration before deploying the same revision to isolated VPS staging.

## Desktop Product Book edit shortcut (2026-12-07)

The isolated native Tauri fixture became accessible again. With its older
`d5940a47` backend and the current development frontend, opening a Product
Book chapter's Edit Product Area action showed a blank edit form. The product
detail route unconditionally reset the workspace selection on mount, clearing
the area selected by the overview. The route now changes the active product
only when it differs, preserving the selected hierarchy when navigating within
the same product. The native fixture then opened the named area with its name
populated. Mock-Tauri browser regression tests also cover the corresponding
area and capability shortcuts; the complete 11-test semantic-tree suite, the
frontend production build, terminology check and diff check passed. A capability
was then created in the same isolated fixture, and the native Product Book
shortcut opened its correctly populated editor. This native sample used a
historical backend, not a newly built desktop bundle; broader desktop parity
remains unverified. A new clean candidate and deployment are needed for this
source revision. On a subsequent fresh launch of that historical fixture, the
overview's chapter stayed at “Loading sections” during a brief recheck; the
cause and current-backend behavior were not established and need investigation.
A further fixture launch returned `cgWindowNotFound`, preventing a repeat.
The frontend unit suite passed 143 tests. A broader mocked-desktop Playwright
run reported 87 passed only after its idle worker was interrupted after more
than five minutes; the process exited 130. A subsequent one-worker run passed
all 87 tests with exit status zero. The earlier parallel-run teardown remains
unexplained. `npm audit --audit-level=high` reported zero vulnerabilities.
The area and capability shortcut regression tests now also submit edited names
to intercepted Tauri commands and verify the exact original record IDs. These
are mocked command checks; the native fixture's save operation was not exercised.

## Branch deployment revalidation (2026-12-07)

The user cleared rebuildable Rust development artifacts and the Mac had about
14 GiB free before deployment. Hosted test runs `47599431863` and `47599425938`
and clean ARM64/AMD64 image run `47599425992` passed for source
`9ff3d9ceebdb3dc4e9ccdeca8700f4042c3f0333`. The ARM64 archive SHA-256 was
`86a8c5fa1b651cc9d40b3e81c4c24f4fe2514c6276f7f4c7884c71725b6d2fbc`.
Its 24 OCI blobs, source label, architecture and 11 imported layers were
verified. The worktree app and PDF containers run image
`sha256:aa99e921b3f6c2f440dbc9859cd438098fb93729eee3b708a7760c1b0a03d342`.
Before the switch the SQLite database passed `quick_check`, no active jobs
were found, and a verified backup was saved at
`/private/tmp/aruvi-deploy-9ff3d9ce/final-predeploy.db` (SHA-256
`bb4430d5feb78ef9a9c1a07ea4e54d5a159affad160927b79a2781273a5dc039`).
The previous image is retained as `aruvi-studio-worktree-backup:pre-9ff3d9ce`.

Acceptance passed after restart for persistence, product, PDF, mobile and MCP
authorization and origin protection. Phone and desktop layout checks covered 13
sections, and the isolated exact-image Product Book preview passed. Real 7B
model MCP coding and browser streaming, a real Piper/Whisper MCP round trip,
and browser WAV decoding passed. A disposable exact-image workflow used real
model inference, browser approvals, skill filtering and a workspace override;
its generated module passed behavioral assertions. Continuous browser voice
passed with synthetic audio, real Whisper and coding inference, and simulated
speech playback. The isolated large Book browser/MCP download fixture also
passed against this image, including its PDF content check. The endpoint was
`http://127.0.0.1:55004/remote` after the
restart; the dynamic port may change. The coding host and its Studio watcher
remain worktree/foreground processes, not durable services. These checks do not
prove physical audio, full native-window parity, merged integration or VPS
staging acceptance. The VPS was reachable with healthy existing Model Host
staging and production containers; no VPS deployment or routing was changed.

## Book rendering without a JavaScript runtime (2026-12-05)

The production Book HTML path now passes the typed snapshot directly into
Rust assembly and does not create a QuickJS runtime or value containers. Web,
print and EPUB modes share that path. Docs still uses QuickJS as a value
container, and test-only legacy paths retain the desktop renderer oracle.
The existing bounded input serialization, output checks and cooperative
deadline remain; native allocations are not a strict process-memory cap, and
individual native operations cannot always be interrupted.

The focused Book suite passed 43 tests with six ignored; five Docs tests and
the captured desktop comparison passed. The captured 2,109-item fixture was
also normalized to current supported work-item types and compared through the
actual typed production Book path in all three modes, including contents and
trim metadata. Full headless and desktop-feature library suites passed (396/8
ignored and 438/9 ignored); strict all-target Clippy passed in both modes. A
fresh native headless server passed the isolated browser Book preview. Clean
images and deployment of this candidate remain pending. Scoped rebuildable
Studio caches were removed after testing because Mac free space fell near
2 GiB; the running app and persistent data were retained.

## Native reference hierarchy inputs (2026-12-05)

Book reference filtering and atlas construction can now use typed hierarchy
nodes without receiving a QuickJS hierarchy array. They retain the legacy
array path and reject calls that provide neither source. Tests compare both
paths, including missing hierarchy and existing bounds. The Book selection
passed 43 tests with six ignored; five Docs tests, the captured desktop-output
comparison, strict headless all-target Clippy and the full headless library
suite passed (396 tests, eight ignored). Top-level Book assembly still creates
other QuickJS containers; desktop-feature, clean-image and deployment checks
remain pending.

## Native Product Book assembly arrays (2026-12-05)

Book assembly no longer creates empty QuickJS arrays for sorted work and
selected references when typed Rust records are available. Legacy and partial
value-based paths still allocate their required arrays. The Book selection
passed 43 tests with six ignored; five Docs tests, the captured desktop-output
comparison, strict headless all-target Clippy and the full headless library
suite passed (396 tests, eight ignored). The runtime still uses other QuickJS
containers. Desktop-feature, clean-image and deployment checks remain pending.
Two older temporary image archives were removed after confirming the previous
worktree image remains tagged for rollback; application data was retained.

## Native Product Book chapter inputs (2026-12-05)

Product Book chapter rendering now accepts typed area, work and reference
inputs without constructing a QuickJS object or empty arrays for each area.
Partial and legacy inputs retain their value path. Shared work/reference scope
helpers continue to serve Docs. The focused Book suite passed 43 tests with six
ignored, the Docs selection passed five, and the captured desktop output
comparison passed. Strict headless all-target Clippy and the full headless
library suite passed (396 tests, eight ignored). Desktop-feature, clean-image
and deployment validation of this candidate remain pending; other Book and Docs
assembly paths still use QuickJS containers.

## Native Product Book back-matter inputs (2026-12-05)

When product, trim, atlas and index are available as typed Rust values, Book
assembly now calls the back-matter renderer without constructing a QuickJS
input object. Partial and legacy comparison inputs retain their value path.
The focused Book suite passed 43 tests with six ignored; the captured desktop
output comparison, strict headless all-target Clippy and full headless library
suite passed (396 tests, eight ignored). Other Book and Docs assembly paths
still use QuickJS containers. Desktop-feature, clean-image and deployment
validation of this candidate remain pending.

## Native Product Book front-matter inputs (2026-12-05)

When product, references and contents are available as typed Rust values,
Book assembly now calls the front-matter renderer without constructing a
QuickJS input object or scoped reference array. Partial and legacy comparison
inputs retain their value-container path. The focused Book suite passed 43
tests with six ignored; the captured desktop-output comparison and strict
headless all-target Clippy passed. The complete headless library suite passed
396 tests with eight ignored. Other Book assembly and back-matter containers
still depend on QuickJS; clean-image, desktop-feature and deployed acceptance
of this candidate remain pending.

## Browser speech decoding (2026-12-05)

The deployed worktree's browser speech-generation form requested real Piper
audio from the native Model Host. The strengthened host-speech fixture fetched
the resulting browser audio blob, decoded it with `AudioContext`, and verified
positive duration, channels and non-silent sample amplitude. This goes beyond
checking the player's duration, but does not establish intelligibility or
physical speaker playback.

## Continuous voice reply handoff (2026-12-05)

The existing continuous voice fixture turned spoken replies off and therefore
did not verify reply playback handoff. It now leaves replies enabled, replaces
the browser speech methods with a test observer, checks that the real model's
reply is handed to speech, and verifies that ending the session cancels the
pending utterance. The deployed worktree passed this strengthened fixture twice
with synthetic Piper input and real Whisper/coding models; the final run had
zero errors in the nine-word transcript. The simulated speech API does not
test a physical speaker or the browser's real synthesis implementation.

## Deployed browser voice paths (2026-12-05)

On worktree image `9d6a1c74`, the continuous browser voice fixture sent
synthetic Piper audio through real Model Host Whisper and a real local coding
model. Its nine-word transcription had zero errors. A separate inline Chat
fixture transcribed the same synthetic speech, retained an existing draft and
inserted the transcript without sending it; it also had zero word errors. A
Planner fixture transcribed synthetic speech, then sent a reviewed and
corrected command to the planner voice endpoint. These are synthetic browser
microphone inputs, not physical microphone or audible speaker acceptance.
The coding-validation host is supervised in the active launchd session but is
a worktree without login startup; Studio's synchronization watcher runs in the
foreground and is not installed as a service.

## Front and back metadata candidate deployment (2026-12-05)

Both ARM64 and AMD64 clean-image jobs in run `47593658445` passed for source
`9d6a1c749edf724006848cf19898ac59f9335464`. The ARM64 archive SHA-256 was
`b38e97011be1cadf00a1486810d0164b4fd71d160400f04225f84f275789012e`.
All 24 OCI blobs, source label and 11 imported layers verified; worktree app
and PDF services now run image
`sha256:613c1c9d9df4e7b6f5fdbc71f6c3a0d657563b185ea95d065c3ba456c2ef0c43`.
An immediate pre-switch SQLite backup passed `quick_check`, with no running
workflow, agent, CLI or import observed. Backup SHA-256:
`100e149c81d391809fb10108cc8d64f62c47f2b39e2c3ba30dcb0e9f8ae9cc05`.
The prior image remains tagged `aruvi-studio-worktree-backup:pre-9d6a1c74`.

Restart acceptance, MCP origin and authorization, 13-section layout checks,
Book preview, real 7B MCP coding and browser streaming, and Piper/Whisper MCP
round trip passed. A disposable MCP-created product rendered front matter,
back matter and table of contents in web, print and EPUB modes and was then
archived. An exact-image real-model workflow passed both browser approval gates,
skill selection, workspace isolation and generated-code assertions. The hosted
PR suite `47593662899` and full push suite `47593658446` passed. The Mac
desktop-feature library suite passed 438 tests with nine ignored.
Native-window, physical-audio and
staging acceptance remain open. Rebuildable Studio dependency caches were
removed before import, preserving application data and tagged rollback images.
Six older temporary ARM64 image archives were later removed, increasing Mac
free space from about 3.3 GiB to 6.2 GiB; database backups, the current
artifact and retained rollback image tags were left in place.

## Live active-agent routing check (2026-12-05)

Read-only MCP routing preflight against the running worktree found all nine
active agents explicitly bound to `qwen25-coder-7b-q4`, advertised by the
separate Studio coding-validation host. This checks enabled records and live
discovery, not every agent's inference quality. The earlier exact-image
product-to-code workflow separately exercised real planning and coding. The
validation host and its foreground watcher are not persistent Mac services.

## Previously visible desktop fixture recheck (2026-12-05)

The older isolated `/private/tmp/aruvi-desktop-parity-uAH5tt` app, which had
previously shown its native Product Book window, was retried with the current
Vite server listening on its configured loopback port. Computer use again
returned `cgWindowNotFound`; the fixture process and Vite server were stopped.
This narrows the observation to the current desktop session or discovery path,
but does not identify the cause and does not establish current native parity.
Mac free space had fallen to approximately 2.4 GiB; removing rebuildable
Studio-local Tauri and Whisper build caches increased it to about 4 GiB.
Those caches will need rebuilding for later native development; no running
container or persistent database was removed.

## Product Book back-matter metadata (2026-12-05)

Back-matter generation time, render mode, node count and metrics now pass as
typed Rust values, avoiding another set of QuickJS object properties. The
value-based comparison path remains. The Product Book selection passed 43
tests with six ignored, the captured desktop-output comparison passed, and the
full headless library suite passed 396 tests with eight ignored. Formatting and
diff checks passed. QuickJS containers remain elsewhere; clean-image and
deployment validation of this candidate are pending.

## Product Book front-matter metadata (2026-12-05)

Front-matter counts, generation time, render mode and metrics now pass between
the Rust assembly and renderer as a typed value instead of being copied into a
QuickJS object. The legacy value-based comparison path remains. The focused
Product Book selection passed 43 tests with six ignored; the captured desktop
renderer comparison passed, as did the full headless library suite (396 passed,
eight ignored). Formatting and diff checks passed. Other front-matter inputs
and assembly containers still use QuickJS, and this candidate has not yet been
validated in a clean image or deployed to the worktree.

## DeepSeek voice protocol recheck (2026-12-05)

The pinned client and Studio routing were compared with DeepSeek's current
[speech-to-text guide](https://api-docs.deepseek.com/guides/asr/) and
[text-to-speech guide](https://api-docs.deepseek.com/guides/tts/). The
implemented standalone ASR and buffered WAV TTS paths, bearer authentication,
8 MiB upload limit and omission of a language parameter match the documented
interfaces. Studio selects these paths using its registered DeepSeek voice
selectors. The client intentionally does not implement the documented WebSocket
TTS transport, PCM output or speed control, and unknown-length WAV does not
prove a complete synthesis. Existing tests use simulated endpoints; this source
comparison is not a live DeepSeek credential or physical-audio test.

## Typed contents candidate deployment (2026-12-05)

Clean-image run `47590892782` passed ARM64 and AMD64 for source
`890b0a3b53d329070a7072a1c836ca165b170d03`. The ARM64 archive SHA-256 was
`703111eb0532a505f4f72b5d3c3205971e444cab9cd693bb3ba04b063ba4fc78`;
all 24 OCI blobs, source label and 11 imported layers were verified. The
worktree app and PDF services now use image
`sha256:cc73a63bdd60f2e7cea1146e8af53c74b70a024378d80aae3227579f4a0a7b36`.
An immediate pre-switch backup passed SQLite `quick_check`, with no running
workflow, agent, CLI or import observed; its SHA-256 is
`e048ce5fc63030824bf7825b4a17930268500514229395d3fa7a06eb62f40710`.
The previous image is tagged `aruvi-studio-worktree-backup:pre-890b0a3b`.

Restart acceptance passed persistence, authorization, MCP origin and PDF
checks. Mobile and desktop-sized layouts, Product Book browser preview, real
7B-model MCP and streaming chat, and Piper/Whisper MCP round trip passed. A
disposable exact-image real-model workflow passed browser plan and test
approvals, skill selection, workspace isolation and generated-code assertions.
Hosted PR suite `47590897410` passed; push suite `47590892967` remained in
progress when checked. Native-window, physical audio and staging acceptance
remain unverified. Mac free space was approximately 3.1 GiB after scoped
cleanup of rebuildable Studio caches and older image archives whose rollback
images remain tagged; database backups were retained.

Follow-up: hosted push suite `47590892967` completed successfully. Against the
running worktree, an MCP-created disposable product and chapter rendered Book
HTML and a matching table of contents in web, print and EPUB modes, and rendered
Docs HTML; the product was archived afterward. This checks the deployed output
for that small fixture, not complete visual or reader parity.

## Product Book native contents result (2026-12-05)

The native Product Book assembly now keeps its typed Rust contents records
through rendering and converts them directly to the returned JSON value,
without first encoding and parsing an intermediate JSON string. The same
bounded serialized-size check remains in place; the legacy value-container
comparison path is retained. This removes one conversion, not the remaining
QuickJS value containers or all transient allocations.

The headless Product Book selection passed 43 tests with six ignored. A
freshly captured desktop export fixture passed the ignored desktop-renderer
comparison; three desktop export browser fixtures also passed. Formatting and
`git diff --check` passed. Clean images, full hosted checks and deployment of
this candidate remain pending.

Follow-up on source `890b0a3b`: the full headless Rust library suite passed
396 tests with eight ignored, and the desktop-feature suite passed 438 with
nine ignored. Clean-image run `47590892782` was still building ARM64 and AMD64
when checked. The running worktree remains on the previous validated image.

## Native-host model discovery monitoring (2026-12-05)

While watching, Studio's helper now also repeats bounded, authenticated host
discovery and verifies that the selected text model remains advertised. A live
host process and unchanged port alone no longer hide a discovery failure or
removed model. It reports and retries failures without printing credentials;
discovery is not a completion or model-quality check. All 24 synchronization
unit tests passed, including malformed discovery and unchanged-endpoint model
loss. The isolated Docker/MCP recovery fixture passed with a local HTTP host
whose advertised model was removed and restored. The foreground watcher was
restarted against the live 7B validation host. It remains opt-in and does not
survive login or Mac restart automatically.

## Native-host disabled-state monitoring (2026-12-05)

The opt-in watcher now reports an explicitly disabled watched provider or
model instead of treating mere existence as readiness. Reconfiguration also
reports the disabled state and does not re-enable either record. The watcher
retries while the state remains disabled and can resume after it is enabled;
it does not establish that a model can answer every request. All 22 sync unit
tests passed. An isolated Docker Studio fixture used the real MCP API to disable
each record, checked both probe and configuration failure, verified the record
remained disabled, and restored it; the existing recovery and host credential
rotation scenario passed in the same fixture. The foreground watcher was
restarted with this code and configured the actual 7B validation provider.
It is not a login service. Hosted full push test run `47588195318` completed
successfully for runtime source `a0bbb617` before this script-only change.

## Lint candidate worktree deployment (2026-12-05)

Docker Desktop's virtual disk was enlarged; the Docker filesystem reported
101 GiB free before deployment. Mac host free space fell from 7.4 GiB to
approximately 5 GiB after importing the image, so the virtual disk's available
space must not be mistaken for free space on the Mac.

Clean-image run `47588195283` passed ARM64 and AMD64 validation for source
`a0bbb617088fb896cebb572cf035f399c455b113`. The downloaded ARM64 archive's
SHA-256 was `e36f529feec5a26674717920b4dbac2e760ca98ec24497456f2447e6b3730f38`.
Its source label, 24 OCI blob hashes, configuration and 11 imported layers
were verified. The app and PDF services run image
`sha256:5243b9b2ca496ea4477398825c12049c005dc8028321a53481ec5626c901efae`.
The immediate pre-deployment SQLite backup passed `quick_check`, with no
running workflow, agent, CLI or import observed; its SHA-256 was
`4b3e33fed9cffafe96d01b0fc2364938ce47b9d834f2fabcf2f72d9bf73b531b`.
The prior image remains tagged `aruvi-studio-worktree-backup:pre-a0bbb617`.

Restart acceptance passed product persistence, credentials, MCP origin,
mobile authorization and PDF checks. Browser layout covered 13 sections at
390 and 1280 pixels, and the isolated Product Book preview passed. Real 7B
model MCP coding and browser streaming passed, as did a Piper-to-Whisper MCP
round trip. On the exact image, a disposable real-model product workflow
passed browser plan and test approvals, skill toggling, workspace isolation,
generated-code syntax and behavior checks. The hosted full test runs
`47588195318` and `47588198916` remained in progress at this checkpoint.
Native desktop window parity, physical audio, merged integration and VPS
staging remain unverified.

Follow-up: pull-request full test run `47588198916` passed. Push run
`47588195318` was still executing Rust unit tests when checked. Against the
same clean ARM64 image, the isolated browser/MCP story hierarchy fixture and
101-child pagination fixture passed; the action comparison is recorded in
`docs/web-parity-audit.md`.
The foreground native-host watcher remained live; a fresh read confirmed that
the validation host advertised `qwen25-coder-7b-q4` and that Studio's enabled
provider used its current port. All 21 native-host synchronization unit tests
passed. This is a point-in-time check, not an automatically restarted service.

## Rust lint and feature-scope cleanup (2026-12-05)

Strict `cargo clippy --all-targets --locked --offline -- -D warnings` passed
on macOS both with the default desktop feature and with `--no-default-features`.
Workflow transition lifecycle and native rendering inputs are grouped in named
internal values. Desktop-only helpers are compiled only with the desktop
feature; the shared server paths remain available headlessly. Seven local
`#[expect]` annotations document the deliberate flat desktop IPC signatures,
direct HTTP error responses, and test helpers that vary independent inputs;
they are not a global lint suppression.

After the final feature-scope changes, the headless Rust library suite passed
396 tests with eight ignored, and the desktop-feature suite passed 438 with
nine ignored. A freshly built native headless server also passed an isolated
Product Book browser preview and an official-SDK real 7B-model workflow,
including generated-code behavior checks and delivery to a disposable Git
origin. Formatting and `git diff --check` passed. Clean Linux images,
the full hosted suite and worktree deployment of this candidate remain pending.
The local checks do not establish native-window, physical-audio or staging
acceptance.

## Product rendering budget cleanup (2026-12-05)

Product Book and Docs assembly now receive their existing output limit and
deadline as a named internal rendering budget. This does not change either
bound. The headless Product Book selection passed 43 tests with six ignored;
the Docs selection passed five tests. Strict all-target Clippy still fails,
with eight library and ten library-test findings. Full-suite, clean-image and
deployed acceptance of this source remain pending.

## Product Book atlas interface cleanup (2026-12-05)

The native reference atlas now receives product ID and name as one named
internal value. The underlying filtering, rendering and size/deadline checks
are unchanged. The focused reference tests passed; the broader headless Product
Book test selection passed 43 tests with six ignored. Strict all-target Clippy
still fails, now with nine library and 13 library-test findings. A clean image,
full suite and branch deployment of this source remain pending.

## Coding-agent cleanup worktree deployment (2026-12-05)

Clean-image run `47584575335` passed its ARM64 and AMD64 jobs for source
`ea4ce53fa56f62218e707425479c176ce00f07f2`; push suite `47584575391` passed.
The ARM64 archive SHA-256 was
`b6fa604cf6f6dc3a52ff6e9547ab63ee838cd76685a1814aeed043426f2d7367`.
All 24 OCI blobs, platform and source revision were verified, and the imported
configuration and 11 layer IDs matched. The worktree app and PDF services now
run image `sha256:bbc3599163ff3c6e98ce8b6d8fddd7a90dcbf1c1719d86c76ab91ea216d95efd`.
The immediate pre-switch online backup passed `quick_check` at
`/private/tmp/aruvi-deploy-ea4ce53f/final-predeploy.db` with SHA-256
`68b865c2de0d29986e5ba336386a0af16b9f4183d88da23ae42c5d1ac5e43bb6`;
no running workflow, agent, CLI or import was observed before switching. The
previous image remains tagged `aruvi-studio-worktree-backup:pre-ea4ce53f`.

Product, mobile/MCP authentication, published-origin protection, PDF and
persistence passed across restart. The watcher detected the restart and
revalidated the provider. Chrome checked 13 sections at phone and desktop
sizes; real local MCP coding and Copilot, browser streaming Chat, and synthetic
Piper/Whisper passed. A separate exact-image real-model workflow passed both
browser approval gates, skill and workspace checks, isolated generated-code
assertions and delivery to a disposable Git origin. The current URL is
`http://127.0.0.1:55064/remote`; it may change. The later commits at this
checkpoint affect test code and documentation rather than runtime source. The
separate pull-request suite was still running. Physical audio, native-window
parity, stable-host coding placement and staging remain open.

## Shared coding-model placement recheck (2026-12-05)

The stable native integration host's worker snapshot showed all five registered
models unloaded at the time of this read. The separate validation host reports
`qwen25-coder-7b-q4` installed, with an 8,192-token context and 7,168 MiB
reservation. Its existing 4,683,073,536-byte GGUF file was independently hashed
and matched `509287f78cb4d4cf6b3843734733b914b2c158e43e22a7f4bf5e963800894d3c`.
The Mac had about 11 GiB available after task-owned build-cache cleanup. The
host's supported local-source installer copies the file; it does not share the
existing installation. Installing it on the shared host would therefore consume
about 4.4 GiB, and using it under the shared host's 8,192 MiB model budget can
evict other loaded models. The worker snapshot is point-in-time, not a guarantee
of inactivity. The shared host's registry, model files and configuration were
not changed. Stable-host coding acceptance remains open.

## Branch Model Host watcher (2026-12-05)

The worktree's opt-in native-host watcher was started in the foreground against
the separate Studio coding-validation host, for `qwen25-coder-7b-q4` with a
10-second polling interval. It configured the existing branch provider and a
subsequent real MCP coding and general Copilot check passed. The watcher remains
a local process, not a login service; it will need restarting if it exits or the
Mac restarts. It can restore the watched provider/model if deleted, as described
in `headless-server.md`. This does not put the coding model on the stable shared
host or remove the existing management-capable credential limitation.

## Coding-agent interface cleanup (2026-12-05)

The coding-agent tool loop now receives its base prompt and recap together in
an internal named structure. External requests and model selection are
unchanged. Three focused headless agent-service tests passed, including coding
trace generation and model revalidation. Strict all-target Clippy still fails,
with 11 library and 15 library-test findings after this change; the headless
test build also emitted existing warnings. The full headless Rust library suite
subsequently passed 396 tests with eight ignored. Clean images and branch
deployment of this source remain pending.

## Current desktop launch recheck (2026-12-05)

The desktop binary was rebuilt from the provider-cleanup source and launched
as a separately signed fixture bundle, with a distinct bundle ID, data path,
keychain service, synthetic tokens and loopback ephemeral bridge. Its Vite
development server returned HTTP 200. The process started and created its
isolated database with 53 migrations and a passing `quick_check`, but computer
use reported `cgWindowNotFound` for both the bundle path and its running bundle
identifier. No native controls were observed. The fixture process and Vite
server were stopped and the temporary bundle removed; the fixture data remains
at `/private/tmp/aruvi-native-parity-20261205/data`. The deployed worktree UI
continued to return HTTP 200. This confirms startup only, not native-window or
physical-device parity.

A follow-up used a fresh fixture bundle path and a reserved loopback port.
After the embedded server's `/health` returned HTTP 200, computer use still
reported `cgWindowNotFound` for both the bundle path and running identifier.
This rules out an early lookup before backend readiness for that attempt; it
does not establish whether the underlying cause is Tauri or the desktop
environment. The fixture process and Vite server were stopped afterward.

A subsequent isolated launch reached HTTP health and was sampled for three
seconds. Its main thread was waiting in the macOS application event loop, not
blocked dropping the temporary startup runtime. Computer use could inspect
Finder in the same session but still returned `cgWindowNotFound` for the
fixture. The sample is at
`/private/tmp/aruvi-native-parity-20261205/sample.txt`; it does not prove whether
the app created a visible window or explain the discovery failure. The fixture
and Vite processes were stopped after inspection.

## Story-detail parity recheck (2026-12-05)

The Product Management story-detail controls were compared with the browser
Work view and MCP; see `web-parity-audit.md` for field and action mapping and
the on-demand pagination distinction. On the currently deployed ARM64 image,
two isolated Chrome fixtures passed nested parent/child operations, task edit
and guarded deletion, stale responses and pagination over 101 child items. A
mocked-Tauri desktop test displayed both fixture tasks. A first browser attempt
could not launch Playwright's absent bundled Chromium; the successful run used
the installed Chrome executable. These are not native-window acceptance.

## Provider cleanup worktree deployment (2026-12-05)

Hosted ARM64 job `47581902018` built and validated source
`692cd78e4a6046a49e7932d09dab468444b369d9`. The downloaded archive's
SHA-256 was `bd5224a91042f53babccc64373260b29c23e790ef9de9288890e5393a67643fb`;
all 24 archive blobs, platform and revision were checked. Its configuration and
11 layer IDs matched the imported image. The worktree app and PDF service run
`sha256:6a9c3e7ab7b5633425a6ac397be13e7b6dc22b92900917f05551096c6b87926e`.
An online pre-switch database backup at
`/private/tmp/aruvi-deploy-692cd78e/final-predeploy.db` passed `quick_check`
and has SHA-256 `245b8d17e07942b92d3ba1fde2ee27bbc9f5b0b46d51898951b4f93cc649c21f`.
No running workflow, agent, CLI or import was observed before switching. The
previous image remains tagged `aruvi-studio-worktree-backup:pre-692cd78e`.

The deployed image passed product, authentication, MCP published-origin, PDF
and restart-persistence acceptance. Chrome checked 13 sections at phone and
desktop widths. Real 7B coding and general Copilot through MCP, browser streaming
Chat and synthetic Piper/Whisper round trip passed. The current worktree URL is
`http://127.0.0.1:55058/remote`; its port may change. The later commits at this
checkpoint change test diagnostics and documentation, not runtime source. A
disposable fixture using the exact deployed image passed a real 7B new-module
workflow with browser plan and test approvals, enabled/disabled skill checks,
work-item workspace isolation, syntax and independent behavior assertions,
and delivery to a disposable Git origin. Both ARM64 and AMD64 jobs in the
clean-image run passed. Pull-request CI run `47581906188` for the same runtime
revision passed the Rust unit and integration suites, Playwright UI suite and
its final failure gate; the separate push-triggered run `47581902072` also
completed successfully. These model samples do not establish general model reliability,
native-window parity, physical audio or staging acceptance.

## Provider repository interface cleanup (2026-12-05)

Provider creation and partial updates now use named internal configuration and
patch structures; the desktop and MCP request shapes and existing validation
and transactional update behavior are unchanged. The full native Rust library
suite passed, including provider protocol, URL and concurrent-update checks.
A freshly built headless server passed the isolated browser/MCP stale-provider
update fixture. The same native server also used the real 7B coding-validation
host for MCP coding and general Copilot, and for buffered and streaming browser
Chat and general Copilot. These samples used the separate validation host, not
the stable shared host. An official MCP SDK real-model workflow failed after
reaching plan approval; its original fixture did not expose the failed action or
cause. A repeat completed plan and test review, checked generated JavaScript
behavior in an isolated container, and delivered the reviewed file to a
disposable Git origin. The fixture now reports the action and a redacted error
category. The first failure remains unexplained; a successful retry does not
establish consistent model behavior. One additional isolated SDK workflow run
also passed plan approval, generated-code syntax and behavioral assertions, and
delivery; it did not reproduce the failure. Strict all-target Clippy still fails: the repository cleanup
reduced its findings from 14 to 12 for the library and from 18 to 16 for the
library test target. The headless build also emits 13 warnings. Formatting and
the focused checks passed, but the modified Rust source has not yet passed a
clean Linux image build or been deployed to the worktree.

## Native Model Host watcher recovery (2026-12-05)

The opt-in foreground watcher now checks its configured Studio provider ID,
name, address and protocol and its model definition on unchanged-host polls.
Missing or changed records enter the existing retry path, which can recreate
the provider or model and restore an owned native-host address. It still cannot
verify a stored credential, enabled status or every edit, and does not rotate an
unchanged token during recovery. A restored database with a stale credential
requires a one-shot reconfiguration. The watcher is not installed as a service.
The 21 focused helper tests passed, including provider/model loss, malformed
responses and recovery; a read-only probe matched the running worktree's actual
7B provider and model. A separate disposable Docker Studio with a simulated
authenticated host removed the registered model and then the provider while
the watcher ran. It recreated both and completed a model request; the fixture
then switched to a second host fixture on a different port with a different
credential, and verified that Studio completed a request against that second
host. The host-state transition was simulated; it was not an actual native-host
restart. The fixture used temporary data and did not replace the running worktree database. Run it
with `bash scripts/test native-model-host-recovery`. This does not make the
validation host's dynamic endpoint a stable shared coding service or validate
an actual database replacement.

## Security and clean-image recheck (2026-12-05)

`scripts/test sqlx-patch` verified the vendored SQLite crate against the
checksum-pinned published archive and its documented changes. Offline Cargo
dependency trees for the headless server with default features disabled, for
both `aarch64-unknown-linux-gnu` and `x86_64-unknown-linux-gnu`, selected no
normal or build dependency path to `rsa`. The ARM64 tree selects the patched
`sqlx-sqlite` and `libsqlite3-sys` 0.39.1. This is dependency-resolution
evidence, not an inspection of the shipped binary or proof for all build
configurations. The RSA advisory remains in the Studio lockfile, and the
downstream SQLx/SQLite combination still requires release review.

Clean-image run `47579530356` for `fd43aeee` passed both ARM64 and AMD64
image builds and their exact-image validation. That revision adds the phone
viewport test after runtime revision `d3e55c71`; the currently deployed
worktree remains on the latter runtime image. Full-suite run `47579536186` was
still running at this checkpoint. Neither result establishes full desktop
parity or staging acceptance.

## Stable Model Host coding-capability recheck (2026-12-05)

The stable native Model Host integration endpoint advertised
`qwen-05b-comparison`, Piper and Whisper, but not the 7B or 15B coding models;
those were advertised by the separate coding-validation worktree. A disposable
native Studio server connected to the stable integration endpoint. Registered
browser Chat returned buffered and streaming responses, and MCP returned a
response containing the requested JavaScript function name. This latter check
did not execute the generated code. The same run's general Copilot request
reached its 512-token limit; a separate retry with a 2,048-token budget also
reached the limit. These outcomes do not establish that the comparison model
is suitable for coding. The validated 7B workflows still use the separate
worktree endpoint, whose dynamic port may change after restart. The stable host
was configured for an 8,192 MiB model budget, and its live capacity snapshot
showed 2,048 MiB reserved; the existing 7B definition requests 7,168 MiB, so
loading it there could require evicting other resident models. No shared host
configuration or model installation was changed. Selecting or installing a
suitable coding model on the stable host and validating it there remains open.

## Large hierarchy worktree deployment (2026-12-05)

Clean-image run `47578318068` passed browser, MCP, workflow and CI fixtures for
both ARM64 and AMD64 at `d3e55c71e489d8830378d0af676c16cac10fab5b`. The
ARM64 archive SHA-256 `f41f335f81a9a00bc265c8aa15c7ff14851295087d16706664c94076a2626928`,
config `sha256:4dd035cbc05180567670b108ba04f410d4463247838c36931c354e309b86300e`,
revision and all 11 layers were verified against the imported configuration and
layer IDs. The worktree runs image
`sha256:3a5d0a19b5bafb0de8aba95cdcefada1c65d965e071b24f799b104bede5ac7ab`.
The later branch commits at this checkpoint change tests and documentation, not
runtime source. An online pre-switch backup at
`/private/tmp/aruvi-deploy-d3e55c71/final-predeploy.db` passed `quick_check`
with SHA-256 `6f822b1119a1a097aa3e6217dc66e1850b00ce5a75b3df33e2166f3fa594035a`;
no active worktree jobs were observed before switching. The previous image is
retained as `aruvi-studio-worktree-backup:pre-d3e55c71`.

A disposable container using the exact image passed the 1,001-area browser/MCP
move and stale-write scenario at phone width and verified PDF isolation and
fail-closed behavior during renderer outage. On the running worktree, a
separate two-area fixture passed the first-class MCP adjacent move, verified the
resulting order and rejected a stale repeat; the fixture product was archived.
The worktree passed product, MCP/mobile authentication, published-origin, PDF
and restart persistence checks; Chrome checked all 13 sections at phone and desktop sizes. Real local
coding, Copilot, streaming browser chat and a synthetic Piper/Whisper round trip
passed. A separate disposable exact-image workflow passed real-model coding,
browser plan/test approval, skill selection, isolated behavioral checks and
delivery to a disposable Git origin. These are sampled scenarios, not full
native-window, physical-device, external-provider or staging acceptance. The
worktree address after restart was `http://127.0.0.1:55053/remote`; it may change.
Studio full CI run `47578323769` for the image revision completed successfully.

## Current native desktop startup recheck (2026-12-05)

The current source built an unoptimized macOS Tauri binary. An ad-hoc-signed,
separate bundle used a disposable database, private data directory, distinct
keychain service, synthetic bridge credentials and loopback ephemeral port.
The application process started and its isolated database applied 53 migrations
and passed `quick_check`. Computer use reported `cgWindowNotFound` both when
selecting the bundle and when selecting its running bundle identifier; no
native-window controls were observed or tested. The fixture process and its
Vite server were stopped, its temporary application bundle removed and its
synthetic database retained at `/private/tmp/aruvi-current-desktop-vyadbgpo/data`.
The existing worktree UI continued to return HTTP 200. This is startup evidence,
not native-window parity or signed-release acceptance.

## Audio-device availability recheck (2026-12-05)

The Mac's audio inventory reported its built-in speakers but no input device.
The synthetic Piper/Whisper and browser microphone fixtures recorded below do
not validate capture from a physical microphone. Audible speaker behavior also
requires a listener or another appropriate output-verification setup.

## Scoped Model Host credential recheck (2026-12-05)

The separate Model Host candidate `ffb4cfb` was started with temporary data, a
fresh inference-only credential and a temporary copy of the installed
`qwen-05b-comparison` model. Using the currently deployed Studio worktree image
`79bfbdea`, the fixture passed model discovery, denied the inference credential
on a management route, completed Studio MCP and browser-API streaming, and
completed a headless browser streaming session. The temporary host and its
test data were removed. This does not change the deployed Model Host: the
running integration and coding-validation hosts still use their existing
management-capable credentials, and the inference-scope host PR remains
unmerged and undeployed. The small-model sample does not establish broad model
quality or transport security for a remote host.

## Large hierarchy reordering parity (in validation)

The browser no longer hides hierarchy move controls for groups above 1,000
siblings. For those groups, a new authenticated endpoint and the MCP action
`catalog.hierarchy.move_adjacent` submit only an item, its expected neighbor,
direction and scope. A SQLite write transaction checks that the pair is still
adjacent in the selected product/area/parent and renumbers the group atomically.
Changes elsewhere do not invalidate the move if the pair remains adjacent; this
is a narrower conflict check than the complete-order snapshot used for smaller
groups. The transaction currently updates every sibling, so very large groups
may take longer and hold the SQLite write lock for the duration. Browser
rendering receives each sibling index from iteration rather than repeatedly
searching the sibling list; this removes that quadratic lookup, but does not
eliminate the cost of rendering a large tree.

A Mac Rust fixture with 1,001 areas passed authorization, product scope, stale
neighbor, invalid direction, trigger-induced rollback and simultaneous MCP
move checks, plus equal-order root capabilities and nested features. A
headless Chrome test against an isolated native server imported 1,001 areas,
moved one through the browser, verified its position and rejected a stale
browser request after an MCP move. The scenario also passed at a 390-pixel
phone viewport without document-level horizontal overflow. The complete macOS Rust library suite passed
438 tests with nine ignored; the headless Rust library suite passed 396 tests
with eight ignored. Formatting, terminology, tool-discovery and client-pin checks
passed. Clean ARM64/AMD64 images and deployed-worktree acceptance are still
required for this change. Separately, a synthetic migration-42 database was
upgraded by a native server built from the adjacent-move source and by the
previously deployed `79bfbdea` Linux image; its product, hierarchy, work item,
model and binding records survived startup and restart, and integrity checks
passed. This does not cover all historical databases or the not-yet-built
current image.

## Merged-client worktree deployment (2026-12-05)

Hosted clean-image run `47574755297` passed ARM64 and AMD64 browser, MCP,
workflow and CI fixtures for revision `79bfbdead4e9009b39565f38dad365bc53401ee6`.
The ARM64 archive SHA-256 was
`5572085f6189c03d72fc2979423ca02d68e13c1b86530ba8b58920dc988eb964` and
config digest `sha256:3da18c3b56e0cf52dacad436431a8302ed5b044b5fd585a2fb4ec86a00dc4556`;
the archive revision, configuration and all 11 layers were verified against
the imported image. The worktree runs image
`sha256:00dc34aefcc5d95611f5f4c0df5252b8d646cd2260dcdc64cb9745998e3d54b8`.
A fresh online backup at `/private/tmp/aruvi-deploy-79bfbdea/final-predeploy.db`
passed `quick_check` with SHA-256
`95d10cd20d4587e161d731ef3cadeef276079de016d9efc1ed13f2010691d940`;
no active or unknown worktree runs were observed before the switch. The
previous image is retained as `aruvi-studio-worktree-backup:pre-79bfbdea`.

The deployed image passed product creation, MCP/mobile authorization,
published-origin, PDF and persistence checks across restart, plus browser
layout checks for 13 sections at phone and desktop sizes. Real local-model MCP
coding and Copilot, synthetic Piper/Whisper speech through MCP, browser
streaming chat, and continuous browser voice with a nine-word synthetic fixture
passed. A separate native server built from the current source used the official
MCP SDK and real coding model to complete a reviewed product-to-delivery
workflow; generated code passed syntax and isolated behavioral checks before
being pushed to a disposable Git origin. A separate disposable workflow using
the exact container image passed both browser approval gates, real-model coding,
enabled/disabled skill checks, workspace isolation, syntax and independent
behavioral checks, and delivery. Studio full CI run `47574759574` completed
successfully. The current dynamic worktree address was
`http://127.0.0.1:55046/remote`. These samples do not prove all desktop
features, physical audio, live cloud-provider behavior or staging acceptance.

## Merged standalone client pin in Studio (2026-12-05)

The standalone client formatting and lint PR was reviewed and merged to its
private repository's `main` at `604d75801cdc4f74ff3046ed74902b07a4468e36`;
its candidate passed hosted Linux/macOS formatting, strict Clippy, tests and
package checks. Studio's manifest, consumer, lockfiles and checked-in Cargo
snapshot now select that merged revision. The generated source, examples and
license were compared byte-for-byte with upstream. A fresh Cargo home with no
Git cache resolved the consumer offline. Studio's locked headless server
`cargo check` passed with 13 existing compiler warnings. The package passed 67
tests and the independent consumer passed 33 tests locally and in a clean
Docker build with its test step network-disabled. The new pin also passed real
local coding discovery, completion, streaming, JSON and token-limit checks,
and a separate synthetic Piper/Whisper speech round trip. On macOS the desktop
Rust library suite passed 436 tests with nine ignored; the frontend suite passed
143 tests, and the frontend build, formatting and terminology checks passed.
Local Chrome mocked-Tauri browser runs passed all 85 cases under Node 24 and
Node 26. Node 26 took about five minutes including a long teardown; Node 24
finished in about 1.2 minutes. These do not establish native-window behavior.

These checks cover the updated source and independent client; the worktree
runtime is still the previously accepted `8a3ce17f` image with the older client
pin. Rebuild the new Studio revision through clean ARM64/AMD64 image and full
CI checks, then update the worktree deployment with the same backup and
acceptance precautions. Studio's strict Clippy warnings, desktop/native-device
parity, third-party credentials, integration and staging remain open. No
release was published.

## Standalone client formatting and lint candidate (2026-12-05)

The private client draft branch now has commit
`57dbad12c7f3a76bc4c11c9872a99305158a4673`, which applies Rust formatting,
replaces one equivalent `map_or` expression flagged by Clippy, and adds format
and strict all-target Clippy checks to its Linux/macOS CI. On macOS,
`cargo fmt --check`, strict `cargo clippy --all-targets --locked --offline`,
67 library tests and 67 unpacked-package tests passed. A temporary independent
consumer linked to the local candidate passed 33 tests and the real
`qwen25-coder-7b-q4` discovery, completion, streaming, JSON and token-limit
probe. These are local results; hosted client CI is running for the candidate.
Studio still consumes and deploys the earlier `6c6efc2a` client snapshot. Do
not claim that the formatted candidate is integrated or deployed; update the
pin and vendor snapshot only after its hosted validation and normal upstream
review, then rebuild and retest Studio.

## Current dependency audit (2026-12-05)

After the standalone client migration, `npm audit --audit-level=high` reported
zero Node vulnerabilities. `cargo-audit` 0.23.0 against the locally available
RustSec database at `7720381ba9643c278c87f0a39c94c5e129d1522d`, without a
network refresh or yanked-crate check, found no advisories or warnings in the
independent consumer lockfile. The Studio lockfile still reports
`RUSTSEC-2023-0071` for `rsa` 0.9.10, 14 unmaintained warnings and two
unsoundness warnings. An offline all-features, all-targets `cargo tree -i rsa`
selected no dependency path in this resolution; this does not establish binary
contents, cover other configurations, or eliminate the lockfile finding. The
local SQLx patch and remaining warnings still require release review.

## Standalone client worktree deployment (2026-12-05)

Hosted clean-image run `47571932844` passed browser, MCP, workflow and CI
fixtures for both Linux ARM64 and AMD64 at Studio revision
`8a3ce17fe708de7bb0a1f26e51d674b3f79e288f`. The ARM64 archive SHA-256
`2d449bde7ea630f987471770012f4fef50aca9ea65b82768e260a2b4a5c52c68`, config
`sha256:1cac559757ebed232a16366dd89f9ab677aa5b85e27b7e8edf3295a39128777a`,
revision and all 11 layers were checked, and the imported configuration and
layer IDs matched. The worktree runs imported image
`sha256:4a912e7ac26cafd72b1e5e7ce14bb36c41a856e76a303e92fa6886d283391a18`.
The immediate pre-switch online SQLite backup at
`/private/tmp/aruvi-deploy-8a3ce17f/final-predeploy.db` passed `quick_check`;
its SHA-256 is `1d37327c60e7d673bf2255c3c381a4b4576d7b816c8079110d1061a8c2ee6a6d`.
No active workflow, agent, external CLI or import was observed before the
switch. The prior image is tagged `aruvi-studio-worktree-backup:pre-8a3ce17f`.

The running image passed the product, MCP and mobile authorization, published
origin and PDF acceptance checks across restart. Host Chrome checked 13 sections
at phone and desktop widths. Real `qwen25-coder-7b-q4` coding, Copilot and
limit handling passed through Studio MCP, as did a synthetic Piper/Whisper speech
round trip. A separate disposable container using the same image passed a real
model new-module workflow, enabled/disabled skill checks, workspace isolation,
network-isolated generated-code checks and both browser approval gates through
delivery. These are sampled scenarios and do not prove general model reliability,
physical audio, native desktop parity or staging acceptance. The dynamic
worktree URL after restart was `http://127.0.0.1:55042/remote`. Further deployed
browser acceptance passed real streaming chat and a continuous voice turn
using synthetic Piper audio, real Whisper transcription (zero errors in the
nine-word fixture) and the local coding model. Inline Chat recording preserved an
existing draft and inserted the real Whisper transcript with zero fixture word
errors. A separate Planner recording reached the voice endpoint after its
transcript was reviewed and corrected; it is not evidence of recognition
accuracy for the planner command. Browser product import was
verified through MCP and its fixture was archived; a browser workspace edit was
verified through MCP, including stale-snapshot rejection, and its unattached
fixture was deleted. An isolated container using the same image passed real
file-aware Copilot follow-ups and patch proposals through web and MCP; a browser
discussed an unsaved Monaco buffer without saving it and reviewed and applied a
model proposal. These are individual scenario samples, not physical-device or
complete native desktop acceptance. Hosted Studio run `47571937834` for this revision passed the independent Docker
consumer, headless server and MCP, headless Rust, desktop Rust, integration and
Playwright test steps; report upload was still in progress when recorded. The branch remains unmerged; Mac
integration and VPS staging must use and validate the eventual merged revision.

## Standalone client pinned in Studio (2026-12-05)

Studio commit `cc5d0a53` consumes the private standalone repository's commit
`6c6efc2ac224542133b71ca0ee5123b0bdd20b00` via a selectively vendored Cargo
source. Both Studio and its independent consumer have matching immutable Git
pins and lockfiles; the container and CI build need no private-repository
credentials. The source, example and license files were compared byte-for-byte
with the selected upstream commit. The independent consumer passed 33 offline
tests, and the unpacked client package passed 67 tests. With a fresh Cargo home
and no Git cache, `cargo vendor --respect-source-config` and offline dependency
resolution succeeded. The pin guard also checks the snapshot's file hashes;
these checksums do not themselves establish upstream authenticity.

Hosted Studio test run `47570158466` and the clean ARM64/AMD64 image run
`47570155784` are in progress for `cc5d0a53`. The earlier `4dd43ca4` image
remains healthy in the isolated worktree; it does not contain this migration.
Wait for the current runs and validate the exact new image before deploying it.
A later scoped cleanup of rebuildable Studio compiler output increased Mac
host free space from approximately 2.8 GiB to 5.6 GiB. A later cleanup of
Studio compiler object files older than seven days raised the measured available
space to approximately 21 GiB. Running containers, databases and rollback
images were retained; native builds may need to regenerate the removed cache.
The current image is additionally tagged `aruvi-studio-worktree-backup:pre-8a3ce17f`.
A preparatory online SQLite backup at `/private/tmp/aruvi-deploy-8a3ce17f/predeploy.db`
passed `quick_check` (SHA-256 `1d37327c60e7d673bf2255c3c381a4b4576d7b816c8079110d1061a8c2ee6a6d`);
there were no active or unknown workflow, agent, CLI or import statuses at its
creation. Refresh the backup and active-work checks immediately before a switch.
The Studio worktree UI returned
HTTP 200 and app and PDF services remained healthy. The pinned standalone
client subsequently passed real local coding-model discovery, completion,
streaming, JSON-object mode and token-limit handling. A second live host passed
synthetic Piper speech generation and Whisper transcription plus text discovery,
completion, streaming and token-limit handling; this is not physical audio
validation. The Docker consumer probe was corrected to use the repository-root
build context after the vendoring move; its isolated build and offline tests
passed, and the exported Linux probe passed real coding discovery, completion,
streaming, JSON mode and token-limit checks. The exported Linux probe also
passed synthetic Piper generation and Whisper transcription against the
integration host, along with its text checks. CI now runs the Docker consumer
check. Desktop/native audio, full feature parity, live external
providers, merged integration and VPS staging remain open. No release has been
published. See [client maintenance](model-client-vendor.md) for update steps.

## Strategy update interface cleanup

The internal strategy-node update now groups optional fields in a named patch
while preserving the desktop and MCP request shapes and the existing guarded
transaction. The focused MCP portfolio/strategy lifecycle test and the full
headless Rust suite passed (394 passed, eight ignored). Strict Clippy was rerun:
it still fails with 14 library and 18 library-test diagnostics. Formatting and
terminology checks passed; clean-image/deployment checks remain open.

## Hierarchy parity evidence and native-window recheck

Hosted clean-image run `47565288976` passed the hierarchy-draft browser/MCP
fixture on both ARM64 and AMD64, including hierarchy field edits, preservation
of other drafts, rendered details and stale-write checks. This confirms the
packaged browser path; it does not establish native-window interaction.

A separate copied debug desktop fixture was started with an isolated data
directory, keychain service, database and loopback Vite server. The process
started, but the computer-use interface returned `cgWindowNotFound` for both
the app path and its isolated bundle identifier, so no UI comparison was made.
The fixture and Vite server were stopped. The debug binary predates the current
branch; a current native-window comparison remains open.

## Standalone model-client candidate

A local standalone Git repository now exists at
`/Users/rajanthegoat/work/aruvi-model-client`, with extracted client history
and the same license and source. It is on `codex/standalone-client` with
validation recorded in its `VALIDATION.md`. Candidate `6c6efc2` passed 67
offline crate tests and local package verification; an independent local Git-
pinned consumer passed 33 offline tests and real Model Host coding, streaming,
JSON and synthetic speech checks. A disposable copy of Studio compiled its
headless server against that local Git pin, including a locked offline repeat.
A second disposable source copy at `f4c011ae` built and ran a native server
linked to the same standalone pin: real coding, MCP Copilot and headless
browser Chat passed, as did a complete MCP product-to-delivery workflow with
independent generated-code review. The first synthetic Piper-to-Whisper
transcription failed its expected-phrase check; an immediate repeat passed.
The mismatch cause remains unknown. After freeing disk space, five additional
Studio native-server speech runs passed its expected-phrase check, and five
independent standalone-client runs passed a less strict keyword check. These
small samples use different criteria and do not establish the cause or speech
reliability. The candidate lockfile's 161 crates.io entries passed a sparse-index yanked and
checksum check, not a complete advisory audit.

This is not yet a canonical shared library: there is no remote, no published
release and no migration of the live Studio dependency. Its manifest disables
publication. A Linux/macOS GitHub Actions workflow is prepared in the local repository;
equivalent offline tests and packaged tests passed on macOS, but hosted CI has
not run. Remote ownership/visibility, hosted CI, compatibility policy, consumer
migration and full integration testing remain open. The local candidate
is based on Studio commit `c0b233ec`; the current source and copied license were
checked against Studio at extraction.

## Packaged real-model delivery and browser gates

The deployed worktree image `sha256:c9bfbcc780ee7fd1f11ae6a4bf1cab09dbc8c393aaf8fe4a8ca9f0fbf34ba611`
also passed a full disposable `qwen25-coder-7b-q4` coding workflow. MCP created
the product, work item and workspace; headless Chrome approved the plan and
test gates. The coding request included the enabled skill and excluded the
disabled skill. The generated JavaScript passed syntax and independent
behavioral assertions before delivery to a temporary Git origin, which was
unchanged before test review. The fixture container and its owned volumes were
removed afterward; the branch app and PDF services remained healthy. This is
one real-model sample, not broad model reliability, physical-device, merged
integration or staging acceptance.

## Provider-update worktree deployment

Clean hosted run `47565288976` passed ARM64 and AMD64 image validation for
revision `4dd43ca4527c7cfab0677d4f43f44507577362ef`. Its ARM64 archive
SHA-256 is `4fe77d7e1fda451bab6eecf9345b3d70e4a88be99222528bfd3c7290c66840ea`;
the archive configuration, all 11 layer IDs, platform and source revision
matched the imported image `sha256:c9bfbcc780ee7fd1f11ae6a4bf1cab09dbc8c393aaf8fe4a8ca9f0fbf34ba611`.
Changes from that revision to the current branch were confined to the goal
checkpoint and native test scripts, not the runtime inputs checked here.

Before switching the worktree, no workflow, external CLI or agent runs were
recorded. The online SQLite backup at
`/private/tmp/aruvi-deploy-4dd43ca4/predeploy.db` passed `quick_check`; its
SHA-256 is `9ce2a51cb550ac12e268289abf1f337e8959635152968e9b9c78b0deea393d3e`.
The prior image remains tagged `aruvi-studio-worktree-backup:pre-4dd43ca4`.
The shared worktree `up` command started a local rebuild, which was interrupted
before service changes; the verified imported image was then started using
Compose `--no-build`. Product, MCP/mobile authorization, origin, PDF export
and persistence checks passed across restart. A separate disposable container
using the exact deployed image passed the headless Chrome/MCP provider stale-edit
fixture, including draft retention and HTTP 409. The fixture also passed against
the native server. Headless Chrome checked all 13
sections at phone and desktop sizes, and a real local coding model passed
MCP coding, Copilot and token-limit checks. The endpoint after restart was
`http://127.0.0.1:55038/remote`; it is dynamically assigned. This is an
isolated branch deployment, not merged integration or VPS staging acceptance.

## Current native real-model MCP delivery

A disposable native Studio server built from runtime source `4dd43ca4` used
the running `qwen25-coder-7b-q4` Model Host through MCP to create a product,
attach a temporary Git repository, configure agents and drive an approved work
item through plan approval, code generation, test review and delivery. The
generated JavaScript passed syntax and behavioral assertions in a disposable
network-isolated Node container before the reviewed file was pushed to a
temporary local Git origin. The fixture used raw MCP HTTP and an existing
management-capable Model Host credential; it did not test live cloud providers,
physical audio, the updated container or staging. The test isolates Git config
using `GIT_CONFIG_GLOBAL` and `XDG_CONFIG_HOME` without changing `HOME`.

## Current native Model Host revalidation

On 2026-12-05 a disposable native Studio server built from runtime source
`4dd43ca4` connected to the running native Model Host validation worktree.
Using the installed `qwen25-coder-7b-q4` model, it discovered the model and
received coding and general Copilot responses through MCP. Headless Chrome
used the registered model for both buffered and streaming Chat. A second native
fixture also generated synthetic Piper speech and transcribed it through the
integration Model Host's Whisper endpoint via MCP. Both used disposable Studio
databases and the hosts' existing management-capable credentials. This validates a real local-model sample, not physical audio, live
cloud providers, the updated container or staging. Commit `72791be3` changes
only the provider browser fixture and checkpoint, not runtime source.

## Concurrent provider edits

Provider updates previously read the existing provider outside the write, so
two concurrent partial updates could each write stale values for fields the
other request changed. The shared persistence operation now takes an SQLite
`BEGIN IMMEDIATE` transaction before reading, validating and writing the
provider. Desktop and MCP use that operation; the browser uses a separate
snapshot-checked SQL update. Both cooperate through SQLite's write lock. A two-connection
WAL fixture holds a rename in one transaction while another disables the
provider and verifies both changes persist; validation failure and legacy
URL tests also pass. The full headless Rust library suite passed 393 tests
with eight ignored. Simultaneous writes to the same field still use the last
committed value, and other writers that bypass this operation are not protected
from overwriting data. A separate in-process browser HTTP handler and MCP
dispatch fixture held a concurrent rename, verified the MCP disable preserved
it, rejected the stale browser draft with HTTP 409 and rejected an unauthenticated
browser request. A disposable native server and headless Chrome subsequently
opened a provider draft, changed the provider through MCP, and verified the
browser displayed the HTTP 409 conflict and retained its draft while the MCP
change persisted. This was a sequential stale-draft scenario, not a simultaneous
physical-browser race. Clean-image and deployment acceptance remain unverified.

## Real Studio target planning for Aruvici

On 2026-12-05, no Aruvici-named service or container was found on the Mac or
VPS by the checked process, systemd and rootless Docker inventories. The
separate Aruvici protocol branch and its draft PR remain unmerged. A disposable
planning-only configuration pointed candidate `33e5a08` at the actual Studio
checkout, using `rust-docker@1`, `src-tauri/Cargo.toml`, the repository
Dockerfile and the Linux ARM64 platform. Its plan reported no missing inputs
and included `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, strict
Clippy, locked tests and OCI packaging; no pipeline was approved or queued.

Running that exact formatting command against Studio revision `f5a60406` with
installed `rustfmt 1.11.0-stable (0ef1bc3860 2026-11-09)` returned exit 1:
1,791 diff sections across 168 files. The full output was captured outside the
repository in `/private/tmp/aruvi-studio-ci-fmt-audit.log`. The checkout had no
tracked source changes. This means the current real Studio target cannot pass
the proposed profile's format stage even though the earlier disposable sample
build passed. The standard formatter was subsequently applied in commit `5927f416` to those
files, and the same format check now passes. The native headless Rust library
suite passed 392 tests with eight ignored; the terminology check also passed.
This does not cover the default-feature desktop test target or a rebuilt image.
The following profile command, strict Clippy with
`--all-targets -- -D warnings`, failed with 58 library and 54 library-test
diagnostics (some overlap); its output is in
`/private/tmp/aruvi-studio-ci-clippy-audit.log`. Follow-up cleanups moved test
modules, simplified equivalent expressions and tightened a test lock scope.
The exact strict command was rerun and still failed with 43 library and 23
library-test diagnostics, including dead code, function arity and large error
variants; no blanket lint suppression was added. A subsequent cleanup removed
four unreferenced private database helpers and kept four test-only helpers and
18 Product Book/Docs comparison helpers out of production builds while retaining
them for tests. Strict Clippy then reported 15 library and 19 library-test
diagnostics, chiefly function arity and large error variants. The headless Rust
library suite passed 392 tests with eight ignored after this cleanup, and the
production headless server passed `cargo check`; formatting and terminology
checks also passed. These checks do not establish a clean-image deployment.
The actual product image
build and a deployed Aruvici workflow also remain unvalidated; plan success
alone is not build acceptance.

## Current AMD64 image against VPS Model Host

On 2026-12-05, the clean hosted Linux AMD64 image for source revision
`7974146d11a43946db1dea6e37d476f6bfc868e4` was tested on the VPS in a
disposable rootless Studio container. The artifact passed ZIP and SHA-256
verification; the imported image configuration and root filesystem layers
matched the archive. The archive configuration ID was
`sha256:f8b451b7cac2e20dd28cb2c4c49f10b8e5317666189eafac68bdf06ec3b81497`;
the local imported image ID was
`sha256:8c7c5199a406e8b654c4743cc983a9fb430cf4da5134830a4573638517d9bb79`.

The temporary container used tmpfs data and a loopback-only port. It denied
unauthenticated and cross-origin MCP requests, discovered `smol-test` through
the existing staging Model Host HTTPS endpoint, returned a nonempty MCP chat
completion and delivered a mobile API stream ending successfully (41 events).
The fixture used the host's management-capable staging token; it did not test
a scoped deployed token, a coding model, a physical browser, PDF, or persistent
Studio staging. The container, temporary artifact and newly imported image were
removed. Native Studio staging and production remained active and both Model
Host containers were healthy afterward. Inference can generate normal host
telemetry. This is candidate evidence, not a stable staging deployment or
acceptance of full desktop parity.

Docker Desktop reported approximately 114 GiB free inside its enlarged VM;
the Mac filesystem reported approximately 6 GiB free, so future Docker growth
remains constrained by physical storage. The worktree app and PDF service were
healthy on the current branch image.

This is the active implementation checkpoint. Completed items require the
evidence named below; simulated providers do not prove real-provider behavior.

## Dependency check after SDK fixture addition

On 2026-12-05, `npm audit --audit-level=high` reported zero vulnerabilities for
both Studio's Node dependencies and the separately locked MCP SDK fixture. A
fresh RustSec checkout at `7720381ba9643c278c87f0a39c94c5e129d1522d` reported
the same Studio lockfile findings: RSA `RUSTSEC-2023-0071`, 14 unmaintained and
two unsound warnings. The locked all-features, all-target dependency tree still
selected no RSA path; that is not a binary audit. The independent consumer
lockfile had no advisory findings. Cargo Audit could not open the local registry
index, so neither Rust audit established yanked-package status. Release review
of the remaining advisories and warning applicability remains open.

A separate 2026-12-05 direct crates.io sparse-index check fetched the entries
for all 606 distinct registry package names in those lockfiles. It found no
yanked versions or checksum mismatches across 863 locked entries (702 Studio,
161 consumer); no fetches or version lookups failed. The check used the index
`yanked` and `cksum` fields. Repeat with Python 3.11 or later using
`python3 validation/check-yanked-crates.py`. Registry state can change and the
requests did not form one atomic snapshot. Git dependencies and locally patched
sources are outside this check, which supplements rather than replaces Cargo
Audit's advisory scan and the vendor-provenance review.
Offline unit checks also exercise sparse-index path rules, yanked versions,
missing or mismatched records, duplicate versions and failed fetches; the
refactored checker was rerun against the live index with the same 863-entry
result.

## Bulk-binding guidance and source-page fixture

The Models page now describes bulk model binding as one atomic update and
advises refreshing if its response is lost. Its previous warning incorrectly
said earlier changes could remain after a failed operation. The workflow
browser fixture's source-page override now inserts the workflow topology just
as the server does. An initial source-page run failed workflow-stage review
because the override left that placeholder unexpanded; after correcting the
fixture, all 71 isolated workflow tests and their post-run checks passed,
including bulk-binding conflict and atomicity coverage.

Clean-image run `47560249013` passed ARM64 and AMD64 validation for
`7974146d11a43946db1dea6e37d476f6bfc868e4`. The ARM64 archive SHA-256 was
`d7f75d81e55471879fd99b086c7377aac92baac3b503ba4652ec24b094154985`.
Its CI configuration hash, runtime configuration, platform and 11 layer IDs
matched the imported local image
`sha256:fe6115f4dfe875bfc490c302f0bdc4022f3e9c8cc2ccd397c2383b6595252665`,
which now runs both worktree services. Before replacement, the online database
backup at `/private/tmp/aruvi-deploy-7974146d/predeploy.db` passed `quick_check`,
no jobs were active, and the prior image was retained as
`aruvi-studio-worktree-backup:pre-7974146d`. Product persistence,
authentication, MCP origin protection and PDF export passed after a restart;
the packaged browser displayed the corrected guidance. The dynamic endpoint
was `http://127.0.0.1:55036/remote` after acceptance. This is branch validation,
not merged integration or VPS staging acceptance.

## Updated client worktree deployment

Clean-image run `47556255519` passed ARM64 and AMD64 browser, workflow, CI
fixture and TLS proxy validation for `d24df6810408b338b7f00798e6289a5ae4d9ed46`.
The ARM64 archive SHA-256 was
`4ba457198bcf00dacc62a3db8b46ae7d3019c84fab3b0ededa25a5e3367c4c26`.
Its archive configuration hash matched the CI image ID
`sha256:febc260872881d5b0c59be385b415a5102b923dfd7d6d9505e16db413e0d8679`;
Docker assigned local image ID
`sha256:89e49de5d185a91c1f56b6523c680d78db60ad3ce5b485a0cc974900cf5c37cd`
on import. Platform, runtime configuration and all 11 layer IDs matched the
archive. Both worktree services run that local ID. Before replacement, no
workflow, agent or external CLI runs were present; the online SQLite backup at
`/private/tmp/aruvi-deploy-d24df681/predeploy.db` passed `quick_check` and the
previous image was retained as `aruvi-studio-worktree-backup:pre-d24df681`.

After deployment, product persistence, authenticated MCP/mobile access,
published-origin protection and PDF export passed across a restart. A
disposable packaged browser fixture used the real 7B Model Host model for
provider/model setup, MCP listing, coding chat and stream cancellation. The
deployed worktree also passed real 7B MCP Copilot/coding and truncation checks,
and a synthetic Piper-to-Whisper MCP speech round trip. These used the hosts'
existing management-capable credentials. The dynamic worktree endpoint after
restart was `http://127.0.0.1:55026/remote`. This is not physical-audio, complete
desktop parity, merged integration or VPS staging acceptance.

A further disposable workflow using the same image and real 7B model passed
browser plan and test approvals, verified that the enabled coding skill and
duplicate-definition guidance reached the model while the disabled skill did
not, and checked syntax, behavior and duplicate declarations before delivery
to a temporary Git origin. The generated file matched the verified file. This
is one model sample; the model did not attempt the duplicate-patch case in this
run. Both hosted test runs `47556255579` and `47556259696` for the image
revision passed in full, including the official SDK stdio workflow.

The deployed packaged UI also passed read-only navigation of all 13 sections at
390×844 and 1280×900 without page errors, document-level horizontal overflow or
oversized checkboxes. A browser request through its published port reached MCP
with the token, while missing-token and cross-origin requests were rejected.
This is a layout and origin smoke check, not an action-by-action parity audit.

An isolated fixture using the updated image and real 7B model also staged a
browser Planner request under an existing product area and confirmed it through
MCP. The fixture verified that nothing was saved before confirmation, the
existing area was neither duplicated nor replaced, and the requested capability
was saved beneath it. The model needed two format retries in three calls; this
sample does not establish general Planner reliability.

The same image and real 7B model passed a disposable browser repository-analysis
flow followed by MCP confirmation; that sample needed one model call and no
format or draft retries. A separate disposable file-aware Copilot fixture passed
web and MCP follow-up questions and reviewed patch proposal/application. The
browser also discussed an unsaved Monaco buffer without saving it. These are
specific fixture scenarios, not comprehensive model or IDE parity validation.

On the deployed worktree, packaged browser manual recording, continuous voice
and Chat inline recording passed using a synthetic Piper microphone input and
real Model Host Whisper transcription. Each run transcribed the nine-word test
sentence without errors; continuous voice also submitted a turn to the real
local coding model, and Chat inserted the transcript into an existing draft.
These use Chrome's fake microphone and do not validate physical audio capture,
audible playback, other accents or broader recognition quality.

The independent consumer from hosted run `47556255579` at `d24df681` was also
tested as a native x86-64 process on the VPS against the existing loopback
Model Host staging service. The probe SHA-256 was
`56c57f46d479fa96ac487598643074a244f07f85d0bda7eba87afa0ab81a29a4`;
its checksum was verified on both machines. Running as `dockerapps`, it passed
discovery, completion, streaming and token-limit handling with `smol-test`.
The temporary VPS probe was removed. This used the existing management-capable
credential and may have recorded normal inference telemetry. It is not Studio
staging acceptance, a coding-model quality check or native AMD64 speech testing.

The `d24df681` image passed the isolated remote browser suite locally (80
passed, two skipped) and the PDF-renderer outage check. Captured Product Book
PDFs had the expected A5, 6×9 and US Letter dimensions. An eight-page A5 render
and the image-bearing PDF's first page were inspected for visible layout and
image placement. The plain and image EPUB archives passed ZIP integrity, first
uncompressed mimetype and XML parsing checks. The fixture output is retained
under `/private/tmp/aruvi-book-d24`; this small sample does not establish EPUB
reader compatibility, physical desktop rendering or full visual parity.

The image-bearing EPUB was then opened in an isolated headless Chrome session
using the epub.js 0.3.93 reader engine. Its seven table-of-contents entries
loaded, the title and chapter links navigated, and all five displayed image
instances decoded with nonzero dimensions. The chapter render was visually
inspected. This is a single browser-reader sample with a temporary test-only
dependency, not validation in Apple Books or across EPUB readers. The first
fixture attempt inspected the navigation spine item rather than the title page;
the corrected check explicitly selected the title link before checking images.

An opt-in large-book fixture on the updated image passed browser and MCP exports
of Docs HTML, Book HTML, EPUB and PDF for 2,101 stories and a child task. It
checked every story and excluded another product's private item; macOS PDFKit
also verified the expected text in both PDF exports. The isolated PDF-renderer
outage check passed afterward. This is synthetic scale coverage, not a visual
inspection of every page or a complete reader-compatibility assessment.

## Model gateway base URL validation

The fallible OpenAI-compatible constructor and shared gateway factory now
reject invalid, credential-bearing or query-bearing base URLs before sending
requests, consistent with the Anthropic and DeepSeek constructors. The legacy
infallible constructor still checks at request time. The client suite and a
separately packaged crate each passed 67 tests offline. Studio's running
worktree image now contains this change; merged integration and staging checks
remain to be repeated. The independent Git consumer now pins the updated client;
source-parity checks and all 33 consumer tests pass, including constructor
rejection of a credential-bearing URL.
The `689d75ad` pinned consumer also passed native discovery, completion,
streaming and token-limit checks against the real `qwen25-coder-7b-q4`
validation host. Against the separate native integration host it passed the
same text checks with `qwen-05b-comparison` and a synthetic `piper-ljspeech`
to `whisper-tiny-metal` speech round trip. Both hosts used their existing
management-capable credentials. This validates the independent client, not the
updated Studio image, scoped host credentials or physical audio.

## Standalone MCP workflow CI coverage

The native workflow fixture now selects Playwright's installed Chromium on
Linux and keeps the existing macOS Chrome default. The hosted test workflow
builds both headless binaries and runs the official SDK's standalone stdio
catalog lifecycle and product-to-delivery workflow, including the scripted
duplicate-patch guard. Its SDK dependency is pinned in a separate lockfile.
Locally, lockfile installation, SDK import, npm audit, JavaScript syntax and
workflow YAML parsing passed. Hosted run `47555955548` at `de2a04b6` completed
both the headless binary check and official SDK stdio lifecycle/workflow step
successfully on Linux AMD64. The overall job continued to its later suites at
the time of this checkpoint. The run predates the model-client constructor
change and does not establish real-provider or deployed-container behavior.

## Expanded Docker storage and SDK workflow validation

On 2026-12-05 Docker's filesystem reported 253 GiB total and 119 GiB free;
the worktree app and PDF renderer were healthy. The Mac host separately had
about 8.3 GiB free, so further large host builds require space monitoring.
Against the deployed `4f1a221e` image and the `7d18c566` test fixture, the
isolated host-Chrome workflow suite passed all 71 tests and its post-run Git
checks. The MCP product-to-delivery test used the official TypeScript SDK over
HTTP and exercised the duplicate-creation guard using a scripted provider.
The initial host attempt was interrupted after browser-dependent tests could not
launch because Playwright's bundled browser was absent; the successful rerun
explicitly selected installed Chrome. This does not establish live external
provider behavior, native stdio coverage of this new regression, full desktop
parity, or integration/staging acceptance.

## Container workflow duplicate-patch regression

The deployed `4f1a221e` image passed an isolated MCP workflow in which a
scripted provider writes a file and then attempts the same creation-style patch.
The coding trace records the duplicate guard's error, the file remains a single
copy, and the workflow subsequently completes and delivers the reviewed file to
a temporary Git origin. The full local container workflow fixture passed 71
tests and its post-run checks. This deterministically exercises the observed
sequence; it does not establish general model quality or all duplicate patterns.

## Agent guard worktree deployment and real workflow

The clean `4f1a221e` ARM64 and AMD64 image validations passed in hosted run
`47552991542`. The downloaded ARM64 archive SHA-256 was
`1e5df29d2fe750f85dcf81189eeac3db2eb3b33a0835aa6cc46e7031b5a4b1c1`;
configuration, revision, platform and 11 layer IDs matched. Both branch
services run `sha256:5bc2b3ce4ab85e1763bae71a4e77174e8af9de01521f3c2ca060522d339a262f`;
the prior image is retained as `aruvi-studio-worktree-backup:pre-4f1a221e` and
the predeployment SQLite backup passed `quick_check`. Restart acceptance
passed product persistence, MCP/mobile authentication, origin protection and
PDF export. A disposable real 7B coding workflow then passed browser plan and
test approval, enabled/disabled skill checks, syntax and behavioral review,
duplicate review and delivery to its temporary Git origin. The model recovered
from one malformed tool response; this sample did not attempt the guarded
duplicate-patch sequence. The endpoint after restart was
`http://127.0.0.1:55020/remote` (worktree ports are dynamic). This is branch
validation, not full parity, Mac integration or VPS staging acceptance.

## Tauri-free library test suite

Web, MCP, model-selection and speech tests now obtain disposable application
state directly instead of requiring a Tauri mock window. Desktop-only IPC
assertions remain enabled in desktop builds; the artifact web/MCP checks run
in both configurations. The complete `--no-default-features --lib` suite
passed 392 tests with eight ignored, and the default desktop-feature suite
passed 434 with nine ignored. CI now runs both configurations. These are test
setup changes; clean Linux CI results for this revision remain pending.

## Agent creation-patch duplication guard

The real-model rejection below showed a file write followed by a zero-origin,
zero-context creation-style patch for the same path. In the same agent run,
that unguarded sequence now fails with a request to read the file and use
matching context or a current `base_sha256`. Agent file reads return the hash
of the complete file even for a clipped selection. A focused test verified the
observed duplicate is rejected without changing the file, new-file patches and
contextual edits work, and intentional insertions require a matching hash. The
full default-feature Rust library suite passed 434 tests with nine ignored; the
headless server built and completed a real 7B workflow through the official MCP
SDK. That sample passed syntax and isolated behavior checks; it does not prove
the model took the rejected tool sequence or establish general code quality.
The attempted headless-feature library test did not compile because existing
test modules depend on desktop-only helpers; the supported default-feature test
suite passed. Clean-image and deployment validation remain pending.

## Current-image real coding workflow: review rejection

On the deployed `9f746e88` image, a disposable `qwen25-coder-7b-q4` workflow
reached test review with browser plan approval. The enabled coding skill was
present in model requests, the disabled skill was absent, and the generated
file contained the required skill marker. Its syntax and behavioral checks
passed, but the independent fixture review detected duplicate named function
declarations and rejected the result before test approval. The temporary Git
origin remained unchanged. This run did not deliver; it demonstrates a model
quality limitation and the fixture's task-specific review guard, not a general
JavaScript lint guarantee or a complete application safety check.

## Current-image real chat and speech check

The deployed `9f746e88` image passed a disposable packaged browser quick start
against the real 7B coding model, including stream cancellation and a later
successful chat. MCP generated Piper speech and transcribed it with real
Whisper; the browser also loaded generated WAV audio and transcribed a
synthetic microphone recording with zero errors for the nine-word fixture.
The host's existing management-compatible credentials were used. Synthetic
audio does not establish physical microphone or speaker behavior, and this is
not VPS staging acceptance.

## Current-image inference-scoped host check

A disposable candidate Model Host and the current `9f746e88` Studio image
passed discovery, MCP completion, browser API streaming and headless browser
streaming using an inference-only credential with the real `qwen-05b-comparison`
model. The same credential was denied a host management request. This used a
separate candidate process and temporary host state; it did not change or prove
the authorization of the deployed Model Host, which still uses its existing
credential configuration. It is a small-model connectivity sample, not a
general coding-quality or physical-audio check.

## Current-image Aruvici relay and browser check

The deployed `9f746e88` image and current native headless server were exercised
against a separate disposable Aruvici service from candidate `33e5a08`. Studio
reached the real service through its authenticated loopback relay, rejected an
invalid relay token and a deploy request, and queued a disposable Rust/OCI build
with mapped repository roots. MCP and browser API checks, OCI integrity, browser
inspection and a distinct browser-queued build passed. The fixture used a
temporary repository and service, not a deployed Aruvici instance or an actual
product build; those remain open.

## Product Book shortcut worktree deployment

Clean-image run `47548939526` passed ARM64 and AMD64 for `9f746e88`;
both hosted test runs also passed. The ARM64 archive SHA-256 was
`64cd7e7a5c4e4d0cb5e1a6badb0e48b7f0a2b2c85332665d90574e097db9da10`.
Its configuration, source revision, platform and 11 layer IDs were verified
before both worktree services were switched to
`sha256:766115c37d46998bed1f8798fa5d741550ef90629ea01ab069224243fcc323ce`.
The prior image is tagged `aruvi-studio-worktree-backup:pre-9f746e88`; an online
SQLite backup at `/private/tmp/aruvi-deploy-9f746e88/predeploy.db` passed
`quick_check`, with no active jobs observed before deployment. Product, MCP and
mobile authorization, origin protection, PDF export and restart persistence
passed on the running stack. A separate local browser fixture using the same
image passed 80 tests with two skipped and a PDF outage check, including the
new Product Book edit path and delayed-navigation guard. The loopback endpoint
after acceptance was `http://127.0.0.1:55012/remote`; worktree ports can change.
This is branch validation, not merged integration, full parity or VPS staging.

## Product Book work-item editing shortcut

The browser Product Book preview now offers a direct work-item edit action. It
uses the existing product-scope check, unsaved-edit confirmation and guarded Work
editor. A disposable native-server browser fixture verified the editor opens
for the selected item, saves and reads back an edit, rejects a foreign product's item and does not open after
the user navigates away during loading. Editing remains in the Work view, not
inline in the preview. A rebuilt Tauri-free native server served the embedded
HTML and passed the Product Book test plus three related Planner, work-editing
and reference-draft browser scenarios. A navigation-generation guard also prevents
an earlier edit request from reopening the editor after leaving and returning
to Work; a delayed-response browser fixture checks that sequence. Clean-image
and deployed-image checks remain pending.

## Current desktop and web sample comparison

At `d5940a47`, the current desktop binary built successfully in the dev profile
with the installed Rust toolchain (26 existing warnings). In a separate app
bundle and database, with its required Vite server bound to loopback, the native
window loaded the previously created fixture product and its area in Product
Book, including the expanded chapter. A native headless server used a copy of
that fixture database; a Chrome browser displayed the same product and chapter
and opened the chapter editor. The debug desktop initially showed a blank window
when its configured Vite dev server was absent; the configured rerun worked.
The app and Vite server were stopped afterward. This is a representative
navigation and data-compatibility check, not complete desktop/web parity or
release-package and physical-audio validation.

## Native desktop window sample

The Mac desktop became accessible. A separate copy of the previously prepared
`bfff783` debug bundle was given a distinct bundle identity and a wrapper that
selects a disposable application-data directory, SQLite database and loopback
ephemeral bridge port. In the actual native window, a sample product and product
area were created; the Product Book overview showed the product, its area as a
chapter, and its edit, planning and export controls. The isolated database passed
`quick_check` and contained both sample records. The app was closed afterward;
the branch web service remained healthy. The isolated fixture remains under
`/private/tmp/aruvi-desktop-parity-uAH5tt`. This is one desktop navigation sample
on an older debug build, not a complete comparison against the latest browser
or a physical microphone, speaker, or signed-release acceptance test.

## Local clean-image remote browser recheck

The deployed `511ec373` image passed the disposable remote browser fixture on
the Mac: 80 tests passed and two were skipped, followed by a PDF-renderer
outage check that failed closed. Coverage includes Product Book preview and
exports, work-item hierarchy and editing, Planner, workspace and draft guards.
The first attempt was stopped because Playwright's bundled Chromium was absent;
the passing run explicitly selected the installed Google Chrome. These are
isolated browser fixtures, not complete native-window or physical-audio parity.
The existing worktree remained healthy after the fixture.

## Two-worktree isolation recheck

Two simultaneous worktrees ran the clean `511ec373` ARM64 image with separate
Compose projects, loopback ports, credentials and named volumes. An MCP product
created in the temporary worktree appeared there but not in the existing
worktree; the temporary credential was rejected by the existing worktree. The
temporary project's containers, volumes, network, image tag and Git worktree
were removed, and the original worktree remained healthy afterward. The shared
environment configuration record remains as prescribed by the environment
contract. This verifies this isolation scenario, not merged integration or
staging acceptance.

On that deployed image, a continuous browser voice fixture used synthesized
Piper audio as a fake microphone, transcribed it with real Whisper, and sent the
recognized turn to the real local coding model. The nine-word synthetic English
sentence had zero word errors in this sample. Physical capture, audible playback,
other languages and broader speech quality remain unverified.

## Clean 511ec373 worktree deployment

After increasing Docker Desktop's disk allocation, the full clean ARM64 image
for `511ec37391f48078067eeabb8cf4f1de89ba72d7` was imported from successful
hosted run `47491644246`. Its archive SHA-256 was
`d1a652e1ea0b2aed8423917d6d4bc0c99c93f9728ee160053bcea174e477a5aa`;
the archive configuration SHA-256, ARM64 platform, revision label and all 11
layer IDs matched the hosted artifact. Both worktree services run image
`sha256:8e6f12787f293c537f52a70096a5bd9b48977bfe67f33787363b0e2b1c079d7a`.
The previous image is retained as `aruvi-studio-worktree-backup:pre-511ec373`;
the existing database was backed up at `/private/tmp/aruvi-deploy-511ec373/predeploy.db`
and passed SQLite `quick_check`. Before deployment no workflow, agent or CLI
runs were present and all import jobs were complete.

On the deployed image, restart acceptance verified product and work-item creation,
MCP/mobile authorization, browser-origin checks, PDF export and persistence.
Browser layout checks covered 13 sections at phone and desktop sizes; MCP origin
checks passed on the published port and through a disposable TLS proxy. The real
`qwen25-coder-7b-q4` Model Host passed MCP Copilot and coding checks and a
disposable packaged browser quick start. A separate disposable workflow on this
image used the same model, browser plan/test approvals, syntax and behavioral
checks and a temporary Git origin, and completed successfully. The worktree
endpoint after deployment was `http://127.0.0.1:55003/remote` (its port is
dynamic). This is not full desktop/native hardware parity, merged Mac integration
or VPS staging acceptance; those remain open.

## Real model through the official MCP client

The disposable native workflow also passed with every MCP action sent over HTTP
by the official TypeScript SDK 1.32.2 and the real `qwen25-coder-7b-q4` Model
Host model. It reached both approval gates, checked generated code in the
restricted review container, and delivered exactly the reviewed file to the
temporary Git origin. The optional `--sdk-dir` argument enables this path in
`scripts/test native-real-mcp-workflow`. This is native fixture evidence, not
acceptance of the branch image, Mac integration or VPS staging.

## Real-model native MCP workflow

A disposable Tauri-free native Studio server completed the product-to-delivery
workflow twice with the real `qwen25-coder-7b-q4` Model Host model. Both runs
reached plan and test approval, verified the temporary origin was unchanged
before approval, syntax-checked the generated JavaScript without executing it
on the host, and ran behavior assertions in an unprivileged, network-disabled,
read-only container. The reviewed file matched the file delivered to the
temporary bare Git origin. The second run included ownership-checked cleanup for
the review container. The fixture uses the host's existing management-capable
credential; this is a model sample, not general model-quality, deployed-image,
physical-audio or staging acceptance. `scripts/test native-real-mcp-workflow`
provides the repeatable check.

## Native MCP workflow lifecycle recheck

A disposable Tauri-free native server with a simulated model passed the MCP
product, hierarchy, work-item, approval and workflow lifecycle. The fixture
verified the generated file was delivered to a temporary bare Git origin. The
first native attempt used Docker's `/bin/true`, absent on macOS; the fixture
now selects `/usr/bin/true` for native execution and the rerun passed. This does
not test a real-model workflow or the deployed image. `bash scripts/test
native-mcp-workflow` repeats the isolated check. With an explicitly supplied
TypeScript MCP SDK 1.32.2, the same workflow passed with every MCP action sent
through the SDK over HTTP and standalone stdio; the raw-HTTP version also passed.
The stdio fixture rejects a missing SDK path rather than silently using HTTP.

## Reduced headless container dependencies (in validation)

The clean ARM64 image for `39197d6` passed its hosted tests. Its verified
archive SHA-256 is `f5f0d5a054bcc7b6f4b2411a9e094ed60f98515a528d58f4af29aa260a454e55`;
the extracted server binary SHA-256 is
`50431fe54ed5add5bee176793278d8e3b0cf781f63586bad7e989a2b459f41c9`.
A read-only Linux `ldd` inspection showed only the standard C/C++ runtime and
zlib, with no GTK or WebKit library linked. The headless build graph excludes
Tauri. The Dockerfile now omits the explicit Tauri desktop build/runtime
packages; Chromium retains its own PDF-rendering dependencies. Hosted clean
ARM64 and AMD64 builds for `cb5a19f` passed workflow, remote-browser, CI, PDF
isolation/outage and TLS/MCP proxy checks. Their downloaded archives, image
configurations and eleven layer digests were verified:

- ARM64: `/private/tmp/aruvi-reduced-cb5a19f-arm64/aruvi-branch-arm64.tar.gz`,
  SHA-256 `98dbe7497a9f002c73da43a3ebdeece0b4381eb55966c470aa94f48a98f05ea1`.
- AMD64: `/private/tmp/aruvi-reduced-cb5a19f-amd64/aruvi-branch-amd64.tar.gz`,
  SHA-256 `1b0684133a173a903f4bbd7a8789392c564e56efe439e6cdcdd38756a7daed4e`.

These artifacts include the stdio framing change. Later changes at this
checkpoint affect documentation and test fixtures. Neither image has been
imported or deployed. Two-worktree isolation, integration and staging remain
pending; Docker reports 4.6 GiB free.

## Official HTTP MCP client recheck

The official TypeScript MCP SDK 1.32.2 connected to a disposable Tauri-free
native server over HTTP. It verified unauthorized requests are rejected, listed
tools, created and updated a product and an area, archived the product, and
confirmed the product and area survived a server restart. A subsequent check
also created a scoped story and child task, edited the task and verified their
relationship after restart through both HTTP and stdio. The repeatable fixtures
accept an SDK installed outside the application dependencies; they do not run
a workflow or establish external ingress or deployed-container acceptance.

## Standard stdio MCP framing (in validation)

The standalone MCP server now accepts and emits newline-delimited JSON-RPC,
as required by the [MCP stdio transport specification](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports), while preserving the
existing Content-Length framing for legacy clients. It limits input messages to
16 MiB and headers to 8 KiB. Unit tests cover both formats, malformed lengths,
truncation and size limits. The isolated stdio fixture checked both formats and
product persistence; TypeScript MCP SDK 1.32.2 connected, listed tools, created
a product and read it after restarting. A repeatable SDK fixture additionally
verified product update, area creation and archive persistence across restart.
The full Rust suite passed 433 tests with nine ignored. Clean-image and deployed
validation remain pending.

## Tauri-free standalone MCP (in validation)

Standalone stdio MCP build and startup scripts now select the Tauri-free
configuration, and the README describes the headless and MCP commands. An
isolated stdio fixture initialized MCP, listed tools, created a product and
verified it persisted after restarting the process. CI now builds that binary and
runs the fixture alongside the all-target Tauri dependency guard. The native
build and check passed; hosted CI and deployment remain pending.

## Tauri-free headless build (in validation)

The desktop command layer and Tauri dependencies are now behind the default
`desktop` feature. The headless server, Docker build and Linux release-server
build use `--no-default-features`; the desktop executable retains the default
feature. A CI guard checks that the headless normal/build dependency graph for
all targets contains no Tauri packages. The native headless build and default
desktop executable check passed, as did 431 desktop-feature Rust tests (nine
ignored). The headless binary passed 56 browser scenarios (26 skipped), CI/MCP
fixture checks, restart persistence and real 7B Model Host chat/Copilot. Synthetic
speech missed its expected transcription on the first run and passed a retry;
this does not establish physical audio reliability. The Dockerfile still
installs the existing Linux desktop libraries; removing them needs separate
image-level verification. Clean ARM64/AMD64 builds, two-worktree isolation,
worktree deployment, integration and staging for this change remain pending.

## Independent client test recheck

The reusable client passed 67 offline tests, and the Git-pinned independent
consumer passed 32 offline tests. Pin verification confirmed the README,
consumer manifest and lockfile select `484cce1f698be34c7ae901717640e6ad299deb95`
and that the current client manifest, license and sources match it. The client
package test generated a temporary lockfile that was removed after the run.
This is protocol-fixture coverage; live cloud credentials and staging remain
unverified.

## Current clean image artifacts

Hosted ARM64 and AMD64 image jobs `47486365014` passed for source `d18ed9b`;
the hosted test job also passed.
The ARM64 archive is at `/private/tmp/aruvi-deploy-d18ed9b/aruvi-branch-arm64.tar.gz`;
its SHA-256 is `c7e4a10ccb09339679dda2bb56506dddee61d4dd44544a795df58b6144232695`.
The archive's checksum, configuration digest, eleven layer digests, Linux ARM64
architecture and embedded source revision were verified. Later branch changes
at this checkpoint only affect documentation and the native CLI test fixture.
The AMD64 archive is at `/private/tmp/aruvi-deploy-d18ed9b-amd64/aruvi-branch-amd64.tar.gz`;
its SHA-256 is `8fedde8e92dfe9435124ae6dfc2f48d41d29d33b5076fb8f50dc43f30206d698`.
Its archive checksum, configuration and eleven layer digests, Linux AMD64
architecture and embedded source revision were also verified. Neither artifact
has been imported or deployed; Docker has 4.6 GiB free and additional headroom
is needed before changing the running worktree image.

## Current real Model Host recheck

The native server with the runtime source from `d18ed9b` passed buffered and
streaming browser Chat, browser and MCP Copilot, MCP discovery and coding with
`qwen25-coder-7b-q4`, plus synthetic Piper/Whisper speech through Model Host.
The fixture used existing host credentials and a disposable Studio database.
This does not establish physical audio, scoped credentials or container/staging
acceptance.

## Native workflow and CLI recheck

At `ae2e1bd`, disposable native browser/MCP fixtures passed workflow model-call
review and isolation, workflow recovery, findings, external CLI coordination,
and binary workspace download. The CLI fixture initially failed on a stale
selector after reorder controls were added, then on a conflict message changed by
the atomic workflow reservation. The updated fixture targets the work card and
checks that the conflicting CLI remains running; the rerun passed with a fake
CLI, not a live provider. A further rerun confirmed the rejected start leaves
no workflow record. The checks do not establish container or staging
acceptance.

## Product Book renderer parity recheck

At `e78740c`, the Product Book renderer comparison passed: one frontend fixture
test, three mocked-desktop browser export tests, and the Rust renderer comparison
against a 2,102-item desktop fixture. The check covers Docs and Book web, print
and EPUB HTML as defined by the fixture; it is not native-window visual or
reader compatibility acceptance. Clean-image and staging checks remain open.

## Specialized native browser recheck

Disposable server fixtures passed agent grouping and bulk model binding, two
Planner-action checks, four hierarchy-draft checks, Product Book preview and
seven synthetic voice/draft interactions. The Planner, hierarchy, preview and
voice groups also passed using the server-embedded HTML. Agent fixtures may
inject current source HTML. These checks do not establish physical audio,
container deployment or native desktop-window parity.

## Current source validation

At `d18ed9b`, the native Rust library suite passed 431 tests with nine
ignored; 143 frontend tests, the frontend production build and terminology
check passed. The isolated native browser suite passed 56 scenarios with 26
specialized scenarios skipped. Earlier hosted builds and tests for `5659090`
passed on both Linux architectures; hosted results for `d18ed9b`, deployment
and the skipped specialized scenarios are not established by this checkpoint.
The branch included the latest `origin/main` at the time of validation.

## Model setup reload warning (in validation)

The browser now warns before reload when provider, model or local speech-model
setup forms contain a draft. An isolated native browser test canceled a reload
for each form and verified the draft remained, then confirmed an empty form did
not warn. The model-save and bridge-bind regressions passed in the same run.
The headless server built; clean-image and deployment checks remain open.

## Model setup draft protection (in validation)

Provider creation, model creation and local speech-model registration now
retain newer form edits made while a request is pending. A delayed-response
browser fixture covered all three paths; provider and model creation used a
disposable server, while speech registration used a simulated response. Three
related provider/model browser regressions also passed and the native headless
server built. Clean-image and deployed-image validation remain open.

## Browser bridge bind draft protection (in validation)

A browser reload now warns when loaded bridge bind settings have unsaved edits.
The native headless browser check confirmed that canceling reload preserves the
host and port, a stale MCP edit remains protected, and saving clears the warning.
The headless server built; clean-image and deployed-image validation remain open.

## Additional native browser and MCP recheck

A disposable native server passed seven further inspection scenarios covering
bridge binding, workflow and planner settings, pagination and example catalog
conflicts. A separate isolated hierarchy-deletion test passed with its related
records and a disposable Git repository. The opt-in native fixture now creates
that repository automatically; the larger checkout-dependent tests require their
own populated fixture. The full workspace lifecycle fixture also passed using a
temporary staged Git checkout, simulated model provider and PDF support. These
checks used native headless Chrome, not the deployed container or native window.

## Native browser parity recheck

The native server built from `5659090` passed 54 general browser scenarios;
26 specialized scenarios were skipped in that run. A separate disposable
inspection run passed 12 editor, workspace, agent, import and work scenarios.
The inspection harness now creates temporary Git repositories and a workspace
parent when no paths are supplied. Earlier attempts failed on missing
container-only fixture paths; the configured rerun passed. These runs do not
establish native-window behavior, physical audio, or clean-image acceptance.

## Current native Model Host recheck

A disposable native Studio server built from `5659090` passed buffered and
streaming browser Chat, browser general Copilot, MCP model discovery and coding,
MCP general Copilot, and synthetic Piper/Whisper speech against the running
Model Host, using `qwen25-coder-7b-q4`. The test used existing host credentials.
This is not validation of the container image, physical audio or staging.

## Shared CI target bindings (in validation)

CI target bindings, repository matching and guarded queueing now live in a
backend service called by desktop wrappers, browser and MCP. The full Rust
suite passed 431 tests with nine ignored, and the headless server built. A
disposable Studio/Aruvici fixture verified browser/MCP binding agreement,
deletion and recreation, branch and commit listing, and rejection of
unapproved, unbound and invalid revision requests. A subsequent run also
queued an approved target through MCP and verified the recorded target, commit
and product provenance. It checked feedback, artifact integrity and browser
download; the CI worker stayed locked and no build was executed. Clean-image
and deployment checks remain pending.

## Shared CI repository revisions (in validation)

Git branch and commit inspection and revision validation now live in a backend
service shared by desktop wrappers and MCP. A real temporary Git repository
fixture verified registered branches, commits, revision resolution and invalid
selections. The full Rust suite passed 431 tests with nine ignored; the headless
server built and the disposable native Studio/Aruvici protocol and browser
artifact fixture passed. That protocol fixture did not execute a CI build.
Clean-image, deployment, full desktop parity and staging acceptance remain open.

## Shared CI feedback service (in validation)

CI feedback persistence and passed-run verification now live in a backend
service shared by desktop wrappers, web and MCP. The full Rust suite passed
430 tests with nine ignored. A disposable native Studio/Aruvici fixture checked
web-to-MCP and MCP-to-web feedback, run provenance, failed-run rejection and
unauthenticated rejection; its browser artifact integrity check also passed.
The CI service and run records were disposable fixtures, not a deployed build
service. Clean-image and deployment checks remain pending.

## Shared local model management (in validation)

Local speech model registration and managed installation now live in a
backend service used by MCP and desktop wrappers. The native file picker
remains desktop-specific. The managed-download fixture passed path confinement,
MCP registration, checksum and incomplete-download checks; the headless server
built and the full Rust suite passed 430 tests with nine ignored. No model was
downloaded from a live provider in this check. Clean-image and deployment
validation remain pending; other Tauri dependencies remain.

## Shared model-call snapshot reads (in validation)

Model-call snapshot retrieval now lives in a backend service used directly by
desktop, web and MCP. Existing confinement, symlink and size-limit tests moved
with it. A new router/MCP test checked matching content, web authorization and
remote size limits. The full Rust suite passed 430 tests with nine ignored, and
the headless server built. This removes one command-module dependency; other
model operations and Tauri dependencies remain. Clean-image and deployment
checks are pending.

## Workspace registration and provisioning extraction (in validation)

Workspace registration, conflict-aware updates and scoped local provisioning
now live in backend services. Desktop wrappers, web and MCP call the same
operations; web and MCP no longer import the repository command module for
these paths. The full Rust suite passed 429 tests with nine ignored. A rebuilt
native server passed browser/MCP workspace editing, creation and competing
attachment checks; nine desktop command tests passed. The first creation
fixture run skipped because its inspection flag was absent; the configured
retry passed. Clean-image and deployment checks remain pending.

## Shared repository-root guard (in validation)

The SQLite workspace-root reservation and stale-path check now lives in the
backend repository service. Desktop commands, web Copilot and MCP use that
same guard directly, reducing another dependency on desktop command code.
The full Rust suite passed 429 tests with nine ignored; a rebuilt native server
passed browser/MCP stale-path and concurrent-update checks. A separate
two-Linux-server check passed against the previously deployed image, not this
change. The first compile found a missing import; the corrected build passed.
Clean-image and deployment checks remain pending.

## Shared CI transport extraction (in validation)

The bounded Aruvici Unix-socket and relay transport now lives in a backend
service used directly by web, MCP, workflow dispatch and desktop commands,
instead of requiring those callers to use the desktop command module. This is
one step toward separating the headless server from Tauri; other command-module
dependencies and Tauri itself remain. The full Rust suite passed 429 tests
with nine ignored. A disposable native Studio and Aruvici candidate passed MCP
health, targets, runs, guarded retry and artifact integrity; a browser fixture
downloaded an artifact and rejected changed bytes. Clean-image and deployment
checks remain pending.

## Independent client real-host recheck

The README, consumer manifest and lockfile still agree on client revision
`484cce1f698be34c7ae901717640e6ad299deb95`, whose manifest, license and source
match this branch. The independent native consumer passed discovery, completion,
streaming and token-limit handling against the running 7B coding host. Against
the integration host it passed those text checks with `qwen-05b-comparison`
and a synthetic `piper-ljspeech`/`whisper-tiny-metal` speech round trip. These
use existing management-capable credentials and do not establish live cloud
providers, physical audio or staging acceptance.

## VPS staging operations checkout

A clean `main` checkout was created under `dockerapps` at
`/home/dockerapps/work/AruviStudio`, currently at
`1edb9ddbb8f69620968c881f5da9158774d8de75`. A read-only staging plan resolved
the isolated `aruvi-studio-staging` project. Existing native Studio endpoints
and Model Host containers remained healthy. No Compose stack, ingress or data
was changed. Refresh this checkout to the exact merged revision accepted on
Mac integration before deploying; this preparation is not staging acceptance.

## VPS staging preflight recheck

On 2026-12-05 UTC, read-only SSH checks found rootless Docker and Compose
available for `dockerapps`, the reserved Studio Compose staging port 20280
unbound, and 155 GiB free on its filesystem. Existing native Studio staging
and production health endpoints returned HTTP 200; the Model Host staging
and production containers reported healthy. The shared environment contract
is present; the Studio operations checkout was absent at that check and was
subsequently created as recorded above. At the preflight, no VPS files,
services, data or ingress were changed. A merged revision and Mac integration
acceptance remain prerequisites for staging deployment.

## Hierarchy save retry (in validation)

When a hierarchy save completes while its form has newer edits, the browser
retains those edits and advances its conflict baseline to the submitted values.
A delayed browser request verified that the newer draft can be saved on a second
attempt while another form remains dirty. The test and Product Book preview
passed with the current HTML injected into the deployed `cb964e1` worktree;
the new HTML has not yet been built into or deployed as an image. The save
baseline is separate from the displayed tree snapshot, so completing a save
does not silently change the target name used by other tree actions. The
browser fixture also confirmed that a delete using the displayed stale name
receives a conflict after the node is renamed, leaving the node intact.
Clean-image run `47478771938` for `bbbadce` passed both ARM64 and AMD64.
The ARM64 archive at `/private/tmp/aruvi-deploy-bbbadce/aruvi-branch-arm64.tar.gz`
passed SHA-256 `f7091582b3573cf12dafedefa82b4d17b1950d18b439f4bffd0c718e87971302`;
its revision, architecture, manifest and configuration hash were checked.
It has not been imported or deployed. Later commits through `5030d55` change
the checkpoint and host voice fixture, not the application runtime.
Read-only headless layout checks passed for 13 sections at 390×844 and
1280×900 both on the deployed image and with the newer source HTML injected.
They check page errors, document overflow and visible checkbox sizing; they do
not establish full visual, native-window or physical-audio acceptance.

## Worktree deployment of cb964e1

Clean-image run `47476499048` passed ARM64 and AMD64 workflow, remote-browser,
CI and MCP-origin fixtures. The downloaded ARM64 archive passed SHA-256
`f61b74a7048901627d4846281526ec962a2a649a8fa2b7dbf3655c2ada374bab`;
its CI configuration hash and 11 filesystem layers matched the imported image
`sha256:12087882f000d6111217564193575d8908f73115ed979fa7b9be2d416d24114f`.
Both worktree services run that image. Before switching, no workflow, agent,
CLI or import jobs were active; the online SQLite backup at
`/private/tmp/aruvi-deploy-cb964e1/predeploy.db` passed `quick_check` and the
previous image was retained as `aruvi-studio-worktree-backup:pre-cb964e1`.
Product persistence across restart, MCP and mobile authorization, origin
protection and PDF export passed. Three running-image browser tests covered
Product Book preview, guarded hierarchy details and product archive. Real
`qwen25-coder-7b-q4` coding, general Copilot and token-limit checks passed
through Studio MCP. The dynamic loopback port is currently 55202; Docker had
about 4.6 GiB free after import. This is worktree acceptance, not native-window,
merged integration or VPS staging acceptance.

On that image, browser speech generation loaded a real Model Host WAV, and an
MCP Piper-to-Whisper round trip passed. A synthetic browser microphone test
initially missed the start of the sentence; an unchanged retry passed. The
fixture now includes more startup silence and a longer manual recording; three
repeats, Chat inline and draft, Planner review, and continuous voice through real
Whisper and the local coding model passed. This is consistent with a fixture
timing issue but does not prove the cause or validate physical microphone and
speaker use.

The deployed `cb964e1` image also completed a disposable product-to-delivery
workflow with the real 7B coding model. MCP created the fixture, headless
browser actions approved both gates, and syntax and independent behavior checks
passed for the generated module. The enabled skill reached the model while a
disabled skill did not; the fixture repository, container and volumes were
removed. This samples one workflow and is not general model-quality acceptance.

## Browser chapter detail editing (in validation)

The product hierarchy editor now exposes explanation, examples, implementation
notes and test guidance for areas and capabilities. The authenticated update
checks supplied field snapshots atomically and retains omitted fields for older
clients. A disposable browser/API fixture checked both node types, stale and
cross-product requests, missing expected values, authorization, older-client
preservation and unsaved drafts; Product Book preview also passed. The first
browser attempt found a JavaScript syntax error and the corrected retry passed.
The same disposable fixture subsequently rendered Docs and Book through MCP
and verified that all eight saved area and capability values appeared.
Clean-image and deployed validation remain pending.

## Dependency audit refresh

On 2026-12-05 UTC, `npm audit --audit-level=high` reported zero vulnerabilities.
Cargo audit of the Studio lockfile against RustSec database revision
`7720381ba9643c278c87f0a39c94c5e129d1522d` reported one vulnerability,
`RUSTSEC-2023-0071` (`rsa` 0.9.10), 14 unmaintained and two unsound warnings.
The all-target, all-features locked dependency tree selected no path to RSA;
that is not a binary audit. The newly reported `RUSTSEC-2026-0543` identifies
`chrono` 0.4.44 as unmaintained, and the same tree shows it as a direct Studio
dependency. Replacing it requires a migration and compatibility review; this
audit does not establish release readiness.

## Browser product archive (in validation)

The browser now supports the desktop product archive action with a typed-name
confirmation and acknowledgement. Its authenticated endpoint atomically
rejects stale snapshots and concurrent archive attempts. Product data and
already-running workflows remain intact; the browser preserves newer drafts
made while the request is in flight. Existing desktop and MCP archive behavior
is unchanged. The Rust library suite passed 429 tests with nine ignored, and
three focused browser checks passed, including authorization, stale and
concurrent requests, and draft preservation. Clean-image and deployment checks
remain pending.

## Minimal production renderer context (in validation)

The direct Book and Docs renderer now creates a base QuickJS context for its
temporary assembly values rather than loading the full standard context. The
desktop comparison oracle still uses a full context. Focused renderer tests
passed for Docs and all Book modes and trims; the full Rust suite passed 429
tests with nine ignored. The desktop export comparison and rebuilt-server
browser preview passed. QuickJS is still required by assembly; clean-image
and deployment checks remain pending.

## Independent client with the real 7B model

At Studio revision `514595b`, the independently pinned client passed model
discovery, completion, streaming and token-limit handling against the running
`qwen25-coder-7b-q4` Model Host validation worktree. The pin check confirmed
the client manifest, license and sources match the consumer's selected commit;
the README differs only in its current pin documentation. The host's existing
management-capable credential was used. This is a sampled local inference
check, not live third-party or staging acceptance.

## Direct typed renderer request (in validation)

Book and Docs production assembly now receives the typed source snapshot and
format parameters directly, without serializing and reparsing a lean request.
The complete source still receives the same input-size check. The prior request
adapter remains test-only for differential comparisons across Docs and all Book
modes and trims. The full Rust suite passed 429 tests with nine ignored; the
desktop export comparison and rebuilt-server browser preview passed. The first
non-test build found a comparison wrapper that still needed test-only gating;
the corrected build and browser retry passed. QuickJS still supplies temporary
assembly containers, so its runtime migration is not complete. Clean-image and
deployment checks remain pending.

## Typed Book trim presets (in validation)

The direct Book renderer now reads trim presets as typed Rust data for styles
and back matter instead of creating a QuickJS trim object. Export metadata
retains additional preset fields; the value-based comparison path remains.
Focused tests cover all trim presets and Book modes; 44 renderer tests passed
with six ignored. The full Rust suite passed 429 tests with nine ignored, and
the desktop export comparison and rebuilt-server browser preview passed.
Other assembly parameters still use QuickJS; clean-image and deployment checks
remain pending.

## Typed Book metrics (in validation)

Book front and back matter now receive delivery metrics as typed Rust data
instead of constructing a QuickJS metrics object. Their value-based test paths
remain. The focused renderer suite passed 44 tests with six ignored; the full
Rust suite passed 429 tests with nine ignored. The desktop export comparison
and rebuilt-server browser preview passed. Other assembly parameters and trim
values still use QuickJS; clean-image and deployment checks remain pending.

## Product metadata omitted from QuickJS (in validation)

Book and Docs assembly and Book front/back matter now read product metadata
from the typed Rust snapshot. Production no longer copies the product object
into QuickJS; the complete original source still receives the input-size check.
Differential tests cover Docs and all Book modes, metadata, contents and
missing or inconsistent inputs. The focused renderer suite passed 44 tests
with six ignored; the full Rust suite passed 429 tests with nine ignored. The
desktop export comparison and rebuilt-server browser preview passed. QuickJS
still holds assembly parameters, metrics and trim values; clean-image and
deployment checks remain pending.

## Hierarchy roots omitted from QuickJS (in validation)

The production Book and Docs request now also omits hierarchy roots; typed
roots supply navigation, counts and reference scope. Inconsistent omitted
inputs fail closed, and the complete original source still receives the same
input-size check. Differential tests cover Docs and all Book modes, contents,
scope, counts and missing snapshots. The focused renderer suite passed 44
tests with six ignored; the full Rust suite passed 429 tests with nine ignored.
The desktop export comparison and rebuilt-server browser preview passed. The
product and other small assembly values still use QuickJS; clean-image and
deployment checks remain pending.

## Product-area values omitted from QuickJS (in validation)

Book and Docs now omit product-area and capability trees from the QuickJS
request and render chapters from the typed Rust snapshot. The original complete
source still receives the same serialized input-size check. Differential tests
cover Docs and all Book modes, contents, omitted or inconsistent values, and
the input budget. The focused renderer suite passed 44 tests with six ignored;
the full Rust suite passed 429 tests with nine ignored. The desktop export
comparison and rebuilt-server browser preview passed. The hierarchy roots and
other document values still use QuickJS; clean-image and deployment checks are
pending.

## Typed Docs chapter reads (in validation)

Docs chapters now share the Book chapter's typed product-area and capability
reader, while preserving Docs-specific hierarchy and delivery metrics. The
existing value-based path remains for comparison. A fixture compared Docs and
all Book modes and rejected mismatched area counts; 44 focused Product Book
tests passed with six ignored. The full Rust suite passed 429 tests with nine
ignored, and the desktop export comparison and rebuilt-server browser preview
passed. The source tree is still copied into the QuickJS value container for
assembly; clean-image and deployment checks remain pending.

## Typed Book chapter reads (in validation)

The production Book chapter renderer now reads product-area and capability
fields and traverses their children from the typed Rust snapshot. The existing
value-based chapter path remains for comparison. Fixture comparisons passed in
web, print and EPUB modes and rejected a mismatched area count. The full Rust
suite passed 429 tests with nine ignored; the desktop export comparison and
rebuilt-server browser preview passed. Docs chapter reads and the surrounding
QuickJS value container remain in use; clean-image and deployment checks are
pending. The size checks for the typed atlas and index now reuse the existing
bounded counting serializer.

## Direct typed Book atlas and index (in validation)

The production Book back matter now consumes the typed reference atlas and
sorted node index directly, without serializing and reparsing them. A counting
serializer preserves their exact previous JSON-size limits, and the value-based
comparison path remains. Focused tests compared output, locale ordering, exact
size boundaries and deadlines; 44 passed with six ignored. The full Rust suite
passed 429 tests with nine ignored; the desktop export comparison and rebuilt
native-server browser preview passed. The first desktop browser attempt lacked
its Chrome executable setting; the configured retry passed. Other document
values still use QuickJS, and clean-image and deployment checks are pending.

## Staging ingress fixture against the current branch image

The infrastructure draft `codex/aruvi-compose-staging` at `aacd938` passed
its disposable TLS proxy test against the deployed `c0cd297` image. The test
covered a static asset, mobile and MCP authentication, and browser-origin
rejection with synthetic credentials and a self-signed certificate. It did not
contact or modify the VPS, apply ingress configuration, or establish a staging
deployment. The same three template checks and disposable TLS proxy test later
passed against the `cb964e1` worktree image. The host deployment remains gated
on the merged, accepted revision.

## Real-model product-to-delivery recheck

The deployed `c0cd297` image ran a disposable end-to-end workflow with the
real `qwen25-coder-7b-q4` Model Host model. MCP created and coordinated the
fixture, and a headless browser approved the plan and test gates. The enabled
coding skill reached the model; a disabled skill did not. Syntax and independent
behavioral assertions passed, the workflow reached `done`, and the verified file
was present in its disposable Git remote. The fixture container and volumes
were removed. This is one sampled workflow, not general model-quality or
native-window acceptance. The current computer session could not access a Chrome
window for native-window inspection.

## Worktree deployment of c0cd297

Clean-image run `47466320832` passed ARM64 and AMD64 acceptance. The ARM64
archive checksum was `3b613d020ff5c39350cdb23fdedba1a1516ebf0745e564460fed60f093facca1`.
Its source revision, configuration digest and 11 filesystem layers matched the
imported image `sha256:67c754a1fe2ede4cc340bfc95f10f64fd4ca646ce24f7d2e08eb1857806df3c3`.
Docker Desktop reports the imported manifest ID; the CI configuration ID was
`sha256:ef7b2b47f7291592be003c3350317d3cfca4de015a86ea57e98297e9aca05dd6`.
Both worktree services run the imported image. Later commits through `c416181`
change test scripts and checkpoint documentation, not application runtime code.

Before the switch there were no nonterminal workflow, agent, CLI or import
jobs. The online SQLite backup at `/private/tmp/aruvi-deploy-c0cd297/predeploy.db`
passed `quick_check` with SHA-256
`5cd707949dcee7f1828c8482e53343b4d592dcc7d95c47d47668a31e9236b2cc`;
the previous image is tagged `aruvi-studio-worktree-backup:pre-c0cd297`.
After restart, product persistence, MCP and mobile authorization, origin
protection and PDF export passed. Browser tests on the running image passed
Product Book preview and product-editor draft/conflict scenarios. A real 7B
model passed MCP coding, token-limit handling and streaming browser Chat;
synthetic Piper/Whisper passed through MCP. Layout checks covered 13 sections
at phone and desktop sizes. The current loopback port is 55198 and may change
on restart. Docker reported about 6.9 GiB free after import. The first browser
attempt used the wrong Chrome environment variable and never launched; the
configured retry passed. Physical audio, native-window parity, merged Mac
integration and VPS staging remain unverified.

## Full native workspace scenario

At revision `9a5df3b`, the browser/MCP workspace scenario passed against a
disposable native server, temporary Git repositories and a simulated provider.
It covered product-scoped Book exports, workspace attachment, repository file
operations and Copilot paths. The first attempt used a macOS temporary path
whose symlinked spelling differed from the server's canonical workspace root;
the rerun used its canonical path and passed. The clean `1491854` image also
passed its hosted ARM64 and AMD64 acceptance; the newer image containing the
product editor draft fix remains in acceptance, and neither was deployed by
this check.

## Unit, frontend and additional isolated acceptance

At revision `140fbec`, `scripts/test unit` passed the terminology check, 429
Rust library tests (nine ignored), and 143 frontend tests across 30 files.
Disposable native-server browser/MCP fixtures additionally passed workflow
automation, planner defaults, signed-webhook verification, Docker host provider
draft, reverse-proxy origin, catalog settings, planner draft editing and
hierarchy deletion. A simulated model provider passed the signed external
channel scenario. Separate disposable bridge fixtures passed bind persistence,
environment precedence and browser token rotation across restart. These are not
acceptance of the latest container image or VPS staging.

## Additional native workspace acceptance

At revision `ffceae5`, five additional isolated browser/MCP scenarios passed:
workspace edits and conflict protection, JSON/CSV import, workspace assignment,
area workspace creation, and rejection of a concurrent default attachment. The
optional code-editor scenario initially failed because the generic native
fixture lacked Monaco's asset path. It passed with the dedicated fixture and
again after the generic fixture was taught to use installed local assets when
available. These tests used temporary repositories and a disposable database;
they do not validate the deployed image or native desktop window.

## Native Studio and 7B coding model recheck

At Studio revision `2354d41` (whose server source matches `c0cd297`), the
separate running Model Host validation worktree advertised both
`qwen25-coder-7b-q4` and `qwen25-coder-15b-q4`. A disposable native Studio
instance used the 7B model for buffered and streaming browser Chat and MCP
coding and general Copilot; synthetic Piper and Whisper used the integration
host. The fixture passed with its default 256-token Copilot budget. The host
credentials were management-capable; physical audio, model quality, the latest
container image and VPS staging were not established by this check.
On the same native server source, the general isolated browser/MCP run passed
53 scenarios with 26 skipped. Seven of those skipped work and agent scenarios
then passed separately with the disposable inspection fixture enabled. The other
specialized fixtures were not covered by this run.

## Current native Studio and Model Host recheck

At Studio revision `c0cd297`, a disposable native Studio instance discovered
the integration host's `qwen-05b-comparison` model and exercised buffered and
streaming browser Chat, MCP coding and general Copilot, and synthetic Piper
generation and Whisper transcription. The first Copilot attempt hit its
256-token fixture limit; a retry with an explicit 1,024-token budget passed.
The running integration host did not advertise `qwen25-coder-7b-q4` at this
check. Its existing management-capable credential was used; this is not scoped
credential, physical audio, quality, container-image or staging acceptance.
The fixture now accepts `--general-max-tokens` to select the Copilot budget.

## Browser product edit draft protection (in validation)

The product editor warns before its draft is discarded by closing the editor,
changing product scope or reloading the page. When a save finishes after a newer
edit, it retains that edit and uses the saved server version as the baseline for
the next checked save. Isolated native-server browser tests passed for the editor
and Book preview, including conflict handling, a delayed save and a scope switch.
The product-related native browser selection passed 20 scenarios with one skipped.
Clean-image and deployment validation are pending.

## Typed Book back matter (in validation)

The Book reference atlas and node index are deserialized into typed Rust rows
for back-matter rendering instead of being loaded into QuickJS. Their bounded
JSON intermediate and the value-based comparison path remain. Other document
values still use QuickJS. The focused Product Book suite passed 44 tests with
six ignored, including the existing native-versus-value assembly comparison.
The full Rust suite passed 429 tests with nine ignored. The desktop export
comparison and rebuilt-server browser preview also passed. Clean-image and
deployment checks are pending.

Docker build-cache cleanup reclaimed 5.5 GB; Docker reported about 9.1 GiB
available afterward. Persistent volumes and retained rollback images were not
removed. The running worktree has not yet been updated to this checkpoint.

## Typed Book contents and sidebar HTML (in validation)

Book contents and sidebar HTML now render from typed contents items and an
iterative Rust forest, without loading the generated contents tree into QuickJS.
The existing serialized-tree size check remains in place; the value-based path
is retained for comparison. Focused checks compare HTML, escaping, deadlines
and exact size boundaries. The full Rust suite passed 429 tests with nine
ignored, and the desktop export comparison and rebuilt-server browser preview
passed. Clean-image and deployment checks remain pending; other document values
still use QuickJS.

## Typed table-of-contents preparation (in validation)

Book and Docs now reuse typed table-of-contents items without round-tripping
them through QuickJS; Book also builds the contents tree from those typed items.
Book contents and sidebar rendering were subsequently moved off the value
container as described above.
Focused comparisons cover hierarchy numbering, JSON output, deadlines and exact
size boundaries. The full Rust suite passed 429 tests with nine ignored; the
desktop export comparison and rebuilt-server browser preview also passed.
Clean-image and deployment checks remain pending.

## Typed Book hierarchy index (in validation)

The Book node index is now built from the typed Rust hierarchy. Its previous
value-based implementation remains as a comparison path. Focused tests compare
index output and stable ordering for English, Swedish and Turkish, including
repeated names, paths, deadline and size limits. The full Rust suite passed
429 tests with nine ignored, and the desktop export comparison and rebuilt-server
browser preview passed. Clean-image and deployment checks remain pending; other
document values still use QuickJS.

## Typed hierarchy counts and contents (in validation)

Book and Docs now count hierarchy nodes and construct table-of-contents items
from the typed Rust tree. Their value-based implementations remain available for
comparison. Generated mixed hierarchies matched both contents formats and
exercised numbering, work and back-matter entries, deadlines and size limits.
Other tree and document values still use QuickJS. The full Rust suite passed
429 tests with nine ignored; desktop export comparison and rebuilt-server
browser preview also passed. Clean-image and deployment checks remain pending.

## Reference values omitted from QuickJS (in validation)

The production Book and Docs renderers no longer serialize work-item or
reference records into QuickJS. The full original request still passes the
same bounded serialized-size check, and native records supply reference
counts, grouping, atlas data and HTML. Hierarchy and document values still use
QuickJS, so this is not yet a complete value-container migration. Focused
comparisons cover Docs and all Book modes, counts, missing/mismatched data and
the input budget. The full Rust suite passed 428 tests with nine ignored, as did
the desktop export comparison and rebuilt-server browser preview. Clean-image
and deployment checks remain pending.

## Typed Docs reference HTML (in validation)

Docs product and chapter reference sections now group and render reference
records from the typed Rust snapshot. The value-based comparison path remains,
and reference values are still serialized into QuickJS for assembly. Focused
checks compare scoped HTML and URI handling, including unsafe links, invalid
indices, deadlines and output limits. The full Rust suite passed 428 tests with
nine ignored; the desktop export comparison and native-server browser preview
also passed. Clean-image and deployment checks remain pending.

## Typed Book reference HTML (in validation)

Book front matter and product-area/capability reference sections now group and
render references from the typed Rust snapshot. The value-based path remains
for comparison; Docs reference rendering was subsequently moved to typed
records as described above, while other document values still use QuickJS. Focused tests compare web, print and EPUB HTML, scope selection,
invalid indices, deadlines and output limits. The full Rust suite passed 427
tests with nine ignored; the desktop export comparison and rebuilt-server
browser preview also passed. Clean-image and deployment checks remain pending.

## Typed reference hierarchy scopes (in validation)

The production reference filter and Book atlas now build their scope map from
the typed Rust hierarchy snapshot. The previous value-based map remains as a
comparison path. The document tree is still serialized into QuickJS for other
assembly work, and reference rendering still uses those values. Focused tests
compare scope maps, selected references, atlas output, input mismatch, size
and deadline behavior, including generated mixed-kind and duplicate-key trees.
The full Rust suite passed 427 tests with nine ignored before the additional
generated-tree check; desktop export and native-server browser preview passed.
Clean-image and deployment checks remain pending.

## Typed reference selection and atlas (in validation)

Book and Docs now select product references from typed Rust records, and Book
builds its reference atlas from those records. The hierarchy scope map was
subsequently moved to typed records as described above; later reference rendering
still uses QuickJS values, and reference data is still serialized into that
container. A differential fixture compares the typed and
value paths across Docs and Book modes and checks mismatched reference counts.
Focused Product Book tests passed, including direct filter/atlas and error-boundary
comparisons. The full Rust suite passed 426 tests with nine ignored before the
additional focused test; desktop export and native-server browser preview also
passed. Clean-image and deployment checks remain pending.

## Work-item values omitted from QuickJS (in validation)

The production renderer now validates the same full serialized request-size
budget with a counting writer, then serializes a request without work-item
values for QuickJS. Typed Rust records drive work counts, grouping and work
HTML. Tree and reference values still enter QuickJS, so the value-container
migration remains incomplete. Differential checks cover Docs and all Book modes,
missing or inconsistent work values, a 2,102-item hierarchy and the exact
input-size boundary. The full Rust suite passed 426 tests with nine ignored;
the desktop export comparison and rebuilt-server browser preview also passed.
Clean-image and deployment checks remain pending.

## Native product-level work forests (in validation)

Book and Docs product-level delivery sections now prepare and reuse a typed
work forest, including the front-matter root count and table-of-contents
decision. Production no longer builds a QuickJS work tree for product or
chapter work-item rendering; the surrounding document still uses QuickJS
values and other assembly modules still need migration. The comparison path
retains the value tree. Focused renderer tests cover scoped and rootless parent
cycles. The full Rust suite passed 425 tests with nine ignored, as did the
desktop export comparison and rebuilt-server browser preview. Clean-image and
deployment checks remain pending.

## Native chapter work forests (in validation)

Book and Docs chapters now prepare one typed work forest per scope and reuse it
for empty checks and HTML rendering. They no longer build a QuickJS work tree or
repeat the forest plan for those chapter scopes. The value-container path remains
as a comparison oracle, and product-level assembly was subsequently moved to the same typed forest path,
as described above.
Differential checks include nested and cross-scope parents plus rootless cycles.
Focused Product Book tests and the full Rust suite passed (425 passed, nine
ignored). The desktop export comparison and native-server browser preview also
passed. Clean-image and deployment checks remain pending.

## Typed Docs work-item HTML (in validation)

Docs work-item lists now render their content and nested HTML from the typed
Rust snapshot in product, chapter and capability scopes. Book and Docs share
the bounded native forest plan; the existing QuickJS tree still supplies
document assembly and product-level empty checks. Chapter rendering now reuses
one native forest as described in the checkpoint above. Differential fixtures cover nested order, work types,
priorities, complexity, escaped text, deadlines and output limits. Focused
checks passed. The full Rust library suite passed 425 tests with nine ignored,
as did the desktop export comparison and browser preview against the rebuilt
native server. Clean-image and deployment checks remain pending.

## Typed Book work-item HTML (in validation)

Book work-item lists for product, chapter and capability scopes now render
their fields and nested HTML directly from typed Rust records. Existing
QuickJS trees are still built for document assembly and empty checks, and Docs
work-item HTML was subsequently moved to typed records as described above. The new path replans the
selected forest for rendering; it is not yet a complete removal of QuickJS.
Differential tests cover ordering, nested work, escaping, deadlines and output
limits; 41 focused Product Book tests passed with six ignored. The full Rust
suite passed 424 tests with nine ignored, as did the desktop export comparison
and a browser preview against the rebuilt native server. Clean-image and
deployment checks remain pending.

## Real coding workflow and scoped-credential recheck — 2026-12-05

A disposable Studio container using the deployed `c1d65ff` image completed a
real local `qwen25-coder-7b-q4` workflow. MCP created the fixture; headless
Chrome approved the plan and test gates. The enabled coding skill reached the
model while the disabled one did not. Syntax and isolated behavioral checks
passed, and the verified generated file appeared in the disposable Git remote.
The fixture removed its container and volumes. This is one model sample, not
proof of general coding quality or acceptance of later unbuilt revisions.

The existing scoped-host candidate binary passed a separate disposable packaged
quick-start fixture: an inference credential worked, and missing or
management-capable credentials were rejected without fallback. The running
native Model Host integration still has no configured inference-only token; its
management-compatible probe works, but selecting inference fails closed. No
running Model Host was reconfigured. The scoped candidate remains a separate
draft PR and has not been merged or deployed.

## Independent model-client revalidation — 2026-12-05

The packaged reusable client passed 67 tests offline and the separately pinned
consumer passed 32. Pin verification confirmed that the README, consumer
manifest and lockfile select `484cce1f698be34c7ae901717640e6ad299deb95`
and that the client manifest, license and sources match that revision. The
native consumer probe also passed discovery, completion, streaming and token
limit handling against Model Host integration using `qwen-05b-comparison`,
plus synthetic `piper-ljspeech` / `whisper-tiny-metal` generation and
transcription. The host used its configured management-capable credential;
this does not establish physical audio, production credential scoping, live
third-party provider behavior, or VPS staging acceptance.

## Dependency audit refresh — 2026-12-05

At branch revision `0c9ebc2`, npm reported zero vulnerabilities for both the
full and production dependency sets. A fresh RustSec database at
`7720381ba9643c278c87f0a39c94c5e129d1522d` reported RSA 0.9.10
(`RUSTSEC-2023-0071`) in the Studio lockfile, plus 14 unmaintained and two
unsoundness warnings. `cargo tree --all-features --target all -i rsa` found no
selected path in the inspected graph. This does not prove safety for other
consumers or future feature/lockfile changes. The independent model-client
consumer lockfile had no findings or warnings. Cargo audit could not open the
local crates.io index, so it could not supplement advisory results with
registry metadata. The SQLx SQLite vendor-provenance check passed; it is not a
security review of the local patch. Release review remains open.

## Typed chapter work grouping and planning (in validation)

Book and Docs chapter assembly now groups work and plans scoped trees from the
typed Rust snapshot when available. The existing value-container path remains
as a comparison oracle; QuickJS still holds document objects for later rendering.
Differential fixtures exercise chapter and capability IDs, current statuses,
parent-child links and cross-scope parents across Docs and Book modes. The
focused Product Book suite passed 40 tests with six ignored; the full Rust
suite passed 423 tests with nine ignored. Desktop export comparison and a
browser preview against the rebuilt native server also passed. Clean-image and
deployment checks remain pending.

## Typed product-level work-tree planning (in validation)

Product-level work trees in Book and Docs now plan their selected records
from the typed Rust snapshot. The current QuickJS objects still hold the
resulting tree for rendering. Chapter-level scoped planning was subsequently
moved to typed records as described in the checkpoint above. Differential checks cover selected order, parent links,
parents outside the selected scope, duplicate and invalid indices, deadlines,
and Docs/Book outputs. The Product Book tests and full Rust library suite passed
(423 passed, nine ignored), as did the desktop export comparison and browser
preview against a rebuilt native server. Clean-image and deployment checks remain
pending.

## Typed Product Book work-item classification (in validation)

Product Book and Docs assembly now read work-item scope and status directly
from the typed Rust snapshot when one is available, instead of extracting
those fields from the temporary QuickJS value container. The sorted values are
still passed through that container for later assembly; this does not remove
QuickJS or complete the renderer migration. A differential Rust test compares
typed and value-container output across every current status, absent/empty and
scoped IDs, Docs plus three Book modes, and a 2,102-item hierarchy. The full
Rust library suite passed 423 tests with nine ignored. The desktop mocked-Tauri
export and renderer comparison passed with installed Chrome, as did a browser
preview fixture against a rebuilt native server. Clean-image checks and
deployment remain pending.

## Draft-loss protection (in validation)

Failed Voice chat submissions now restore the transcript when the composer is
still empty, just as Chat does. A newer draft typed during the request is kept
instead of being overwritten. A simulated-provider browser fixture covers both
cases; the updated image has not yet been deployed.

The browser now asks before reload or navigation away from the page when the
Planner, Chat or Voice composer has unsent text. Canceling the browser prompt
keeps the draft, and clearing or sending it removes this reason for the warning.
This is a browser unload warning, not durable draft storage; browser behavior
may suppress the prompt without a prior user gesture or on mobile termination.
A focused native-server browser fixture exercises all three composers and an
actual canceled Chat reload. The updated image and staging deployment remain
pending.

The staging ingress templates also passed three checks, and a disposable TLS
proxy fixture passed mobile/MCP authentication, asset and origin checks against
the deployed `c1d65ff` image. This did not deploy or contact the VPS.

## Worktree deployment of c1d65ff

Clean-image run `47449201189` passed on ARM64 and AMD64. The downloaded ARM64
archive checksum was `6c9b71e14c370114d8f338fd57cd02bcd4839cdbcbbedde8520ae3b67a24c990`;
its revision, 24 blobs, configuration and 11 layers were verified. Docker's
imported manifest, configuration and root filesystem matched the archive, and
both worktree services now run image
`sha256:2e3f242be51cbdc2db7fe873aab3e85fe2c0c53fc330c52d5468ef3d875a867e`.
Before deployment an online SQLite backup passed `quick_check`, and the prior
image was retained as `aruvi-studio-worktree-backup:pre-c1d65ff`.

On the Mac, the clean image passed 69 workflow browser tests, 77 remote browser
tests (two skipped), the CI browser test, PDF renderer outage protection, and
Docker-to-host fixture model discovery and MCP completion. Restart acceptance
passed product, MCP credentials and origin, mobile authorization and PDF checks.
A real local 7B model responded through MCP and streamed through browser Chat;
real Piper and Whisper passed an MCP speech round trip, and synthetic Piper
audio was transcribed by Whisper into the deployed Chat draft. Browser MCP
origin protection and a disposable browser/MCP workspace edit also passed.
Phone and desktop layout checks covered 13 sections at both sizes. The current
loopback port is 55193 and can change on restart. These checks do not establish
physical audio, full native-window parity, live cloud providers, Mac integration
or VPS staging.

## Direct Chat microphone checkpoint

Browser Chat now records a message directly, using the saved Voice transcription
provider, model and locale. The result is appended to the current unsent draft,
without sending it. Navigation cancels recording and ignores late permission or
transcription responses. Simulated microphone tests cover those races and draft
preservation. Synthetic Piper audio was also transcribed by the real Model Host
Whisper service and inserted into Chat. Physical microphone capture and audible
playback remain unverified; staging deployment is still pending.

## Reviewed multi-file patch preflight

Reviewed multi-file patches now have backend orchestration shared by the
browser, `aruvi_repositories.apply_reviewed_repository_patches` and
`repositories.files.apply_reviewed_patches`. Under the workspace-root lock,
the server validates every reviewed baseline and rejects duplicate or aliased
files before writing. That lock coordinates workspace-root changes, not other
filesystem writers. It rechecks each target at write time and reports applied
paths plus any failed path. Filesystem writes are sequential, not atomic; a
later write error can leave both earlier files and the failed file changed. If
the response is lost, clients must inspect all targets. The browser preserves
dirty buffers and invalidates potentially affected clean tabs after an attempt.

Native tests cover stale later targets, hard-link aliases and a forced later
write failure. A disposable native browser/MCP workspace scenario covered
unauthenticated and stale-root rejection, preflight rejection without an early
write, and successful multi-file application through both MCP interfaces and
the browser. It also dropped the HTTP response after a successful server write:
the browser warned that the outcome was uncertain and invalidated an affected
clean tab while retaining an unrelated unsaved edit; direct reads confirmed the
changes. The full Rust library suite
passed 423 tests with nine ignored. The clean `c1d65ff` image passed the
container browser/MCP workspace scenario, including the reviewed multi-file
patch paths. The deployed worktree passed a separate workspace edit check;
the destructive multi-file fixture ran only in disposable containers.

Before loading the next worktree image, Docker had about 6.1 GiB free. An old
unshared, reclaimable build-cache chain rooted in an AruviStudio server COPY
was verified by its parent relationships and removed by exact cache IDs. Docker
then had about 7.8 GiB free; the worktree services remained healthy and the
named rollback images were retained. This removed rebuildable cache, not data.

## Staging ingress fixture revalidation

The infrastructure draft `codex/aruvi-compose-staging` at `aacd938` remained
open and mergeable. Its three ingress-template tests passed again, and its
disposable TLS proxy fixture passed against the current deployed worktree
image `e1eba60`, including mobile/MCP authentication, asset and origin checks.
The fixture did not contact or modify the VPS. The newer reviewed-patch image,
actual staging ingress and post-merge integration deployment remain unverified.
A subsequent read-only VPS check returned HTTP 200 from both existing native
services, confirmed loopback port 20280 was free, and reached the rootless
Docker daemon as `dockerapps`. The installed shared environment checkout was
still at `c92b87a`; the Studio staging checkout was absent. No VPS deployment,
service, ingress or data was changed by that check.

## Worktree deployment of e1eba60

Clean-image run `47440446512` passed on ARM64 and AMD64. Each architecture
passed 67 workflow tests, 77 remote tests, one CI browser test and the PDF
outage check. The ARM64 archive
`/private/tmp/aruvi-verified-e1eba60/aruvi-branch-arm64.tar.gz` has SHA-256
`e376dd469488de3bfd27f1a2e0608f87c4561a74235ab54ff1b7ee2efbb64af3`.
Its 24 OCI blobs, revision and 11 layers were verified; the imported manifest,
configuration and layers match Docker image
`sha256:de0caaf3314a44b5d0a202abc6148c525700f08bee2372b5ba607d612aac90cc`.
Commits from `e1eba60` through `7e10a6d` contain only documentation and an
additional `#[cfg(test)]` test, not runtime changes.

The imported image passed the local disposable fixtures: 67 workflow tests,
77 remote tests (two skipped), the CI browser test, PDF isolation and outage
checks, and discovery and completion against a loopback host-model fixture.
The worktree app and PDF services now run it. Product persistence, MCP and
mobile authentication, published-origin protection and PDF export passed
after restart. The deployed MCP group action rejected a stale target list with
the expected error and did not change existing bindings. A real local 7B model
answered MCP coding and general Copilot requests, passed generated-code and
token-limit checks, and completed a streaming browser Chat request. A synthetic
Piper/Whisper round trip passed through MCP. Headless layout checks covered 13
sections at phone and desktop sizes. These are sampled checks, not physical
microphone, native-window or staging acceptance. The current dynamic URL after
restart was `http://127.0.0.1:55185/remote`; recheck worktree status for changes.

The online predeployment backup `/private/tmp/aruvi-deploy-e1eba60/predeploy.db`
passed `quick_check` (SHA-256
`72c3884594a17f7175e86457ddd6831b4f7784fb19626a5afc3af6868f3021ec`), with no
active workflow, agent or external CLI runs. The preceding image remains tagged
`aruvi-studio-worktree-backup:pre-e1eba60`. Docker had about 6.1 GiB free after
acceptance. No merge, integration or VPS staging deployment is claimed.

## Atomic agent group model binding

The browser and MCP can now bind the active or coding/developer agent group
to an enabled text model in one SQLite transaction. Browser confirmation sends
the displayed target IDs; a changed group rejects the update. MCP action
`aruvi_agents.set_agent_group_model_binding` takes `group`, `model_id`, and an
optional `expected_agent_ids` snapshot. A client that loses the response must
read the bindings to determine whether the transaction committed.

A forced failure on the second insert preserved both original bindings; stale
targets, disabled models/providers and local speech models were rejected. A
disposable native browser/MCP fixture covered cancellation, authenticated and
unauthenticated calls, a stale target list, simulated request failure and
successful coding and active group updates. The Rust library suite passed 420
tests with nine ignored; the additional provider cases passed independently.
An additional two-connection SQLite test held a concurrent agent change open,
then verified the waiting group update rechecked the committed target list and
left the existing bindings untouched. A later writer can still change bindings
after that transaction commits.
Clean ARM64/AMD64 image and deployed-worktree checks remain pending. Desktop's
older bulk shortcuts still perform separate writes, as described in the parity
inventory.

At `e1eba60`, the frontend production build, terminology check and 143 frontend
tests passed. The separate Rust integration-test command reported no tests in
its configured directory. The mocked-desktop Playwright suite completed with
85 passing tests in two full runs; one run took 6.5 minutes to finish despite
all scenarios reporting success earlier. The cause of that intermittent delay
was not established. Separate groups of 28, 28 and 29 tests also completed.
These browser fixtures do not replace native-window or physical-audio testing.
The preceding runtime revision `78a3650` passed clean-image run `47438817220`
on ARM64 and AMD64, including 67 workflow and 77 remote tests, one CI browser
test and the PDF outage check on each architecture. The latest `e1eba60`
image validation remains in progress and includes additional agent changes.

## Worktree deployment of 8a4722b

Clean-image run `47433147605` succeeded for `8a4722b` on ARM64 and AMD64.
Each architecture passed 67 workflow tests, 77 remote tests, the CI browser
test and the PDF outage check. The ARM64 archive at
`/private/tmp/aruvi-verified-8a4722b/aruvi-branch-arm64.tar.gz` has SHA-256
`c01b8a09b49e1c0e2534bc0c876d0b6091eb49e2a90393e670e8e95edea48d86`.
Its source revision, 24 OCI blobs and 11 layers were verified; the imported
manifest, configuration and layers match Docker image
`sha256:fa30135bab4b46dedc9b308309d0170c44551797044fa02d84eac56cf8366a02`.
The only committed changes between `8a4722b` and `c087717` are documentation.

The exact imported image passed the local disposable fixtures: 77 remote tests
(two skipped), 67 workflow tests, one CI browser test, PDF isolation and outage
behavior, and MCP discovery and completion against a loopback host model
fixture. The first local remote attempt could not launch its missing Playwright
headless-shell binary; the successful retry used installed Google Chrome via
`ARUVI_CHROME_PATH`. That fixture used a simulated model.

The worktree app and PDF services now run this image. Product persistence,
MCP and mobile authorization, browser origin checks and PDF export passed
after a service restart. The dynamic URL after the restart was
`http://127.0.0.1:55179/remote`; obtain the current port from worktree status.
Immediately before switching, the online SQLite backup
`/private/tmp/aruvi-deploy-8a4722b/immediate-predeploy.db` passed `quick_check`
(SHA-256 `2c28d72ea6ecd75763e8e1803b3346fa9f15ba2cebdb52e613479eeb888c7c5c`),
and its snapshot showed no agent, workflow or external CLI runs and four
completed imports. The preceding image is retained as
`aruvi-studio-worktree-backup:pre-8a4722b`. This is worktree acceptance, not
integration or staging deployment, complete desktop parity or physical-audio
validation.

On the deployed worktree, the real `qwen25-coder-7b-q4` Model Host model then
answered MCP general Copilot and coding requests; generated JavaScript passed
isolated assertions and a token-limited request produced the expected error.
Authenticated browser Chat passed buffered and streaming requests while checking
the selected registered model and custom settings. A real Piper-to-Whisper
synthetic speech round trip passed through MCP. A headless browser checked all
13 operational sections at phone and desktop widths for page errors and
document-level overflow. These are sampled checks; physical audio, native-window
comparison, live third-party providers and staging remain unverified.

## Earlier clean-image validation and Docker capacity

Clean-image run `47431422643` for `e566a96` succeeded on ARM64 and AMD64.
On each architecture the workflow suite passed 67 tests, the remote suite
passed 77 tests, the CI browser fixture passed, and PDF renderer outage failed
closed. This includes the standalone checkpoint versus workflow decision
scenario. It does not validate later runtime revision `8a4722b`.

After the Docker disk filled, unused untagged AruviStudio-derived build
candidates were removed without forcing image deletion. The named rollback
images and running services were retained. Available Docker filesystem space
increased from approximately 6.4 GiB to 10.7 GiB; the existing worktree app
and PDF services remained healthy at that checkpoint.
An online worktree SQLite backup at `/private/tmp/aruvi-deploy-8a4722b/predeploy.db`
passed `quick_check` (SHA-256
`2c28d72ea6ecd75763e8e1803b3346fa9f15ba2cebdb52e613479eeb888c7c5c`).
It showed no agent, workflow or external CLI runs and four completed imports.
The later predeployment backup and acceptance are recorded above.

## Worktree deployment of 4474a91

Both hosted test workflows and the clean ARM64 and AMD64 image jobs passed for
`4474a91534cb6b66af518c8d0aebf6fb698748cf`. The ARM64 archive at
`/private/tmp/aruvi-verified-4474a91/aruvi-branch-arm64.tar.gz` has SHA-256
`2957fe909ee10af16742f8d15ab9204d77a673d9a6e01f854253e895fd83b271`.
Its 24 OCI blob hashes, architecture, source label, config and 11 layers were
verified. Docker Desktop identifies the imported OCI manifest as
`sha256:770cfab29b207f0501ef7b2f61a1df94627cc4a47a4698267be3221a2d5a4cfc`;
its manifest, hosted config, runtime settings and layer IDs matched the archive.

The exact imported image passed a disposable local fixture: 77 remote browser
tests passed with two skipped, 67 workflow tests and one CI browser test passed,
PDF isolation and outage behavior passed, and Docker reached a Mac-host model
fixture through MCP. It is now running in the worktree app and PDF containers.
Acceptance passed through a restart for product persistence, MCP and mobile
authorization, origin checks and PDF export. The real local 7B model completed
MCP coding and Copilot requests; the real 15B model completed buffered and
streamed browser Chat using the registered-model selector and custom settings.
Read-only browser checks covered 13 sections at phone and desktop widths. The
current dynamic URL is `http://127.0.0.1:55151/remote`; check worktree status
after recreation.

The checked online SQLite backup is `/private/tmp/aruvi-deploy-4474a91/predeploy.db`
(SHA-256 `67f4b2cd7f1a8920cafde0ba5a00bbd6cd04a86d582b95aa61de318db60d8775`);
the matching in-container copy passed `quick_check`. The previous deployed image
is retained as `aruvi-studio-worktree-backup:pre-4474a91`. Four unused historical
derived images were preserved in the checksum- and blob-verified archive
`/private/tmp/aruvi-derived-archive-20261204/derived-images.tar.gz` before their
local tags were removed. A specifically identified inactive AruviStudio build
cache chain and rebuildable Rust package artifacts were cleaned; all named
rollback images remain. Docker had 6.5 GiB free and the Mac 59 GiB free after
acceptance. This is worktree validation, not merged integration, native-window,
physical-audio, live third-party provider or VPS staging acceptance.

## Registered Chat model validation checkpoint

The browser now sends the registered model identity with Chat requests. Both
buffered and streaming endpoints reject a missing, disabled, renamed or
mismatched registration before contacting the provider, and the browser restores
the unsent draft after an error. Ad-hoc requests and MCP callers that do not
provide this optional identity retain their existing behavior. Registry validation
and external inference are separate operations, so a concurrent change between
them is still possible.

The native Rust library suite passed 412 tests (nine ignored). An isolated native
server and mock provider passed three browser Chat scenarios, including stale
selection rejection without an upstream request. A separate disposable native
Studio instance registered the real Model Host `qwen25-coder-7b-q4` model and
successfully used it for buffered and streaming browser Chat, MCP model discovery
and coding completion, and MCP general Copilot. These checks do not establish
complete desktop parity or staging acceptance. Hosted checks and deployment for
this change remain pending.

Browser Chat now matches desktop's default system prompt and 2,048 response
token limit and retains completed turns rather than silently dropping those
older than ten exchanges. A browser test using current HTML with a disposable
native-server backend sends twelve turns and checks that the first reaches the final request. This retains history
only for the page session; provider context windows and the server's request
body limit still apply. Voice history retains its separate limit. Clean-image
and deployed checks for this source change are pending.

## Objective

Create a reusable, independently consumable Rust library for model access, and
use it in AruviStudio while preserving existing desktop, web, MCP and workflow
behavior. Route local model inference to Aruvi Model Host. Do not move third-party
provider hosting into the model-host service as part of this work.

## Acceptance evidence map

This is a navigation aid to the checkpoints below, not a completion claim.
An individual passing scenario does not prove the whole row.

| Requirement | Current evidence | Still needed |
| --- | --- | --- |
| Reusable Rust model client | The independent `aruvi-model-client` repository is consumed by Studio at a pinned Git revision, with a vendored private-client copy for the container build. The client and independent consumer passed their recorded test suites; its security update is in draft PR #2. | Review and integrate the client security PR and finish ownership/versioning and dependency review; do not publish a release under this goal. |
| Local Model Host text and speech | Real local coding, discovery, streaming and synthetic Piper/Whisper scenarios passed through the client and Studio, including MCP and browser checks. A disposable candidate host also passed real 7B coding with an inference-only token and denied management access. | Revalidate the accepted merged integration and VPS staging deployments; the running coding host and watcher still use a management-capable credential and are not durable. |
| OpenAI, Anthropic, DeepSeek and existing providers | Protocol and failure-path fixtures exercise simulated services. | Real third-party credentials and services were not configured in the checked worktree; live-provider behavior remains unverified. |
| Desktop, web and MCP workflows | `web-parity-audit.md` maps many actions and records browser/MCP fixtures and actual local-model samples. A disposable native window and browser displayed the same copied product and area; the official MCP SDK exercised an isolated product-to-delivery workflow over HTTP and, in Linux CI, standalone stdio. | Finish the complete action-level comparison and resolve outstanding differences. The window sample was limited, physical audio remains unverified, and the stdio workflow uses a simulated provider. |
| Product Book migration | Shared Rust assembly serves desktop, browser and MCP exports; typed production Docs and Book rendering, renderer comparison, EPUB and PDF fixtures and guarded browser preview editing are recorded above. | Broad native-window, visual and reader checks and additional interactions are not complete. Browser editing opens separate forms rather than desktop's inline interactions. |
| Builds, tests and security | Runtime `94e29dc8` is deployed in the worktree and passed clean ARM64 and AMD64 image validation. The desktop Rust suite passed 444 tests (nine ignored); the headless suite passed 402 (eight ignored). The independent client package and consumer passed 67 and 33 tests in their recorded runs. | Pass checks for the final merged revision and finish dependency/security review. The remaining RSA advisory and RustSec warnings are recorded above. |
| Integration and staging | Separate Mac and VPS adapters, isolation checks, HTTPS probe and draft infrastructure routing are prepared. | Merge only after readiness, accept the exact default-branch revision on Mac integration, then deploy and validate its target-compatible artifact on isolated VPS staging. No staging deployment has been claimed. |

## Remaining acceptance work

- [ ] Reconcile and repeat the ARM64/AMD64 build and acceptance for the eventual
  merged revision. Runtime `94e29dc8` is deployed and validated in the Mac
  worktree; the merged integration and staging revisions remain to be checked.
- [ ] Complete the action-by-action desktop/web/MCP parity inventory, including
  direct voice selection edge cases, native dialogs and deliberately platform-specific
  behavior. Expand the limited native-window comparison and validate physical
  audio when a suitable input device is available.
- [ ] Validate live third-party provider and real Aruvici paths where available;
  retain explicit limitations where credentials or external services are absent.
- [ ] Reconcile the final branch with `main` and run all required checks. Merge
  only when the parity and validation work is ready, then build the exact merged
  revision and pass the Mac integration environment acceptance.
- [ ] Promote that accepted revision to the isolated VPS staging environment,
  including ingress, persistence, authentication, MCP, PDF and Model Host
  connectivity checks. Production promotion and release require separate work.

## Checkpoints

### Current native server with Model Host

After the latest-workflow lookup change, a freshly built native server used a
temporary database and private credentials to discover the real local 7B coding
model and obtain MCP coding and general Copilot replies. A headless browser also
used the registered model for buffered and streaming Chat. This is a limited
real-model sample, not Docker deployment, native-window or broad model-quality
acceptance.

### Native debug-strip warning

On this Mac, Cargo's `rust-objcopy` failed to find its bundled `libLLVM.dylib`
when stripping debug information, although tests and builds completed. A fresh
native server rebuild succeeded without that strip warning when
`DYLD_LIBRARY_PATH` was set for the command to
`/Users/rajanthegoat/.rustup/toolchains/stable-aarch64-apple-darwin/lib`.
Other existing compiler warnings remained. No global toolchain configuration
was changed.

### Consistent latest-workflow selection

The browser delivery endpoint and MCP latest-run query now use the same SQLite
insertion ordering as Git-delivery retry. Previously equal start timestamps
could allow an older run updated later to be selected. A native database test
and disposable native-server/browser/MCP fixture checked two runs with equal
start times and a newer update on the older run; both selected the later inserted
run. Insertion order, not an imported timestamp, defines latest. Clean-image and
deployed validation remain pending. The native Rust library suite passed 417
tests with nine ignored after this change.

### Distinguish standalone checkpoint records from workflow decisions

The legacy MCP checkpoint actions for plan approval, plan rejection and test
review create standalone approval records; they do not move a workflow gate.
MCP discovery now states that distinction, and the current browser source labels
standalone records and workflow-linked gate decisions separately. A disposable
native server and source-HTML browser fixture verified both labels after an
MCP-created standalone record and a manual gate decision. The fixture's later
coding stage failed readiness because it had no repository; it was not a full
delivery. Ten MCP discovery tests passed. Clean-image and deployment validation
remain pending; existing checkpoint action behavior is unchanged.

### Guard stale workflow gate decisions

Browser gate decisions now submit the displayed stage and status; MCP callers
can supply the same pair. The shared Rust service rejects an outdated pair
before executing the decision, and the transition still atomically checks the
current stage and running status. Both values must be provided together; older
desktop and API/MCP clients that omit them keep their previous behavior. A
native-server fixture rejected stale and incomplete HTTP snapshots and stale MCP
snapshots without changing the gate, then accepted a matching decision. Its
browser also submitted the displayed stage and status for a gate action. The
fixture has no repository, so its later coding stage failed readiness; it is not
a completed workflow. The native Rust library suite passed 416 tests with nine
ignored. The check does not distinguish a workflow that leaves and
returns to exactly the same stage and status. Clean-image and deployment checks
remain pending.

### Generic workflow advance respects approval gates

The generic `advance_workflow` action previously advanced pending task, plan
and test-review gates without an explicit decision. The shared Rust service now
rejects that operation at all three gates; clients must use the approval or
rejection action. This changes the behavior of existing desktop and MCP callers
that used generic advance at a gate. Automatic approval continues through the
existing configured workflow path. Eight focused workflow-advance tests passed,
including unchanged non-gate and delivery behavior. A disposable native-server
fixture verified an MCP bypass request was rejected without changing stage or
creating an approval, then used the explicit plan-decision path. Its later
coding stage failed repository readiness because no repository was attached;
this fixture does not prove a completed workflow. A clean-image workflow test
also covers the MCP rejection, but that image has not yet been built or deployed.
The native Rust library suite passed 416 tests with nine ignored; after the MCP
tool description was updated, all ten discovery tests also passed.
After the automatic-approval transaction change, a fresh native server repeated
the MCP gate-bypass, manual plan and test-review checks and browser approval
display. The fixture had no repository, so coding readiness still failed after
the decisions; this is not evidence of a completed delivery.

### Work approval-history parity

The browser Work detail now displays the approvals already returned by the
authenticated delivery endpoint, including type, status, time and notes. A
disposable source-HTML browser fixture approved and rejected an item, checked
the two persisted records and verified that markup in rejection notes was
rendered as text. The endpoint's existing result is unpaginated and combines
separate reads; this is not a consistent snapshot during concurrent changes.
Clean-image and deployed validation for this change remain outstanding.

A workflow fixture then exposed that manual plan and test-review decisions were
in stage history but absent from the approvals table. The current Rust source
now records those decisions in the same transaction as the guarded workflow
transition and history, so a stale competing request cannot add a duplicate and
an approval insert failure rolls back the transition. Automatic plan and test
approvals now use that atomic transition instead of a separate prior insert,
preventing phantom or duplicate records if a transition fails or races. Focused
database and service tests cover forced
rollback, concurrent plan decisions, manual plan approval/rejection and both
test-review outcomes. Two independent native processes also raced approval and
rejection against one SQLite database: exactly one transition and one matching
approval were recorded. Existing historical manual decisions are not backfilled.
The automatic path's focused tests cover rollback and competing transitions,
and the full native Rust library suite passed 416 tests with nine ignored after
the change. Clean ARM64 and AMD64 images at revision `1620794` each passed 67
workflow and 77 remote browser/MCP tests, including the gate-bypass rejection;
the PDF renderer outage failed closed. Later stale-decision and checkpoint-label
changes require their own image checks, and deployment remains pending.
The expanded browser workflow assertion initially failed against the older
deployed backend. It subsequently passed in both clean ARM64 and AMD64 images
at revision `0e2ebd2`, each with 67 workflow and 77 remote tests passed. The
later gate-bypass and automatic-approval changes require their own image checks.
The native Rust library and `--tests` runs each passed 414 tests
with nine ignored; the latter also ran three binary test targets. A disposable
newly built native server accepted a plan approval and
exposed it through workflow history, delivery and the browser; its subsequent
coding stage returned a repository-readiness error because the fixture had no
repository. That verifies recording after a downstream failure, not a completed
workflow. The same disposable native fixture rejected a test-review gate through
MCP and verified the rejected record in browser history; its downstream coding
also failed readiness because no repository was attached. No running deployment
contains this change yet.

### Clean-image validation and storage preflight for 81c00c3

Both hosted branch test jobs and the clean ARM64 and AMD64 image jobs passed
at application revision `81c00c3`. Each image passed 67 workflow and 77 remote
browser/MCP tests (two remote cases skipped), including the Work draft scenario,
and the PDF renderer outage failed closed. The ARM64 archive checksum is
`f9bd7d3f931b0104c66167ac06c1fcf5ad4ac723a491a9a788669cf8eda6f31e`;
the archive, 24 blobs, 11 layers, revision and platform were verified locally.
Docker loaded it as manifest ID
`sha256:a595cce46823442f253a46330f48153b96591eff1d8f4fd1d702bcd5740abfd5`.
Loading left only 4,367,472 KiB free on the daemon filesystem, below the 5 GiB
operating margin, so the unused import was removed. Free space returned to
6,767,076 KiB and the validated archive was retained; the running `4474a91`
image and named rollback images were not replaced. More space is needed before
loading and validating this candidate for worktree deployment. The hosted
checks do not establish native-window, physical audio, full parity, integration
or staging acceptance.

### Work-item save preserves newer edits

The browser Work editor now keeps fields changed while a save is in flight,
and updates its expected snapshot from the saved server response so those
newer edits can be saved separately. A response from an earlier editor session
does not close a newly opened session. The targeted host-Chrome test held a
real server response, entered newer text, saved it in a second request and
also checked concurrent MCP conflict handling. It ran with the modified HTML
served from source against a disposable current-image server; it does not yet
verify a newly built or deployed image. Other work-editor navigation and draft
lifecycle paths still require audit.

Reopening the editor for the same work item now focuses the existing form
instead of resetting it; the source-HTML fixture checked draft retention.
The Work list and Product Book work-item shortcut now ask before discarding a
changed work edit; selecting the already-edited item retains the form. The Work
product selector also asks, and browser unload includes dirty work edits. A
host-Chrome fixture with source HTML verified accepting and rejecting the Work
list prompt, preserving the draft when reselecting the same item, and rejecting
a Work product switch. When a filter or refresh excludes the selected item,
an unsaved edit remains selected outside the list with a warning; a filtered
fixture checked that behavior. A synthetic beforeunload event was canceled for
the dirty draft. Creating another work item retains an open dirty edit instead
of changing selection; a source-HTML browser fixture checked creation and the
retained draft. Explicit product changes from Products, Portfolio and Planner
now use the work-draft confirmation; creating a product retains a dirty Work
edit and its current product. The source-HTML fixture rejected changes in
Products and Planner, verified creation and retention, and accepted Work and
Planner product switches after confirming draft discard. If the selected
product disappears from the returned list, a dirty Work edit now stays bound
to that product, with an unavailable-product option and a warning rather than
automatic fallback. A source-HTML browser fixture simulated the missing list
entry and verified draft and selection retention; archiving the fixture product
did not remove it from the server's product list, so it did not exercise this
case. A source-HTML preview fixture verified both rejecting the work-item
shortcut while retaining the draft and accepting it while closing the editor.
Portfolio, accepted product changes from other views, and physical unload
interaction still need direct lifecycle checks. This follow-up has not
yet been built into the running image.

The full source-HTML remote fixture passed 77 cases with two intentionally
skipped, and the workflow fixture passed 67 cases. Host browser layout checked
13 sections at phone and desktop widths. The updated source also passed a real
Model Host streaming-chat sample and synthetic Piper-to-Whisper browser capture
with zero word errors in the nine-word fixture. These checks used the existing
deployed backend and source-served HTML, not a newly built image; they do not
establish physical audio, native-window or complete parity.

### Current-image large Product Book acceptance

On 2026-12-04 the worktree image for application revision `4474a91` passed the
isolated `ARUVI_TEST_LARGE_BOOK=1` host-browser fixture. Browser downloads and
MCP exports covered Docs HTML, Book HTML, EPUB and PDF for 2,101 stories and a
child task; the fixture checked every story and excluded a second product's
private story. macOS PDFKit checked the contents of both generated PDFs. The
separate PDF container's isolation was checked and an outage failed closed.
The app used disposable fixture data, not the persistent worktree database.
The first attempt did not start a browser because Playwright's bundled browser
was absent; the passing run selected the installed Chrome with
`ARUVI_CHROME_PATH`. Native-window and reader acceptance remain open.

### Clean-image test correction

The `f389b73` clean ARM64 and AMD64 images both built, but their remote browser
fixtures each failed two tests: a held request was unregistered before its route
handler completed, and the hierarchy test did not accept the new discard-draft
confirmation. The test fixture now waits for the handler and explicitly accepts
the confirmation. Both affected scenarios passed against an isolated current
native server; a new clean-image run is required before deployment. The two
hosted test workflows for `f389b73` passed, as did 85 mocked-desktop browser
tests locally. These results do not establish staging or native-window parity.

### Product Book chapter actions (in validation)

Docs and Book browser previews now add product-scoped chapter buttons to open
the guarded hierarchy editor, scoped Work view or a Planner improvement request.
The parent adds them to a same-origin sandbox without script permission; a
restrictive content policy blocks external resources. `bash scripts/test
native-book-preview` checks both HTML formats, action routing, failed tree reads,
stale product changes and attempts to run scripts and load external resources.
Work-item cards now carry escaped record IDs in the exported HTML and offer an
Open work item action; the browser fetches the item and checks its product before
selecting it. Preview controls also open product editing and prepare product,
child-section, story and work-item Planner actions; work-item improvement uses
the current fetched item and verifies its product. The fixture covers both
formats and rejects an injected foreign product item for both work actions.
Existing Planner draft and late-response fixtures also passed with the refactored
action handler. Native Product Book and Docs tests passed, as did the desktop
2,102-item renderer comparison for Docs, Book, EPUB and PDF. The browser test
uses current HTML with an isolated native server. Inline edit forms, broader
native-window comparison, clean-image and deployed checks remain open.

The chapter edit shortcut now asks before replacing a changed product-tree form
and abandons its pending refresh if the form changes again or the preview is
closed. The native browser fixture checked cancellation, edits during the refresh
and closure during the refresh. Product selection, explicit product refresh,
creation and browser reload now also guard changed tree forms; the fixture
checks cancellation and edits made during refresh or creation. Hierarchy form
saves, creation and reorder retain other changed tree forms rather than
refreshing them away. Deleting a node or resetting a plan asks before discarding
tree drafts, and a new edit during either request prevents automatic refresh.
`bash scripts/test native-hierarchy-drafts` checks an in-flight edit during save,
a product save with a tree draft, delete cancellation, creation and reorder.
Reference forms now preserve edits made while a save is pending and clear their
draft state after an unchanged successful save. Product, Work and Planner scope
changes and reloads guard those drafts; the same native browser fixture checks
cancelled and confirmed changes. Other product mutations still need audit.

### Agents grouped by team (in validation)

The browser Agents section now groups agents under expandable teams, lists
unassigned agents, and navigates to the corresponding agent or team editor.
`bash scripts/test native-agent-teams` checks these paths with current HTML,
an isolated native server and fixture records. The three roster reads are not
an atomic snapshot. Clean-image, deployed, and native-window checks are pending.

### Independent browser Chat model (in validation)

Browser Chat can now choose an enabled registered provider/model independently
of the shared Connection fields, or explicitly keep using the Connection model.
The selection lasts for the page session. Refresh excludes disabled providers,
disabled models and known voice-only selectors; a previously selected model
that becomes unavailable remains selected but cannot be sent. A failed refresh
also prevents sending the selected model until a successful refresh or an
explicit switch to Connection. The server rechecks the registered model and
provider on each request; refresh also updates the displayed choices. The
selection is not an atomic lock on provider or model configuration.

The 65-test isolated workflow fixture passed with branch HTML and the deployed
container backend, covering independent routing, disabled and re-enabled
providers, failed refresh, draft preservation and explicit Connection fallback.
With the same mixed-source setup, real 15B Model Host browser requests passed
in buffered and streaming modes even when the page's Connection values were
deliberately different. Phone and desktop layout and terminology checks passed.
Clean-image and deployed-worktree validation remain pending; these tests do not
establish live third-party provider or physical audio behavior.

### Empty conversation layout branch deployment

Both hosted test workflows and the clean ARM64 and AMD64 image jobs passed for
`4a60e3c4ce22e4c133aeb93029af1fb3484cb545`. The ARM64 archive SHA-256 is
`02054c1cd6f62bdd32d84f28fd9df7579b3e56aa96ddf6b9b7775b8b3730d28d`;
its published configuration, 24 OCI blobs, architecture, source revision and
11 imported layers were verified. The imported Docker image is
`sha256:534dd64b337c176da6b37bd1ded5697ae9d52178e25a8f72cdd980b5b8c48cfe`.
Since `279ad58`, runtime source changed only by the empty-conversation CSS;
the remaining changes were tests and documentation.

Both worktree services now run the image. Product persistence, MCP credentials
and published-origin handling, mobile authorization and PDF checks passed
across restart. In the deployed page, Chat and Voice empty conversation areas
measured zero pixels at both 390 and 1280 pixels; after a synthetic message,
they retained a scroll area of approximately 304 and 354 pixels respectively,
without document-level horizontal overflow. The preceding image's real-model
and voice checks are recorded below. The current dynamic address is
`http://127.0.0.1:55143/remote`; check worktree status after a restart.

The online SQLite backup `/private/tmp/aruvi-deploy-4a60e3c/predeploy.db`
passed `quick_check` and its SHA-256
`f397fad95c4749c6c9eb9c9a541ce528fb19c7f81f07e9c0e8393df03c2fea82` matched
the in-container copy. The preceding image is retained as
`aruvi-studio-worktree-backup:pre-4a60e3c`. Seven redundant temporary archive
copies for `861ffbe`, `beb4822`, `d617cc4`, `dbc2d64`, `dedde63`, `ed58023`
and `ff68287` were removed only after both copies' blobs, published
configurations, architectures, revisions and layer lists matched; the hosted
archives and checksum files remain in their `aruvi-verified-*` directories.
The Mac and Docker filesystems had about 6.4 GiB and 6.6 GiB free respectively.
Full parity, native-window and physical audio, integration and staging remain open.

### Incremental secret scan

Gitleaks 8.30.1 scanned the 41 commits in `2a76621..c594dbc` with secret
redaction enabled and reported no leaks. The previous scan through `2a76621`
is recorded below. This is a pattern-based scan of committed history, not a
review of uncommitted files, runtime credentials or dependency security.

### Chat and voice branch deployment

Both hosted test workflows and the clean ARM64 and AMD64 image jobs passed for
`279ad58d2dab43b8d2439cc458bafc7a272f1d9d`. Its ARM64 archive SHA-256 is
`7e47d5268545224d7af40e7b832658fd058b15712bb85236235fc1e381b42e5b`.
The published configuration, all 24 OCI blobs, architecture, source revision
and 11 imported layers were verified. The first verification script selected a
legacy compatibility metadata record lacking `rootfs`; it was corrected to
match the published configuration digest and the complete verification passed.
The imported image is
`sha256:73d028326f8bea33315957918fcea7bfb09b693e048da0ee4d0768822dcf3d1d`.
The 64-test workflow fixture passed against that exact image.

Both worktree services ran this image at that checkpoint. Product persistence, MCP credentials
and published-origin handling, mobile authorization and PDF checks passed across
restart. The browser passed buffered and streaming coding-model requests with
custom Chat settings, and synthetic Piper audio was transcribed by real local
Whisper and inserted into an existing Chat draft without sending. Phone and
desktop layout checks across 13 sections passed. The later layout deployment
above supersedes this image.

Before the switch, the online SQLite backup
`/private/tmp/aruvi-deploy-279ad58/predeploy.db` passed `quick_check`; its
SHA-256 `18f0850845cf2dc522447da877256d9950d610844523dc17a288c2c10a0ddb2a`
matched the in-container copy. At that checkpoint the preceding image was tagged
`aruvi-studio-worktree-backup:pre-279ad58`. To recover Docker headroom, the
unused `637d4e7` image and `pre-52827ad` tag were removed after confirming no
container used it and verifying the checksum, published configuration, all 24
blobs, architecture, revision and layers in the retained
`/private/tmp/aruvi-deploy-637d4e7/aruvi-branch-arm64.tar.gz`. Docker had about
8.9 GiB free afterward. Physical audio, native-window, full parity, merged Mac
integration and VPS staging remain unverified.

### Empty chat and voice layout

A 390-pixel browser inspection found that the empty Chat and Voice conversation
containers each reserved 36% of the viewport height, pushing their controls down
before any messages existed. The browser now collapses only those empty
containers; conversations with messages retain the existing scroll area. A
repeat phone-width screenshot showed the Chat settings and composer together,
and the source-HTML layout check passed at phone and desktop sizes. The
terminology check passed. Clean-image and deployed-worktree validation passed as
recorded above; the inspection used headless Chrome and is not physical-device testing.

### Product Book action parity inventory

The desktop Product Overview controls are now mapped to browser Products,
Work and Planner and to scoped MCP actions. HTML/EPUB/PDF exports, selection,
editing and Planner shortcuts have corresponding paths; browser preview remains
read-only and its editing/navigation controls are outside the rendered document.
The comparison does not establish broad visual parity, native-window behavior
or all large-product cases. See `web-parity-audit.md` for the action table.

### Work backlog and review parity inventory

A source comparison now maps the desktop backlog and workflow-review actions to
the browser Work section and MCP: list/filter, create/edit/delete, decisions,
reordering, workflow start/recovery, gates, artifacts and external CLI. It records
the browser's selection and move limits, conflict checks, separate-read views and
server-side CLI behavior. Existing fixtures provide representative evidence;
the comparison does not establish native-window, all-state or live Aruvici
acceptance. See `web-parity-audit.md` for the action-level table.

### Live cloud-provider availability recheck

On 2026-12-04, the running worktree listed three enabled OpenAI-compatible
providers, none using the standard OpenAI, Anthropic or DeepSeek API hostnames.
The current shell had no nonblank `OPENAI_API_KEY`, `ANTHROPIC_API_KEY` or
`DEEPSEEK_API_KEY`. This read-only check did not inspect credential values or
other projects' configuration. It does not establish that credentials or
providers are unavailable elsewhere; live cloud-provider validation remains
open for an authorized configured environment.

### Chat voice handoff (in validation)

Chat now has an opt-in device-speech toggle for completed replies. A failed or
cancelled stream is not spoken. The Voice section can insert a reviewed
transcript into the existing Chat draft without sending it, preserving earlier
draft text. This uses the browser's speech synthesis and existing transcription
path; it is not native OS voice selection. A simulated browser audio fixture
checks transcript handoff, draft preservation and existing automatic voice
submission; a speech-synthesis stub checks successful and incomplete streamed
replies. The first workflow run failed because its test counted six bubbles
after an incomplete response where the UI also displayed a seventh error bubble;
the assertion was corrected to check the incomplete message. The 64-test
workflow fixture then passed with branch HTML and the existing isolated
container backend. Phone and desktop layout checks and the terminology check
also passed. A separate browser check supplied branch HTML to the deployed
backend and recorded synthetic Piper audio through real local Whisper; its
nine-word transcript had zero word errors and was inserted into an existing
chat draft without sending. Clean-image and deployed-worktree checks passed as
recorded above; physical-device validation remains open.

### Workspace list parity inventory

The desktop Workspaces page was compared action by action with browser
Workspaces and `aruvi_repositories`. Registration or reuse, attachment,
listing, default selection, detachment and refresh have browser and MCP paths.
The browser's register-then-attach flow uses a Git working repository on the
server; the desktop offers a native folder picker and performs registration and
attachment together. Existing browser/MCP fixtures cover representative scope,
default and detach flows; this source comparison adds no new native-window
evidence. See `web-parity-audit.md` for the distinctions.

### Direct chat controls (in validation)

The browser Chat section now exposes a page-session system prompt, temperature
and response token limit through the existing mobile completion and streaming
APIs. Defaults preserve the previous browser behavior. Invalid sampling values
leave the draft untouched; clear removes only the chat conversation and keeps
an unsent draft. Clear is disabled during a request, and a keyboard shortcut
cannot submit a second chat request while busy. A disposable browser/server
fixture checks buffered and streamed payloads, invalid input, clearing and
subsequent history, and a separate voice fixture checks automatic transcription
still submits. The 64-test workflow fixture passed with the changed HTML supplied
to an isolated existing container backend. The frontend build, terminology check,
13-section phone/desktop layout check, and expanded Chat settings at phone width
passed. With branch HTML supplied to the deployed backend, a browser also sent
the selected prompt, temperature and token limit to the real local 15B coding
model in buffered and streaming modes; both returned code, and chat clear was
checked afterward. This is a pair of real-model samples, not a general model
quality guarantee. Clean-image and deployed-worktree validation passed as
recorded above.

### Bulk agent binding branch deployment

Both hosted test workflows and the clean ARM64 and AMD64 image jobs passed for
`52827ad30f55a8862b140950eaefcd108e481e82`. Its ARM64 archive SHA-256 is
`7aa80f1fa07ab9a3e14fc66a0eb8aae173d21fb0374d8513f3a98e0a562d8555`;
all 24 OCI blobs, architecture, source revision and 11 loaded layers were
verified. The imported image is
`sha256:09e5fde55aa9c1fbab31dcec96913b9c74732b4d248194e22ada8ce87870262c`.
The complete 63-test workflow fixture passed against this exact image using the
subsequently expanded bulk-binding test, including a successful update,
inactive-agent exclusion and a simulated partial failure.

The image ran both worktree services at that checkpoint. After restart, product persistence,
MCP authentication and published-origin checks, mobile authorization and PDF
export passed. Browser checks at 390 and 1280 pixels saw both bulk controls and
cancelled their confirmation without writes. The first browser attempt checked
model options before their asynchronous load finished; the corrected check
waited for an option. The 13-section layout check and a real local 15B coding
request with token-limit handling through Studio MCP passed. A synthetic speech
round trip also passed through MCP using the real Piper and Whisper services;
this does not exercise physical audio devices. The later deployment above
supersedes this image.

The final online database backup
`/private/tmp/aruvi-deploy-52827ad/predeploy-final.db` passed `quick_check`,
and its SHA-256 `0b33c59ef0858ac227d60efab153abd05f19cecb3a238469760a8b876033cd73`
matched the in-container copy. The later checkpoint above records removal of
its preceding image after archival. For Docker headroom, the unused
`ee560e4` image and its `pre-637d4e7` rollback tag were removed after checking
that no container used it and verifying all 24 blobs, checksum, architecture,
revision and matching layers in the retained
`/private/tmp/aruvi-deploy-ee560e4/aruvi-branch-arm64.tar.gz`. Docker had about
8.9 GiB free afterward. Native-window and physical audio, complete parity, the
merged Mac integration and VPS staging remain unverified.

### Product Book preview branch deployment

Both hosted test workflows and the clean ARM64 and AMD64 image jobs passed for
`637d4e7a38b9616c7edc52e1d0abec7ff80828e5`. Its downloaded ARM64 archive has
SHA-256 `99f9866f8c7db3158ae9934a67ed3e10bd220d0b0c4540a52cb9ed0b362e9aa9`;
all 24 OCI blobs, architecture, source revision and 11 loaded image layers
were verified. The imported Docker image is
`sha256:e4db3ca61fa1e6e6ce025763b2bab47f08293867ed2dbde5de95daa8817931f8`.
It ran the worktree app and PDF services at that checkpoint; the later
deployment above supersedes it.

Product, MCP authentication and published-origin checks, mobile authorization,
PDF export and persistence passed across a restart with the expected image ID.
The direct browser preview test passed against the running image, including the
synthetic script, image, CSS and automatic-refresh cases. Its first invocation
used the pre-restart port and failed to connect; the retry obtained the port
from Docker. The host browser layout check passed all 13 sections at phone and
desktop sizes. A real local 15B coding request and the token-limit failure
check passed through Studio MCP, and the published-origin and local HTTPS proxy
fixtures passed. The HTTPS fixture is not the VPS ingress.

Before switching, the online SQLite backup
`/private/tmp/aruvi-deploy-637d4e7/predeploy.db` passed `quick_check` and its
SHA-256 `129cc44b3284ecbdc97eb4818480c0cd52186ceef5e5ee0e3217f90ee22ef6a8`
matched the in-container copy. The later deployment above records archival and
removal of its preceding image. This deployment did not include the later
bulk-agent binding UI.
Native-window, physical audio, complete parity, integration and staging remain
unverified.

### Bulk agent model binding (in validation)

An action-by-action source comparison found that the desktop agent page can
bind groups of agents to DeepSeek while the browser had only individual binding.
The browser Models section now offers bulk binding of either enabled coding or
developer agents, or all enabled active agents, to the explicitly selected
enabled model. It confirms the target names and warns that existing bindings
will be replaced. Writes are sequential and not atomic: on failure the UI reports
how many earlier writes succeeded. MCP callers can issue the existing individual
binding action for each agent; there is no atomic MCP bulk operation. A
disposable browser/server test passed cancellation, coding-agent selection, a
simulated partial failure and a subsequent complete active-agent update. It
checked persistence and preservation of an inactive agent's earlier binding.
The 63-test workflow fixture passed against the deployed container;
the new test supplied the branch HTML to the existing container backend. The
terminology check also passed. Clean-image and deployed-worktree checks passed
as recorded above; this does not establish complete agent-management or desktop
parity.

### Web Product Book preview

The browser now previews Docs and Book HTML returned by the existing
authenticated export service in a read-only sandboxed frame. Its CSP blocks
scripts and external resources; the preview is cleared on product, format,
trim or tab changes, and in-flight requests are aborted and generation-checked
to prevent a stale product result appearing. EPUB and PDF remain downloads.
A rebuilt native-server browser/MCP fixture and a mixed-source packaged-backend
fixture passed both HTML formats, product scoping, script and external-resource
blocking using a synthetic response, delayed product switching, mobile layout
and navigation cleanup. Clean-image and deployed-worktree validation passed as
recorded above. The preview is not the desktop's interactive document editor;
edit and Planner actions remain in the browser's product tree.

An additional synthetic `meta refresh` in the preview response was blocked by
the sandbox in host Chrome. The preview browser fixture passed with branch HTML
against the deployed image's disposable backend, including the no-external-request
assertion and PDF outage check. This does not establish other browsers' behavior
or prevent a user from following a link within the frame.

### Native desktop acceptance preparation

On 2026-12-04, source `bfff783` built a current ARM64 debug desktop binary
and Tauri application bundle. A separate copy at
`/private/tmp/aruvi-native-acceptance-qt5zpjgl/AruviStudio.app` was ad-hoc
signed with the hardened runtime and audio-input entitlement; strict deep
signature verification passed, and the bundle has the microphone purpose
string. Its signed executable SHA-256 is
`f6366690f67982a5f7caee5a5152d3943882b6078f11a85fadcd645cfd0807ff`.
This is an isolated debug fixture, not a notarized release. The Mac console was
locked, so the app was not launched and native-window, microphone permission,
physical capture and speaker checks remain open. Use an isolated data directory
and database when launching it; do not attach it to worktree or production data.

### HTTPS staging ingress acceptance preparation

An opt-in, read-only `scripts/test https-ingress` probe now checks an exact
configured integration or staging HTTPS origin with normal certificate
verification, missing and invalid mobile/MCP tokens, a foreign Origin, and
authenticated mobile and MCP access. It refuses an origin outside the profile's
allowlist and disables proxy and redirect following so it does not forward the
tokens through a redirect. It also verifies discovery of the product, work-item
and model tools and exercises catalog dispatch with a generated nonexistent ID,
without reading or changing user products. Discovery responses are limited to
2 MiB. A disposable local TLS proxy connected to the actual
worktree image passed these checks; its test-only trust context accepted the
fixture certificate, while the default context rejected it. The fixture also
checked the origin allowlist and that a redirect was not followed. The first run
failed because the fixture's self-signed certificate was not trusted; the
corrected test explicitly trusts only that temporary certificate. This prepares
the acceptance gate; it does not validate the real VPS ingress, an actual staging
deployment, browser behavior, image identity or model inference.
The exact-image CI workflow now invokes this TLS fixture for both architectures.
The fixture passed locally using both the normal worktree and the explicit
disposable identity/image configuration used by CI. Hosted run `47379859499`
for `db3f43d` passed the complete clean-image suites and TLS fixture on both
ARM64 and AMD64. One hosted test workflow for that revision passed; the other
failed before running tests because its runner's package sources lacked the
required Linux development packages. Attempt 2 passed. This hosted
evidence still does not establish the actual VPS ingress.

### Browser portfolio hierarchy

Clean-image run `47377711394` for `425d78a` passed ARM64 but its AMD64
remote-browser suite timed out while filling a product-reference content field;
cleanup then reported a closed browser context and obscured that original
timeout in the summary. The retained trace identifies the field action but does
not establish the cause. The same product-reference scenario passed locally
against the packaged `6551e48` backend with current HTML supplied from source.
The later `ee560e4` exact-image run passed on both architectures, and attempt 2
of the `425d78a` AMD64 job subsequently passed. The earlier failure remains a
failure and its cause is not established.

The browser strategy list now renders parent-before-child hierarchy with
individual and global expand/collapse controls, closing a desktop navigation
gap. Root and domain nodes also offer a direct add-child action that selects the
valid child type and parent without clearing the creation form's other fields.
Each node can select the product-scope view directly; its `aria-pressed` state
stays synchronized with the scope dropdown. Rebuilt native-server and
mixed-source container fixtures checked parent and child selection and
descendant product filtering. The mixed-source fixture also checked that
dropdown selection and deletion refresh the tree buttons' accessible selected
state.
Toggling preserves unsaved edit forms; expansion state survives a portfolio
refresh for existing nodes. An isolated native-server browser/MCP fixture
covered three levels, individual and global toggles, unsaved edits, refresh,
scope filtering, guarded changes and a phone viewport. The native server built
and the terminology check passed. The same browser/MCP fixture subsequently
passed against a disposable `6551e48` container backend with the new browser
page supplied from branch source; PDF isolation and outage checks passed too.
That mixed-source fixture was not an exact-image build. Clean-image and deployed
worktree validation subsequently passed as recorded below.
The add-child action passed both a rebuilt native-server browser/MCP fixture
and the mixed-source packaged-backend fixture, including creation, type and
parent selection, draft preservation and absence on leaf nodes. The first
mixed-source run failed on an ambiguous test label; scoping the selector to the
creation form resolved it. Exact-image validation subsequently passed.

### Current Mac worktree deployment

Runtime `ee560e49ce3e4773aee241012723f0954a73a2e6` passed both hosted test
workflows and clean ARM64/AMD64 image jobs, including browser, workflow and CI
fixtures. Changes since that revision affect acceptance scripts, CI and
documentation, not application image source. The ARM64 archive SHA-256 is
`e9a9be07dc7cda00cc2fd28ae06c89609830b0c49d211494a8e09874b4d85fe4`;
all 24 OCI blobs, configuration, platform and source revision were verified.
The imported image
`sha256:01583bb2e303c325952df35c1d53f8bebbf14a4b048d4a3714eff637594f2305`
has matching 11 layers and runs both app and PDF services. The current dynamic
URL is `http://127.0.0.1:55118/remote`.

Worktree acceptance passed product persistence across restart, MCP credentials
and published-origin protection, mobile authorization and PDF export. The live
portfolio browser/MCP scenario passed hierarchy, child creation, selection,
guarded edits and phone viewport checks. Published-port MCP origin, real 15B
coding and token-limit handling, synthetic Piper/Whisper speech, and layout of
13 sections at phone and desktop sizes passed. The isolated HTTPS proxy fixture
also passed against this image. The current frontend build, 143 frontend tests
and 85 mocked desktop browser tests passed. These results do not establish
native-window or physical-audio behavior, full parity or staging acceptance.

There were no workflow or CLI runs and import jobs were complete before the
switch. The online SQLite backup `/private/tmp/aruvi-deploy-ee560e4/predeploy.db`
passed immutable `quick_check` and matched its in-container copy (SHA-256
`db81b6cd5643fdde9e314ee2c5d2514ce99df275bc388d189d2164a2ae2e62e1`).
The previous image remains tagged `aruvi-studio-worktree-backup:pre-ee560e4`.
For Docker headroom, the unused `cca80c6` image's tags, including
`pre-6551e48`, were removed after confirming no container used it and verifying
the checksum, all 24 blobs, platform, revision and matching layers in
`/private/tmp/aruvi-deploy-cca80c6/aruvi-branch-arm64.tar.gz`; load that archive
to restore those tags while it remains available. Docker had about 6.6 GiB and
the Mac about 6.1 GiB free after cleanup.

### Previous Mac worktree deployment

Runtime `6551e483f419f50e90cffcc8f70d9cf3820c1227` passed both hosted test
workflows and clean ARM64/AMD64 image jobs, including their browser, workflow
and CI fixtures. Subsequent branch changes through `6a8f61d` affect tests,
acceptance scripts and documentation, not the application image source. The
ARM64 archive SHA-256 is
`31d92556b3a077fbbdf4dfe5b762b8efd87b6109f51acfebd745f321aee28445`;
all 24 OCI blobs, image configuration, platform and source revision were
verified. The imported image
`sha256:b40d8a1e4d9339000195d47a2a3fbc6ac9b6ac17241e9b6d3b1ccc3ce52032ba`
has the same 11 layers and runs both app and PDF services. The dynamic URL is
`http://127.0.0.1:55100/remote`.

Worktree acceptance passed product persistence across restart, MCP credential
and published-origin protection, mobile authorization and PDF export. The
deployed browser/MCP Unicode voice-selection fixture passed; so did published-port
MCP origin checks, synthetic Piper/Whisper speech, real 15B coding and its
token-limit check, and layout across 13 phone and desktop sections. These are
representative scenarios, not native-window, physical-audio, full parity or
staging acceptance.

There were no active workflow or CLI runs and the import jobs were complete
before switching. The online SQLite backup
`/private/tmp/aruvi-deploy-6551e48/predeploy.db` passed immutable `quick_check`
and matched the in-container copy (SHA-256
`d3817b1b9f223d5edb88a003dd8cc209e375da030a07b4ab5a29fa21a07949b5`).
The previous worktree image was tagged
`aruvi-studio-worktree-backup:pre-6551e48` at that checkpoint; its later
archival and tag removal are recorded above. The verified archive is retained at
`/private/tmp/aruvi-deploy-6551e48/aruvi-branch-arm64.tar.gz`.
To restore Docker headroom, the older unused `337358e` image's two local tags,
including `pre-cca80c6`, were removed after confirming no container used it and
verifying all 24 blobs, checksum, revision, platform and matching layers in
`/private/tmp/aruvi-deploy-337358e/aruvi-branch-arm64.tar.gz`. That archive
can restore the tags with `docker load -i` while it remains available. Two
redundant GitHub downloads for `57e0809` and `708ac89` were also removed after
both copies' blobs and checksums were verified and their revisions, platforms
and layers matched the retained `/private/tmp/aruvi-archive-*` copies. Database
backups and the immediate rollback image were retained. After cleanup, Docker
had about 6.6 GiB and the Mac about 8.1 GiB available.

### Post-restart real model checks

After the 2026-12-04 worktree restart, a synthetic Piper-to-Whisper round trip
passed through Studio MCP. The 7B coding model passed general Copilot, coding
assertions and the explicit one-token truncation check. The initial default
15B coding fixture failed an MCP call; a follow-up general-Copilot diagnostic
reported a truncated response with the previous 256-token budget. Raising the
normal-response fixture budgets to 1,024 for general Copilot and 512 for coding
allowed a subsequent 15B run to pass those same checks, including the separate
one-token truncation check. These are individual samples, not a guarantee of
model behavior; physical audio remains unverified.

### Environment acceptance authentication

On 2026-12-04, the environment acceptance script was extended to reject missing
and invalid MCP credentials and an unrelated browser Origin, and to require a
successful MCP ping through the published loopback origin. The updated script
passed against the healthy `cca80c6` worktree image, including product creation,
mobile authorization and PDF export; its fixture product was archived. This
checks the direct Compose endpoint, not the VPS ingress or a staging deployment.
A subsequent worktree `--restart` run passed the same authorization and origin
checks before and after restart, along with product persistence and PDF export.
No workflows or CLI runs were present and all four import jobs were completed
before restart. The test fixture product was archived.

### IDE action comparison

On 2026-12-04, the desktop IDE page and Copilot controls were compared
action-by-action with browser controls and the repository MCP handlers; see
`web-parity-audit.md`. The comparison identifies the desktop Finder and folder
picker as machine-specific, documents server-side path semantics and browser
tab persistence, and links existing fixture evidence. This source comparison
does not complete native-window acceptance or establish full IDE parity.
The disposable `cca80c6` image's Chrome fixture also verified that cancelling
the close and reload prompts preserves a dirty inactive file while the active
file is clean. Confirming a reload still discards in-memory tabs; other browsers
and native desktop behavior were not tested by that fixture.

### Unicode voice selection

Existing catalog selection by voice now compares Unicode lowercase mappings in
the shared backend instead of SQLite's ASCII-only `NOCASE`. Matching remains
product-scoped, exact after that mapping, and rejects ambiguity before staging.
It does not perform Unicode normalization, locale-specific case folding or
accent-insensitive matching. Rows are streamed and matching stops at two, but
the lookup can scan the selected product while holding the staging transaction.
The full Rust library suite passed 410 tests with nine ignored. A disposable
native-server browser/MCP fixture passed Unicode selection and duplicate
rejection. Clean-image and deployed browser/MCP validation subsequently passed
as recorded above; physical audio remains outstanding.

### Packaged work-item parity checks

On 2026-12-04, a disposable container fixture using the deployed `cca80c6`
image passed three Chrome browser/MCP scenarios: workflow readiness and its
Start gate, work-item workspace creation, and rejection of a concurrent default
workspace change. The PDF sidecar isolation and fail-closed outage checks also
passed. The first attempt stopped before running any tests because Playwright's
bundled Chromium was absent; the retry used the installed Chrome. The fixture
used temporary data, and does not establish physical desktop or staging parity.

### Independent client and branch checks

On 2026-12-04, the independent client pin and offline package checks passed,
including 67 packaged-client tests. The pinned client passed real discovery,
completion, streaming, JSON-object completion and token-limit handling against
the coding-validation host using `qwen25-coder-7b-q4`. A combined speech probe
against that host reported that the requested voice models were not advertised.
Against the separate native integration host, the pinned client passed discovery,
completion, streaming, token-limit handling and a synthetic `piper-ljspeech` to
`whisper-tiny-metal` round trip using `qwen-05b-comparison` for text. These
checks do not validate physical audio devices.

Gitleaks scanned the 590 commits through `2a76621` relative to `origin/main`
and reported no leaks. The merge diff whitespace check and shell syntax check
passed after removing an extra blank line from the workflow fixture setup script.

### Dependency audit refresh

On 2026-12-04, npm audit reported zero vulnerabilities for both the full and
production dependency sets. An isolated RustSec database at revision
`8dd68b7c17215d78c6e099d5b13e1443128276df` reported
`RUSTSEC-2023-0071` for RSA 0.9.10 in the Studio lockfile, plus 14
unmaintained and two unsoundness warnings. `cargo tree --all-features --target
all -i rsa` reported no selected path for the inspected graph; this is not a
blanket assurance for other consumers or future configurations. The pinned
independent model-client consumer lockfile had no findings or warnings. The
SQLx SQLite vendor-provenance check passed; audit results do not review that
local patch. Release review of the remaining warnings is still open.

For the default-feature package graphs inspected offline on 2026-12-04,
`rsa@0.9.10` had no selected path on either `aarch64-apple-darwin` or
`x86_64-unknown-linux-gnu`. The Linux graph selects `glib@0.18.5` through
GTK/Tauri; the Mac graph does not. The GLib advisory concerns specific
`VariantStrIter` methods, and this inspection does not prove whether they run.
Both graphs select `rand@0.7.3` through `phf_generator` and a build-dependency
path; the inspected Linux feature tree does not enable its `log` feature, one
of the advisory's required conditions. The graphs also select unmaintained
`chrono` directly and `pin-utils` through Hyper, among other transitive warnings.
These package graphs include build and development edges and do not prove
binary-level reachability or provide a complete security analysis. Review other
targets, feature sets and future lockfile changes separately.

### Previous Mac worktree deployment

Runtime `cca80c63ad34bff92d66b0bc08a8e9b998b18a87` passed both hosted test
workflows and clean ARM64/AMD64 image workflows, including packaged browser,
workflow and CI fixtures. The ARM64 archive SHA-256 was
`9c40731e5b3130a7f028b8b5bc3a7134f7fd9c15563c9810dd60ca9e57ae7d8c`;
all 24 blobs, platform, revision and imported layers were verified. The app and
PDF services run local image
`sha256:e1f24f1b3ad1771ccc878db88466ac3eb37a272876b636c264055cedcd2558f0`.
The dynamic URL at that checkpoint was `http://127.0.0.1:55093/remote`.

Worktree acceptance passed product creation, MCP and mobile authorization,
PDF export, restart and persistence. Six deployed browser/MCP Product Book
checks passed for Docs/Book references, nested work, locale ordering, image
EPUB/PDF export and Unicode excerpts. The first attempt used the port from before
restart and failed to connect; the retry resolved the current Compose port.
Phone/desktop layout across 13 sections, published-port MCP origin checks, real
local coding and Piper/Whisper speech through MCP passed. This is not staging
acceptance.

No workflow or CLI run was active before switching. The final backup at
`/private/tmp/aruvi-deploy-cca80c6/pre-deploy-final.db` passed immutable
quick_check and checksum comparison (SHA-256
`cd144c935db907e23b6b7f88fcb5e59ba9e828c151094844d46b6c88dd838006`).
The previous image was tagged `aruvi-studio-worktree-backup:pre-cca80c6` at that
checkpoint; its later archival and tag removal are recorded above. Three redundant
downloads for `1229644`, `e43161b` and `2e59d32` were removed after verifying
their retained archives had matching checksums, platform, revision and layers;
database backups and the separately documented archives remain available.
Three additional duplicate downloads for `406bce2`, `f6fa27b` and `1245ce5`
were removed after verifying every blob and comparing them with their retained
archives. Docker had about 6.6 GiB free and the Mac filesystem about 8.9 GiB
free after scoped cleanup.

### Real coding workflow revalidation

On 2026-12-04, disposable fixtures using the deployed `337358e` image and the
real `qwen25-coder-7b-q4` Model Host model exercised a multi-file coding workflow
with a work-item workspace override and browser approval gates. In the
negative scenario, a deliberately missing file failed the test gate and the
disposable Git remote remained unchanged. In a separate successful scenario,
the model produced both requested files, independent generated-code assertions
passed, browser plan and test approvals completed, and the work-item override
received the result while the product default workspace remained untouched.
The model initially claimed no changes were needed; the tool loop rejected that
response and the model then wrote the files. These are two model samples, not a
guarantee of general model correctness or external Git delivery. Both fixtures
were disposable and used the host's management-capable credential.

### Model/provider parity recheck

The model-screen actions were compared across desktop source, browser controls
and MCP. A disposable fixture using the currently deployed `337358e` worktree
image and the real local Model Host discovered and registered a 7B coding
model from the packaged browser quick start, verified provider/model listings
through MCP, completed coding chat, stopped a stream after partial output and
completed a subsequent chat. The fixture used a management-capable credential;
the inference-only host candidate is not deployed. Native-window interaction,
physical audio and live OpenAI, Anthropic and DeepSeek calls remain unverified;
those cloud providers are not configured in this worktree. The detailed action
comparison is in `web-parity-audit.md`.

### Native Product Book work planning (in progress)

Work-item sorting and parent planning now return a native Rust plan to Docs,
Book and chapter assembly instead of serializing and parsing an intermediate
JSON string. The planner retains its previous serialized-size bound using a
counting writer, and its sort/parent logic is isolated from the value container
for the remaining migration. QuickJS still supplies the input values. Focused
tests cover the exact size boundary, native parent ordering, a 10,000-item tree
and comparisons against desktop. The 2,102-item desktop export fixture matched,
and the full Rust suite passed 409 tests with nine ignored. Clean-image
validation and worktree deployment passed as recorded above.

### Direct Product Book assembly (in progress)

Production Docs and Book requests now call the Rust assembly services directly
instead of executing the bundled desktop renderer to prepare their arguments.
Trim preset metadata is generated from the desktop oracle and checked for drift;
the desktop renderer is compiled only for differential tests. QuickJS remains
the bounded value container used by the assembly code, so removing it remains
future work; the production path no longer evaluates JavaScript. Rust now formats the generation timestamp; fixed timestamps matched
QuickJS in UTC and New York, including daylight-saving boundaries. All nine
mode/trim combinations, randomized comparisons and the 2,102-item desktop
export fixture passed; the production server binary built without the bundled
renderer. Five native-server browser/MCP scenarios covered scoped links,
nested chapters, locale ordering, Unicode excerpts and EPUB/PDF image export.
The frontend build and 143 frontend tests passed, as did 407 Rust tests with
nine ignored. A terminology check initially rejected a code comment; corrected
wording passed. Clean-container validation and worktree deployment passed as
recorded above.

### Live service recheck

On 2026-12-04, no Aruvici-named process or container was running on the Mac.
The clean local Aruvici protocol worktree remained at `33e5a08`, four commits
ahead of current `origin/main`; the inference-scope Model Host worktree remained
at `ffb4cfb`, two commits ahead of its current `origin/main`. These are local
read-only observations: they do not establish whether either candidate is deployed
elsewhere, and neither service nor working tree was modified. The previously recorded
disposable protocol fixture is still the available Aruvici integration evidence.

### Product Book stylesheet migration (in progress)

Book web, print and EPUB styles are assembled in Rust from checked-in templates
generated from the desktop style oracle. The generator preserves trim-value
slots and the frontend test checks that its templates stay synchronized. The
native Book assembly no longer receives a completed stylesheet from the embedded
JavaScript. All nine mode/trim combinations match desktop output in a focused
test; the frontend build and 143 frontend tests passed. Request adaptation has
since moved to Rust as recorded above; the desktop comparison oracle still uses
QuickJS. The 2,102-item desktop export fixture matched and the full Rust suite
passed 406 tests with nine ignored. Clean-image validation and worktree
deployment passed as recorded above.

### Product Docs stylesheet migration (in progress)

Product Docs now reads its shared stylesheet directly in the Rust assembly
service from a resource also used by the desktop comparison renderer. The
embedded JavaScript no longer supplies Docs styles to that service. The clean
frontend build and 143 frontend tests passed; a 2,102-work-item desktop export
fixture matched backend output, and randomized Docs/Book comparisons and the
Docs output-limit/style test passed. Book styles have since moved to Rust as
recorded above; request adaptation and timestamp formatting have since moved to
Rust, and the desktop source remains a
comparison oracle. A fresh isolated native app process started, but computer
control returned `cgWindowNotFound`; its temporary data was removed and native
window and physical-audio acceptance remain open. The full Rust suite passed
405 tests with nine ignored. Clean-image validation and worktree deployment
passed as recorded above.

### Previous Mac worktree deployment

Runtime `337358ea3e52b6dfa8a9de13852316ae18973345` passed both hosted test
workflows and clean ARM64/AMD64 image workflows, including packaged workflow,
remote browser and CI fixtures. Its ARM64 archive SHA-256 was
`62cf898cebb9da233f7ad651d1116294af740ba509994fee47d2b3a955f5ff2b`;
all 24 blob digests, platform, revision and imported layers were verified.
The app and PDF services run local image
`sha256:ee3247f7119928e290183d0fd539fa0879dcdf34764536e7ca1e11bd7c573d6d`.
The dynamic loopback URL is `http://127.0.0.1:55087/remote`.

Worktree acceptance passed product creation, MCP and mobile authorization,
PDF export, restart and persistence. Phone/desktop layout across 13 sections,
published-port MCP origin protection, a real local coding request and
Piper/Whisper speech through MCP passed. This is not staging acceptance.
There were no active workflow or CLI runs before switching. The backup at
`/private/tmp/aruvi-deploy-337358e/pre-deploy.db` passed immutable quick_check
and checksum comparison (SHA-256
`b643cb2bed40c27ac2fad4165193ccfc32568b200429e24d6078655c3f8a38a8`).
The previous `7663927` image is retained at
`/private/tmp/aruvi-deploy-7663927/aruvi-branch-arm64.tar.gz` (SHA-256
`23fe02b3ff8506aca20c8f976805400960bbdba83e76c19f59ae725f6f1e97c7`).
All 24 blobs, revision, platform and layers were verified before its unused
Docker tags were removed. Restore it with `docker load --input` and retag
`aruvi-studio-worktree-backup:pre-337358e` while the artifact exists. Docker
had approximately 4.3 GiB free after that switch.

### Work-item creation transaction

Direct work-item creation now resolves parent, hierarchy scope and sibling
ordering under the same SQLite write reservation as the insert. This shared
path is used by desktop, browser and MCP; Planner already creates inside its
own transaction. Previously, independent reads could observe an older parent
or assign the same sibling order during concurrent creation. Tests using
concurrent database connections cover a parent scope change and 16 sibling
inserts. A browser API test also exercises a concurrent parent move. The caller
does not provide a parent snapshot, so a change made before the reservation is
acquired is inherited rather than reported as a stale edit. The complete Rust
suite passed 405 tests with nine ignored. Packaged-image validation and
worktree deployment passed as recorded above.

### Previous Mac worktree deployment

Runtime `7663927deeb42abb1f5b58bdd33510b373044baa` passed both hosted test
workflows and clean ARM64/AMD64 image workflows including packaged browser,
workflow and CI fixtures. Its ARM64 archive SHA-256 was
`23fe02b3ff8506aca20c8f976805400960bbdba83e76c19f59ae725f6f1e97c7`;
all 24 blob digests, platform, revision and imported layers were verified.
The app and PDF services run local image
`sha256:b422b5821e53570e680de75c90c0892f7195003f67d0f86f511ae916108b9891`;
the dynamic loopback URL is `http://127.0.0.1:55085/remote`.

Worktree acceptance passed product, MCP, mobile authentication, PDF, restart
and persistence checks; phone/desktop layout and published-port MCP origin
checks passed. The first real coding fixture failed with an MCP error whose
details the fixture does not expose. A separate direct model request and a
full fixture retry passed, as did a real Piper/Whisper round trip through MCP;
the initial failure's cause remains unknown. This is not staging acceptance.

No workflows or CLI runs were active before switching. The SQLite backup at
`/private/tmp/aruvi-deploy-7663927/pre-deploy.db` passed immutable quick_check
and checksum comparison (SHA-256
`2b6310e2aebcd0fa472bf7e60ba3cf580b21fc8fdb1d0be7afa574ffa54bcc96`).
The previous `e43161b` image was archived to
`/private/tmp/aruvi-archive-e43161b/image.tar.gz` (SHA-256
`9043d676d1e02536b4c3cb925e6dc727d35e6730008d7412d37cde398c87813f`).
Its 13 blobs, manifest, tags, platform, revision and layers were verified
before removing the unused Docker tags; restore with `docker load --input
/private/tmp/aruvi-archive-e43161b/image.tar.gz` while the archive exists.

### Workflow workspace recursion guard

Agent workflows copy the registered repository into a private per-run workspace.
If the configured workspace root resolves inside the source repository, copying
would otherwise include its own output recursively. Workspace creation now
resolves both paths and rejects that configuration before creating the per-run
directory. A focused Rust test covers a nested root, a symlinked root and
preservation of the source; the other workspace delivery tests passed as well.
Creating the configured workspace root may leave an empty directory before the
check. As elsewhere in this copy implementation, unrelated processes changing
filesystem links concurrently are not coordinated. The full Rust suite passed
403 tests with nine ignored. Packaged-image validation and worktree deployment
passed as recorded above.

### Previous Mac worktree deployment

Runtime `e43161b81ad08406043da3ca6d97e3c68e16b844` passed both hosted test
workflows and the clean ARM64 and AMD64 image workflows, including their
packaged workflow, remote browser and CI fixtures. The ARM64 archive SHA-256
was `b665baa48cf4ade4040d23afe6fe56da13dba4ab5e3c322181d59a01635cb957`;
all 24 blob digests, revision, platform and imported layers were verified.
Both worktree services are healthy on local image
`sha256:12c3b88f93ab87e286fd74236044a2bddead12cb71496e3f841d6291769f9680`.
The current dynamic loopback URL is `http://127.0.0.1:55083/remote`.

Worktree acceptance passed product creation, MCP and mobile authentication,
PDF export, restart and persistence. Browser layout passed for 13 sections at
phone and desktop widths; same-origin MCP and rejection of missing credentials
and cross-origin requests passed. A real local coding request and token-limit
case passed through MCP, as did a real Piper/Whisper speech round trip. This is
worktree acceptance, not complete feature parity or staging acceptance.

There were no active workflow or CLI runs before switching. The pre-switch
SQLite backup at `/private/tmp/aruvi-deploy-e43161b/pre-deploy.db` passed
immutable `quick_check` and checksum comparison (SHA-256
`e3d846fa583c3baa3d8435e7d7e6ac644cd1b7d31c404229487ba06eba2495f7`).
The previous `1229644` image is archived at
`/private/tmp/aruvi-archive-1229644/image.tar.gz` (SHA-256
`d7d3a6559942d337288065d67183fa8641eae26de2cc5ad14c5248f59df70e73`).
Its manifest, both tags, 13 blob digests, platform, revision and layers were
verified before its unused Docker tags were removed. Restore with `docker load
--input /private/tmp/aruvi-archive-1229644/image.tar.gz` while the archive
exists. The switched Docker disk had approximately 4.3 GiB free; archiving
older unused images restored approximately 6.6 GiB free.

### Work-item workspace creation (in progress)

The browser Work detail can now create a Git workspace for the selected item's
product or area, attach it as the scope default and assign the item to `main`,
matching the desktop action. The shared desktop/MCP/browser creation path now
holds a database write reservation while checking active work and initializing
the folder, and commits the repository, attachment and item assignment together.
The browser supplies the item's scope, workspace fields and resolved repository
as an expected snapshot; MCP callers may supply the same optional snapshot.
Active item runs and active work inheriting the changed scope default are
rejected. A focused database test covered stale and concurrent edits, active
workflow and CLI runs, rollback after an injected database failure, and MCP
creation. A disposable native browser/MCP scenario created and verified an area
workspace. The first temporary-directory shell cleanup was rejected by the
command reviewer; the test was rerun successfully with an owned temporary
directory managed by the test process. The first stale-default browser test
exposed that work creation silently ignored explicit product-area fields; the
API now forwards explicit area and capability fields and accepts camel-case
scope/parent aliases. Shared work creation rejects a requested area that
conflicts with the selected hierarchy node. Corrected browser tests verify
actual area placement and stale-default rejection. The first-class MCP tool
also advertises the optional conflict snapshot.

Filesystem operations cannot roll back with SQLite: if initialization fails
after a folder is created, the error identifies the folder for inspection.
The database reservation spans Git/filesystem initialization, so slow storage
can delay other writes; independent filesystem writers are not coordinated.
The frontend build, 143 frontend tests, 85 desktop browser tests, terminology
check and both focused native browser tests passed. The full Rust suite passed
402 tests with nine ignored. Clean-image browser fixtures passed on both
architectures and the corrected image is deployed to the worktree as above.

The first clean ARM64 image built, but its workflow fixture expected the older
"path already exists" message when retrying an already registered workspace.
The server correctly rejected the retry with its more specific registered-path
message. The fixture now checks that message and confirms the existing default
attachment remains visible; the corrected image workflow passed on both
architectures.

### Suggested work-item steps (in progress)

Desktop's work-item execution suggestions were previously computed only in
TypeScript and absent from browser and MCP. The shared Rust readiness report
now returns the same type-specific suggestions, including the resolved
workspace name for setup work. Desktop and browser display them as guidance,
not guaranteed execution stages, and MCP receives the same list. A Rust test
covered setup, story and task variants; an authenticated database-backed test
compared HTTP and MCP. The desktop browser interaction and a disposable native
browser/MCP scenario passed. Frontend build, 143 frontend tests and 85 desktop
browser tests passed. The Rust suite passed 399 tests with nine ignored before
an empty-workspace-name edge-case adjustment; the focused type test passed
afterward. Hosted test workflows and clean ARM64/AMD64 images and their browser
fixtures passed for commit `ac33ea6`; the newer deployed image includes it.

### Previous Mac worktree deployment

Runtime `122964455465b111b1e099f00ffed99e54b04677` passed both hosted test
runs and clean ARM64/AMD64 image jobs and their browser fixtures. Its ARM64
archive SHA-256 was `20aab4b7a33a916daae5a4515fce9dc1e72685dd531ddd41ad9e050e483a1c6d`;
the revision, platform, configuration and 24 blobs were verified before import.
Hosted image identity `sha256:b69d672398a66ff57f6c9537df0c0b0c5fcab9aa2f8c01f9780277fb159ea97d`
was imported as `sha256:db4485f77c6ac01c81b8d03e80858559c5d839b3e5f948389376aa6ebbf8e444`,
with matching layers. Both worktree services are healthy on that image. The
current loopback URL is `http://127.0.0.1:55082/remote`; the port is dynamic.

The deployed worktree passed image identity, product/MCP, authorization, PDF,
restart and persistence acceptance. A live browser fixture verified readiness
HTTP/MCP equality, refresh and the Start gate; its product was archived. A
separate disposable workspace used the browser patch shortcut with the real
local `qwen25-coder-7b-q4` Model Host and received a patch containing the
unsaved function name while the editor buffer and saved file remained intact;
the fixture repository record and files were removed. MCP origin protection,
13-section phone/desktop layout, real coding assertions and token-limit handling,
Piper/Whisper speech through MCP, and continuous browser voice with synthetic
audio also passed; the nine-word transcription had zero word errors. Physical
microphone, playback and native-window validation remain open.

The previous `2e59d32` image is archived at
`/private/tmp/aruvi-archive-2e59d32/image.tar.gz` (SHA-256
`f483cc3421a464d6453c62adeaf7a50d7252da3028e54a29c635a3b6d1c6f859`).
Its manifest, tags, platform, revision and 13 blob digests were verified, and
its layers matched the local image before the unused tags were removed to
restore Docker headroom. Restore its tags with `docker load --input
/private/tmp/aruvi-archive-2e59d32/image.tar.gz` while the archive exists.
The pre-switch SQLite backup at
`/private/tmp/aruvi-deploy-1229644/pre-deploy.db` passed checksum comparison
and immutable `quick_check` (SHA-256
`4e42b12dfe7f848cd6b2fc83d9f6bd66e75d7c6ce224a273bcf149601d605aea`).
For Docker headroom, the unused older `57e0809` image was archived at
`/private/tmp/aruvi-archive-57e0809/image.tar.gz` (SHA-256
`730644b185d9adafe951a58a9f588bcfbb9111bd18d4ae0913eb42dd3412a7f0`),
its OCI manifest/configuration/layers and tags verified, and its two tags removed
only after confirming no container used it. This supersedes earlier references
to the `pre-4214a71` tag: restore that tag with `docker load --input
/private/tmp/aruvi-archive-57e0809/image.tar.gz` while the archive exists.
Docker had about 6.5 GiB free. The prior interim deployment's MCP-origin and
13-section layout checks also passed after its checkpoint was written.

This is a worktree deployment, not Mac integration or VPS staging. Full parity,
real external-provider and deployed Aruvici validation remain open; do not
merge or promote solely on this evidence.

### Interim workflow-readiness deployment

Runtime `2e59d327664ad1b4e517658ff6419bc50b2e039c` passed both hosted test
runs and clean ARM64/AMD64 image builds with their browser fixtures. The ARM64
archive SHA-256 was `fdedda6729e2a78b40ca216cf2d602cf75e1816692602789a18fd704db21e089`;
its source label, configuration and 24 image blobs were verified before import.
The hosted image identity was `sha256:b92d79245d5a2dc9070d92f26e2ae550721ef7204de6b40603d3c4ed0b6509a9`,
and Docker imported it as `sha256:0526229f706c5b4e449f70f786a416b117717fc0c23e357945a7ebf98e9e2cb2`
with matching layer identities. Both worktree containers run that image and are
healthy at `http://127.0.0.1:55080/remote` (the dynamic port can change).
The worktree acceptance check passed product creation, MCP and mobile auth,
PDF export, image identity, restart and persistence. A live headless browser
fixture confirmed readiness HTTP/MCP equality, auth, refresh and the disabled
Start gate, and its fixture product was archived. Live MCP checks also used the
real local `qwen25-coder-7b-q4` model for general Copilot, coding assertions and
token-limit handling; Piper/Whisper speech generation and transcription passed.
A headless browser sent synthetic Piper audio through real Whisper and the local
coding model, with zero word errors for the nine-word fixture. Physical audio
remains untested. The first live helper used Node fetch's `ok` property as a
function and failed after creating a product;
that exact product was found and archived, and the corrected run passed.

The previous `4214a71` runtime is retained as
`aruvi-studio-worktree-backup:pre-2e59d32`. The consistent SQLite backup at
`/private/tmp/aruvi-deploy-2e59d32/pre-deploy-retry.db` has SHA-256
`3a347d9edd010ec001bf057082b3a2331a4a57efffc8073d9162c221fb250e26`
and passed immutable `quick_check`. The first verification attempt used a
Python function unavailable on this Mac; a fresh backup passed with a compatible
hash implementation. To restore Docker headroom, one unused `d617cc4` image
was archived as `/private/tmp/aruvi-archive-d617cc4/image.tar.gz` with SHA-256
`58e3418340a41105250638b1835c9a827061078d1fe9829b7ed8e20fcb26ddb8`.
Its OCI manifest, configuration, layers and two tags were verified, and no
container used it before its two tags were removed. Restore with `docker load
--input /private/tmp/aruvi-archive-d617cc4/image.tar.gz` while that archive
exists. Docker had about 6.5 GiB free afterward.

This is an interim worktree deployment, not the latest branch runtime: the
unsaved-context Copilot and keyboard changes still require clean-image validation
and deployment. Mac integration, VPS staging, full feature parity and physical
native-window/audio acceptance remain open.

### Copilot patch proposals with unsaved context (in progress)

Browser and MCP can request a patch proposal using unsaved editor content, as
in the desktop editor. Previews still apply hunks to the saved file, and the
browser checks all patch targets for dirty open buffers before applying. A
native browser fixture with a simulated model verified the unsaved context is
sent without saving it, rejection of a hunk that matches only unsaved text,
refusal to overwrite a dirty target, and successful application to an unrelated
file while the open buffer remains intact. MCP unsaved-context generation and a
stale saved-file hash were also checked. The first fixture attempted to edit a
mixed-line-ending file and hit the existing read-only safeguard; it passed after
using an editable file. A disposable MCP fixture then used the real local
`qwen25-coder-7b-q4` Model Host to produce a valid patch proposal containing
the unsaved function name while confirming the saved file was unchanged. A
headless browser also used the real model and patch keyboard shortcut to receive
a proposal containing the unsaved function name, then verified both the editor
buffer and saved file remained intact. The MCP fixture's first run used a
noncanonical macOS temporary path and correctly failed the workspace guard; the
canonical-path retry passed. This is one model scenario; packaged-image
validation is pending. The browser's outdated instruction to
save before proposing was corrected. Ctrl/Command+Enter now submits a Copilot
question, and adding Shift requests a patch; a simulated-provider browser test
checked both shortcuts and that patch submission stays disabled without a workspace.

### Workflow readiness parity (in progress)

The previous desktop-only calculation has been replaced with a backend advisory
report shared by desktop IPC, authenticated browser HTTP and MCP. The service
reuses execution's team, stage-agent and model selection; reports a missing
workspace as a later-stage warning; and avoids applying new-run checks to an
active run. A database-backed fixture passed team specificity, team-first agent
selection, shared fallback, disabled providers, resume handling, HTTP auth and
MCP/HTTP equality. The frontend build and 143 frontend tests pass; the Rust library suite passed
398 tests with nine ignored, and the desktop browser suite passed 84 tests plus
a new readiness interaction test using installed Chrome. A disposable native
server and Chrome also passed the browser readiness, refresh, HTTP auth and MCP
comparison. Packaged browser/image checks are pending; do not treat this as staging-ready.
The report is advisory, uses separate reads and does not check network access,
credentials, filesystem access, capacity or later workflow stages. Desktop and browser now disable Start while the latest report has blockers or
cannot be loaded, and refresh the report periodically. A disposable native
server/browser test covered blockers, periodic and manual refresh, request failure,
recovery, and a delayed response after switching to another task; the
first attempt used the earlier compiled HTML and failed, and the corrected
source-HTML run passed. The freshly compiled native server then passed the same
browser/MCP scenario with its embedded HTML; the broader native remote suite
passed 50 tests with 24 fixture-dependent skips. npm audit reported zero
vulnerabilities and the SQLx vendor-provenance check passed. Approve-and-start
and other callers still rely on server validation. Clean-image and deployment
checks for this change remain pending.

### Work-item resolved workspace (branch validation)

The browser Work detail now displays the server-resolved workspace, path,
effective branch and remote-presence state, including inherited product/area
attachments and work-item overrides. The delivery API returns a reduced summary
without remote URL or auth profile. A disposable native browser/MCP test covered
inherited and overridden workspaces, concurrent stale edit rejection and return
to the inherited workspace; the first attempt failed because its fixture
directories were not Git repositories, and the corrected run passed. The
authenticated Rust delivery test and frontend build/terminology check passed.
The broader native browser/MCP suite passed 50 tests with 23 fixture-dependent
skips, and the full Rust suite passed 397 tests with nine ignored.
An additional disposable native browser/MCP scenario verified that an area
workspace takes precedence over the product workspace and that detaching it
falls back to the product; both interfaces agreed on the resolved repository.
Delivery uses separate reads rather than a single database snapshot; the display
can become stale and does not guarantee a future workflow will use that exact
workspace.

Runtime revision `4214a71d86df54bfba34b7d9cd8000baca38ace6` passed both hosted
test runs and ARM64/AMD64 image jobs. The ARM64 archive checksum, source
revision, configuration and layer digests were verified. Hosted image ID
`sha256:a7cec81d947e2dddf44caad4764c5fb95e31c1aad20ed1da036dd9c8a8591b3d`
was imported as
`sha256:4694e8eb97b1a9fdf50113aa3c696a60fe208f8b14233bd620cfc86c3ad11ba4`.
The imported image passed 71 packaged browser/MCP tests (two skipped), 62
workflow tests, one CI test, the large 2,102-item export fixture, and PDF
worker isolation/outage checks. The worktree deployment passed image identity,
restart, persistence, product, MCP, mobile authorization and PDF acceptance.
A disposable live product and repository record confirmed that the browser and
MCP agreed on the inherited workspace and that the delivery summary omitted
remote URL and auth profile; the product was archived and repository record
deleted afterward. Live MCP origin, layout, six export checks, local coding,
synthetic speech, coding UI and continuous voice passed; the voice sample had
zero word errors. Physical audio and native-window validation remain open.

The pre-switch backup at `/private/tmp/aruvi-deploy-4214a71/pre-deploy.db`
matched its source hash and passed immutable SQLite `quick_check`. The prior
image remains tagged `aruvi-studio-worktree-backup:pre-4214a71`. To keep Docker
above the free-space target, an unused older image was removed after verifying
its retained archive at `/private/tmp/aruvi-verified-b05e6a3/aruvi-branch-arm64.tar.gz`
(SHA-256 `410fab556df93cfa5d7726cf7365bd9ba61bc7619039df486d4288c0dd116ed8`)
against its image configuration and layers and confirming no container used it.
Restore with `docker load -i` and retag as `aruvi-studio-worktree-backup:pre-b015567`
if needed while the temporary archive exists.

### Real Aruvici protocol candidate revalidation

The deployed `57e0809` image subsequently passed a disposable real Rust/OCI
pipeline with Aruvici candidate `33e5a08`: Chrome cancelled a running test
before package publication, retried it, inspected the resulting artifact and
queued a distinct build. The container's authenticated relay, browser API and
OCI integrity checks passed. The fixture used a synthetic local repository;
Gitleaks 8.30.1 was checked against its release checksum. This does not prove
the deployed Aruvici service or a real product build works.

The deployed `57e0809` Studio image and a disposable native Studio server were
tested against the separate Aruvici protocol candidate `33e5a08`. MCP health,
targets, runs and browser API health passed; the Docker Studio image reached
the service through the authenticated loopback relay and rejected invalid
credentials and deployment requests. Target binding, guarded retry, artifact
integrity, browser download with changed-byte rejection, and a 512 KiB artifact
chunk through the relay passed. Worker execution was deliberately locked, so
this run did not execute a build. It used a disposable service from an unmerged
protocol branch, not a deployed Aruvici service or staging integration.

### Branch deployment at `57e0809`

Runtime revision `57e0809333a47d641dbebe53a6f08a13ecea5c8e` passed both
hosted test runs and the ARM64 and AMD64 clean-image jobs. The ARM64 archive's
checksum, source revision, image configuration, labels and all layer digests
were verified. Its hosted image ID was
`sha256:070e7aeb80e7012c3316b6960a281346cea7a40657aec6fc0336a8b302cdc393`;
the imported Docker image ID is
`sha256:69f97d17b63124df66d7bb6be224b479d555aca8c35edf311d3a3165c398f6fd`.
The imported image passed 71 packaged browser/MCP tests (two skipped), 62
workflow tests, one CI test, the large 2,102-item export fixture, and PDF
worker isolation and outage checks. The worktree deployment passed image
identity, restart, persistence, product, MCP, mobile authentication and PDF
acceptance. Six focused live Docs/Book export tests, MCP origin, layout, real
local coding, synthetic speech, coding UI and continuous browser voice passed;
the voice sample had zero word errors. Physical audio, native-window behavior,
other providers and staging remain unverified.

The pre-switch SQLite backup at `/private/tmp/aruvi-deploy-57e0809/pre-deploy.db`
matched the copied source hash and passed `quick_check` using immutable read
mode. The first host read-only integrity attempt could not open the WAL-mode
backup; no switch had occurred at that point, and a fresh backup was made and
verified before deployment. The prior running image is retained as
`aruvi-studio-worktree-backup:pre-57e0809`. An unused older image was archived
at `/private/tmp/aruvi-archive-1f26f/image.tar.gz` (SHA-256
`a4f5e17ce7cdc9f9ba8dc270eb511c4071988d2c1cd88ca00474e1d7c764d527`),
checked against its configuration and layers, and removed from Docker after
confirming no container references. Restore it with `docker load -i` while the
temporary archive exists.

### VPS staging prerequisites

On 2026-12-04 the VPS rootless Docker and Compose daemon was reachable as
`dockerapps`, its reserved Compose staging port 20280 was unused, and the
existing native staging and production services returned healthy responses.
The shared environment checkout and discovery were installed for `dockerapps`
from checksum-verified revision `c92b87a06879a5cc08138a0aefc005351a68ac72`.
That local revision was three commits ahead of its configured upstream; the
VPS checkout deliberately has no tracking branch. Both existing services
remained healthy afterward. This is preparation only: no Studio candidate,
data migration or ingress change was deployed. See `headless-server.md`.
On the same day, the VPS Model Host staging container remained healthy, and
its loopback and public HTTPS health endpoints returned 200. A disposable
rootless container also reached that HTTPS health endpoint successfully. This
checks generic container egress and TLS, not the future Studio Compose network,
credentials, model availability or inference.

An opt-in Compose staging ingress is prepared in the separate infrastructure
branch `codex/aruvi-compose-staging` at `aacd938` and draft
[infrastructure PR #1](https://github.com/vivasaayi/infra/pull/1). It retains the native
staging and production routes by default, rejects selecting production with the
Compose option, and routes staging UI, assets, authenticated mobile API and
MCP to the loopback Compose port only when explicitly selected. The product's
exact external MCP origin must be configured separately. Infrastructure syntax,
lint and three template tests passed. Nginx validated default staging,
candidate staging and production configurations; an isolated TLS proxy test
checked routing, Host/Origin forwarding and request-size limits against a mock
upstream. The first syntax-test harness failed to import its helper; the
corrected run passed. The same rendered Nginx candidate was subsequently
tested over TLS against an isolated container of the actual `57e0809` Studio
image. Headless Chrome verified authenticated MCP and mobile requests, 401
responses without their tokens, a static asset and a 403 for a foreign browser
origin. The local fixture used a synthetic hostname and certificate; it does
not establish the actual VPS ingress. A repeatable disposable-container script
in the infra branch passed against the same image, also rejecting invalid
tokens, mismatched Host/Origin and null Origin. The infra branch is not merged or
applied; a host `--check --diff` and live checks remain required after a
candidate is ready.

### Model-client packaging and yanked dependency

The offline shared-client package check initially failed because the local
cache only had yanked `pin-project-lite` versions. The registry's 0.2.19 was
then cached and the packaged client passed 67 tests. The committed Studio and
independent-consumer lockfiles now select 0.2.19 instead of yanked 0.2.17;
upstream describes a macro soundness fix in its
[changelog](https://github.com/taiki-e/pin-project-lite/blob/main/CHANGELOG.md).
The independent pinned consumer passed 32 tests and its source/pin checks.
Cargo-audit 0.23.0 using refreshed RustSec commit
`5cbfe494a310f0527586e8caed26224659dc12c5` (2026-12-04) reported zero
vulnerabilities or warnings for the consumer lockfile and one RSA advisory,
14 unmaintained and two unsound warnings for Studio. `cargo tree --target all
-i rsa` selected no RSA dependency; the lockfile advisory is not proof of a
reachable vulnerability. The scan does not review the local SQLx patch.
The full Rust suite passed 397 tests with nine ignored; a freshly built native
server passed 50 browser/MCP tests with 23 fixture-dependent skips. It also discovered the real local
`qwen25-coder-7b-q4` model, completed coding and general Copilot requests via
MCP and browser, and generated and transcribed synthetic speech using the
real Piper and Whisper services. This is limited scenario coverage; it does not
verify physical audio or model quality. Clean-image and deployment checks for
the lockfile update remain pending.

### Docs export visual layout (branch validation in progress)

A visual check of synthetic Docs exports at 390 px and 1440 px found an
oversized phone sidebar, horizontal overflow for long unbroken text, and
low-contrast unsafe-reference text. The shared desktop/backend Docs styles now
size the mobile sidebar to its contents, wrap long content at both widths, and
show unsafe URLs as readable non-links. The authenticated browser/MCP fixture
reproduced each issue on the preceding build, then passed after the fix,
including sidebar toggling and URL safety. The frontend build, eight focused
frontend tests and the 2,102-item desktop export fixture passed. Visual
inspection used synthetic data in headless Chrome; hosted images and branch
deployment remain pending.

### Native Docs assembly (validation in progress)

Docs data preparation and outer page assembly now run in Rust: work ordering
and direct ownership, metrics, hierarchy counts, reference scoping, contents,
and native chapter rendering. The embedded layer still supplies styles and a
formatted timestamp, and the desktop implementation remains the comparison
oracle. The static shell is extracted from that source; CI checks its contents
and requires review if the source's interpolated expressions change. The 270
generated full Docs cases and the 2,102-item desktop fixture matched. The
frontend build, terminology check and 146 frontend tests passed. The Rust suite
passed 397 tests (nine ignored), the mocked desktop browser suite passed 84,
and the native browser/MCP suite passed 50 with 23 fixture-dependent skips.
Hosted-image and deployment checks are pending. As with
Book, native deadlines are cooperative and native allocations and QuickJS
copies are outside the JavaScript heap limit.

### Native Docs contents navigation (branch validation in progress)

Docs hierarchy traversal and contents numbering now use the bounded, iterative
Rust contents builder. Docs retains the desktop's node-type and node-ID rules,
which differ from Book's capability identifiers. The remaining Docs assembly
still runs in the embedded renderer. Native and desktop contents matched 2,000
generated hierarchy/work-presence combinations; 270 full Docs variants also
matched the embedded oracle. Output bounds and deadline rejection were checked.
The full Rust suite passed 395 tests (nine ignored), and the additional generated
hierarchy test passed separately. The frontend build and overview tests passed.
A newly built native server passed the broad browser/MCP suite (50 passed,
23 fixture-dependent skips), as well as two focused Docs/Book export checks.
A 2,102-item desktop export fixture matched all four variants after
Playwright was configured to use installed Chrome without video; the first two
attempts could not launch because the bundled browser and video encoder were
absent. Hosted image checks and branch deployment are pending for this change.

### Voice smoke-test recognition tolerance

The real Model Host browser voice smoke test now compares the complete known
synthetic sentence by word edit distance and reports its error count. It allows
one word error out of nine, so a missing sentence or two matching keywords alone
cannot pass. Manual and continuous browser checks both passed with zero errors
using Piper and Whisper; continuous mode also reached the local coding model.
This is a smoke-test threshold, not a speech accuracy benchmark, and does not
validate physical microphones. Comparison cases run with
`node --test scripts/voice-transcript-check.test.mjs`.

### Native Product Book assembly (branch validation)

Book data preparation and outer HTML assembly now run in Rust, including work
ordering and direct ownership, metrics, reference scoping, contents and index
construction, and calls to the native front matter, chapter and back matter
renderers. The embedded layer still generates styles, formats timestamps and
adapts the request/result; Docs assembly still uses the embedded renderer.
The original embedded orchestration remains a comparison oracle. A synthetic
fixture covered 270 combinations of empty and populated areas, work ownership,
status, reference scope, locale, trim and render mode; optional sections and
output/deadline limits were checked separately. The 2,102-item desktop fixture
matched all four variants. The frontend build, terminology check and 146 tests
passed, as did 84 mocked desktop tests, 50 native web/MCP tests (23 skipped),
and the native 310-page PDF fixture. The full Rust suite passed 394 tests
(nine ignored). Runtime revision `b015567c2feec66c369351bb309c600c0aeffe10`
passed hosted tests and ARM64/AMD64 image builds. The verified ARM64 image
(`sha256:8d21d4c324ffee2baf851be7714b84348cba7234df554e541dfeed89fbff0c5d`;
imported image ID `sha256:41c5bb8e946023c8d2425afa6e2367ce60692062ecc1633c758dd4d4e5ec0246`)
passed 71 packaged remote tests (two skipped), 62 workflow tests, one CI test,
the large 2,102-item export fixture, and PDF worker isolation and outage checks.
The worktree deployment passed restart, persistence, product, MCP, mobile
authorization and PDF acceptance, plus five focused live Book tests, MCP origin,
layout, real local coding, synthetic speech and coding UI checks. Continuous
browser voice passed on repeat using synthetic Piper audio, real Whisper and a
local coding model; its first run transcribed “dog” as “doll” and failed the
exact-word assertion. This does not validate physical audio.

The pre-deployment database backup passed SQLite `quick_check` and is at
`/private/tmp/aruvi-deploy-b015567/pre-deploy.db`; the previous image is tagged
`aruvi-studio-worktree-backup:pre-b015567`. An older image was archived at
`/private/tmp/aruvi-archive-34f13eb/image.tar.gz` (SHA-256
`dece6bf0d093ec458b4341e27e986e09b9aac5459c640120705b775211838823`)
and can be restored with `docker load -i` while the temporary archive exists.
Native output limits and
deadlines are cooperative; sorting, serialization and individual native
operations cannot be preempted, and native allocations plus QuickJS copies are
outside a strict shared memory cap. Native-window and physical audio validation
remain open.

### Native Product Docs chapters (branch validation)

Product-area and nested capability/feature sections of Docs HTML now render in
Rust, including legacy note and reference presentation, scoped delivery trees
and descendant metrics. The implementation builds scope indices and metric
totals iteratively and retains the desktop source as its oracle. Differential
tests compared 900 generated cases in English, Swedish and Turkish, including
missing and empty capability IDs, cross-area scope, nested delivery, markup,
control characters and split-surrogate excerpts. A synthetic 1,000-level
hierarchy exercised the callback, not end-to-end JSON parsing or real database
depth. The 2,102-item desktop fixture matched all four export variants. The
frontend build, terminology check and 146 frontend tests passed; 392 Rust tests
(nine ignored), 84 mocked desktop tests and 50 native web/MCP tests (23 skipped)
passed. The native web suite was repeated after its first worker stayed idle
after emitting all results; closing that disposable server led to a 50-pass,
23-skip result after 6.2 minutes, and the independent repeat exited normally
in 45.5 seconds. A focused nested Docs/Book MCP/browser test and a native
310-page PDF fixture passed. Native deadlines are cooperative; sorting,
serialization and individual native operations cannot be preempted, and native
allocations and QuickJS copies are outside a strict shared memory cap.

Runtime revision `b05e6a3b6b4096841764f5bfda66dfb13cf002cf` passed both
hosted test runs and clean ARM64 and AMD64 image jobs. The ARM64 archive
checksum, revision, identity, imported configuration and layers were verified.
Imported image
`sha256:de0242fda28e7528552883d136e33fe97033610cdbdc77e1ea0a1556fe40a43e`
(hosted ID `sha256:748eabdadc74c29b23a2085f87156c7c9438c264c1f35dfb5b42099241f5f4ff`)
passed 71 packaged web/MCP tests (two skipped), 62 workflow tests, one CI test,
the 2,102-item browser/MCP export fixture and PDF worker isolation/outage
checks. The branch deployment passed restart and persistence, authenticated
MCP/mobile, PDF, published-port origin, 13-section mobile/desktop layout,
five focused Book/Docs tests, real local coding via MCP and streaming browser
chat, and synthetic Piper/Whisper MCP and continuous browser voice checks. The
checked backup is `/private/tmp/aruvi-deploy-b05e6a3/pre-deploy.db`; rollback
image is `aruvi-studio-worktree-backup:pre-b05e6a3`. To recover Docker space,
the unused older image was verified and archived at
`/private/tmp/aruvi-archive-ff68287/image.tar.gz` (SHA-256
`c56891e2c0e4cd1b95016dad462eeceff86df14853ddc0f918a82cfffde364f7`);
`docker load -i` restores it while that temporary archive exists. Outer Book
and Docs assembly remains in QuickJS; native-window and physical audio
validation remain open.

### Native Product Book chapters (branch validation)

Product-area and nested capability/feature chapter HTML now renders in Rust,
including scoped references, delivery trees, chapter metrics and note blocks.
The chapter traversal is iterative, and work and reference scope indices are
built once per product area. The embedded outer Book assembler still calls this
backend renderer; the original desktop chapter implementation remains the
comparison oracle. Differential tests covered 900 generated cases in English,
Swedish and Turkish, including nested nodes, scoped and unrelated references,
work-item parents, statuses, rich text and empty sections. A synthetic
1,000-level hierarchy tested the chapter callback itself, not end-to-end JSON
parsing or real database depth. The 2,102-item desktop fixture matched all four
render variants. The frontend build, terminology check and 146 frontend
tests passed, along with 84 mocked desktop browser tests, 49 native web/MCP
tests (23 skipped), and a native PDF fixture containing 2,101 stories and a
child task across 310 pages. The full Rust suite passed 389 tests (nine ignored); it was started before the
separate depth test was added, which passed in the focused chapter suite. Native
callbacks use cooperative deadlines; serialization, sorting and individual
native operations are not preemptible, and native allocations and QuickJS
copies are outside a strict shared memory cap.

Runtime revision `1f26f2fb379409b2fe589363511dbdb5c97cfc60` passed both
hosted test runs and clean ARM64 and AMD64 image jobs. The ARM64 archive
checksum, revision, identity, imported configuration and layers were verified.
Imported image
`sha256:8180eacd00645ca95efe70ebf9cf4a656da642a744e97e70104f9f433996b276`
(hosted ID `sha256:1049c57e314701581d5836b517d5392b4cd57bc45fec9ce10629fefd71915f38`)
passed 70 packaged web/MCP tests (two skipped), 62 workflow tests, one CI test,
the 2,102-item browser/MCP export fixture and PDF worker isolation/outage
checks. The branch deployment passed restart and persistence, authenticated
MCP/mobile, PDF, published-port origin, 13-section mobile/desktop layout,
four focused Book tests, real local coding via MCP and streaming browser chat,
and synthetic Piper/Whisper MCP and continuous browser voice checks. A new
nested-chapter test passed separately on the running branch and isolated
packaged image, creating an area, capability, feature, story, task and unsafe
reference and checking web, print, EPUB and browser HTML outputs. The checked
backup is `/private/tmp/aruvi-deploy-1f26f2f/pre-deploy.db`; rollback image is
`aruvi-studio-worktree-backup:pre-1f26f2f`. To recover Docker space, the unused
older image was verified and archived at
`/private/tmp/aruvi-archive-ed58023/image.tar.gz` (SHA-256
`f4481a654c4464a3c1347b5870fa9f3496a9f10a250d289247fa88acd69df7f7`);
`docker load -i` restores it while that temporary archive exists. Outer Book
assembly and parts of Docs remain in QuickJS; native-window and physical audio
validation remain open.

### Native Product Book delivery tree planning (branch validation)

Product Book delivery-tree sorting and parent planning now run in Rust; the
embedded renderer attaches the original objects to the returned flat plan.
The planner uses the same backend ICU locale, preserves stable order and treats
parents outside a scope as roots. Duplicate IDs and non-finite sort values fail
explicitly. The original desktop algorithm remains the comparison oracle.
Differential tests covered 3,000 generated cases across English, Swedish and
Turkish, including missing parents and unreachable cycles. A 10,000-level
synthetic chain verified the planner itself is iterative. The 2,102-item desktop
fixture matched all four export variants. The frontend build, terminology
check and 146 frontend tests passed, along with 84 mocked desktop browser
tests and 49 native web/MCP tests (23 skipped). After a deadline-handling
adjustment, the final full Rust suite passed 388 tests (nine ignored), and the
310-page native PDF fixture retained all 2,101 stories and its child task.
The sort and an individual ICU comparison cannot be interrupted, and native
allocations plus QuickJS copies are outside a strict shared memory cap.

Runtime revision `d617cc459a327aae18645588049edbababeb1c98` passed both
hosted test runs and clean ARM64 and AMD64 image jobs. The ARM64 archive
checksum, revision, identity, imported configuration and layers were verified.
Imported image
`sha256:90bea2a4aa9c6e0713bdb98e1535263f51cd9e0328d02a123b46ee7e155f8e34`
(hosted ID `sha256:dccd22eacc557ef45b190d7e19c700b21abaa636c225a20bfcecbb4b38f44427`)
passed 70 packaged web/MCP tests (two skipped), 62 workflow tests, one CI test,
the 2,102-item browser/MCP export fixture and PDF worker isolation/outage
checks. The branch deployment passed restart and persistence, authenticated
MCP/mobile, PDF, published-port origin, 13-section mobile/desktop layout,
four focused Book tests, real local coding via MCP and streaming browser chat,
and synthetic Piper/Whisper MCP and continuous browser voice checks. The
checked backup is `/private/tmp/aruvi-deploy-d617cc4/pre-deploy.db`; rollback
image is `aruvi-studio-worktree-backup:pre-d617cc4`. To recover Docker space,
the unused older image was verified and archived at
`/private/tmp/aruvi-archive-dedde63/image.tar.gz` (SHA-256
`5ca77fa6f800bdf9093fc39f3425f1dd660eeb40bc506af3f7ce02e780ddf5db`);
`docker load -i` restores it while that temporary archive exists. Book chapter
layout and parts of Docs layout still use QuickJS; native-window and physical
audio validation remain open.

### Native Product Book front matter (branch validation)

Book title, publishing details and contents front matter now render in Rust,
including product-reference scoping and goal rendering. The desktop source
remains the comparison oracle. Differential tests covered 300 generated cases
with empty goals, fallback text, product-scoped and unrelated references,
nested contents and all three render modes, as well as output and deadline
limits. The 2,102-item desktop fixture matched all four render variants.
The frontend build, terminology check and 146 frontend tests passed, as did
386 Rust tests (nine ignored), 84 mocked desktop browser tests and 49 native
web/MCP tests (23 skipped). A native 310-page PDF fixture retained all 2,101
stories and its child task. Native output and deadline limits are cooperative;
native allocations and QuickJS argument/result copies are outside a strict
shared memory cap.

Runtime revision `34f13eb41d2077935fe74d6dc609deb43966775a` passed both
hosted test runs and clean ARM64 and AMD64 image jobs. The ARM64 archive
checksum, source revision, identity, imported configuration and layers were
verified. Imported image
`sha256:302d42545e4db474f3381bfd3a6ae2719ba8d941bcc1b5043329df26758ba213`
(hosted ID `sha256:532b1133a4df3a7b0a92a1fea52b8e16489a16fa14fc37aa6482aede5a618769`)
passed 70 packaged web/MCP tests (two skipped), 62 workflow tests, one CI test,
the 2,102-item browser/MCP export fixture and PDF worker isolation/outage
checks. The branch deployment passed restart and persistence, authenticated
MCP/mobile, PDF, published-port origin, 13-section mobile/desktop layout,
four focused Book tests, real local coding via MCP and streaming browser chat,
and synthetic Piper/Whisper MCP and continuous browser voice checks. The
checked backup is `/private/tmp/aruvi-deploy-34f13eb/pre-deploy.db`; rollback
image is `aruvi-studio-worktree-backup:pre-34f13eb`. To recover Docker space,
the unused older image was verified and archived at
`/private/tmp/aruvi-archive-861ffbe/image.tar.gz` (SHA-256
`54256a3ae70ac855f0c0eb586c4e8babdb59419cec1aa14662428ee0db951d67`);
`docker load -i` restores it while that temporary archive exists. Book chapters
and portions of Docs layout still use QuickJS; native-window and physical-audio
validation remain open.

### Native Product Book back matter (branch validation)

The reference atlas, node index and export-notes sections of Book output now
render in Rust, reusing the native reference URI, rich-text and escaping
implementations. The desktop source remains the oracle. Differential tests
covered 300 generated cases, including empty lists, markup, malformed links,
control characters and the web, print and EPUB modes; output and deadline
limits were also checked. The 2,102-item desktop fixture matched all four
render variants. The frontend build, terminology check and 146 frontend tests
passed, as did 385 Rust tests (nine ignored), 84 mocked desktop browser tests
and 49 native web/MCP tests (23 skipped). The native output limit and deadline are cooperative; native
allocations and QuickJS argument/result copies are outside a strict shared
memory cap. Runtime revision `ff682870ad493c0601eeef38c17acfddf95505a3` passed both
hosted test runs and clean ARM64 and AMD64 builds. The ARM64 archive checksum,
source revision, identity, imported configuration and layers were verified.
The imported image `sha256:ff79a98568b33d399db59c403113876490369ced65009c53e774fc1de8cdbeb6`
(hosted ID `sha256:f6e3667e86f2a17900601a86efacae8e2b6f18fbad21f5ccd8c2a7c03d873dd8`)
passed 70 packaged web/MCP tests (two skipped), 62 workflow tests, one CI test,
the 2,102-item browser/MCP export fixture and PDF worker isolation/outage
checks. The branch deployment passed restart and persistence, authenticated
MCP/mobile, PDF, published-port origin, 13-section mobile/desktop layout,
four focused Book tests, real local coding via MCP and streaming browser chat,
and synthetic Piper/Whisper MCP and continuous browser voice checks. The
checked backup is `/private/tmp/aruvi-deploy-ff68287/pre-deploy.db`; rollback
image is `aruvi-studio-worktree-backup:pre-ff68287`. To recover Docker space,
the unused older image was verified and archived at
`/private/tmp/aruvi-archive-1245ce5/image.tar.gz` (SHA-256
`049ee8cf43c65f4ddf9deeeb037579dc48607648652cee20928c481d87860daf`);
`docker load -i` restores it while that temporary archive exists. Other Book and
Docs layout still runs in QuickJS; native-window and physical audio validation
remain open.

### Large Product Book Docker and browser validation

The previously verified ARM64 branch image was run with a disposable tmpfs
database and isolated PDF worker. Its 2,102-item, two-product fixture was
exported through both authenticated MCP and actual browser downloads in Docs
HTML, Book HTML, EPUB and PDF formats. Each HTML/EPUB contained every numbered
story and the child task and excluded the other product's work. On macOS,
PDFKit extracted every story and the child task from both the MCP PDF and the
browser download and confirmed the other product's work was absent. The PDF
worker isolation and outage checks passed. The normal packaged web/MCP suite
also passed 70 tests with two skipped, including this opt-in scale test. The
test uses synthetic data, does not assess visual layout or native windows, and checks only the PDF signature
on non-macOS hosts. Reproduce on Mac with `ARUVI_TEST_LARGE_BOOK=1
ARUVI_TEST_APP_IMAGE=<verified-image> bash scripts/test-host-browser-fixture.sh
remote -g 'large Product Book downloads through browser and MCP'`. An initial
fixture attempt used an invalid work-item type and stopped before testing; the
corrected isolated fixture passed.

### Product Book export coverage beyond 2,000 work items

The desktop/backend differential fixture now has 2,102 work items. It compares
all four Docs, web Book, print and EPUB render variants, ignoring only their
generation timestamps. The mocked desktop export cases and native differential
comparison passed. A separate real SQLite fixture checked every one of 2,101
numbered work items and a nested task in Docs HTML, Book HTML and the generated
EPUB, and verified another product's work was excluded. A separate native
Chromium export produced a 310-page PDF; macOS PDFKit extracted all 2,101
numbered titles and the child task. Reproduce with
`scripts/test-large-product-book-pdf` on a Mac with Rust, Swift and Chromium.
This synthetic fixture does not establish large-book Docker PDF performance,
visual layout, browser downloads at this scale or native-window behavior.
The first desktop fixture attempt passed its browser tests but could not find
`cargo` on PATH; rerunning with the installed Rust toolchain on PATH passed the
complete fixture.

### Native Product Book references (branch validation)

Product Book reference scoping, atlas generation, URI safety and reference
HTML now run in Rust; the original desktop implementation remains the parity
oracle. Differential checks covered 2,000 generated URIs across three render
modes and 1,000 generated scope trees. The expanded desktop export fixture
matched all four modes. A browser/MCP test checked unsafe, external and
relative links plus product isolation in web, print and EPUB rendering and
the browser HTML export. The frontend build and 146 frontend tests passed;
84 mocked desktop browser tests, 384 Rust tests (eight ignored) and 48 native
web/MCP tests (22 skipped) passed. The focused new web/MCP test also passed.
Native output limits and deadline checks are cooperative, and input/result
copies are outside a strict process-memory cap. Other Product Book layout and
chapter code remains in QuickJS. Runtime revision `ed580236e11db0b8384229883fcb0ab559ffe405` passed both
hosted test runs and the ARM64 and AMD64 clean image jobs. The ARM64 archive checksum, source
revision, image identity, imported configuration and layers were verified.
The imported image `sha256:bc9509eb6693ebaedd70acf3f2b5989e6c66592d4701ac51618dfc3573b9ff39`
(hosted ID `sha256:af7567cfe7896320d3b23a9cd3ea0a6c571990b34a173892fba8a2fa54cb14f6`)
passed the Mac packaged fixtures: 70 web/MCP browser tests (one skipped), 62
workflow tests, one CI browser test and PDF outage isolation. It was deployed
to the branch; restart acceptance verified persistence, authenticated MCP and
mobile access, and PDF generation. The live deployment passed four focused Book
tests, published-port origin, 13-section phone/desktop layout, real local coding
model via MCP and streaming browser chat, and synthetic Piper/Whisper MCP and
continuous browser voice tests. The checked backup is
`/private/tmp/aruvi-deploy-ed58023/pre-deploy.db` and the previous image is
tagged `aruvi-studio-worktree-backup:pre-ed58023`. To recover Docker space, an
unused older image was verified and archived at
`/private/tmp/aruvi-archive-708ac89/image.tar.gz` (SHA-256
`c082bcaca4210ff707a93d357fe36ca6d6a394a1f64b1291abe1ed51e9c4d8cf`);
`docker load -i` restores it while that temporary archive exists. These checks
do not establish native-window or physical-microphone parity, staging readiness,
or real external-provider behavior.

### Native Product Book delivery lists and Unicode excerpts (branch validation)

Nested delivery work-item lists now render in Rust for both existing desktop
Book variants. Differential tests compared 2,000 generated trees, all status
classes, nested items, fallback descriptions, whitespace, control characters
and truncation boundaries against the two desktop implementations. An existing
deployed MCP Book export failed when a 279-unit excerpt split an emoji's UTF-16
surrogate pair; both the desktop reference and Rust renderer now replace that
split surrogate with U+FFFD so the export remains valid. The expanded 501-item
desktop fixture matched all four export modes, and a native MCP regression test
passed for web, print and EPUB render modes. The frontend build and 146 frontend
tests passed; 84 mocked desktop browser tests, 383 Rust tests (eight ignored)
and 48 native web/MCP tests (22 skipped) passed. Native output and deadline
checks are cooperative; input/result copies are outside a strict process-memory
cap. Other Product Book layout and chapter code remains in QuickJS. Native-window
validation remains open.

The exact runtime revision `dedde6314f1ee2ad37911c27e8bc90bb8420a693` passed
both hosted test runs and clean ARM64 and AMD64 image jobs. Its verified ARM64
image was imported as
`sha256:6e86b964a46a5b19faf706df80a2d9c990ac7ec998ba8aab98387470e2bf5cc3`
(hosted ID `sha256:c38d635fca2277abef16c1e572f5b78c8df67a4ab898491f39df1b87e3dc9ae3`).
The Mac candidate passed 69 packaged-browser tests (one skipped), 62 workflow
tests, one CI test, and PDF isolation/outage checks. The worktree deployment
passed app/PDF identity, persistence, authenticated mobile/MCP and PDF checks
across restart. The formerly failing emoji-boundary fixture passed live MCP in
web, print and EPUB modes; live locale and WebP exports, MCP origin and layout
checks passed. Real 7B coding and streaming, plus synthetic Piper/Whisper and
continuous browser voice, passed after deployment. The pre-switch database backup
at `/private/tmp/aruvi-deploy-dedde63/pre-deploy.db` passed `quick_check`; the
previous image is tagged `aruvi-studio-worktree-backup:pre-dedde63`.

To make room, unused image `3ea0e8f` was archived with both tags at
`/private/tmp/aruvi-archive-3ea0e8f/image.tar.gz`, gzip-tested and checked
against its configuration and layers before removing those tags. Its SHA-256 is
`f235552ade18a1d1370ea9dce727924c0faf5b72814f2b58bba09b9db04f7719`;
`docker load -i` restores it while that temporary archive remains available.

### Native Product Book contents-tree construction (branch validation)

Product Book contents-item numbering and tree construction now run in Rust,
joining the previously migrated contents and sidebar HTML and index generation.
The desktop implementation remains the comparison reference. Differential
tests covered 1,000 generated hierarchies with all four delivery/back-matter
combinations and irregular levels, plus output/deadline limits. The 501-item
desktop fixture matched all four export modes. The frontend build, terminology
check and 146 frontend tests passed; 382 Rust tests (eight ignored), 47 native
web/MCP tests (22 skipped), and three focused desktop Product Book tests passed.
The full desktop run eventually exited successfully with 84 tests passed after
an unusually long teardown. Native-window validation remains open. Other Product
Book layout and chapter code remains in QuickJS; native copies and JSON
serialization are not covered by a strict per-render process-memory limit.

The exact runtime revision `861ffbe3af91519e58bdddd899f0d430082888c8` passed
both hosted test runs and clean ARM64 and AMD64 image jobs. Its verified ARM64
image was imported as
`sha256:5aeb59a3dbb6a661d16446e69b1cb8907d8daad2cf97156c1e04879ab5e70b0d`
(hosted ID `sha256:c16957e0881e375d6b39188a0b860042e81bcac429fea37f6b59f62816f4c666`).
The Mac candidate passed 68 packaged-browser tests (one skipped), 62 workflow
tests, one CI test, and PDF isolation/outage checks. The worktree deployment
passed app/PDF identity, persistence, authenticated mobile/MCP and PDF checks
across restart. Live MCP verified nested contents numbering and escaping in web,
print and EPUB modes; locale and WebP exports, MCP origin and layout also passed.
Real 7B coding and streaming, plus continuous browser voice with synthetic audio,
passed. The first synthetic Piper/Whisper MCP round trip missed its transcript
similarity threshold (0.89); an immediate retry passed. The pre-switch database
backup at `/private/tmp/aruvi-deploy-861ffbe/pre-deploy.db` passed `quick_check`;
the previous image is tagged `aruvi-studio-worktree-backup:pre-861ffbe`.

To make room, unused image `beb4822` was archived with both tags at
`/private/tmp/aruvi-archive-beb4822/image.tar.gz`, gzip-tested and checked
against its configuration and layers before removing those tags. Its SHA-256 is
`d36a7d5dcde35738ca0f341bdc58ce225849adfefae432b747972cde4af4db5f`;
`docker load -i` restores it while that temporary archive remains available.

### Native Product Book contents and index (branch validation)

Product Book contents HTML, the web sidebar and hierarchy index collection and
locale-aware sorting now run in Rust. Construction of the table-of-contents
tree and the remaining Product Book layout still run in QuickJS. Differential
tests matched 1,000 generated contents trees and 2,000 generated index trees
across English, Swedish, Turkish and Tamil, including stable equal-title order.
The 501-item desktop fixture matched all four export modes. The frontend build,
terminology check and 146 frontend tests passed; 84 mocked desktop browser,
381 Rust (eight ignored) and 47 native web/MCP tests (22 skipped) passed. Native
callbacks have bounded output and cooperative deadline checks, but native copies,
single collation calls and JSON serialization are not subject to a strict
per-render process-memory or preemptive time limit. Native-window validation
remains open.

The exact runtime revision `1245ce56e4b94e3a03089690cdce1199b682782c` passed
clean ARM64 and AMD64 image jobs and one hosted test run; a duplicate test run
was still active at this checkpoint. Its verified ARM64 image was imported as
`sha256:47805723115a85de518c95495ad05edd629186e699cc595c7f322cd3bcacddc0`
(hosted ID `sha256:80d396548cee3ca2a105e7234e4b025f9ac3b6a5616cf7b2e92a869721b23b89`).
The Mac candidate passed 68 packaged-browser tests (one skipped), 62 workflow
tests, one CI test, and PDF isolation/outage checks. The worktree deployment
passed app/PDF identity, persistence, authenticated mobile/MCP and PDF checks
across restart. A live MCP fixture verified nested contents, sidebar, index and
escaping; live locale and WebP exports, MCP origin and layout checks passed.
Real 7B coding and streaming, plus synthetic Piper/Whisper and continuous
browser voice, passed after deployment. The pre-switch database backup at
`/private/tmp/aruvi-deploy-1245ce5/pre-deploy.db` passed `quick_check`; the
previous image is tagged `aruvi-studio-worktree-backup:pre-1245ce5`.

To make room, unused image `dbc2d64` was archived with both tags at
`/private/tmp/aruvi-archive-dbc2d64/image.tar.gz`, gzip-tested and checked
against its configuration and layers before removing those tags. Its SHA-256 is
`7fad65995474fda903b29d5572d6a8a7dd8dad223e101dbd6b3bf1f648d24cc4`;
`docker load -i` restores it while that temporary archive remains available.

### Native Product Book rich-text blocks (branch validation)

Product Book paragraphs, lists, quotes, code blocks, figures and tables now
render in Rust alongside the previously migrated inline text. The desktop
implementation remains the reference. Direct differential tests compared
4,000 generated mixed inputs plus explicit whitespace, Unicode and markup
cases; an expanded 501-item desktop fixture matched Docs HTML, Book HTML, EPUB
and PDF modes. The frontend build and 146 frontend tests passed; 84 mocked
desktop browser tests, 379 Rust tests (eight ignored) and 47 native web/MCP
tests (22 skipped) passed. The callbacks use bounded output and a cooperative
deadline, not a strict per-render process-memory limit. Other Product Book
sections still run in QuickJS. Native-window validation remains open.

The exact runtime revision `708ac891698336b007508676d37196679987bb11` passed
both hosted test runs and clean ARM64 and AMD64 image jobs. Its verified ARM64
image was imported as
`sha256:92d68d2493e1315bf924bdde67e29818f738265fd468ae144a75471dc899ae6c`
(hosted ID `sha256:fbcfe25ebc86a1e9972c33b8129e27ace8499c099a49a6978eb1c7576054b9ab`).
The Mac candidate passed 68 packaged-browser tests (one skipped), 62 workflow
tests, one CI test, and PDF isolation/outage checks. The worktree deployment
passed app/PDF identity, persistence, authenticated mobile/MCP and PDF checks
across restart. A live MCP fixture verified mixed rich-text blocks and escaping
in web, print and EPUB modes; live WebP and locale exports, MCP origin and layout
checks passed. Real 7B coding and streaming, plus synthetic Piper/Whisper and
continuous browser voice, passed after deployment. The pre-switch database backup
at `/private/tmp/aruvi-deploy-708ac89/pre-deploy.db` passed `quick_check`; the
previous image is tagged `aruvi-studio-worktree-backup:pre-708ac89`.

To make room, unused image `406bce2` was archived with both tags at
`/private/tmp/aruvi-archive-406bce2/image.tar.gz`, gzip-tested and checked
against its configuration and layers before removing those tags. Its SHA-256 is
`057006dc4f3e33ba9464ab09ee29a0399969f94ce2a9f4203340bf3461ce0874`;
`docker load -i` restores it while that temporary archive remains available.

### Native Product Book inline rendering (branch validation)

The backend now renders Product Book inline escaping and backtick spans in
Rust, while the desktop TypeScript implementation remains the comparison
oracle. A direct differential test compared 2,000 generated inputs including
markup, control characters, Unicode and backticks. The 501-item desktop
fixture, extended with inline escaping cases, matched backend Docs HTML, Book
HTML, EPUB and PDF modes. The frontend build and 146 frontend tests passed,
as did 84 mocked desktop browser tests, 377 Rust tests (eight ignored) and 47
native web/MCP tests (22 skipped). Input and output copies in the native
callback remain outside a strict process-memory cap. The rest of the Product
Book renderer is still embedded JavaScript; native-window validation remains open.

The exact runtime revision `3ea0e8fdf2a4a419001091b37bf742ec95727ddf` passed
both hosted test runs and clean ARM64 and AMD64 image jobs. Its verified ARM64
image was imported as
`sha256:ff18cefacc64c84b1875eab3ef604afd9f7f417e3b0fe479f42007f3f12ef806`
(hosted ID `sha256:6e5e5288f3f2eb02ab508902b5fda210e2488838025ec081e48a33132e10ed8e`).
The Mac candidate passed 68 packaged-browser tests (one skipped), 62 workflow
tests, one CI test, and PDF isolation/outage checks. The worktree deployment
passed app/PDF identity, persistence, authenticated mobile/MCP and PDF checks
across restart. A live MCP fixture verified inline escaping in web, print and
EPUB modes; live WebP and locale exports, MCP origin and layout checks passed.
Real 7B coding and streaming, plus synthetic Piper/Whisper and continuous
browser voice, passed after deployment. The pre-switch database backup at
`/private/tmp/aruvi-deploy-3ea0e8f/pre-deploy.db` passed `quick_check`; the
previous image is tagged `aruvi-studio-worktree-backup:pre-3ea0e8f`.

To make room, unused image `f6fa27b` was archived with both tags at
`/private/tmp/aruvi-archive-f6fa27b/image.tar.gz`, gzip-tested and checked
against its configuration and layers before removing those tags. Its SHA-256 is
`48f04798589c7e6a95031492c00df88da62709699097607e51ec6fea3ddb33de`;
`docker load -i` restores it while that temporary archive remains available.

### Embedded WebP Product Book exports (branch validation)

EPUB and PDF now convert embedded static WebP images into PNG, preserving EXIF
orientation and ICC profiles. Both input and converted output have byte limits;
animated WebP remains explicitly rejected. Unit tests cover conversion, image
deduplication, metadata, animation and dimension rejection. A disposable native
browser fixture exported a WebP through MCP to EPUB and through the mobile API
to PDF. Before the last deduplication adjustment, the Rust suite passed 375 tests
with eight ignored; afterward, the focused image tests and native export fixture
passed again. The full native remote suite passed 47 tests with 22 skipped, and the
frontend build, terminology check and 146 frontend tests passed. A disposable
EPUB had a valid ZIP and PNG manifest entry; a PDF page with a converted WebP
illustration was visually inspected. EPUBCheck and broader reader validation
for this new fixture remain open.

The exact runtime revision `beb4822c68d602a6e3da1875db202c8522371938` passed
clean ARM64 and AMD64 image jobs and one hosted test run; a duplicate test run
was still in progress at this checkpoint. Its verified ARM64 image was imported
as `sha256:12db4045f75f907cabb4fb04d45b01972078a817802d86c0ab6e8b61e193ef50`
(hosted ID `sha256:09a80e06c81a12101eca0b816b891c75c164e883677d084807c981aa023ff860`).
On the Mac it passed 68 packaged-browser tests (one skipped), 62 workflow tests,
one CI test, and PDF isolation/outage checks. The worktree deployment passed
app/PDF identity, persistence, authenticated mobile/MCP and PDF checks across
restart; live WebP and locale exports, MCP-origin and layout checks also passed.
Real 7B coding and streaming, plus synthetic Piper/Whisper and continuous browser
voice, passed after deployment. The pre-switch database backup at
`/private/tmp/aruvi-deploy-beb4822/pre-deploy.db` passed `quick_check`; the
previous image is tagged `aruvi-studio-worktree-backup:pre-beb4822`.
Native-window, physical audio, full parity and staging checks remain open.

To make room, unused image `f1f9a0b` was archived with both tags at
`/private/tmp/aruvi-archive-f1f9a0b/image.tar.gz`, gzip-tested and checked
against its configuration and layers before removing those tags. Its SHA-256 is
`ce87f5d7f22be7a45b70a243084c193ca78552b4be6ef4941f172a7eea4f02c5`;
`docker load -i` restores it while that temporary archive remains available.

### Product Book locale parity (branch validation)

Desktop browser locale sorting and the server renderer previously disagreed on
mixed-case and accented names. The renderer now uses ICU4X collation, accepting
the browser locale through desktop and mobile requests and an optional locale
through MCP render and export. A 501-item desktop fixture matched all four
server render modes; native browser tests exercised MCP and mobile exports in
English, Swedish, Tamil and Turkish. ICU data versions can differ from browser
versions, and the QuickJS renderer and its documented resource limitations
remain. This is a targeted parity fix, not completion of the migration.

The runtime revision `dbc2d6497c18b1b0c79daea38ec1265695741010` passed
clean ARM64 and AMD64 image jobs. The verified ARM64 archive's source,
checksum, image configuration and layers matched the imported image
`sha256:0aa8045797883cd30ab779899642398e016a20763e044bb92caee846b0c6f053`
(hosted ID `sha256:b8e84801d3ee3c4680e9a4f45aa2e5001e2b999d773e6771630ba1f29d2c64a9`).
The Mac Docker fixtures passed 67 browser tests (one skipped), 62 workflow
tests, one CI test, and PDF isolation/outage checks. The native Rust suite
passed 373 tests (eight ignored); 146 frontend, 84 mocked-desktop and 46 native
remote tests passed (22 remote skips). An unsigned debug Mac bundle built and
contained the Unicode license. One hosted test run passed; a duplicate was
still installing Linux dependencies when this checkpoint was written.

The verified image is deployed in the isolated Mac worktree. A SQLite backup at
`/private/tmp/aruvi-deploy-dbc2d64/pre-deploy.db` passed `quick_check`; the
previous image is tagged `aruvi-studio-worktree-backup:pre-dbc2d64` for rollback.
App/PDF image identity, product persistence, authenticated MCP/mobile and PDF
passed across restart. Live MCP origin, desktop/mobile layout, Planner packet
rendering and locale-aware Product Book exports passed. Real local 7B coding,
streaming, synthetic Piper/Whisper voice and a browser Planner existing-node
proposal passed; the Planner needed one model-format retry. Physical devices,
native-window behavior, real external services and staging remain unverified.
On 2026-12-03, the unsigned desktop bundle was also started with a disposable
profile, isolated data directory and database, and a loopback-only bridge. Its
health endpoint responded, but Mac UI automation reported `cgWindowNotFound`
even though the application process was running. The isolated process was
stopped; this confirms startup only, not native-window interaction or audio.

To make room, unused image `2c4c79f` was archived with its two tags at
`/private/tmp/aruvi-archive-2c4c79f/image.tar.gz`, gzip-tested and checked
against its configuration and layers before removing those tags. Its SHA-256 is
`d6a11bcfaffc23c5604f2bdf599a9e6a9dffa7e2d331f55ea0db50a0c96c3ff3`;
`docker load -i` restores it while that temporary archive remains available.

### Patched dependency worktree deployment

On 2026-12-03, both ARM64 and AMD64 clean-image jobs and hosted tests passed
for `406bce2d01c8ba38224cc653da2e997c8ee343cf`. Its ARM64 archive checksum,
revision, configuration and layers were verified; Docker imported it as
`sha256:602eeee5c5d35b3b215a11dc623bd5eb04e95cf77ba128fef22be3339743afa8`
(hosted ID `sha256:828fffb4abfe71a2c065d0bd75dea493b32f61964aceeb0608387aa8dfb8a864`).
The Mac packaged browser suite passed 66 tests with one skipped, workflow passed
62, CI passed one, and PDF isolation and outage checks passed. With no active
workflow, CLI or import jobs, a checked SQLite backup was retained at
`/private/tmp/aruvi-deploy-406bce2` and the prior image tagged
`aruvi-studio-worktree-backup:pre-406bce2`. Exact app/PDF image identity,
persistence, authenticated MCP/mobile and PDF passed across restart. The live
MCP/browser legacy comparison and injection regression, published-port origin,
13-section layout, real coding through MCP and browser streaming, and synthetic
speech through MCP and continuous browser voice passed. A disposable real-model
Planner fixture staged an existing area and confirmed it through MCP after one
format retry. This is a worktree deployment, not Mac integration or VPS staging.

### Dependency audit refresh on 2026-12-03

A fresh isolated RustSec database at revision `7a3b44c` found
[RUSTSEC-2026-0594](https://rustsec.org/advisories/RUSTSEC-2026-0594.html)
for `cookie` 0.18.1 and the previously recorded RUSTSEC-2023-0071 for RSA
0.9.10 in the Studio lockfile, plus 16 unmaintained/unsound warnings. The
selected `cookie` graph did not enable its `private` or `secure` features,
which contain the affected private-cookie functionality. The lockfile was
updated to compatible `cookie` 0.18.3; the refreshed scan then reported only
the RSA finding and the same 16 warnings. `cargo tree --all-features --target
all -i rsa` found no selected dependency path, which is not a blanket assurance
about every downstream build. The separate pinned model-client consumer lockfile
had no RustSec findings or warnings. Full npm audit reported zero vulnerabilities. The full Studio Rust library
suite passed 372 tests with eight ignored after the cookie update. The existing
local advisory checkout had uncommitted state and was not changed;
the audit used a separate fresh clone. Dependency warnings and final release
review remain open.

### Worktree recovery after Docker restart

On 2026-12-03 Docker Desktop and the isolated Studio app/PDF containers were
stopped. The previously verified `f1f9a0b` worktree image was restarted; product,
authenticated MCP/mobile and PDF checks passed. The central native Model Host
integration remained healthy, but Studio's coding validation provider pointed
to a stopped dedicated host worktree at its old dynamic port. The host worktree
was started from its previously deployed verified artifact, and the existing
validation provider was refreshed using `scripts/configure-native-model-host`.
This validation host has no configured inference-scoped token, so that setup
used the management credential; replacing it with a supported, inference-scoped
credential remains open. Real 7B coding and token-limit checks, synthetic Piper/Whisper speech, published
MCP origin restrictions and 13-section phone/desktop layout passed. That host
worktree uses a dynamic port and is not persistent across a Mac restart; a later
restart can require starting it and refreshing the provider again. The fixed-port
integration host is a separate environment and did not contain this 7B model at
the time of the check. Its configuration allows four loaded workers and an
8192 MiB declared reservation, with four models configured for preload; the 7B
fixture declares 7168 MiB. Moving that model into the shared host and exercising
it would require checking eviction and concurrent-client impact first. The
standalone packaged Rust client passed all 67 tests.
An independent pinned consumer passed discovery, completion, streaming, JSON
mode and token-limit handling against the restarted 7B host. It also passed
synthetic speech generation/transcription plus discovery, completion, streaming
and token-limit handling against the fixed-port native integration host using its
installed `qwen-05b-comparison`, Piper and Whisper fixtures. These are narrow
live samples and do not validate third-party providers or physical audio.
The `f6fa27b` image artifact had expired, so the same
branch revision was queued for a fresh clean ARM64/AMD64 build.

### Native Planner snapshot rendering

A fresh rebuild of `f6fa27b001125992e48f36c4c37b8ce335099fcb` passed ARM64
and AMD64 clean-image jobs after its earlier artifact expired. The ARM64 archive
checksum, source revision, configuration and layers were verified; Docker
imported it as `sha256:532c0db03ca63a9d71621c8677813c4fe0d83c68e4509512fee151aabe6075c6`
(hosted ID `sha256:987b1909954b38e56c503c5191c3a1dd0f8d9c0ce1697285e1ac9f34f0a30987`).
The Mac packaged browser suite passed 66 tests with one skipped, workflow passed
62, CI passed one, and PDF isolation and outage checks passed. With no active
workflow, CLI or import jobs, a checked SQLite backup was retained at
`/private/tmp/aruvi-deploy-f6fa27b` and the previous image tagged
`aruvi-studio-worktree-backup:pre-f6fa27b`. App and PDF image identity,
persistence, authenticated MCP/mobile and PDF passed across restart. The live
MCP/browser legacy comparison and injection regression, published-port origin,
13-section layout, real coding and synthetic speech passed. Authenticated browser
streaming also returned a real coding-model response, and continuous browser
voice sent synthetic Piper audio through real Whisper and the local coding model.
A disposable real-model Planner fixture staged an existing area and confirmed it through MCP
after one format retry. That interim worktree image predates the `cookie` lockfile update; the later
patched-dependency deployment supersedes it. This
is not integration or VPS staging.

The no-session and proposal snapshot path now renders in Rust rather than
executing the bundled TypeScript in QuickJS. It preserves the ten packet
sections, offline diagram and complete hierarchy, action summaries, caller
snapshot labeling, and structured change set. The old renderer remains in the
repository solely as a test oracle; Product Book still uses its separate
QuickJS renderer. Native Rust tests compare representative action summaries
against the oracle, exercise escaping, malformed and bounded trees, and cover
desktop IPC. A native authenticated MCP/browser comparison checks the text,
structured data, and header/diagram screenshots for empty, proposal, unusual
and over-100-node snapshots. An additional one-off deterministic run (seed
20261123) compared 40 varied snapshots through authenticated MCP with the
legacy renderer; visible content, hierarchy and parsed structured data matched.
The frontend suite passed 146 tests; the frontend
build passed; the mocked desktop suite passed 84; and the native browser suite
passed 45 with 22 fixture-dependent skips. The full native Rust suite passed 372 tests with eight ignored after the
limit and coercion refinements; the terminology guard also passed. The `f6fa27b` candidate passed clean-image and deployed worktree checks as
recorded below; physical native-window validation remains open.

The new implementation retains the 8 MiB serialized input cap and two render
slots, adds a 64 MiB output cap, a 32 MiB combined action-summary cap and
350,000-node/action/issue bounds, and
checks a ten-second deadline cooperatively. Unlike the previous QuickJS
runtime, it does not impose a separate hard per-render heap cap or forcibly
interrupt every operation. The output and item limits can reject unusually
large inputs that were previously accepted; transport limits may be lower.
Draft tree nodes now require string labels and children arrays; malformed nodes
are rejected instead of being coerced. Structured JSON preserves the legacy key
order and common integral-number spelling, but very large or exponential numeric
values may be spelled differently from JavaScript's JSON output. This snapshot work does not remove Product
Book's separate embedded renderer.

### Planner session summary parity finding

A source comparison found that Rust session-packet action summaries omitted
fallback descriptions present in the snapshot/desktop renderer. The branch
change restores fallbacks for capability and work-item creation, template
application, capability conversion, and report scope; it also restricts the
capability creation scope to product and area. Focused Rust cases cover these
examples, and the persisted-session fixture verifies the actual action summary
through desktop, browser API and MCP. The full native Rust suite passed 369 tests
with eight ignored. Further action-by-action comparison and native-window validation remain open; this is not complete packet-renderer parity.

Both ARM64 and AMD64 clean-image jobs and hosted tests passed for
`f1f9a0b07fd218041971e7758be5b670030cb565`. Its ARM64 archive checksum,
revision, configuration and layers were verified; Docker imported it as
`sha256:7cb58a911ea9d21233c69762922ef759a69771b495c8ea1cf66ec210429a649d`
(hosted ID `sha256:141f2ad9f943edb233aefe000692e409aacdc19f29b9b93a7609b036240dad79`).
The packaged browser fixture passed 65 tests with one skipped, workflow passed
62, CI passed one, and PDF isolation and outage checks passed. After a checked
SQLite backup at `/private/tmp/aruvi-deploy-f1f9a0b`, the worktree was updated;
`aruvi-studio-worktree-backup:pre-f1f9a0b` retains the previous image. Exact
image identity, persistence, authenticated MCP/mobile and PDF passed across
restart. The deployed MCP/browser injection regression, published-port origin,
13-section phone/desktop layout, real local coding and synthetic speech through
MCP passed. A disposable real-model Planner fixture staged an existing area in
the browser and confirmed it through MCP after one format retry. The action
summary content itself is directly covered by the native persisted-session test,
not by that real-model sample. This is not a staging deployment.

To preserve Docker space before loading this image, two tags for the unused
`c518bca` image were removed after verifying its retained archive at
`/private/tmp/aruvi-verified-c518bca` against the local configuration and layers;
no container used it. The immediate rollback image remains available.

### Planner snapshot readiness escaping

The caller-supplied readiness score was interpolated into the snapshot HTML
without escaping, although MCP accepts a caller-supplied validation object. It
is now HTML-escaped. Focused frontend and native Rust tests pass for an HTML
injection payload; an authenticated native MCP/browser test verifies that the
payload is displayed as text and creates no image element. The frontend build
passed. Both ARM64 and AMD64 clean-image jobs and hosted tests passed for
`2c4c79f32906f7312255cd9c849ad5d1f8519895`. The ARM64 archive checksum,
source revision, configuration and layers were verified; Docker imported it as
`sha256:2275039f20c15e84759eb5284e1e1f0b2871efec58d5db26eb447c0de920fdc2`
(hosted ID `sha256:62c4d5db45b6c9f01a91b9b01055e72569f32380ad34c85765a6cfdea010c17a`).
Local packaged browser passed 65 tests with one skipped, workflow passed 62,
CI passed one, and PDF isolation and outage checks passed. After a checked
SQLite backup at `/private/tmp/aruvi-deploy-2c4c79f`, the worktree was updated;
`aruvi-studio-worktree-backup:pre-2c4c79f` initially retained the previous image.
On 2026-12-03 that older, unused image was archived with both tags at
`/private/tmp/aruvi-archive-4576218/image.tar.gz` (SHA-256
`fbd73075d74dff765e1235f693d5d7e20eb94c03733e8675fae265bed26fb0f6`);
its archive configuration and layers matched before its local tags were removed.
It can be restored with `docker load -i` while the archive remains available.
Exact image identity, persistence, authenticated MCP/mobile and PDF passed across
restart. The deployed MCP/browser injection test passed, as did origin, 13-section
phone/desktop layout, real local coding and synthetic speech through MCP.
This is not a staging deployment.

Importing the candidate reduced Docker free space to 4.4 GB. Two tags for the
unused `227fde4` image were removed after verifying its retained archive at
`/private/tmp/aruvi-verified-227fde4` against the local configuration and layers;
no container used it. Free space increased to 6.7 GB. The immediate rollback
image remains available.

### Worktree deployment at `4576218`

The clean ARM64 and AMD64 image jobs and both hosted test workflows passed for
`4576218102304e4d98ffe0d4d3e0e8f1f26e725c`. The ARM64 archive checksum and
source revision were verified; its exported configuration and layer digests
matched the imported Docker image `sha256:1068980450ccd55e315e59627f698869042f1681fec9553d01c18251709d0cfa`
(hosted image ID `sha256:ebf8072e1006f3f77f0458525bc1b8af85b4332590d633de116af9db4485b3c4`).
The isolated local packaged browser fixture passed 65 tests with one skipped;
workflow passed 62, CI passed one, and PDF isolation and outage checks passed.
The latest native Rust suite passed 368 tests with eight ignored; frontend passed
145, mocked desktop browser passed 84, and the native server browser fixture
passed 44 with 22 skips. The first desktop rerun used the wrong Chrome path
variable and failed to start the browser; the corrected run passed.

With no active workflow, CLI or import jobs, an online SQLite backup passed
`quick_check` and was retained under `/private/tmp/aruvi-deploy-4576218` before
deploying. The previous image was tagged `aruvi-studio-worktree-backup:pre-4576218`.
That older image's local tags were later removed to recover space after its
archive at `/private/tmp/aruvi-verified-38d0acb` was verified against its
configuration and layers; no container used it.
App and PDF health, exact running image, persistent product and authenticated
MCP/mobile/PDF checks passed across restart. Published-port MCP origin checks,
phone and desktop layout for 13 sections, real local coding through MCP and
browser streaming, synthetic Piper/Whisper speech through MCP and continuous
browser voice all passed. The deployed MCP snapshot test returned an escaped,
offline hierarchy without scripts. A disposable real-model Planner fixture
staged an existing area in the browser and confirmed via MCP; it needed one
model-format retry. Physical microphone and native-window behavior remain
unverified. This is a worktree deployment, not Mac integration or VPS staging.

### Offline Planner snapshot diagrams

The no-session snapshot packet now renders a self-contained SVG overview and a
complete text hierarchy instead of loading Mermaid from a public CDN. The SVG
shows at most 100 nodes; the text retains all nodes and the existing serialized
change set remains available. Labels are escaped. A focused frontend test checks
the over-limit tree and malicious markup, and headless Chrome rendered the
packet with networking disabled and made no requests. The frontend build passed.
At that checkpoint the legacy TypeScript renderer still ran inside the bounded
Rust service; the later native snapshot checkpoint supersedes that implementation.

### Planner proposal packet identity

Desktop proposal messages now retain independent copies of the plan and staged
tree returned with each message. Exporting from a proposal passes that message's
snapshot to the bounded backend renderer; if no draft was recorded, it uses an
empty draft rather than substituting the current one. The packet distinguishes
the selected proposal from catalog context collected at export time. These
snapshots exist only in the current UI session and are not a persisted audit
record. Proposal-card apply/clear labels now explicitly refer to current Planner
state. A desktop browser fixture exported the first of two proposals and
verified its earlier draft and actions; a second fixture covered a proposal
without a draft. The full mocked desktop browser suite passed 84 tests; the
disposable native-server browser suite passed 44 with 22 fixture-dependent
skips. Frontend tests passed 144 tests, the production frontend build and
terminology guard passed, and focused Rust packet/IPC tests passed. The first
type-check failed on an incorrect test fixture type; it was corrected and the
build rerun. The full native Rust library suite passed 368 tests with eight
ignored. Current-draft session export remains on the persisted backend path.
Native-window, clean-image and deployed validation remain open.

### Planner no-session snapshot rendering

Desktop no-session packet export now sends its explicit in-memory snapshot to a
backend renderer rather than rendering in the frontend. The same bounded path
is exposed as MCP `render_planner_packet_snapshot`; it does not query or modify
the catalog and labels the snapshot as potentially stale. Serialized input is
was capped at 8 MiB, execution at 10 seconds, JavaScript memory at 128 MiB and
concurrency at two; transport limits can be lower. The later native snapshot
checkpoint supersedes the bundled renderer and its resource limits. The later offline-diagram checkpoint removes the
external Mermaid script. Proposal identity handling is recorded above. Direct desktop IPC, a no-session desktop browser harness, authenticated
and unauthorized MCP, invalid and oversized snapshots, and nonempty draft/action
content passed. The full mocked desktop browser suite passed 82 tests, including
14 Planner tests; a disposable native-server browser suite passed 44 tests and
skipped 22 requiring additional fixtures. The Planner suite's first run
failed because a new test mock had a syntax error; that was fixed and the suite
rerun. The frontend suite passed 143 tests, including three focused renderer
tests. The native Rust library suite passed
368 tests with eight ignored, followed by focused packet checks after extending
the test. Clean-image, full remote fixture, deployed and native-window checks
remain pending.

### Planner packet fallback audit

The desktop no-session export previously built a packet from in-memory product,
tree, work, draft, plan, validation and assistant-message snapshots. The shared
Rust session renderer requires a persisted staged draft, so it cannot replace
that fallback without losing the no-session behavior. Proposal-message buttons
also previously invoked one shared exporter using current state instead of the
clicked message's plan. The snapshot-rendering and proposal-identity changes
recorded above address those paths; fully native rendering remains open.

### Current worktree deployment at `38d0acb`

Clean ARM64 and AMD64 images and both hosted test runs passed for `38d0acb`.
The checksum-verified ARM64 archive was imported with local image ID
`sha256:01f881adb4d706640cffb7b2da9f16580221aa4879ed3be09e81755b96c04587`;
its configuration and filesystem layer diff IDs matched the exported image,
whose hosted ID was
`sha256:5a5864a257dc54de767cf76f1a90a0d6bd55f84ce2506616ed6f26aef5e9c2b8`.
Only checkpoint documentation differed from the tested runtime at deployment.
Local isolated remote (64 passed, one skipped), workflow (62 passed), CI and
PDF isolation/outage fixtures passed. A fresh database backup passed
`quick_check` at `/private/tmp/aruvi-deploy-38d0acb/pre-deploy.db`; active
workflow, CLI and import checks were clear before deployment. The previous
image remains tagged `aruvi-studio-worktree-backup:pre-38d0acb`.
Restart acceptance passed persistence, MCP/mobile authorization and PDF;
published-port MCP origin and 13-section phone/desktop layout passed. Real
local coding and synthetic Piper/Whisper speech passed through MCP. The
deployed portfolio browser/MCP fixture passed scope filtering, descendant
links, deduplication, navigation, refresh and narrow-screen checks. Physical
audio, native-window interaction, full parity, integration and staging remain
open.

A subsequent disposable container using the deployed image exercised an
existing-area Planner turn in the browser with the real `qwen25-coder-7b-q4`
host. The proposal required one format retry, remained uncommitted before
review, and was confirmed through MCP. This is one successful model sample;
the Mac console still reported locked, so native-window comparison remains open.

### Dependency audit after interim deployment

`npm audit --audit-level=low` reported zero vulnerabilities. With the locally
available Rust advisory database at `d1fe6ac3e`, the Studio lockfile audit
reported `RUSTSEC-2023-0071` and 16 warnings; the independent consumer audit
exited successfully. The audit tool could not open the crates.io index, so this
is a recheck against that local advisory snapshot, not proof of current online
advisory completeness. The unresolved lockfile advisory and release review are
described below.

### Docker capacity recovery and interim worktree deployment

At the user's request to clean Docker, a BuildKit cache cleanup limited to
entries older than 24 hours reclaimed 14.22 GB; volumes, containers and images
were not removed by that cleanup. Docker then reported approximately 12 GB
available and the existing worktree passed a product write/archive, MCP, mobile
authorization and PDF check. Superseded branch push and pull-request workflow
runs were cancelled to let the current revision run; the latest runs remain.

The already-tested `c518bca` ARM64 image was deployed as an interim update;
the later portfolio runtime is still awaiting clean-image validation and
deployment. A fresh SQLite backup passed `quick_check` at
`/private/tmp/aruvi-deploy-c518bca/pre-deploy-final.db`; no workflows, CLI runs
or imports were active immediately before the switch. The prior running image
was retained as `aruvi-studio-worktree-backup:pre-c518bca`. Restart acceptance
passed persistence, MCP and mobile authorization, and PDF; published-port MCP
origin checks and 13-section phone/desktop layout passed. Real Model Host coding
and a synthetic Piper/Whisper speech round trip passed through MCP. This does
not establish physical audio, native-window parity, integration or VPS staging.
Subsequent authenticated browser checks also passed real coding-model streaming
chat and continuous synthetic Piper audio through Whisper and a local model.

### Shared client packaging recheck

With the portfolio work on the branch, the offline package check again passed
all 67 client tests, and the independent pinned consumer passed all 32 tests
offline on the Mac. The pin check confirmed its revision matches the current
client manifest, license and sources. This does not establish live third-party
provider behavior or an independently published release.

### Native Model Host revalidation with portfolio revision

A disposable current native server passed Model Host discovery, coding and
general Copilot through MCP, browser general Copilot, and a synthetic
Piper/Whisper speech round trip. Coding used `qwen25-coder-7b-q4` on the
validation worktree; speech used the integration host. Two preceding attempts
with the integration host's `qwen-05b-comparison` returned coding output but
hit the configured token limit on the general Copilot prompt, so they did not
reach browser or speech checks. This records individual model outcomes, not a
guarantee for other prompts, physical audio or deployed Docker behavior.

### Portfolio strategy scope

Browser Products now displays all products or those linked within a selected
strategy subtree, and shows the unlinked count. Scope choices include ancestor
names to distinguish identically named nodes. Clicking a result loads its
product summary. A disposable native-server browser/MCP fixture passed parent
and child scope filtering, navigation, and refresh after the selected strategy
was deleted; the fixture also verifies empty scope messaging, counts,
deduplication when a product is linked at multiple levels, selection retained
on refresh, and product selection at phone width without document-level
horizontal overflow.
The broader disposable native-server browser suite passed 43 tests
and skipped 22 requiring additional fixtures. The frontend suite passed 140
tests, the terminology check passed, and the native Rust library suite passed
366 tests with eight ignored. The locked Rust `--tests` target also passed 366
tests with eight ignored; the binary targets contained no tests. This covers a
desktop portfolio action but is not a complete portfolio audit. Clean-image
and worktree deployment evidence is recorded above.

### Workflow-stage artifact paging

The browser workflow-stage view now offers the same bounded artifact paging
controls as the general artifact list, scoped to the selected work item and
artifact. A disposable native-server browser test passed with a real recorded
artifact, checked next/previous pages and rejection of a changed file, and
confirmed the other workflow's artifact was excluded. The first
test attempt asserted the page status before the asynchronous request finished;
the corrected test waits for the status and passed. The deployment evidence is
recorded above. The full native Rust library suite also
passed 366 tests, with eight ignored.

Clean ARM64 and AMD64 hosted image checks and both hosted test runs passed for
`c518bca`. The checksum-verified ARM64 image's imported filesystem layers and
configuration matched the exported image; its local image ID is
`sha256:05b296de2dbaf624d2241f7bc5f375b5c5221a1559c1542b135defbf85737393`.
Local isolated workflow (62 passed), remote (64 passed, one skipped), CI and
PDF sidecar checks passed. A focused workflow test passed but its wrapper's
full-suite postcondition failed; the subsequent full fixture passed. A backup
attempt before deployment failed with SQLite disk full: Docker's `/data` mount
reported zero bytes available to the app user. The old worktree app and PDF
containers remained healthy on `227fde4`; no new deployment was made. The empty
failed backup file was removed. Two unused, unreferenced candidate image leaves
created during this work (`fa06a06` and `a2fcb8e`) were removed, but available
space remained zero. Retained rollback images and other projects were not
removed. A later SQLite online backup through the container's memory-backed
`/dev/shm` was streamed to `/private/tmp/aruvi-deploy-c518bca/pre-deploy.db`
and passed `quick_check` in immutable read-only mode. `docker cp` could not
access that temporary mount, so the successful transfer used `docker exec cat`.
At that point Docker's disk still reported zero available bytes.
To recover project-owned space, 123 historical candidate and rollback tags were
saved in `/private/tmp/aruvi-deploy-c518bca/historical-images.tar.gz`; the
archive's manifest contains every selected tag, gzip integrity passed, and its
SHA-256 is `b9d08cd9854e114baa0b3812311a4a25b4e6426102b7317ed560abb2e0536ed1`.
The tags were then removed locally and one rebuildable server-specific BuildKit
cache entry was pruned using a description filter. The immediate running image
and tested candidate were retained. Reclaimed space was insufficient: the app
still reported zero available bytes. Historical tags can be restored with
`docker load -i /private/tmp/aruvi-deploy-c518bca/historical-images.tar.gz`.
The subsequent user-authorized cache cleanup and deployment are recorded above.

### Current worktree deployment at `227fde4`

Both hosted clean-image architectures and both hosted test runs passed. The
Mac worktree runs the downloaded ARM64 image from run `45072084045`. Its
archive checksum and revision were verified. Docker imported it with local ID
`sha256:420e1295e69f4c431f385ad5a8efcd50e535f32ea4e1889339b140a81aaf4e55`
rather than the hosted ID
`sha256:7aa924f2b01629a7c00860c37c78a54162aefdccbaf7aaa4651987184132e90c`;
the imported configuration and all ten filesystem layer diff IDs matched the
exported image. Branch changes after this runtime are test and documentation
only. A checked SQLite backup was saved to
`/private/tmp/aruvi-deploy-227fde4/pre-deploy.db`, and the prior image was
retained as `aruvi-studio-worktree-backup:pre-227fde4`. The new image passed
the local remote suite (64 passed, one skipped), workflow suite (62 passed),
CI fixture and the targeted Docs export regression. After deployment, restart
acceptance passed persistence, mobile and MCP authentication, and PDF;
published-port MCP origin checks and 13-section phone/desktop layout passed.
MCP real local-model coding and synthetic Piper/Whisper speech passed. The
first deployed Docs export check overlapped the restart and failed; a sequential
retry passed. Physical audio, native window, full parity and staging remain open.

### Docs export reference URLs

Docs HTML previously escaped reference text but allowed unsafe URL schemes in
links. It now shares Book HTML's reference URL policy: unsafe or malformed
URLs remain visible as text, while supported external and relative links remain
clickable. Focused frontend tests (11), the production frontend build, three
mocked desktop export tests and the embedded Rust renderer's desktop-fixture
comparison passed, including an unsafe URL in the backend-rendered output.
The complete frontend suite passed 140 tests and the native Rust library suite
passed 366 tests (eight ignored). Clean-image and worktree deployment evidence
is recorded above.
An additional disposable native-server browser regression checked authenticated
MCP and mobile Docs exports, rendering the returned HTML and verifying unsafe
URLs are text while safe external and relative URLs remain links.
The complete mocked desktop UI suite also passed 81 tests on this branch; it
does not replace native-window interaction.

### Voice selection of existing catalog items (in validation)

Planner voice now accepts an explicit request such as “Select existing product
area Inventory” and resolves an exact unique name within the selected product.
Product, area, capability, feature, story, task and work-item types are supported;
story and task matches are type-specific. The shared staging transaction binds
and snapshots the item and its ancestors, and records the voice exchange
atomically. Missing, ambiguous and cross-product matches are rejected without
staging a different item. Matching at this checkpoint was ASCII case-insensitive;
the later Unicode voice-selection checkpoint supersedes that limitation. An isolated database test covers
scope, duplicates, story/task identity and rollback on conversation failure. A
native browser/MCP fixture stages an area, capability, story and task through
voice transcripts and verifies that an ambiguous request preserves its text
for correction. A separate real Piper/Whisper synthetic-speech round trip produced
“Select existing product area Inventory” and staged the intended area in a
disposable native server. A follow-up real coding-model proposal updated that
same area after MCP confirmation without creating a duplicate. The full native Rust suite passed 366 tests with eight
ignored. Physical microphone capture remains open; clean image and worktree checks are
recorded above.

### Current worktree deployment at `1215881`

Hosted clean ARM64/AMD64 images passed workflow, remote-browser and CI fixtures,
and both hosted test runs passed. The Mac worktree runs a derived candidate
containing the checksum-verified ARM64 server from that build on the matching
existing runtime; it is not the identical clean image. Server SHA-256:
`4d6cac85aac8e707b0df04373d6c741755a23f3f7da1abc0688c3f9b591cc3e1`.
The branch tip at deployment differed only in checkpoint documentation.
A verified SQLite backup was taken with no active workflows, CLI runs or imports.
The candidate passed 62 local browser tests (one skip), 62 workflow tests, the
CI fixture, packaged model quick starts and scoped credential checks. Separate
packaged real Model Host fixtures updated a selected product and child work item
and created one task under a selected story, all only after confirmation.
After deployment, restart acceptance verified persistence, authenticated MCP,
mobile and PDF; six focused Planner tests, 13-section phone/desktop layout,
published-port MCP origin, real MCP coding and synthetic Piper/Whisper browser
voice passed. The backup is `/private/tmp/aruvi-deploy-1215881/pre-deploy.db`.
These are representative checks, not full parity or VPS staging acceptance.

### VPS staging read-only recheck

On 2026-11-22 the existing native staging and production services were both
active and their loopback health endpoints returned HTTP 200. Their running
binaries still resolved to revision `2d1130f921e9967cc8dffa77953ebc1355802e25`.
This is the older native deployment, not the branch or the new staging Compose
adapter. No VPS configuration, ingress, data, or services were changed.

### Real CI relay revalidation

Using the deployed worktree's `f736e10` candidate and the separate Aruvici
protocol branch `33e5a08`, a disposable native service and Docker Studio fixture
passed authenticated relay health, target binding, browser cancellation of a
running test, retry, a separate browser-queued build and OCI artifact integrity
checks. Invalid relay credentials and deployment requests were rejected. This
used a synthetic repository and the unmerged protocol candidate; it does not
establish live product CI, a deployed Aruvici service or staging integration.
The first fixture attempt failed at browser startup because the Chrome path was
supplied under the wrong option; the corrected repeat passed. Gitleaks 8.30.1
was downloaded from its release and checked against its published checksum.

### Current worktree deployment at `f736e10`

Hosted clean ARM64/AMD64 images and both hosted test runs passed. The Mac
worktree runs a derived candidate containing the checksum-verified ARM64
server from that build on the matching existing runtime; it is not the identical
clean image. Server SHA-256:
`6f12ffc6647d7641a23d5ded6328ae2dfcc269e5128d88217323072e835ede73`.
The branch tip at deployment differed only in checkpoint documentation. A
verified SQLite backup was taken with no active workflows, CLI runs or imports.
The candidate passed 63 local browser tests (one skip), 62 workflow tests, the
CI fixture, packaged model quick starts and scoped credential checks. One
packaged synthetic voice selection was safely rejected as unmatched; its
transcript was not recorded, so its cause is unknown. A repeat transcribed the
request, selected the intended area and used the real coding model and MCP to
update it after confirmation. After deployment, restart acceptance verified
persistence, authenticated MCP, mobile and PDF; seven focused Planner tests,
13-section phone/desktop layout, published-port MCP origin, real MCP coding,
and synthetic Piper/Whisper browser voice passed. The backup is
`/private/tmp/aruvi-deploy-f736e10/pre-deploy.db`. Physical audio and native
window interaction, full parity and VPS staging acceptance remain open.

### Nested product and hierarchy updates (in validation)

A real local model placed an update to the selected product description in
`details`; an earlier disposable confirmation reported success without changing
it. Product, area and capability update actions now normalize supported fields
from `fields`, `details`, or the top level and reject empty, conflicting,
malformed or unsupported update fields. After the fix, separate native real Model Host proposals updated the original
selected product, area, capability and child work item only after confirmation.
The full native Rust suite passed 365 tests with eight ignored; packaged-image
validation remains. Each real-model result is a single sample. One two-worker desktop run reported all 81 tests passing after its runner
was interrupted during teardown. A subsequent single-worker run completed
cleanly with all 81 passing.

### Product-root Planner binding (in validation)

The shared `stage_catalog_node` operation now accepts a product root by its
exact ID and snapshots it before planning. Web and desktop product-level
shortcuts use this path, as can MCP. A changed or mismatched product is rejected
without applying the staged update. An isolated database test covered wrong ID,
concurrent edit, rollback and successful retry; native browser/MCP fixtures
covered the product shortcut and a concurrent MCP edit. The desktop mocked
browser test verifies the product ID is passed through to the next turn. The
frontend build and 139 frontend tests passed. Broader tests and a clean image
build passed and this change is deployed to the Mac worktree as recorded above.

### Desktop Product Book selection binding (in validation)

Desktop Product Book area, capability and work-item shortcuts now carry the
selected product and node IDs into Planner. Planner stages the existing node
through the shared Rust command before enabling its actions, preserves text
typed while staging, rejects a failed staging/session request, and ignores a
late response after navigation. Product and model selectors are disabled while
Planner is busy. The desktop draft editor also permits work-item children.
Mocked-Tauri browser tests cover staging, selection passed to the next turn,
failed staging/session creation, navigation races and unsent text preservation;
the frontend build and 139 frontend tests passed. The focused desktop Planner
suite passed all 12 tests. A wider run reported 80 passing tests only after the
Playwright runner was interrupted during teardown; a second run with the list
reporter completed cleanly with all 80 passing. This has not been validated in
a physical native window. An isolated native debug process later started with a
temporary database, but the computer-control interface reported
`cgWindowNotFound` and could not inspect the window; that process was stopped.
Direct voice selection now has scoped binding as described above; physical
audio remains unverified. The desktop frontend change was included in the
clean image and worktree deployment recorded above.

### Current worktree deployment at `79be018`

Clean ARM64 and AMD64 images for source `79be018` passed the hosted full
workflow, remote-browser and CI fixtures. The Mac worktree runs a derived
candidate with the checksum-verified ARM64 server from that build, layered on
the previous runtime with matching configuration; it is not the identical
clean image. Server SHA-256:
`c55ff86b85512fe654f62b7fe54e348b1361a8809dd31992742b29083c6ee667`.
A verified SQLite backup was taken after active jobs were checked; the app and
PDF services passed product persistence, authorization and PDF acceptance after
restart. Before deployment the candidate passed 61 local browser tests (one
skip), 62 workflow tests, CI, packaged model quick starts and scoped credential
checks. A packaged real Model Host fixture updated the selected child work item
without changing its parent or creating duplicates; a separate real model
browser fixture proposed and confirmed an existing-area capability. After
deployment five focused browser/MCP Planner tests passed, along with 13-section
phone/desktop layout, published-port MCP origin, real MCP coding and synthetic
Piper/Whisper browser voice. A packaged independent model client passed 67
tests and its pinned consumer passed real Model Host discovery, completion,
streaming, JSON mode and token-limit checks. Full parity, physical audio and
native-window checks, live external providers, Mac integration, and VPS staging
remain open. Later branch commits include desktop and product-root Planner
binding; their clean build and worktree deployment remain pending.
The backup is `/private/tmp/aruvi-deploy-79be018/pre-deploy.db`.

### Interim worktree deployment at `24ef166`

The earlier clean ARM64/AMD64 image build and browser fixtures passed. The Mac
worktree now runs a derived candidate containing the checksum-verified ARM64
server from that build, layered onto the existing runtime with matching runtime
configuration. This is not the identical clean image. Before restart, a SQLite
backup passed `quick_check` and active workflow, CLI and import counts were zero.
After restart, environment acceptance verified persistence, authenticated
mobile/MCP access and PDF export. The derived candidate passed 59 isolated
remote browser tests (one skip; two newer work-item tests excluded), workflow
and CI fixtures, a real Model Host Planner proposal and confirmation, and the
packaged management/scoped model quick starts. The deployed stack passed three
existing-catalog browser/MCP tests, 13-section phone/desktop layout, published
port MCP origin checks, real coding through MCP and synthetic Piper/Whisper and
browser voice. The worktree runs source `24ef166`, not the later work-item
changes; the clean image build and deployed checks for those changes remain open.
The backup is in `/private/tmp/aruvi-deploy-24ef166/pre-deploy.db`.

### Nested model-generated work-item updates (in validation)

A real `qwen25-coder-7b-q4` proposal put the requested acceptance criteria
inside `details`. Before this fix, confirmation reported success but left the
criteria unchanged in the disposable database. Work-item update normalization
now accepts supported fields from `fields`, `details` or the top level, rejects
conflicting or malformed values, and rejects empty updates instead of silently
doing nothing. Parser and draft tests cover the nested shape. Repeating the same
real Model Host and MCP scenario with a rebuilt native server updated the
original story after confirmation, with no duplicate. This is one successful
sample; packaged-image and broader real-model reliability validation remain.
At source `a8cc6bd`, the native server repeated the real-model child update
successfully; two focused native browser/MCP checks and the frontend build,
139 frontend tests, terminology guard and production npm audit also passed.
The full native Rust suite passed 363 tests with eight ignored immediately
before the final target-mismatch guard; that guard passed its focused test.
The clean ARM64 and AMD64 image build for this source is still pending.
A deeper parent/child test then exposed selection inference walking past the
selected child to its parent. The inference now keeps the closest work item and
capability; the database regression confirms the selected child, active-run
guard and new descendant all use the intended identity. A further disposable
real Model Host run updated a selected child task, left its parent unchanged and
created no duplicates. A bound selected work item also rejects an explicit model
target naming a different work item; a focused test covers that conflict. A model-created
child with no explicit work type defaults to a task under the selected work
item; a database test verifies its persisted type and parent. A native real
Model Host proposal also created one task under the original selected story
after confirmation, with no additional items.

### Existing work-item Planner binding (in validation)

The web work-item shortcut and MCP `stage_catalog_node` can stage an existing
work item by ID, including its product, catalog and parent-work ancestry. Commit
checks complete work-item snapshots and hierarchy, preserves workspace and other
unmodified fields, and blocks edits while its workflow or CLI run is active.
Selected work-item updates reject ambiguous title matches; a new child is
committed under the selected work item. Manual children of work items default to
task type. Existing work items are updated in place and stale edits roll back
new work and other transaction changes.

A disposable database test covers parent identity, new child placement, stale
snapshot rejection, stale parent and forged ancestry, cross-product staging,
active workflow and CLI rejection, and rollback. The native Rust suite
passed 362 tests with eight ignored; the final manual-child default was added
after that suite. A disposable native server passed two focused browser/MCP
checks: the work shortcut selected the existing story, and MCP renamed the same
story and created a task under it. This has not yet been tested in a packaged
image; a single real-model work-item update is recorded above. Not all
stale/deleted parent, duplicate-title, active-workflow and cross-product cases
have been exercised end to end. Desktop Product Book shortcuts now use ID binding as described above; direct
voice selection still needs the equivalent binding. Full desktop parity,
branch-image deployment, integration validation and staging remain open.

### Nested Planner create fields (in validation)

The packaged real-model existing-area fixture failed safely before confirmation:
the model repeatedly put the capability name under `details`, and the Planner
rejected it after retries. Create actions now promote a bounded set of supported
fields from `details`, reject conflicting or malformed values, and do not promote
model-supplied parent IDs. Subsequent native Model Host attempts included one
success and two safe failures; one failure was traced to a list of examples.
Lists of text examples are now retained as newline-separated text; mixed-type
lists are rejected. Parser tests and a simulated model proposal confirmed that
the requested child is staged and created under the selected area. A native
real-Model-Host repeat then succeeded in two model calls, preserving the area ID
and creating the requested child only after confirmation. This is one sample;
the earlier failures remain evidence of model variability. Packaged-image
validation must be repeated against the latest revision. The full Rust library
suite passed 361 tests with eight ignored after this change.

### Bound Planner catalog updates (in validation)

The shared draft-commit path can now recognize server-format product, area and
capability snapshot bindings and update the bound area or capability in place.
It checks product ownership, ancestry, identity, kind and the complete stored
snapshots within the commit transaction; a missing or changed record rejects the
whole commit. Unbound draft nodes retain their existing create behavior. An
isolated database test covers in-place updates, a new child, preserved fields,
cross-product and parent mismatches, malformed bindings, deleted nodes and stale
product, area and capability snapshots, including transaction rollback.
The native Rust library suite passed 357 tests with eight ignored; the latest
focused test also covered unsupported binding kinds and a JSON round trip.

The server can now stage a product area, capability or feature by product and
node ID, including its ancestor chain, under a session lock and database write
transaction. It preserves existing staged changes and refuses conflicting or
stale nodes. Browser hierarchy Planner actions use this operation; MCP exposes
`aruvi_planner` / `stage_catalog_node`, and a desktop command is available.
Focused tests cover in-place MCP updates, concurrent conflicts, browser draft
preservation and navigation races; the desktop confirmation UI retains a draft
after a conflict. An isolated simulated model also proposed an update to a
staged capability, which was applied to the same ID only after confirmation.
A disposable native Studio server connected to the real local Model Host and
used the browser to stage an existing area, ask `qwen25-coder-7b-q4` for one
capability, and confirm it through MCP. Three model calls produced the requested
proposal; the catalog remained unchanged before confirmation and retained the
original area ID with one new child afterward. This is one successful sample,
not a reliability guarantee, and the image-based fixture remains pending. A full
native browser run passed 56 tests with five fixture
skips; the frontend build and 139 unit tests passed. The Rust suite passed 359
tests with eight ignored, including bounded ancestry, cross-product and
unbound-draft handling. Worktree validation is pending.

The desktop Product Book shortcuts now stage these bindings as described above;
direct voice selection now has the scoped binding described above. Selected existing work items now have the ID-bound path described
above, but it has not completed the client and conflict validation matrix. New unbound
hierarchy proposals still create nodes. Real-model behavior and the full client
matrix remain unverified; do not claim complete selected-catalog parity.

For existing work-item parity, staging must bind the work item and its product,
hierarchy and parent-work ancestry by ID. Confirmation must compare the original
work-item snapshot, preserve workspace, status and execution state, and reject
an active workflow or CLI run where the existing edit rules require it. New
child work must remain attached to the intended existing parent. Duplicate
titles, stale or deleted parents, cross-product IDs, rollback and retries need
browser, MCP and server tests before replacing the current name-based shortcut.

### Scoped Planner action targets (in validation)

Planner responses for a selected product now reject an explicit action target
for a different product, rather than executing or reporting against that target.
Missing or null product targets are filled from the selection. Catalog lookup by
name rejects duplicate exact product names instead of choosing the first; this
can make name-based reports unavailable for duplicates until they carry IDs.
The guard applies to text and repository analysis and validates model output;
the model tool-read scope is separately documented below. Focused tests cover explicit cross-product targets,
duplicate product names and null targets; a simulated model also attempted a
cross-product report and was rejected before any action executed. The native
server build, four browser/MCP Planner checks and the Rust library suite (356
passed, eight ignored) passed. Worktree deployment remains pending.

### Planner product identity on commit (in validation)

Applying a staged design now resolves a persisted product by ID first. A draft
marked as an update is rejected if its linked product no longer exists; it is
not rebound by name. For older create drafts with generated IDs, a unique name
match remains supported, but multiple matching products are rejected instead
of silently selecting one. Database errors are no longer treated as missing
products. A disposable database test checks that ambiguous and missing update
targets leave both same-name products unchanged and that an exact ID updates
only its product. Broader regression and deployment checks are pending. This
does not yet bind existing product areas or capabilities to draft nodes.
The native Planner turn regression group passed 23 tests; the full Rust library
suite passed 355 tests with eight ignored.

Selected-catalog migration work, with newer implementation evidence at the top
of this file:

1. Define a server-owned catalog context containing product and node IDs, node
   kind and ancestry. Validate ownership and reject missing or changed targets;
   do not substitute a same-name node.
2. Stage existing nodes with their original values and identity separately from
   newly proposed nodes. Preserve an existing staged design when changing
   context, and make that state reviewable before applying it.
3. Apply updates to the bound records under the same transaction as new child
   creation, checking the stored snapshot for conflicting concurrent edits or
   moves. A rejected operation must leave the complete draft and catalog intact.
4. Carry the context through web, desktop, MCP and voice as applicable; test
   duplicate names, nested nodes, stale snapshots, cross-product IDs, deleted
   targets, failures and retry, as well as real-model behavior. Existing legacy
   drafts and explicitly unscoped requests need documented compatibility.

### Scoped Planner model tool reads (in validation)

Planner model tool calls for a selected product now resolve its tree and work
list by the selected product ID. An omitted tool argument stays within that
product, and a different product name is rejected. This prevents a scoped
model turn from receiving another product's data because of an omitted or
incorrect tool argument, including when product names are duplicated. Explicitly
unscoped sessions retain their existing behavior. This protects tool reads; it
does not supply the separate selected catalog-node identity described below or
eliminate the need to review model-generated actions. An isolated database test
covered duplicate names, missing names, cross-product attempts and unscoped
compatibility. A simulated provider made successive tool calls and received
only the selected product's work and a rejection for another product. The Rust
library suite passed 354 tests with eight ignored. Deployment validation remains
pending.

### Planner product-scope draft protection (in validation)

Planner text, voice and repository-analysis turns now reject a selected product
that conflicts with a staged draft before changing the draft or its selection.
Web, desktop and MCP confirmation pass an optional product scope through the
same guard. The browser retains a failed text request for correction. An
explicit voice clear remains available to discard a staged draft deliberately.
Mobile confirmation accepts legacy empty bodies; a nonempty malformed request
must be rejected rather than interpreted as an unscoped confirmation. Existing
clients that omit product scope remain unscoped; unknown confirmation fields
are rejected. A draft marked as an update cannot fall back by name if its linked
product has disappeared. Older create drafts with a generated root ID can still
fall back to a unique root name; ambiguous same-name matches are rejected.

An isolated Rust test covers same-name persisted products, unchanged stored
draft and selection, text, voice, repository analysis, confirmation, legacy root
matching and explicit clear. Browser/MCP fixtures cover scoped rejection and
unscoped confirmation compatibility, and reject malformed or misspelled scope
fields. The configured native browser suite passed 53 tests with five skips;
the frontend build and 139 frontend unit tests passed. A mocked desktop Planner
test confirmed that its confirmation call carries the selected product. Final
Rust regression and worktree deployment remain pending.

### Contextual Planner actions (in validation)

Browser Products, hierarchy nodes and selected work prepare contextual
improvement and child/story planning requests. Hierarchy actions now stage the
selected catalog node and its ancestors; other shortcuts clear an unrelated
selected Planner draft node. They do not send a request automatically and ask
before replacing unsent text. A missing selected product
requires an explicit scope rather than silently becoming unscoped. A disposable
browser/MCP fixture covers product, area, capability and work actions, declined
replacement and the outgoing scoped turn. The native server build and targeted
tests passed. The configured native browser suite passed 51 tests with five
fixture-dependent skips. Worktree deployment is pending; this does not prove
real-model or native-window parity. Selected existing work items are still
identified by prompt text rather than a validated catalog ID. Do not treat the
shortcuts as complete selected-context parity.

### Product hierarchy to work navigation

The web product tree now offers a direct action to view top-level work for an
area or capability. It clears an existing status filter while preserving the
unsubmitted work title. Returning to Products after Work now loads the selected
product's summary, including when the product changed in Work. A disposable
browser fixture covers both hierarchy levels, draft preservation, the filter,
pagination, and product switching. The configured native browser suite passed
49 tests with five fixture-dependent skips. The native Rust library suite passed
351 tests with eight ignored; frontend build, terminology check and all 139
frontend unit tests passed. The mocked desktop browser suite passed 74 tests
with installed Chrome and one worker. A two-worker attempt reported all cases
passing but did not exit, so it was stopped. A further
source comparison found desktop product-overview planner shortcuts that are
not yet represented by equivalent contextual web actions; see the parity audit.

Clean ARM64 and AMD64 image builds passed for `a09e82d`. The worktree uses a
derived candidate containing its checksum-verified ARM64 server on the prior
runtime, not the full clean image. Candidate image ID is
`sha256:3ecd411b73c677b002ecd0d7468fe8a5cab9e122512bd9e68328ac9d3ad214f0`;
server SHA-256 is
`c68963b465b3740c573332cac1e0678732cc871c626848d5d4d9bc4e957b9162`.
Isolated candidate validation passed 62 workflow tests, 53 browser tests with
one skip, PDF isolation and outage checks, simulated CI access, and real Model
Host discovery, coding, stream cancellation and scoped-credential checks.
After an active-job check and verified database backup, the worktree app and PDF
containers were updated. Restart acceptance passed for product persistence,
MCP, mobile authorization and PDF; deployed navigation, all 13 sections at
phone and desktop widths, origin checks, real MCP coding and speech, and browser
continuous voice with synthetic audio also passed. The prior image is retained
as `aruvi-studio-worktree-backup:pre-a09e82d`. This is not staging acceptance,
physical audio validation, or complete desktop parity.

### Hierarchy-scoped work browsing: branch validation

The desktop product view can show top-level stories for a selected feature;
the web Work view previously exposed only product-wide and status-filtered
lists. It now loads hierarchy choices separately from the creation draft and
requests top-level work directly attached to the chosen area or capability.
The authenticated mobile endpoint accepts paired source-node filters and an
optional top-level flag. MCP `list_work_items` also accepts `top_level_only`
with and without pagination; the first-class `work_items.list` tool advertises
`topLevelOnly`. Both APIs retain their prior defaults. Reordering
is disabled when either filter is active. An opened child can remain selected
outside the filtered list if it belongs to the selected scope; the page reports
that selection even when the filtered top-level list is empty.

A disposable native browser/MCP/API fixture covered 101 scoped top-level items,
pagination, status filtering, children, cross-product isolation, authorization,
invalid input, legacy MCP defaults, stale page responses and changing product
while hierarchy choices load, including at 390×844 without document overflow.
It also checked that an area filter excludes work directly attached to nested
capabilities and vice versa. First-class MCP discovery and a first-class scoped
query were also checked.
Lists use offsets and are not stable snapshots
under concurrent changes. The configured native browser suite passed 49 tests
with five fixture-dependent skips; the native Rust library suite passed 351
tests with eight ignored, including after the empty-list selection and MCP
discovery fixes. This is not full product-screen parity.

Clean ARM64 and AMD64 image validation passed for `265d7c8`. The worktree
candidate combines its checksum-verified ARM64 server with the prior runtime
image; it is not the complete clean image. Candidate image ID is
`sha256:fedd68b6de05ee74c256dfb6f9be9c6a485569ca2252e6bced63900ea15475a4`
and server SHA-256 is
`31a6bf2d8174992c15312da0d3d9f31881622ed560167f23956d63d4fab3d8c3`.
Isolated workflow, browser, PDF and simulated-CI suites and real Model Host
quick-start, cancellation and scoped-credential checks passed. After an
active-job check and verified database backup, the app and PDF containers were
updated; restart acceptance verified product persistence, MCP, mobile
authorization and PDF. The deployed scoped-work browser/MCP/API fixture,
hierarchy and child-work tests, all 13 sections at phone and desktop widths,
MCP origin checks, real local coding and speech through MCP, and continuous
browser voice with synthetic audio passed. The previous image remains tagged
for rollback. Physical desktop and audio, live third-party providers, deployed
Aruvici, Mac integration and VPS staging remain unverified.

### Real-model multi-file delivery revalidation

The currently deployed worktree image passed another disposable multi-file
workflow using `qwen25-coder-7b-q4` through the real native Model Host. Browser
approval advanced the plan and test gates; the disposable Git remote stayed
unchanged before review, and independent generated-code and syntax checks passed
before delivery. The work-item workspace override received the generated files
while the product default workspace remained unchanged. This is one model sample
using a management-capable credential; it does not establish general coding
reliability, physical desktop interaction or staging acceptance.

### Selected work-item metadata: branch validation

The web work-item detail now shows the selected item's type, priority and
complexity, which the desktop story detail displays. A native server build and
three disposable browser tests passed, including creating a high-priority,
very-high-complexity bug and checking its displayed metadata. This does not
establish full work-item parity. A configured native browser run passed 48 tests and skipped five that
require additional fixtures. The native Rust library suite passed 351 tests
with eight ignored.

Clean ARM64 and AMD64 image validation passed for `651cd5b`. The worktree
candidate combines its checksum-verified ARM64 server with the prior runtime
image; it is not the complete clean image. Candidate image ID is
`sha256:e1287236fe708ef9c258a87552671a21dd4bbd12f1ad7b0ba33b50bcf4d3dbc0`
and server SHA-256 is
`d27f2ce43bc23d5d7e9995bf6a8e5fd372214276d874d80810110a8dde551093`.
Isolated workflow, browser, PDF and simulated-CI suites and real Model Host
quick-start, cancellation and scoped-credential checks passed. After an
active-job check and verified database backup, the app and PDF containers were
updated; restart acceptance verified product persistence, MCP, mobile
authorization and PDF. The deployed work-item and child-action browser tests,
all 13 sections at phone and desktop widths, MCP origin checks, real local
coding and speech through MCP, and continuous browser voice with synthetic
audio passed. The previous image remains tagged for rollback. Physical desktop
and audio, live third-party providers, deployed Aruvici, Mac integration and
VPS staging remain unverified.

### Rust advisory revalidation: 2026-11-22

Using the locally available advisory database at revision `d1fe6ac3e`,
`cargo-audit` reported no vulnerabilities or warnings for the independent
consumer lockfile. The Studio lockfile reported one vulnerability,
`RUSTSEC-2023-0071` for RSA, and 14 unmaintained and two unsound warnings.
`cargo tree -i rsa` found no selected path for the current Studio configuration.
A subsequent offline recheck with `--all-features --target all` also found no
selected path for this manifest and toolchain. This does not resolve the
lockfile advisory or prove other manifests and toolchains are unaffected.
Release review of the warnings and locally patched SQLx remains open.

### Child task actions: branch validation

The browser parent-work list now offers direct edit and delete actions for each
child, as the desktop story view does. Editing opens the existing guarded task
form. Deletion asks for confirmation and uses the loaded child as the existing
server-side stale-data baseline; the list is refreshed afterward. Cross-product
legacy children remain disabled. A native server build and disposable browser
tests passed edit/save, cancelled deletion, a concurrent MCP edit rejected by
the delete endpoint, confirmed deletion and 101-child paging. Physical desktop
acceptance remains open.
The broader native browser run passed 31 tests and skipped 22 fixture-dependent
cases. An earlier attempt enabled all disposable-container cases against the
native fixture: 44 passed, five skipped and four failed because that fixture
lacked the packaged Monaco assets, repository paths and configured proxy origin.
All four subsequently passed against the native server with the required assets,
temporary repository paths and origin configuration. The workspace-choice test
now accepts fixture paths while retaining its container defaults. A subsequent
combined native run with those settings passed 48 browser tests and skipped five
that need additional fixtures. The full native Rust library suite passed 351
tests with eight ignored.

Clean ARM64 and AMD64 image validation passed for `285a92f`. The worktree
candidate combines its checksum-verified ARM64 server with the prior runtime
image; it is not the complete clean image. Candidate image ID is
`sha256:decf478c14d1428cfe29863cdbf03dd08818d2b75e6c8b84c5e21f72a6c94ad1`
and server SHA-256 is
`470ea4b1c7d80988984ecab3ff6d7e3cd78ac8139dfbf2b5aa40966a735a1cd0`.
Isolated workflow, browser, PDF and simulated-CI tests and real Model Host
quick-start, cancellation and scoped-credential checks passed. After an
active-job check and verified database backup, the app and PDF containers
were updated; restart acceptance verified product persistence, MCP, mobile
authorization and PDF. The deployed child-action and 101-child browser tests,
all 13 sections at phone and desktop widths, MCP origin checks, real local
coding and speech through MCP, and continuous browser voice with synthetic
audio passed. The previous image remains tagged for rollback. Physical desktop
and audio, live third-party providers, deployed Aruvici, Mac integration and VPS
staging remain unverified.

### Independent model-client revalidation

The packaged client passed 67 tests, and its independent consumer passed 32
offline tests. Pin checks confirmed that the consumer's Git revision still
matches the client manifest, license and sources. Against the native integration
Model Host, that pinned consumer passed discovery, completion, streaming,
token-limit handling and synthetic Piper-to-Whisper speech. These checks do not
establish live third-party provider compatibility or physical audio behavior.
The same 32 consumer tests also passed offline in an ARM64 Linux container with
read-only dependency caches and no network. A separately built ARM64 Linux probe
then passed real Model Host discovery, text completion, streaming, token-limit
handling and synthetic speech generation/transcription. Hosted AMD64 CI run
`45038751154` passed the independent-consumer suite. Run `45040193739` built a
checksummed x86-64 probe from the same pinned consumer; under Docker Desktop's
AMD64 emulation, it also passed real Model Host discovery, completion, streaming,
token-limit handling and synthetic speech. This does not establish live
third-party provider compatibility.

A native x86-64 VPS attempt verified the host's compatible glibc and the copied
probe's checksum, but the SSH server rejected the requested loopback remote
forward. The model probe therefore did not run successfully there. Temporary
probe files were removed; no staging or production service was changed. A
subsequent native x86-64 probe used the existing loopback staging Model Host
instead. Running as an unprivileged user, the checksum-verified pinned client
passed discovery, completion, streaming and token-limit handling with the
`smol-test` model. The temporary binary was removed. The staging model host may
record normal inference telemetry; no service configuration or deployment was
changed. That host did not advertise the required pair of speech models, so
native AMD64 speech remains unverified.

### Child-work details: branch validation

The web parent-work list now displays each child's priority, complexity and
description alongside its title and status, matching information available in
the desktop story task list. Descriptions are rendered as text. A native server
build and two disposable browser tests passed, including 101-child pagination,
phone-width overflow and an HTML-like description. This does not establish
complete story-screen parity.
The frontend production build, all 139 frontend tests, terminology check and
production npm dependency audit (zero vulnerabilities) also passed.

Both clean ARM64 and AMD64 image validations passed for `d86eb04`. The worktree
candidate combines the checksum-verified ARM64 server with the prior runtime
image; it is not the complete clean image. Candidate image ID is
`sha256:c24825a4620db9e216ff68038a01ad655466edd851a359deca36066cfb69f5a6`
and server SHA-256 is
`2ad1fef25d91f443761a44b7c72a9799bfe6a2d327ed1ca34ef741be62905031`.
Isolated workflow, browser, PDF and simulated-CI checks passed, as did real
Model Host quick-start, stream cancellation and scoped-credential checks.
After a checked database backup and active-job check, the app and PDF services
were updated. Restart acceptance verified product persistence, MCP, mobile
authorization and PDF. Deployed browser hierarchy and 101-child tests, all
13 sections at phone and desktop sizes, MCP origin, real local coding and
speech through MCP, and continuous browser voice with synthetic audio passed.
The previous image remains tagged for rollback. Physical desktop and audio,
live third-party providers, deployed Aruvici, Mac integration and VPS staging
remain unverified.

### Off-page work selection: branch validation

Refreshing the backlog now checks an off-page selection against the server and
keeps it when it still belongs to the selected product and matches the status
filter. Missing work returns 404 and falls back to a loaded item; transient
lookup failures preserve the selection and show an error. A response for an
older selection cannot replace a newer selection. The interface indicates when
the selected item is outside the loaded page. A native browser fixture covered
101 children, refresh, a simulated lookup failure, a selection race and status
filtering. Three focused native browser tests passed; the native Rust library
suite passed 351 tests with eight ignored. Both hosted test workflows and the
clean ARM64/AMD64 image workflow passed for `76d08fa`. The deployed worktree
candidate uses the checksum-verified ARM64 server from that image on the prior
runtime image, rather than the full clean image. Its image ID is
`sha256:6ba15c7996131a5accbcf22d5150e613d3a5922c4619ba81ac726ab961881a97`
and its server SHA-256 is
`eea10f4828372d3ae80e54ab02fa92da901a48942d15d5f24100016720316ec7`.
The candidate passed isolated workflow, browser, PDF and simulated-CI suites,
plus real Model Host browser chat, cancellation and scoped-credential checks.

After a checked database backup and an active-job check, the worktree app and
PDF containers were updated. Restart acceptance verified product persistence,
MCP, mobile authorization and PDF. The deployed browser passed hierarchy and
101-child navigation tests, all 13 sections at phone and desktop sizes, and
published-port MCP origin checks. Real local coding and speech through MCP and
continuous browser voice with synthetic audio passed. The previous image is
tagged for rollback. Physical desktop and audio, live third-party providers,
deployed Aruvici, Mac integration and VPS staging remain unverified.

### Child-work navigation parity: branch validation

The desktop story view lists its child tasks, while the web Work view previously
required the user to find children in the product-wide backlog. The web Work
detail now loads direct children in pages of 50, opens a selected child, opens
its parent after checking product agreement, and can set the selected item as
the parent for a new work draft without clearing the draft title. The new
authenticated endpoint shares the existing child-work query. Pagination uses
offsets, not a stable snapshot: concurrent inserts, deletions or reordering can
shift later pages. Legacy cross-product relationships are displayed but cannot
be opened through this control. Off-page selection refresh behavior is described
in the later checkpoint above.

A native Rust test checked authentication, invalid offsets, missing parents
and 51 items across two pages. A disposable native server and headless browser
checked child and parent navigation, shortcut creation with inherited scope,
preserved draft title, and two-page rendering of 51 real children, including at
a 390×844 viewport without document overflow. A delayed child response was
discarded after selecting a different work item. The full native Rust library
suite passed 351 tests with eight ignored.

Hosted test workflows `45034028483` and `45034032766` passed; clean ARM64 and
AMD64 image validation in run `45034028486` passed for source `5e72811`. Later
commits add only tests and checkpoints. The worktree candidate used the
hash-verified ARM64 server from the clean image on the existing runtime image,
so it is derived rather than the complete clean image. Its image ID is
`sha256:8d953c4faf0fb68f6f278ae9ae6d8ff62a3d2d59d9539d574e12f1453762e294`;
the server SHA-256 is
`bd0f896ce8312e3c3d8581550beebbf58cf2d4358d53c9c19231b7884cf5d562`.
The candidate passed 62 workflow tests, 52 browser tests (one skipped), PDF
isolation and outage checks, simulated CI, and the real-host packaged quick
start and stream cancellation. The scoped-credential fixture passed.

After checking active jobs and backing up the database, the worktree app and
PDF containers were updated. Restart acceptance checked product persistence,
MCP, mobile authorization and PDF. The deployed browser passed child/parent
navigation, shortcut creation and 51-child paging with disposable work items
and archived products. Chrome checked all 13 sections and published-port MCP
origin rules; real local coding and synthetic speech passed. The previous image
remains tagged for rollback. Physical desktop and audio, live third-party
providers, deployed Aruvici, Mac integration and VPS staging remain unverified.

### Hierarchy creation transaction: branch validation

Browser hierarchy creation previously checked product and area scope before
dispatching a separate catalog insert. It now reserves the SQLite writer before
checking scope and keeps the same transaction for hierarchy validation, sort
allocation and insertion. The shared desktop/MCP area and capability creation
functions also reserve the writer through sort allocation and insertion.
The planner's existing in-transaction creation continues to use the shared
connection helpers. These reservations coordinate SQLite writers using the
same database; they do not make a multi-step planner or template operation
atomic as a whole.

A Rust race fixture held a competing area move and verified that a browser
request waited, rejected the changed scope and created no child. Simultaneous
browser and MCP area and capability creation produced distinct sibling sort
positions. The full native Rust library suite passed 350 tests with eight
ignored, and the native browser creation and ordering flows passed. A separate
two-container Linux fixture reproduced an incorrect cross-product creation on
the prior worktree image, then rejected it on the fixed candidate. It also
verified distinct sort positions from concurrent browser and MCP creation
across the two servers. The fixture uses its own disposable volume and tokens.
Hosted test workflows `45031694350` and `45031698565` passed; clean ARM64 and
AMD64 image validation in run `45031694352` passed for source `3e08b81`.
Later commits add only the repeatable two-container fixture and checkpoint
material. The worktree candidate used the hash-verified ARM64 server from the
clean image on the existing runtime image, so it is derived rather than the
complete clean image. Its image ID is
`sha256:901fd1d76699ab14298ee1bbb8265a0f82e8f8bca2eb10f6ee04eb915edce2ef`;
the server SHA-256 is
`27c6a7eaae8d6bbb6c9cd7a6bb886d92f0fa3d8a4a6ec5a1f3fc9e28cbdf4676`.
The candidate passed 62 workflow tests, 51 browser tests (one skipped), PDF
isolation and outage checks, simulated CI, and the real-host packaged quick
start and stream cancellation. The scoped-credential fixture passed.

After checking active jobs and backing up the database, the worktree app and
PDF containers were updated. Restart acceptance checked product persistence,
MCP, mobile authorization and PDF. The deployed branch passed browser
hierarchy creation and ordering at phone and desktop widths using disposable,
archived products. Chrome checked all 13 sections and published-port MCP
origin rules; real local coding and synthetic speech passed. The previous image
remains tagged for rollback. Physical desktop and audio, live third-party
providers, deployed Aruvici, Mac integration and VPS staging remain unverified.

### Hierarchy creation details parity: branch validation

The desktop creation forms accept a product-area description and, for a
capability or feature, a description, acceptance criteria and technical notes.
The browser creation forms now accept those fields, and the mobile API forwards
them to the catalog persistence layer. They are optional for older clients;
criteria and technical notes are rejected for a product area. The later
transaction checkpoint covers the scope-check race.

A disposable native server and headless browser created all three hierarchy
levels, checked the stored values through the product tree and MCP, and checked
unauthenticated, wrong-product and invalid-field requests. Creation was also
exercised at 390×844 without document overflow; the ordering regression passed.
The first browser run revealed ambiguous accessible labels and selectors; the
subsequent run passed after the optional-field labels were clarified. The full
native Rust library suite passed 349 tests with eight ignored, and the product
terminology check passed.

Hosted test workflows `45029526022` and `45029531077` passed; clean ARM64 and
AMD64 image validation in run `45029526024` passed for source `71300e8`. Later
commit `c8dbf7e` only records the native checks. The worktree candidate used
the hash-verified ARM64 server from the clean image on the existing runtime
image, so it is derived rather than the complete clean image. Its image ID is
`sha256:860d1024ec4ac3cb336b9bb874028cb76417b39ad9c9284114cff11a31071391`;
the server SHA-256 is
`d6606a9deab8dc9906b10a2caa2567a99aff17cc4188c0df6ab08fb421758984`.
The candidate passed 62 workflow tests, 51 browser tests (one skipped), PDF
isolation and outage checks, simulated CI, and the real-host packaged quick
start and stream cancellation. The scoped-credential fixture passed.

After checking active jobs and backing up the database, the worktree app and
PDF containers were updated. Restart acceptance checked product persistence,
MCP, mobile authorization and PDF. Creation and ordering were then verified
in Chrome against the deployed branch with disposable, archived products at
desktop and phone widths; MCP confirmed the created details. Chrome checked all
13 sections and published-port MCP origin rules; real local coding and synthetic
speech passed. The previous image remains tagged for rollback. Physical desktop
and audio, live third-party providers, deployed Aruvici, Mac integration and
VPS staging remain unverified.

### Product hierarchy ordering parity: branch validation

Desktop supports reordering product areas, capabilities and features, but the
browser did not. The product tree now offers move-up and move-down buttons for
each sibling group of at most 1,000 items. The authenticated endpoint compares
the complete displayed sibling order, checks product and parent scope, and
applies the new permutation under one SQLite write transaction. A stale order
is rejected rather than overwriting a concurrent edit. MCP exposes the same
guard as `aruvi_catalog.reorder_hierarchy_checked` and
`catalog.hierarchy.reorder_checked`. The legacy desktop and MCP reorder calls
remain compatible and do not gain this conflict check. Direct SQL writers and
older clients are not required to use it; separate changes after a successful
request remain possible.

A focused Rust test checked authentication, invalid permutations, cross-product
scope, stale requests, both guarded MCP names, and rollback after an injected
failure. A disposable native server and headless browser reordered areas,
capabilities and features and rejected a stale browser move after an MCP edit.
The initial browser run exposed a stale status-message timing issue; the final
run passed after adding an updating state. The full native Rust library suite
passed 349 tests with eight ignored, followed by a focused test confirming that
only one of two concurrent reorder requests succeeds. A repeat also exercised
the capability and feature controls at 390×844 without document overflow.
Hosted test workflows `45027432866` and `45027437164` passed; clean ARM64 and
AMD64 image validation in run `45027432925` passed for source `ba815c1`.
Later commit `42b41f3` adds only the narrow-screen test and checkpoint. The local
branch candidate used the hash-verified ARM64 server from the clean image on
the existing runtime image, so it is derived rather than the complete clean
image. Its image ID is
`sha256:37de634fbb22607ef76d661cf69510a01728b496d27ab0700f13526daaebe186`;
the server SHA-256 is
`43c54b06f7c1cd8a80570195925fe7eddda921f74db1fdb7d9e0e894718a7b25`.
The candidate passed 62 workflow tests, 51 browser tests (one skipped),
simulated CI, PDF isolation and outage checks, and real-host packaged model
quick start and stream cancellation. A scoped-credential fixture passed.

After checking active jobs and backing up the database, the worktree app and
PDF containers were updated. Restart acceptance checked product persistence,
MCP, mobile authorization and PDF. The hierarchy ordering test then ran against
the deployed branch with a disposable, archived product and passed for all
three hierarchy levels, a stale MCP conflict and a phone-sized viewport.
Chrome checked all 13 sections at phone and desktop widths and published-port
MCP origin rules; real local coding and synthetic speech passed. The previous
image remains tagged for rollback. Physical desktop and audio, live third-party
providers, deployed Aruvici, Mac integration and VPS staging remain unverified.

### MCP file digest workspace snapshot: branch validation

`aruvi_repositories.get_repository_file_sha256` and
`repositories.files.get_sha256` now return `workspace_root` alongside the
existing `sha256`, captured while holding the SQLite workspace reservation.
Either name accepts an optional expected root and rejects a changed path. This
lets a client pass the paired digest and root to file Copilot without an
independent root lookup. It coordinates cooperating Studio processes only;
external filesystem changes can still race the file read, and older callers
that omit the expected root do not detect an earlier path change. Existing hash
response consumers can continue to use `sha256`.

Focused Rust tests covered both MCP names, discovery, unchanged hashes and
stale-root rejection. A disposable native server and browser fixture verified
the returned pair and rejection while another process held a workspace change.
The full native Rust library suite passed 348 tests with eight ignored. The
headless guide documents the paired values.

Hosted test workflows `45024867100` and `45024871343` passed; clean ARM64 and
AMD64 image validation in run `45024867091` passed for source `0bcec7f`. Later
commits add only test and checkpoint material. The worktree candidate used the
hash-verified ARM64 server from the clean image on the existing runtime image,
so it is derived rather than the complete clean image. Its image ID is
`sha256:91350261778367e7fd54df8d0afb3dd8dd7bc785d3a57621dd210edd339ab57a`;
the server SHA-256 is
`9fe71ac99bb2a9b83e1e50e8ee7ddfda8db8fa0e701893f3c0537d3958227f05`.
It passed 62 workflow tests, 50 browser tests (one skipped), simulated CI, and
PDF isolation and outage checks. In a disposable real Model Host fixture, the
paired MCP snapshot was used for web and MCP file chat, patch preview and
application; a browser discussed an unsaved buffer and applied a reviewed real
model proposal. This is one model sample using a management-capable credential.

After an active-job check and verified database backup, the app and PDF
containers were updated. Restart acceptance checked product persistence, MCP,
mobile authorization and PDF; Chrome checked all 13 sections at phone and
desktop widths and published-port MCP origin rules. Real local coding, MCP
speech with synthetic audio and continuous browser voice with synthetic audio
passed. The previous image is tagged for rollback. Physical desktop and audio,
live third-party providers, deployed Aruvici, Mac integration and VPS staging
remain unverified.

### File Copilot workspace-root guard: branch validation

File Copilot previously checked the opened file's SHA-256 but did not bind
the request to the opened repository root. If a repository was redirected to
another root containing identical file bytes, browser or MCP Copilot could use
that other workspace without detecting the change. Browser file Copilot now
sends its captured root. Buffered and streaming requests compare the optional
expected root and read the file while holding the same SQLite write reservation
used by other guarded workspace operations; they release it before calling the
provider. MCP `run_file_copilot` accepts `expected_root` (or `expectedRoot`),
while older clients without it retain their previous path behavior. The lock
coordinates cooperating Studio processes, not older binaries, direct database
writes, or external filesystem writers; the guard does not prevent changes after
the file snapshot is read.

A focused Rust test used two roots with identical contents to reject stale
buffered, streaming and MCP requests, and checked a matching root passed the
guard. A disposable native server and headless Chrome repeated the browser
buffered and streaming checks after another process changed the path; an
existing editor test also passed. The full native Rust library suite passed
348 tests with eight ignored. The server guide now describes current
unsaved-file, streaming and patch behavior. The fixture also sent a buffered
request while another process held the SQLite reservation and changed the root;
the request waited and rejected the newly stale root.

Hosted test workflows `45022991016` and `45022996086` passed; clean ARM64 and
AMD64 image validation in run `45022990959` passed for source `3dde299`. Later
commits add only test and checkpoint material. The local branch candidate used
the hash-verified ARM64 server from the clean image on the existing runtime
image, so it is derived rather than the complete clean image. Its image ID is
`sha256:6ebaa34f24792d4fd51c8ba20cca5e17ecb112ec7de6eed735d465fc50fd73ab`;
the server SHA-256 is
`16f93f8ab99cc2dd550891292394e0c754730f4545a4ce1a51a7a855c90ccc78`.
It passed 62 workflow tests, 50 browser tests (one skipped), simulated CI,
PDF isolation and outage checks, and real-host packaged model quick start and
stream cancellation. A separate scoped-credential fixture passed.

After checking active jobs and backing up the database, the worktree app and
PDF containers were updated. Product persistence, MCP, mobile authorization
and PDF checks passed after restart; Chrome checked all 13 sections at phone
and desktop widths and the published-port MCP origin. Real local coding and
synthetic Piper/Whisper speech passed through MCP, as did continuous browser
voice with synthetic audio. The previous image remains tagged for rollback.
Physical desktop and microphone parity, live third-party providers, real
Aruvici, Mac integration and VPS staging remain unverified.

### Real-model delivery revalidation after URL update

Using the branch image
`sha256:62f6b86206c231d9f6057749f901e8df483bac3ef03d344a80895958efa9341e`,
the disposable multi-file workflow used `qwen25-coder-7b-q4` on the real
native Model Host. Headless Chrome approved the plan and test gates; the model
created both linked modules, the workflow syntax gate passed, and an independent
network-isolated behavior and import check passed before delivery. The
disposable Git remote remained unchanged before review and received the result
after approval. The work-item workspace override was used and the default
workspace remained untouched. This is one successful model sample using a
management-capable host credential, not proof of general model reliability,
physical desktop parity, real Aruvici or staging acceptance. Repeat with
`ARUVI_CODING_TEST_MODEL=qwen25-coder-7b-q4 bash scripts/test
host-coding-workflow --scenario multi-file --json-mode --workspace-override
--non-coding-max-tokens 4096 --browser-approvals`.

### URL dependency security update: branch validation

The refreshed RustSec database at `d1fe6ac3eba823a3515e849045f36dc34543885d`
reports [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592.html)
for `url` 2.5.8: deeply nested `blob:` origins can overflow the stack. Studio's
MCP origin check rejects non-HTTP(S) schemes before calling `origin()`, but `url`
is also selected by other dependencies; this source observation is not a
complete reachability audit. The Studio and independent-consumer lockfiles now
select `url` 2.5.9 and `form_urlencoded` 1.2.3. The shared client directly
requires and uses `url` 2.5.9 or later in the 2.x series, so normal new
resolutions include the fix; consumers must still audit their own complete
lockfiles and other dependency versions.

The packaged shared client passed 67 tests, including a deeply nested blob
origin regression. The Studio MCP origin guard also rejected a 10,000-prefix
blob origin in a focused native test. An audit of the updated Studio lockfile
no longer reports the URL advisory, but still reports `RUSTSEC-2023-0071` for
`rsa` 0.9.10,
14 unmaintained warnings and two unsound warnings. The updated independent
consumer lockfile scan reported no vulnerabilities or warnings. `npm audit`
reported no vulnerabilities. The native Studio Rust suite passed 348 tests
(eight ignored). The independent consumer was repinned to
`484cce1f698be34c7ae901717640e6ad299deb95`, matching the client source and
manifest; its 32 offline tests and lockfile scan passed. The pinned client also
passed real 7B coding-host discovery, completion, streaming and token-limit
checks, and the native integration host passed those checks with
`qwen-05b-comparison` plus synthetic Piper/Whisper. Both hosts used
management-capable credentials.

Hosted test run `45020572278` passed, as did the clean ARM64 and AMD64 image
checks in run `45020572317`, for source `a72b06e63d15847f3f0492af39cc1e33eb26e725`.
The later `da57b86` adds only a test and checkpoint documentation. The local
worktree candidate used the hash-verified ARM64 server from that clean image
on the existing runtime image; it is a derived image, not the complete clean
image. Its image ID is
`sha256:62f6b86206c231d9f6057749f901e8df483bac3ef03d344a80895958efa9341e`.
The server SHA-256 is
`10f5254bffcfc61fdf443c6332bb6ee700d59d8c4c5dd35596995fb22055d3fb`.

The derived candidate passed 62 workflow tests, 50 browser tests (one skipped),
the simulated CI fixture, PDF isolation and outage checks, real-host packaged
model quick start and stream cancellation, and a scoped-credential fixture.
After checking for active jobs and backing up the database, the worktree app
and PDF containers were updated. Product persistence, MCP, mobile
authorization and PDF checks passed after restart. Host Chrome checked all 13
sections at phone and desktop widths and verified browser-origin MCP checks.
Real local-model coding, MCP speech with synthetic audio, and continuous browser
voice with synthetic audio passed. The prior image remains tagged for rollback.
These checks do not establish physical desktop or microphone parity, live
third-party provider behavior, real Aruvici, Mac integration or VPS staging.

### Native Model Host watcher and Studio outages

The opt-in native-host watcher previously checked only the host's endpoint and
process identity after initial setup. A Studio outage with an unchanged host
was not detected, so the watcher could report no error and skip revalidation.
It now probes Studio's MCP provider list while the host is unchanged. A failed
probe follows the existing retry path and revalidates after Studio returns,
without rotating an unchanged host credential. The helper remains a foreground
process and does not start automatically. The read-only probe checks
reachability, not provider contents or credential changes; an outage entirely
between polls can be missed. Revalidation has the helper's existing provider
ownership and completion-profile behavior.

Twenty native synchronization tests passed, including a simulated Studio MCP
failure and recovery, unchanged-token behavior, malformed responses and
secret-free errors. The read-only MCP probe passed against the running branch.
No running service was restarted for this check, so it is not live restart or
integration/staging acceptance.

### Independent client native Model Host probe

The independent consumer remains Git-pinned at
`1d8df226a22e7c4e0ddd21c3e46a654c410ca21f`; its source, manifest and lockfile
pin checks passed. An initial offline test could not check out that revision
because it was absent from this Mac's Git cache. After an online locked fetch,
all 32 independent consumer tests passed offline. The packaged client also
passed 66 tests from its extracted package. These are not live cloud-provider
tests or a published client release.

The independent pinned client then passed discovery, completion, streaming and
token-limit handling against the real `qwen25-coder-7b-q4` coding-validation
host. Against the native integration host it passed the same checks with
`qwen-05b-comparison` plus a synthetic `piper-ljspeech` / `whisper-tiny-metal`
speech round trip. A 7B request against the integration host failed as expected
because that host did not advertise the model. The main checkout's worktree
profile had no available native configuration; the separately registered
coding-validation worktree was used. Both real hosts used management-capable
credentials. This does not establish physical audio, model quality, scoped
production credentials or Mac Studio integration acceptance.

`bash scripts/test host-shared-client ... --native` now builds the locked pinned
consumer offline and runs it as the current user without a Docker build, with
the token passed on stdin. A default Docker probe remains available with its
read-only non-root restrictions. The native mode passed against both hosts,
rejected an unadvertised model without printing provider output, and ignored
inherited voice/JSON probe options when not requested. It is not a sandbox.

### Work-item findings in web review: branch validation

Desktop review displays finding counts and severity, and MCP already returns
the work item's findings, but browser delivery omitted them. The authenticated
delivery response now uses the same Rust query, and browser review displays each
finding's title, severity, category, status, blocking flag, description and any
follow-up ID as text. It does not change or resolve findings. The query remains
unbounded, like the desktop/MCP list, and the independently loaded delivery
sections do not form a single database snapshot.

The native HTTP fixture verifies authorization and returned findings. A
disposable native server/browser fixture checks that the browser and MCP return
the same work-item-scoped findings, excludes a second item's finding, and
renders an HTML-looking title as text. A separate simulated-response browser
test covers the rendering in the remote suite. The frontend suite passed 139
tests, the frontend build passed, and the native Rust suite passed 348 tests
with eight ignored. Hosted test run `45017718956` passed, and clean-image run
`45017718948` passed on ARM64 and AMD64: each ran 62 workflow tests, 50 remote
browser tests (one skipped), PDF isolation/outage and simulated CI. The remote
findings rendering fixture supplies a simulated delivery response.

The packaged shared client passed 66 tests from its packaged source; its
consumer pin and the SQLx vendor-provenance checks also passed. This does not
verify live third-party providers or resolve the recorded lockfile advisories.

The streamed ARM64 archive SHA-256 was
`e87bd31ddb7d0a1bd6c38590f85c4e2f66f9b0a44660d3c2e1a0e84d48d5e795`,
its server layer was
`9942566b10bc3fe7968d2e472cdcaa989324032925bc0030d8d80a0b91fbdcea`,
and its server binary was
`ed2cc4488a87064f0ce8ebc6c9a0a4061cd7efd1357397da8ed9e4ce11d00827`.
The verified server was added to the previous runtime to produce derived image
`sha256:5bff8b55dca9a3d9e0d381e5c8cd6401cb0caa0290a59074c1b07911113bede0`.
Its binary hash and runtime configuration matched, and separately packaged
runtime inputs were unchanged. This is not a locally loaded full clean image.
Local workflow, browser, PDF outage/isolation and simulated CI suites passed,
as did real Model Host quick start and stream cancellation and simulated scoped
credentials; the running host still uses a management-capable credential.

An active-job guard and verified database backup preceded the worktree switch;
the previous image remains tagged. Product, MCP, mobile authorization, PDF,
13-section layout, published-port MCP origin, real coding, Piper/Whisper and
synthetic-audio continuous voice passed after restart. The worktree database had
no existing findings, so nonempty, scoped backend data was verified in the
disposable native fixture and Linux rendering used the simulated response.
Physical audio and native windows, live third-party providers, deployed Aruvici,
Mac integration, staging and complete desktop parity remain unverified.

### Nested work-item creation parity: branch validation

The shared backend and MCP allow a work item under an existing child, inheriting
the parent's hierarchy scope, but the browser parent selector filtered out all
children. The selector now includes them with a `Child:` prefix, using the
existing paged product-scoped API. The labels do not display a complete
ancestor path, and pagination remains offset-based rather than a stable snapshot.
The browser/backend test now creates a story, child and nested child, checks
inherited scope and verifies the complete product export through MCP. It passed
against a disposable native server and database with
`bash scripts/test native-remote -g 'browser places work in hierarchy and under a parent'`.
The new generic fixture requires a locally built `aruvi-studio-server` and
Chrome; it creates its own temporary data and does not use the worktree database.
The frontend suite passed 139 tests and the frontend build passed. Hosted test
run `45015280853` passed 348 Rust tests (eight ignored), integration and UI
checks. Clean-image run `45015280849` passed on ARM64 and AMD64, including 62
workflow tests, 49 browser tests (one skipped), PDF isolation/outage and
simulated CI. The browser suite created and checked the nested item on each.

Docker's Linux filesystem had about 597 MiB free. Twelve explicitly identified
unused Studio test-only images were removed after their build histories and lack
of dependent containers were checked: `aruvi-planner-routing-test`,
`aruvi-speech-select-test`, `aruvi-custom-speech-test`, `aruvi-model-routing-test`,
`aruvi-client-test-local`, `aruvi-rand-all-features-local`,
`aruvi-glib-scan-local`, `aruvi-rand-features-local`, `aruvi-advisory-tree-local`,
`aruvi-voice-select-test-local`, `aruvi-rsa-tree-local` and `aruvi-voice-test-local`.
Their test results were already recorded in this checkpoint file. Docker then had
about 2.2 GiB free; the running branch, its immediately preceding rollback image,
and persistent volumes were retained. This was not a machine-wide prune.

The streamed ARM64 archive SHA-256 was
`9cc85140b7bdaa3441e592c385067225f07b07c370d46b3380a54c754972077f`,
its server layer was
`26cc19ef8a7feb3fe61ea9fe8dce1fed0d2f9b858754b8a0cab2f102a45a6725`,
and its server binary was
`6ae3aa11cab2d844ba5576bee76b12e02d25777dc83c0dc3feecf7594387db7b`.
That verified binary was added to the previous runtime, producing derived image
`sha256:b888d6fc8fd436cb467b5ca89562ccd7f508a7bf1d82c98a041f8df6cdfe916f`.
The binary hash and runtime configuration matched and separately packaged runtime
inputs were unchanged. This is not a locally loaded full clean image. The local
candidate passed the workflow, browser, PDF outage/isolation and simulated CI
suites, a real Model Host quick start and stream cancellation, and simulated
scoped-credential checks; the real host still uses a management-capable token.

The active-job guard and verified database backup preceded the branch switch;
the prior image remains tagged. Product, MCP, mobile authorization, PDF,
13-section layout, published-port MCP origin, real coding, Piper/Whisper and
synthetic-audio continuous voice passed after restart. Physical audio and native
window behavior, live third-party providers, real Aruvici, integration and
staging remain unverified; these checks do not establish full desktop parity.

### Stuck workflow recovery parity: branch validation

Desktop and MCP could mark a workflow failed, but the browser lacked that
recovery action. Those older paths also recorded stage, history and lifecycle
in separate writes. The current source adds an authenticated browser action
and routes all three clients through one atomic override. It rejects terminal
or changed runs and records the reason and `user_override` history in the same
transaction. Browser requests carry the displayed stage and status; MCP may
provide both as `expected_stage` and `expected_status`, while legacy callers
use a freshly loaded baseline. The desktop command retains its existing
already-failed no-op. A legacy failed-stage run with an active status can be
reconciled without a duplicate failed-to-failed history entry. Stage and status
are not a unique revision: a run that
changes away and back between reads may still match. Most importantly, this
database override does not stop an executor or undo external effects; the
browser explicitly warns the operator to check the executor first.

The native HTTP fixture rejects unauthenticated and stale requests, verifies
rollback when history insertion fails, and checks the result and history. Two
concurrent requests against the same snapshot produced one success, one conflict
and one history entry. The
full native Rust library suite passed 348 tests (eight ignored), and the
frontend build passed. `bash scripts/test native-workflow-recovery` passed
against a disposable native server and a synthetic running workflow: it checked
browser cancellation and confirmation and the resulting MCP history. It also
marked a separate synthetic paused workflow failed through MCP with an explicit
stage and status, then verified the run and history. It also reconciled a
synthetic failed-stage/running-status record without adding duplicate history.
The full native Rust suite was rerun after that compatibility change and again
passed 348 tests with eight ignored. Frontend tests passed 139 tests and the
terminology check passed. Hosted test run `45013797807` at `c15bbb0` passed
348 Rust tests (eight ignored), integration and UI checks; clean-image run
`45013797946` passed on ARM64 and AMD64, including 62 workflow tests, 49
browser tests (one skipped), PDF isolation/outage and simulated CI. The workflow
suite includes browser cancellation and confirmed recovery.

The branch candidate uses the ARM64 server from clean-image run `45013458898`
at `6f05ba5`; changes through `c15bbb0` affect only tests and documentation.
Its archive SHA-256 was
`fca5a361916880b161c2025dfe01a433a7f773c293667fb7ab8008ee58c58dcc`,
server layer was
`5a1a93147d5d03e69ef5ba5412c748df7a5b774b5754c83a5bdce563665e3cb6`,
and server binary was
`6b1825f99908c4d2ed605fa3da102f526c7e6b2e159e0800c09918174708e6bf`.
The verified server was added to the prior runtime, producing derived image
`sha256:785c947c35fd7629f586872bbb85c2a6a70d2a2908fda3cbd1f71037da6c9f91`;
the server hash and runtime configuration matched, and the separately packaged
runtime inputs were unchanged. This is not a locally loaded full clean image.
The local candidate passed workflow, browser, PDF outage/isolation and simulated
CI suites, real Model Host quick start and stream cancellation, and simulated
scoped-credential checks. The real host still uses a management-capable token.

An active-job guard and verified database backup preceded the branch switch;
the previous image remains tagged. After restart, product, MCP, mobile
authorization, PDF, layout, published-port MCP origin, real coding, Piper/Whisper
and synthetic-audio continuous voice passed. No real active run was failed during
branch acceptance: recovery behavior was verified in disposable fixtures.
Native-window and physical audio, live third-party services, real Aruvici,
integration and staging remain unverified. Docker's writable filesystem had
about 578 MiB free after validation.

### Agent workspace write confinement: branch validation

An agent's workspace `write_file` previously rejected relative-path traversal
but opened the resulting path directly, so a symlink created in the copied
workspace could redirect a write. On Unix it now opens each parent directory
relative to a directory descriptor without following symlinks, opens the final
file without following symlinks or truncating it, and checks that it is a
regular file with one link before writing. The shared path validator also
rejects `.git` components. This covers both tool-loop and legacy agent writes.
Non-Unix builds use checked paths with a second check after creating parents;
unrelated writers can still race that fallback. Even on Unix, a separate process
can change file contents or add a hard link after the metadata check, and a
concurrent rename can move an already-open directory. This does not make the
agent workspace a security sandbox or make a multi-file workflow atomic.

The native Mac regression test rejects directory and file symlinks, a hard link,
traversal and `.git`, verifies the external target is unchanged, and exercises
new and existing nested files. The complete native Rust library suite passed 348
tests with eight ignored. Hosted test run `45010981696` passed the same 348
Rust tests (eight ignored), Rust integration and UI checks. Clean-image run
`45010982184` passed on ARM64 and AMD64, including workflow, browser, PDF
isolation and simulated CI checks.

The ARM64 archive SHA-256 was
`7b583f80470bd8ebd47a3514cc72d2ea7bee830dd20c68090f890eefff80860b`,
its server layer was
`2a694bc790fce740b77c5a6e621b62045473e45004d40ea60b16790f83f47c40`,
and its server binary was
`99fe9d5b5e7a5aac5adcd3cd029839171fd082f89373ff60eb153628379a1e72`.
The verified binary was added to the preceding branch runtime to create
`sha256:1f56d3be9dd4f5084d7941516d19daade6a5bc29586db32e3581ad89de4966f2`.
Its binary hash and runtime configuration matched, and non-Rust runtime inputs
were unchanged since the prior image. It is a derived image, not a locally
loaded full clean image. The local candidate passed 62 workflow tests, 49
browser tests (one skipped), PDF isolation/outage and simulated CI, plus the
real Model Host quick start and stream cancellation and a simulated scoped-host
credential fixture. The running Model Host still uses a management-capable
credential.

An active-job guard and verified SQLite backup preceded the branch switch; the
prior image remains tagged for rollback. After restart, product, MCP, mobile
authorization, PDF, 13-section layout, published-port MCP origin, real coding,
Piper/Whisper and continuous browser voice with synthetic audio passed. Physical
devices, native-window parity, live third-party providers, real Aruvici, Mac
integration and VPS staging remain unverified. This worktree deployment is not
evidence of complete desktop parity or staging readiness.

### Reviewed MCP patches: validated branch deployment

Hosted test run `45009026679` passed 347 Rust unit tests (eight ignored),
including reviewed-patch root and stale-file guards, plus Rust integration and
UI checks. Clean-image run `45009026686` passed on ARM64 and AMD64: each
passed 62 workflow tests, 49 browser tests (one skipped), PDF isolation and
outage checks, and simulated CI. The corrected workflow-automation conflict
test passed on both architectures.

The ARM64 archive SHA-256 was
`e2cc4c1e86c88c6673d2788625eb582a4aec0091a468ca240870d2cb7b321352`,
its server layer was
`ae318c36e90360742940853b9cd0f6b3f6902d3ff3ff74c7996e0cef04ce4a84`,
and its server binary was
`cc0a29eca363988802cec094d85bfca036cf09196b10e377e6221bafa2790686`.
With Docker storage constrained, the verified binary was added to the preceding
branch runtime to create image
`sha256:95176a6bc4ca5139225667b01e7a57a79602014df4537170bc57ab4c6c25c40f`.
Its binary hash and runtime configuration matched, and non-Rust runtime inputs
were unchanged since that earlier image. This is a derived image, not a locally
loaded full clean image.

The local candidate passed workflow, browser, PDF isolation/outage and simulated
CI checks, including the first-class reviewed-patch flow. The real Model Host
quick start and stream cancellation passed; a separate simulated scoped-host
fixture checked credential restrictions. The running Model Host still uses a
management-capable credential. An active-job guard and verified SQLite backup
preceded the branch switch, and the prior image remains tagged for rollback.
After restart, product, MCP, mobile authorization, PDF, 13-section layout,
published-port MCP origin, real coding, Piper/Whisper and continuous browser
voice with synthetic audio all passed. Physical devices, native-window parity,
live third-party providers, real Aruvici, Mac integration and VPS staging remain
unverified; the worktree deployment does not establish complete parity.

### Workflow automation test timing correction

Hosted ARM64 run `45007731706` failed an existing workflow-automation
conflict test: Playwright's `check()` expected the checkbox to remain checked,
but the expected HTTP 409 could arrive and revert it before `check()` returned.
AMD64 passed the same test. The test now uses a click and still asserts the
409 and reverted state. The host fixture runner forwards optional Playwright
arguments for focused runs. Five sequential repetitions passed against the
previous branch runtime, with PDF outage verification. An initial five-worker
repeat had four failures because all workers shared and modified the same
fixture setting; it did not represent independent test databases. The revised
test subsequently passed the clean-image matrix recorded above.

### MCP reviewed-patch workspace guard in progress

Desktop reviewed patches bind reads, previews and application to a captured
workspace root. MCP reads and previews previously loaded the repository path
without that lock; preview did not return the root. The current source now
uses the shared root guard for text reads and patch previews, accepts optional
`expected_root`, and returns `workspace_root` from preview. It also exposes
first-class `repositories.files.preview_patch` and
`repositories.files.apply_reviewed_patch`; both require a nonblank captured
root in dispatch as well as discovery. The existing first-class read, write and
legacy apply-patch schemas expose their optional root guard. Legacy namespace
actions remain compatible when the guard is omitted. This coordinates only
cooperating Studio processes; external filesystem writers can still race.

Rust tests cover root changes, stale content, missing root, successful review
and legacy behavior; the disposable browser/MCP fixture covers the first-class
flow and rejection. The later checkpoint above records hosted and branch
deployment validation.

### MCP scoped work and attachment parity: branch validation

Hosted test run `45005749461` passed 345 Rust unit tests (eight ignored),
including the new discovery and dispatch tests. Clean image run `45005749463`
passed on ARM64 and AMD64: each exercised the new MCP HTTP scenario with a
nonempty attachment, 62 workflow tests, 49 browser tests (one skipped), PDF
isolation/outage and simulated CI. The streamed ARM64 archive SHA-256 was
`3974ee36211c46ff964a46f20b91394b480889336368132f1313311f4eec625e`,
the server layer SHA-256 was
`ebabe6b387e9b9ebccd65566cac14b2815360b522832989df6a7be0f33eb67d6`,
and the server binary SHA-256 was
`efcc4c2a20a3e1dc51258f8a20ffe039f910d0f93dd179ee26a39f5d473b3d4a`.

A stopped disposable container based on the preceding branch runtime received
the verified server and was committed as
`sha256:54c2f48deee11ec2913ee0afc7983c94b3db614e42b3a2eb73b2d64b05801609`.
Its runtime configuration and binary hash matched; this derived image is not
a locally loaded full clean image. The local workflow, browser, PDF and
simulated CI suites passed, as did real Model Host packaged setup and browser
stream cancellation, and simulated scoped-credential checks.

The active-job guard and a checked database backup preceded the worktree
switch; the prior image remains tagged for rollback. After restart, product,
MCP/mobile authorization and PDF acceptance passed. A temporary product and
work item exercised the live scoped summary through both MCP names and was
archived; attachment inventory results also agreed across names, while nonempty
attachment coverage came from the disposable hosted and local fixtures.
Thirteen-section layout, MCP origin, real coding and Piper/Whisper, and
continuous voice with synthetic audio passed. The live host still uses a
management-capable credential. Physical devices, full desktop parity, live
external providers, deployed Aruvici, Mac integration and staging remain open.

### MCP work-summary and attachment read parity in progress

Desktop work-item scope summaries and the complete workspace attachment list
already use shared Rust queries but were not exposed through MCP. The current
source adds `aruvi_work_items.summarize_work_items_by_scope` and
`aruvi_repositories.list_all_repository_attachments`, with first-class
`work_items.summarize_by_scope` and `repositories.attachments.list_all` tools.
The optional product filter retains the desktop query's behavior. Discovery,
legacy and first-class dispatch, filtering, and disposable HTTP workflow
coverage are included. The later branch-validation checkpoint above records hosted and deployed
checks; the broader parity audit remains open.

### MCP catalog read parity: branch validation

Hosted test run `45003826053` passed 343 Rust unit tests (eight ignored),
including catalog read dispatch and discovery. Clean ARM64 and AMD64 run
`45003927185` passed the HTTP discovery, authorization and hierarchy scenario,
61 workflow tests, 49 browser tests (one skipped), PDF isolation/outage and
the simulated CI test on each architecture. The ARM64 archive SHA-256 was
`64a5633f90306d44cc111a0922ed6be6929fc60c5393dc572ffd4fad2dfa1cf7`,
the server layer SHA-256 was
`203e986c5ea1f2e929d4eb0b1bb61b8085d6b0995d946c67dc95c637a70432e9`,
and the server binary SHA-256 was
`e21ef7b94df117c5577b509218f6fe0df8269d350443a0fd8350a6d784053034`.

The verified server was copied into a stopped disposable container based on
the preceding branch runtime and committed as
`sha256:4742beea19fbf46b61b73f5c9b10ac8a349e493a3f36d8329483ff3328ec6c71`.
Its runtime configuration and binary hash were checked. It is a derived
image, not a locally loaded full clean image. Its isolated local workflow,
browser, PDF and simulated CI suites passed, as did real Model Host browser
quick-start and cancellation and simulated scoped-credential checks.

After the active-job guard and a checked SQLite backup, the worktree app and
PDF sidecar were updated to this candidate; the preceding image remains tagged
for rollback. Restart acceptance passed for product, MCP/mobile authorization
and PDF. A temporary product, area, capability and feature exercised the new
live MCP lookup, ordered product listing and summary, then the product was
archived. Phone/desktop layout, MCP origin, real coding and Piper/Whisper, and
continuous voice with synthetic audio passed. The real host still uses a
management-capable credential. Physical devices, native-window parity, real
third-party providers, deployed Aruvici, Mac integration and VPS staging
remain unverified.

### MCP catalog read parity in progress

The desktop exposes capability lookup, product-wide capability listing and a
product-tree summary through shared Rust queries. MCP now has corresponding
`aruvi_catalog` actions `get_capability`, `list_product_capabilities` and
`summarize_product_tree`, plus first-class `catalog.capabilities.get`,
`catalog.capabilities.list_for_product` and `catalog.products.summarize_tree`
tools. Tests cover discovery, both naming styles, hierarchy order, product
isolation and missing records. The later branch-validation checkpoint above records hosted and deployed
checks; the broader desktop-to-web and MCP inventory remains open.

### Real browser stream cancellation

The disposable packaged Model Host quick-start fixture now accepts
`--cancel-stream`. After browser setup and a real coding chat, it starts a long
stream, waits for visible partial output, presses Stop, checks the stopped state
and enabled controls, then completes another chat. It passed against the
`03da1d0`-derived branch image and real `qwen25-coder-7b-q4` host using the
existing management-capable fixture credential. The disposable container and
its data were removed. The separate simulated scoped-credential quick-start
also passed after this fixture change. This verifies browser recovery and a
subsequent request, not whether the Model Host immediately stops all underlying
computation or how a physical desktop window behaves.

### File-aware Copilot branch revalidation

The worktree runtime derived from `03da1d0` passed two disposable
file-aware Copilot fixtures against the real `qwen25-coder-7b-q4` Model Host
model. Browser and MCP follow-ups identified the fixture function and its
multiplier. Each interface previewed a requested one-file patch without
changing the repository, then applied it and checked the saved content. The
browser also discussed an unsaved Monaco buffer without saving it and reviewed
and applied a proposal. With `ARUVI_TEST_MULTI_FILE_PROPOSAL=1`, MCP previewed
and applied the two requested files. The fixtures used disposable repositories
and containers, which were removed. These samples do not prove general model
quality, native-window parity or authenticated remote delivery.

### Planner retry: validated branch deployment

Hosted runs `45001703218` and `45001703222` passed at `03da1d0`, including
Rust, integration, frontend, browser and clean ARM64/AMD64 image suites.
The streamed ARM64 archive SHA-256 matched
`3eef8c650c25edef9116446a4f6717066b280a8c0c4d8148ae3a20e30d1eed9f`;
the extracted server layer matched
`97b5d6529995a98d27bbbefaa6cbe171f13233db1f8f95fd4d9858eaf6d895ed`;
the server binary hash was
`b85529a2cafe4e497ff0b262cee9e0ee9fe41ab0e28dd1c989ecd12abc134e2c`.
In two disposable strict browser/MCP runs using this binary and real
`qwen25-coder-7b-q4`, the model initially invented another request; after a
format retry it proposed the actual requested capability, and the fixture
verified the initial draft, selected action and final hierarchy before
confirmation. Two samples do not establish general model reliability.

The verified binary was copied into a stopped disposable container based on
the preceding runtime and committed as
`sha256:5fe8ed9c9f702490538097d9afe23a9c65ca0719924b04dc07ab9ca547e293f1`.
The runtime configuration matched the prior image, and the binary hash matched
the clean artifact. This derived image is not a locally loaded clean image.
It passed 60 workflow, 49 browser (one skipped), PDF isolation/outage and
simulated CI checks, the packaged real Model Host quick start and simulated
scoped-credential checks. The live Model Host still uses a management-capable
credential.

After the active-job guard and a checked SQLite backup, the worktree app and
PDF sidecar were updated to the candidate; the preceding image remains tagged
for rollback. Product, MCP/mobile authorization and PDF checks passed after
restart, as did 13-section phone/desktop layout, MCP origin checks, real local
coding and Piper/Whisper, and continuous voice with synthetic audio. Physical
devices, live external providers, deployed Aruvici, Mac integration and VPS
staging remain unverified.

### Branch deployment and planner action audit

Two unused project test images with no containers were removed individually,
recovering about 700 MiB without deleting data volumes or rollback images.
Instead of invoking BuildKit, a stopped disposable container from the previous
runtime received the checksum-verified `6b86e00` server and was committed as
`sha256:c9b73e5db8b7f1b1c5a996c660faf801edcb01d66d15c2fd342452ffc6cd0ed0`.
Its runtime configuration matched the preceding image and the server hash
matched the clean ARM64 artifact. This derived image is not a locally loaded
copy of the complete clean image. It passed 60 workflow, 49 remote browser
(one skipped), PDF outage/isolation and simulated CI tests, plus the packaged
real-Model-Host quick start and simulated scoped-credential checks.

After checking for active jobs, a new SQLite backup passed `quick_check`, and
the prior image was tagged for rollback. The worktree app and PDF sidecar run
the derived image. After restart, product persistence, MCP/mobile authorization
and PDF checks passed, as did 13-section phone/desktop layout, MCP origin,
real coding and Piper/Whisper round trips, and continuous voice with synthetic
audio. Docker internal available space remained approximately 974 MiB.

A subsequent real-model planner run against a disposable copy of the deployed
image revealed that the prior fixture could pass if an earlier turn had already
created the requested capability even when the selected turn proposed a
different feature. The fixture now requires the initial draft to contain no
child nodes and the selected turn to propose exactly the requested capability;
a repeat failed safely before confirmation when the model invented a later
request. The system prompt and format-repair message now restate the actual
latest request and reject continuing invented conversation. The later planner retry checkpoint above records hosted, real-model and
branch-deployment validation of that source change. Model outputs still
require review.
Mac integration, staging, physical devices and live third-party providers
remain unverified.

### Root-area repair: hosted and real-model validation

GitHub Actions runs `44999813243` and `44999813226` passed at `6b86e00`,
including the targeted draft-repair regression, 341 Rust unit tests (eight
ignored), integration and frontend checks, and clean ARM64/AMD64 packaged
image suites. The streamed ARM64 archive SHA-256 matched
`48ba8e47514d73b8b39653d16b6d797007dfec3f2b910e97b53a13ae43fc9c52`;
the server layer matched
`7e3c4419b9bcf913dc1dfbdd1dbeba60a36580b7b5575b1534a6a71978295fd7`,
and the extracted binary was
`b66999ff7a7d361656c81a3974d02e4918220266203f004a8e3b3e45898d113a`.

A disposable browser/MCP workflow used that binary through the verified
read-only mount and real `qwen25-coder-7b-q4`. The first run reached
confirmation but its model trace included an unrequested feature proposal;
the old fixture checked the requested capability but did not rule out extra
nodes. The fixture now requires exactly the product, one inventory area and
one stock capability before confirmation. A second run passed this stricter
check and MCP verified the confirmed capability; its selected-node turn needed
one model call without retries. These two samples do not establish general
model reliability or eliminate the need to review proposals. The later branch deployment checkpoint above supersedes the runtime status at
this point; this result is not integration or staging.

### Read-only binary planner fixture and root-area repair

The disposable real-model planner fixture now accepts `--server-binary` and
mounts an explicitly supplied Linux executable read-only, verifying its SHA-256
inside the container. This runs the verified server without building another
image; it does not validate a complete image or change the branch deployment.
The binary from `7f3ea40` was exercised against the real local 7B model three
times. Each attempt stopped before confirmation when the first turn failed to
produce the requested Inventory area. The first diagnostic was not retained;
the next two returned a product-area name nested only under `details`, then
asked for a parent product area after the draft repair rejected the missing
top-level name. The fixture now reports model and repair trace events when
either turn misses its expected draft.

The source prompt and draft-repair guidance now state that product areas
belong directly to the selected product and that creation actions require a
top-level name. The existing simulated-provider draft-repair test also checks
these instructions. The later branch deployment checkpoint above records hosted and real-model
validation. No generated actions were silently accepted in those failed runs.

After Docker recovery, Mayyam E2E Zookeeper continued restarting and reported
`Last transaction was partial` and `EOFException`. Its prior state was not
verified. Its volumes were left untouched and require separate investigation.

### Selected-node action repair in progress

Further disposable real-model samples passed twice, once with two format
retries and once without retries; another failed safely because the model
returned unsupported `create_feature` for a requested capability. Its draft
was not confirmed. The fixture now has an opt-in `--trace` flag for diagnostic
output, which can contain fixture content. Private synthetic logs were kept
under `/private/tmp/aruvi-selected-node-trace*.log`. The planner system prompt
and schema-repair message now explicitly distinguish capabilities from features
and tell the model not to use `create_feature`; invalid actions are still
rejected rather than silently reinterpreted. GitHub Actions run `44998245597` passed at `7f3ea40`: the simulated-provider
repair regression passed along with 341 Rust unit tests (eight ignored), Rust
integration, frontend and Playwright UI checks. Clean ARM64 and AMD64 image validation also passed in run `44998245595` at
`7f3ea40`. The ARM64 archive was streamed and verified against SHA-256
`afd999c5ce3e6dfec34e94aeebecf862584b54024c7e600214a71f123f8c1097`;
the server layer hash was `9d1f1c0d6b0ac93dbe67f27a6b52ba0baa43ca194f8cd63a65a33a70b6b0acfb`
and extracted binary hash was `3b65ae14faf462c502381a83fd6a41db658b136025828f5c6af5eb2e1908d72c`.

A local derived-image build failed while Docker storage was full. Docker Desktop
stopped because the Mac had no free space, interrupting the branch and other
containers. One older temporary image archive was removed after confirming its
GitHub artifact remained available; its binary and database backup were retained.
Docker Desktop was restarted, the existing branch app and PDF sidecar were
started and reported healthy, `/health` returned 200, and the read-only worktree
database `quick_check` passed. Two interrupted Tamilsteam worktree stacks were
restarted and all six containers reported healthy. The Mayyam E2E Zookeeper
container was observed restarting after Docker returned; its prior state was
not established. Docker internal free space was approximately 348 MiB after
recovery, so no additional build or cleanup was attempted. A rebuilt branch
runtime and real-model revalidation of the planner change remain pending.

### Real-model selected-node planner revalidation

The disposable real-model planner fixture now supports `--browser
--selected-node`. It creates an inventory area, selects it in the browser,
checks that the next request carries that node and product, requires a stock
capability underneath the area in the draft, and verifies the area and child
through MCP only after confirmation. The first `qwen25-coder-7b-q4` attempt
did not show the expected capability and stopped before confirmation; the
fixture did not retain the detailed response for that attempt. A second
attempt passed, with three model calls and two format retries on the selected
turn. The disposable container and volumes were removed. This is one successful
sample, not a guarantee of model reliability, physical desktop parity or
staging readiness.

### Branch runtime revalidation at c48ee96

GitHub Actions run `44996261243` built and tested clean ARM64 and AMD64
images at `c48ee966ee6b9761d5c5e864c4674da1bd61ca72`. Each passed 60
workflow tests, 49 browser tests (one skipped), PDF outage/isolation checks
and the simulated CI-service test. The ARM64 archive SHA-256 was
`11fcebb2311f44a5f42d277dcdae2ee24caf0d2b613fc65c1db5421a831e9f5c`;
the extracted server binary SHA-256 was
`b69ff017ae8aabbbb55cf63a086deddb1ff3c7496089d75cb734a7374c808af4`.

Because local Docker storage was constrained, the verified server binary was
overlaid on the preceding branch runtime after confirming that Dockerfile,
package, resource and ignore inputs had not changed. This derived image is
`sha256:54b2e80e13db83053fc99ba0295bd8fc88901427ad2aaa000b16e3e091e01d5a`;
it is not a locally loaded copy of the complete clean image. The derived image
passed the same workflow, browser, PDF and simulated CI suites, a packaged
browser quick-start against the real Model Host, and the isolated scoped-token
fixture. The real host still uses a management-capable credential.

The worktree app and PDF sidecar now run that derived image. Before switching,
active jobs were checked and a SQLite backup passed `quick_check`; the backup
and previous image remain available. After restart, product persistence, MCP
and mobile authorization, and PDF checks passed. The deployed UI passed the
13-section layout scan at phone and desktop widths, and MCP origin rejection
checks passed. Real local coding, Piper/Whisper speech, and continuous browser
voice using synthetic audio also passed. Physical microphone/native-window
acceptance, actual external provider credentials, real Aruvici integration,
Mac integration and VPS staging remain unverified.

### Real-model multi-file branch revalidation

A disposable workflow on the branch runtime derived from `8618a95` used the
real `qwen25-coder-7b-q4` model, a workspace override, JSON-object coding mode,
a 4,096-token non-coding budget and browser plan/test approvals. The first
sample reached test review but failed the independent behavioral check and was
not delivered; the detailed error was truncated in the captured tool output.
A repeat with a private log passed the workflow syntax check and independent
behavioral assertions, verified the default workspace remained untouched, and
delivered both files to a disposable local Git remote after browser approval.
The remote was unchanged before test review, and both fixtures and their volumes
were removed. These two samples demonstrate the guarded workflow and model
variability; they do not establish general coding reliability, authenticated
network delivery, or staging acceptance.

### Readable browser status messages

The header previously clipped long errors to a single line, including on touch
screens. The updated status wraps into a bounded scrollable area, announces
updates as a status region, provides a keyboard focus target and desktop title,
and shows a scroll hint only when content overflows. It resets the scroll
position when a new message arrives. A regression check failed on the previous
single-line layout and passed in Chrome and Chromium at 390 and 1280 pixels,
including keyboard scrolling and the tab/header alignment. A synthetic long
error was visually inspected at mobile width. The 13-section source-HTML
layout scan and isolated remote suite passed (49 passed, one skipped), with the
PDF outage check. The two provider-setting workflow cases and simulated CI
fixture also passed with the updated HTML; other workflow cases used the
preceding server image. The later branch runtime revalidation above covers the packaged image and deployment.

### Sticky browser navigation

A read-only mobile and desktop check found that after scrolling, the prior
header bottom was about 70 pixels while the tab bar stuck at 62–63 pixels,
causing overlap. A regression test also enlarged the header to exercise a
variable-height case and failed on the prior branch image. Header and tabs now
share one sticky container instead of a fixed offset. The focused test passed
in Chrome and Chromium at both widths; all 13 sections passed the source-HTML
layout scan, and the isolated remote suite passed 48 tests with one skipped
and the PDF outage check. Those local tests used the updated HTML with the
preceding server image; the later branch runtime revalidation above covers the packaged image and deployment.

### Browser provider card and checkbox layout

A visual review of the running Models screen found provider settings crowded
together and checkboxes stretched across their containers. The source now puts
provider identity before its settings, groups the actions, separates the
transcription control and sizes checkboxes correctly across browser forms.
The updated provider card was visually inspected at 390 and 1280 pixels.
With the updated HTML and the preceding server image, 47 remote tests (one
skipped), 60 workflow tests and the simulated CI-service test passed; the
provider-setting and CI cases used the updated source HTML. The read-only
13-section layout check passed at both widths with no oversized visible
checkboxes, overflow or page errors. As a regression control, the prior running
image failed the new checkbox-size check in six sections at both widths.
The later branch runtime revalidation above covers the packaged image and deployment.

### Scoped quick-start fixture

The reusable quick-start check accepts `--credential-scope inference`, requires
`MODEL_HOST_INFERENCE_TOKEN`, and rejects a token unless a management endpoint
returns 403 before Studio receives it. It never falls back to the management
credential. With the packaged branch candidate and a disposable simulated
scoped Model Host, browser setup, MCP listing and coding chat passed; missing
inference credentials and a management-capable credential were rejected. The
fixture uses the separate Model Host draft checkout and its existing native
binary and can be repeated with `bash scripts/test scoped-model-quickstart`.
This checks one management endpoint and simulated inference, not the deployed
host's full authorization policy or a deployed inference-only credential.

### Provider quick-start branch deployment

Hosted matrix run `44993086025` passed on ARM64 and AMD64 at source revision
`8618a95a2f2eb8878872d1f71e0478afb0f66ef4`; each clean image passed 60
workflow tests, 47 remote tests (one skipped), PDF isolation/outage checks and
the simulated CI-service test. The ARM64 image archive was streamed from its
hosted artifact and matched its bundled SHA-256
`513c7934e83e1c7cb2daa94e6eb509bebfdd55fe2a5bf8062a299db8b84fd200`.
Its extracted Linux ARM64 server binary (SHA-256
`375fb82983c3b9c874a78e9bd77c944d5f06862f8f0754af7841c2864befb3ca`)
was placed on the unchanged preceding runtime, producing derived image
`sha256:d38ff9b439582bba2defc09c6e2bce1dba05a70a6c10ce41cd520616cf6ec720`.
The full clean image was not loaded on this space-constrained Mac.

Before deployment, the derived candidate passed the same isolated suites and
the packaged browser quick-start fixture against the real native Model Host,
including browser provider/model setup, MCP listing and coding chat. There were
no active jobs; a SQLite backup passed `quick_check`, and the previous image was
retained. After deployment at `127.0.0.1:55288`, restart persistence, product,
MCP/mobile authorization, PDF, MCP origin, real local coding and Piper/Whisper
speech passed. Continuous browser voice used synthetic audio with the real
speech and coding services. Physical devices, live third-party providers, Mac
integration and staging remain unverified.

### Scoped Model Host authorization recheck

The separate Model Host draft branch `1302b938bbc4edaf260d247ac64b4d607c82dd19`
remains unmerged. Two isolated lifecycle tests passed against its existing local
binary, including inference access and denial for all unapproved protected
routes derived from the current router. Two further isolated lifecycle tests
passed against the same binary: existing authentication when no inference token
is configured, and inference-token streaming and media with simulated workers.
These do not establish that the deployed host uses scoped credentials. An attempted full offline Cargo rerun started a
fresh dependency compilation; it was stopped to avoid exhausting the Mac's disk,
and only files created by that interrupted attempt were removed. A subsequent
direct run of all 18 simulated lifecycle tests against the existing binary
passed. It did not rebuild the binary or rerun the Rust unit tests; the earlier
Cargo results remain historical evidence.

### Browser provider quick starts

The browser Models screen now has the desktop's Aruvi Model Host, DeepSeek and
LM Studio provider drafts. Model Host leaves the endpoint blank for the deployed
server's actual address; the LM Studio draft can use the existing explicit
Docker Desktop host-address conversion. Replacing a nonempty draft requires
confirmation and clears the typed API key; choosing a preset does not save or
contact a provider. At a 390-pixel viewport, a focused Chrome and Chromium test
verified keyboard activation, the named control group and absence of document
horizontal overflow. The isolated remote suite passed (47 passed, one skipped)
with the updated HTML and the preceding server image;
PDF outage checks passed. The existing browser/provider/MCP workflow was also
extended to start from the Model Host draft, supply a simulated endpoint, save
the provider and select its model; the full isolated remote suite passed again.
A separate disposable Docker fixture then used the updated source HTML and the
currently deployed native Model Host: it created a provider with the host's
management credential in temporary data, discovered and registered the real
`qwen25-coder-7b-q4` model, verified both provider and model through MCP without
returning the host credential, and completed browser coding chat. The fixture
was removed afterward. The check can be repeated with
`bash scripts/test host-model-quickstart`; `--packaged` tests the candidate's
embedded HTML instead. The host's scoped-credential draft is not deployed.
Hosted clean-image run `44992754890` at `c24887cb0bcb78095c5abd3de3976bdeef736741`
passed on ARM64 and AMD64, including the initial quick-start test, 60 workflow
tests, 47 remote tests (one skipped), PDF isolation/outage checks and the
simulated CI-service test on each architecture. The later mobile accessibility and extended browser/MCP test passed in the
matrix and on the derived candidate, which also passed the real-host quick-start
check using its packaged HTML; see the deployment checkpoint above. Real
third-party provider and staging validation remain pending.

### Selector fix: clean-image and branch validation

Hosted ARM64 run `44990630486` passed the exact clean image's 60 workflow tests
and 46 remote browser tests (one skipped), including the workspace-selector
case that failed on earlier images. Its archive checksum, source revision
`1c55fcbb40d78649fcc5369eda0f58da526cb6ec` and Linux ARM64 identity were
verified. The branch worktree at `127.0.0.1:55288` now runs derived image
`sha256:2d20fdcdbc1e06173e2446cd269eaba845508c2e3b9ce06eb359a8f108689e9d`,
using that archive's server binary (SHA-256
`2ff5c0c1226edfef400e3e4e455fa4d0b058b37fb3564818618c975657833635`)
over the preceding runtime; non-Rust runtime inputs were unchanged. Docker
storage did not safely accommodate loading the complete clean image. A checked
SQLite backup and the prior image were retained before the branch update.

The derived candidate passed 60 workflow tests, 46 remote tests (one skipped),
PDF isolation/outage checks and the simulated CI-service browser/MCP fixture.
After deployment, restart persistence, product, MCP/mobile authorization, PDF
and published-port MCP-origin checks passed. Real Model Host coding and
Piper/Whisper round trips also passed, including manual and continuous browser
voice with synthetic audio. Authenticated browser chat subsequently returned real
`qwen25-coder-7b-q4` coding output in buffered and streaming modes. These checks
do not establish physical-device, external-provider, Mac integration or VPS
staging acceptance. The newer
multi-architecture matrix passed as described below.

### Branch image architectures

The branch container workflow now builds native ARM64 and AMD64 images on
separate runners, verifies each image's reported platform, and runs the same
isolated workflow, remote-browser and simulated CI-service suites before
exporting separately named, checksummed artifacts. ARM64 is for Mac validation;
AMD64 is an early check of the VPS target, not a staging deployment. Hosted matrix run `44991162005` at
`7fbae74afea75157501481be1a0b64c60fdc6e50` passed on both architectures:
each image passed 60 workflow tests, 46 remote tests (one skipped), PDF outage
and isolation checks, and one simulated CI-service test. Both architecture-
specific artifacts and checksums were uploaded with three-day retention. The
uploaded ZIPs were streamed and verified against GitHub's artifact SHA-256:
`10b6222e9898709c23e63b2216201a774dbd7257b6c2588d00ffe25ec8210ce9`
(ARM64) and `9cfd6dfce2cdd17801498d7214979f949f7dd0bb53d34282f10deda8a923a7d4`
(AMD64). The inner archives were also streamed and independently matched to
their bundled SHA-256 files: `c5d637e00c1d38b3a35aa8f921452d1056e300a90d23c9e8a3e52ddec5825b4e`
(ARM64) and `326298ccf454ded4519543d6b0b6ba353bf08055529bedd169b4552a1fe1db48`
(AMD64). The accompanying identity files report Linux ARM64 image
`sha256:aada1d050021267e9b383ab91d23b00c8881d473d3ac704e41a0128156ed66b4`
and Linux AMD64 image
`sha256:b8ff2513d141bb87e2e4e6bf251e7884af92ff1b78b90bd9456347a1765e778b`,
both at the recorded source revision. The images were not loaded on this Mac.
Staging still requires the merged default-branch revision that passes Mac
integration and its target-compatible build.

### Clean-image CI-service fixture

The hosted clean-image validation also runs the isolated CI-service browser and
MCP fixture. A local run in explicit disposable-project mode passed against
the preceding branch candidate with cached Chromium. This fixture uses a
simulated CI socket and does not prove the real Aruvici integration or staging.
The hosted run containing the new step has not yet completed.

### Hosted workspace selector diagnosis

The diagnostic clean-image rerun reproduced the workspace test failure. Its
browser trace shows the editor was open and the requested repository was present
in the selector; the exact label lookup did not resolve. An isolated browser
experiment also showed that a wrapping label's computed text can include select
options. The workspace and branch selectors now have explicit accessible names.
With the updated HTML, the disposable workspace assignment and conflict flow
and the remote suite passed on cached Chromium (46 passed, one skipped), with
the PDF outage check. The rest of that suite used the preceding server image;
Linux clean-image validation is still required to confirm the hosted failure is
resolved. The locally reproduced label behavior alone does not establish that
it was the hosted failure's sole cause.

### Work-item creation refresh

After a new work item is created, the browser now clears the previous delivery
and workspace edit state immediately and displays `Loading` until the new
item's delivery arrives. A controlled browser fixture delayed that response:
the prior branch image retained the old item's status, while the updated HTML
showed `Loading`, disabled the workspace action, and showed the new item after
release. This reproduces stale display, not the cause of the separate hosted
workspace-editor failure. The updated server image and hosted checks remain
pending at this checkpoint.

### Branch deployment after Planner voice fix

The branch service at `127.0.0.1:55288` runs derived image
`sha256:e6cb7aa37642ecefc574545f4495c7d7f33506e17fcea5e81364a65518d717dc`.
It contains the server binary from the checksum-verified clean ARM64 build of
`735c965`; the previous branch runtime supplies unchanged non-Rust inputs.
Docker storage was insufficient to load the full clean artifact safely. Before
deployment there were no active jobs, and a SQLite backup passed `quick_check`;
the previous image remains tagged for rollback.

The candidate passed 60 isolated workflow tests, 45 remote browser tests (one
skipped), PDF isolation and outage checks. After deployment, restart persistence,
product, MCP/mobile authorization and PDF acceptance passed, as did browser MCP
origin enforcement. A real local coding model completed requests through MCP;
Piper and Whisper completed a real speech round trip, and browser manual and
continuous voice tests used synthetic Piper audio with the real speech and local
coding services. These are branch checks, not physical microphone, external
provider, Mac integration or staging acceptance. The subsequent hosted
clean-image workflow failed in its workflow suite, as detailed below.

### Clean-image browser validation

The ARM64 branch build now runs the isolated workflow and remote-browser suites
against the exact image it just built before exporting that image. CI supplies a
uniquely named disposable Compose project, a private synthetic environment file
and an explicit image, so the fixtures do not need a developer's organization
checkout or credentials. The usual worktree path remains the default. Fixture
identity validation rejects other project names and requires both an environment
file and explicit test image.

On the Mac, this explicit fixture mode passed 60 workflow tests, 45 remote UI
tests with one skipped, and the PDF outage check against the existing derived
worktree candidate; containers and test volumes were removed. An invalid
project name was rejected before startup. The first hosted clean-image run passed 58 of 60 workflow tests but failed
when the work-item workspace editor did not appear; a subsequent routing test
then found a policy left by the interrupted test. The remote suite and artifact
export were not reached. A follow-up run now retains browser traces on failure;
its result and root cause remain to be established. The workflow fixture now
removes its temporary coding policy in a `finally` block. All 60 workflow tests
passed locally, and a separate deliberate failure immediately after policy
creation left the later routing test passing (59 passed, one deliberately
failed). A subsequent hosted run using the cleanup also passed the routing test;
it had 59 passes and the same workspace-label failure. The selector-name fix
was not in that image. The fixture uses simulated providers and does not
establish staging, physical audio or real-provider behavior.

### Planner voice submission lifecycle

Desktop Planner previously treated its own pending transcription as a busy
planner action, so automatic submission could stop after speech recognition.
Voice submission now distinguishes other active planner work from its own
transcription and submission state; other planner controls still use the full
busy state. A generation guard discards a transcription that returns after the
view unmounts or voice is disabled, before creating or submitting a planner
turn. It cannot cancel a transcription already sent to the provider or a
planner turn already submitted.

In mocked-Tauri browser coverage, an active transcription reached a planner
turn; a second delayed transcription returned after navigation and made no new
planner request. With the submission fix but without the generation guard, the
negative control sent that late turn. The production frontend build, 139
frontend unit tests and 27 mocked-Tauri Planner, Chat and Voice Chat browser
tests passed. Physical microphone and native-window acceptance remain open.

### Desktop and browser voice startup cancellation

Desktop Planner, Direct Chat and Voice Chat now cancel microphone startup when
their session ends or the view unmounts. A late permission result has its
tracks stopped, and cancellation during `AudioContext.resume()` closes the
stream and context; an audio context that remains suspended reports an error.
Direct Chat exposes a cancel action while access is pending, and Planner's
recording control can stop a pending request. These guards do not cancel an
already-submitted remote transcription request.

Continuous browser voice now reports a context that remains suspended and
stops the track once when a pending resume is cancelled. The shared frontend
suite passed 139 tests and the production frontend build passed. Twenty-six
mocked-Tauri browser tests covered Planner, Direct Chat, Voice Chat and stream
regressions; seven browser voice tests passed against an isolated native server,
including suspended and interrupted resume. Input devices were simulated, not
physical. The native server used a debug-reduced `rlib` build.

The `74da268` clean ARM64 image build and both hosted tests passed. Its archive
checksum and source revision were verified. The worktree runs a derived image
containing that server binary on the previous runtime, image ID
`sha256:a58503cdb32b5d6e016b889cf0f3204a1002d30c2b990a57ae4d7b3e600cddb6`.
It passed 60 isolated Linux workflow tests, 45 remote UI tests with one skipped,
and the PDF outage check. After checking for active jobs and taking a SQLite
backup that passed `quick_check`, the previous image was retained and the
worktree updated. Restart acceptance, browser-origin MCP, real-model coding,
synthetic MCP speech and manual and continuous browser voice using synthetic
audio with real Whisper all passed. This is not staging or hardware acceptance.

An isolated ad-hoc-signed desktop app was also rebuilt for native comparison.
An initial MCP binary build exhausted disk during debug-symbol stripping: Cargo
reported success with a warning, but the output was not a valid executable.
The bad output was discarded, the package build artifacts were cleaned, and a
separate rebuild produced a valid ARM64 executable. The resulting bundle passed
signature verification. It is a debug fixture, not a notarized release, and has
not been opened in a native window.

### Manual browser voice and suspended audio contexts

Manual browser recording now resumes a suspended `AudioContext` before wiring
the processor. If navigation or page hiding cancels while resume is pending,
the capture stream is stopped and the context closed without transcribing or
starting a late recording. If resume completes but the context remains
suspended, the UI reports the failure and releases the microphone. A disposable native server and headless Chrome ran
five voice cases, including a simulated suspended context that resumes and a
second whose resume is interrupted by navigation, and one that remains
suspended. The test checks track and context cleanup and a late resume; manual transcription and continuous-voice
regressions also passed. The native server was built with reduced debug output
and only the `rlib` crate type. The regression check failed against the previous
server because it never resumed the suspended context.

The clean `1cd663b` ARM64 image build and both hosted test runs passed. Its
archive checksum and source revision were verified; with limited disk the
worktree deployment uses a derived image containing that verified server binary
on the previous runtime, image ID
`sha256:8fbc706205758ae35402aedd238ed798c57f7ce983d38ebf60101d5765fa5890`.
It passed 58 isolated Linux workflow tests, 45 remote UI tests with one skipped,
and the PDF outage check. Before restart, active jobs were checked, a SQLite
backup passed `quick_check`, and the previous image was retained. Worktree
acceptance verified the image ID, product, MCP, mobile authorization and PDF
across restart; MCP origin checks, real-model coding, synthetic MCP speech,
and manual and continuous browser voice with synthetic Piper audio and real
Whisper passed. This does not prove real-device capture or staging readiness.

The same native candidate also passed real Model Host coding, browser and MCP
general Copilot, and a synthetic Piper/Whisper round trip. The first attempt to
run the speech fixture failed before starting Studio because its old default
selected `staging`, which the current native host adapter no longer accepts.
The host's native `integration` environment retains its legacy staging service
identity. The fixture now defaults to `integration`; a repeat without an
explicit speech-environment argument passed. These checks use synthetic audio
and do not exercise the manual suspended-context case with physical hardware.

### macOS microphone bundle configuration

The previously generated macOS application bundle lacked
`NSMicrophoneUsageDescription`, while desktop voice capture uses
`getUserMedia`. Apple requires this purpose string for apps accessing the
microphone; [Tauri's bundle documentation](https://v2.tauri.app/distribute/macos-application-bundle/)
describes merging `src-tauri/Info.plist` into the generated bundle. The file now
provides an explanation covering voice transcription and the configured speech
provider. A current ARM64 debug desktop and MCP executable were built with
package debug information disabled and only the `rlib` crate type to fit disk;
an unsigned debug app was generated in a separate temporary target directory.
`plutil` verified that the resulting bundle contains the new string. This is
not a signed production build or evidence of a successful macOS permission
prompt, WebKit capture, physical microphone or audible playback. The console
was locked, so native-window and hardware acceptance remain open.

Tauri enables the macOS hardened runtime by default. Its bundle configuration
now also includes Apple's `com.apple.security.device.audio-input` entitlement,
which is needed for hardened-runtime audio input. A separate Tauri-generated
debug bundle was signed with an ad-hoc identity; `codesign --verify --strict
--deep` passed, and inspection showed both the runtime flag and the entitlement
on the bundle. Tauri also applied that entitlement to the bundled MCP binary.
This is not Developer ID signing, notarization, user consent or a real
microphone test. Apple still requires explicit user permission. See Apple's
[audio-input entitlement](https://developer.apple.com/documentation/BundleResources/Entitlements/com.apple.security.device.audio-input)
and [hardened runtime guidance](https://developer.apple.com/documentation/xcode/configuring-the-hardened-runtime).

### Historical desktop data startup upgrade

`bash scripts/test legacy-migration NATIVE_SERVER --image IMAGE` reconstructs a
synthetic migration-42 SQLite database from the checked-in migration SQL and
SQLx checksums. It seeds a product, legacy module, capability, story, model
provider and agent binding, then starts each isolated server twice. The
authenticated browser product API and MCP returned the preserved records after
both starts; unauthenticated product access was rejected. SQLite `quick_check`,
foreign-key checks, the latest migration version and the synthetic credential
reference were also verified. Both a native server built from `bd06190` with a
debug-reduced `rlib` configuration and the `9c412bb`-based branch Linux image
passed. Temporary databases and containers were removed.

The database was reconstructed using Python's SQLite, not captured from an
actual historical installation. This exercises one populated migration-42
shape through the current startup path; it does not prove upgrades for every
historic database, desktop session, concurrent user or staging deployment.

### Real CI service and container relay revalidation

An extended disposable fixture now also blocks inside an actual Rust test,
cancels the running build, and retries the same revision. It verified the
cancelled run published no package and that the test did not finish after the
release signal, then verified the retried test and full Rust/OCI pipeline
passed. Both MCP and headless Chrome exercised the controls through the branch
container's authenticated relay to the real protocol-candidate service. In the
browser run, Chrome additionally inspected artifact verification and queued a
distinct revision. The first cancellation fixture failed its formatting stage
before the blocking test; formatting the synthetic source corrected the fixture.
Repeat with the documented `native-ci-service --audit-protocol --execute-build`
fixture and add `--exercise-cancellation`; add `--relay-image IMAGE --browser`
to cover the container and browser. This does not establish behavior of the
deployed service, arbitrary subprocess trees or real product pipelines.

Studio source `bd06190` was built as a native Mac server with only the `rlib`
crate type and package debug information disabled to reduce disk usage. A
disposable Aruvici protocol-branch service at `33e5a08` and the running branch's
`9c412bb`-based Linux image then passed an authenticated host-loopback relay
fixture. It checked invalid-token and forbidden-operation rejection, target and
repository binding, and a container-queued Rust/OCI fixture build through the
real service. Headless Chrome inspected the completed run and verified its
artifact, then queued and inspected a different revision. This ran twice after
the prerequisites were available; it does not exercise the deployed Aruvici
service, a real product build, external ingress or staging.

The first native build exhausted disk while producing a static library; a second
attempt exhausted disk at link time. Only this project's failed Cargo outputs
were cleaned, and a checksum-verified, re-downloadable branch image archive was
removed; the running image and pre-deployment database backup were retained.
The first CI attempt failed at the secret-scan stage because `gitleaks` was not
on PATH. A second passed that stage but lacked `cargo fmt`. For the successful
runs, official Gitleaks 8.30.1 was downloaded to a temporary directory and its
release checksum verified, and the installed stable Rust toolchain supplied
formatting and Clippy. The fixture now checks these and Docker Buildx before
starting services; a missing-Gitleaks control fails at preflight. This is a
fixture convenience check, not a substitute for assessing tool provenance or
the deployed service's configuration. Disk remains constrained.

### Real-model two-file workflow and test-gate review

Against the deployed branch runtime `643e9d6`, disposable workflows used the
real `qwen25-coder-7b-q4` Model Host model, JSON-object coding mode, a
work-item workspace override, 4,096-token non-coding budgets and headless
browser plan/test approvals. A new-module task and an existing-module edit
passed syntax and independent behavior checks and reached a local bare Git
remote. The existing-module run also verified that its managed prompt template
and duplicate-definition guidance reached the coding model. The product's
default workspace remained untouched.

An extended `--scenario multi-file` fixture asks the model to create two
linked CommonJS modules. Its independent review runs in a network-isolated,
read-only, resource-limited container, checks both modules' behavior and uses
a substituted import to verify the entry module actually calls its dependency.
Local controls verify that this review accepts correct modules and rejects bad
math or an ignored import. In three real-model attempts before the stronger
gate, two passed and one created only the entry module. The missing-module run
passed the old single-file syntax check, but independent review stopped before
test approval; the disposable remote was confirmed unchanged at the gate.

The fixture now configures a syntax-only workflow test command that checks both
required files without executing generated code. Local controls cover valid,
missing and syntactically invalid files, including an execution sentinel. A
subsequent real-model multi-file run passed the stronger gate, independent
review, browser approval and delivery of both files; the remote was unchanged
before test review. A separate real-model control deliberately required a
nonexistent file, verified the workflow test artifact reported that specific
failure, and confirmed the remote was unchanged. These are small samples, not
a general model-reliability estimate. The fixture's gate is configured only
for the disposable product; Studio's default test policy is unchanged, and
syntax checks alone do not verify behavior. The generated-code review
container is isolated but is not a proof of safe execution for arbitrary code.
Fixture containers and volumes were removed; the branch remained healthy.
The isolated checks can be repeated with `bash scripts/test real-coding-review`
and `ARUVI_CODING_TEST_MODEL=qwen25-coder-7b-q4 bash scripts/test
host-coding-workflow --scenario multi-file --json-mode --workspace-override
--non-coding-max-tokens 4096 --browser-approvals`. The latter requires the
configured native Model Host and is subject to model variability.

A later single-file syntax-gate control failed before the gate: the real 7B
model repeatedly listed a missing `src` directory and exhausted its tool-step
budget despite receiving error guidance. No test artifact was produced, so
that run is not counted as a successful gate control. An existing-module
control with a seeded `src` directory subsequently verified that the original
syntax gate rejected invalid JavaScript and left the disposable remote intact.

The coding tool now reports an absent allowed subdirectory as a structured
`exists: false` result, including a parent-creation hint only when the agent is
permitted to write. It does not create a directory or file automatically, and
invalid, blocked and non-directory paths still fail. An unavailable workspace
root remains an error. Local agent tests cover these cases, the trace and the
next model prompt. The full native Rust suite passed 341 tests with eight
ignored using two test threads. An earlier parallel run hit disk exhaustion
and failed while creating temporary databases; Cargo package build outputs were
cleaned before the successful rerun.

The Linux candidate at `9c412bb` subsequently passed both hosted test runs
and a clean ARM64 build. Its checksummed build artifact recorded image ID
`sha256:77237a388ef464d4b5737ae9e9c58efb436fd7d3168ba73b4df98cf40b20bf61`.
With limited host disk, the branch deployment uses a derived image containing
the verified server binary from that artifact on the previous branch runtime;
its image ID is `sha256:a711e33d804a8e78bbe11aa497bd21b65368b1eb9718e31b80172d3958f65f60`.
The candidate passed 57 isolated workflow tests and 45 remote UI tests (one
skipped). In a disposable real-model new-module workflow, the model inspected
the absent `src`, observed the structured result, created the module, and
passed syntax and independent behavior checks. Browser approvals completed
delivery; the remote remained unchanged before review and the product's
default workspace was untouched. This is one successful sample, not a model
reliability guarantee. Repeat it with the earlier workflow command, replacing
`--scenario multi-file` with `--scenario new-module --require-missing-tree`.

Before restarting the branch services, active jobs were checked, a SQLite
backup passed `quick_check`, and the previous image was retained. Environment
acceptance verified the derived image ID, MCP and mobile authorization,
product persistence and PDF export across restart. Browser-origin MCP,
real-model coding through MCP, a synthetic Piper/Whisper MCP speech round
trip and continuous browser voice with synthetic audio also passed. This is a
worktree deployment, not Mac integration or VPS staging; physical audio,
desktop-window comparison and complete migration parity remain open.

The same candidate passed a further disposable real-model two-file workflow:
both generated files passed the syntax gate and independent behavior and import
checks before browser approval and delivery. A separate new-module workflow
linked an enabled and a disabled skill to the coding agent through MCP. Every
recorded coding request contained the enabled skill instruction and omitted the
disabled instruction, and the generated file included the requested comment.
Syntax, independent behavior, browser approval and delivery passed; the
default workspace and pre-review Git remote were unchanged. Repeat the latter
with `--scenario new-module --verify-skill` in place of `--scenario multi-file`
in the real-model command above. These are individual model samples and do not
establish general instruction-following reliability or team-skill behavior.

### Static GIF Product Book images

The shared Product Book image pipeline accepts embedded static GIFs in EPUB
and PDF alongside PNG and JPEG. It validates the actual format, applies the
existing dimension and best-effort allocation limits, rejects animated or malformed
GIFs, deduplicates identical images, and applies existing per-image, total-byte
and reference-count limits. Desktop exports and browser/MCP artifact creation
share this pipeline. Rust tests cover static GIF EPUB packaging and PDF input,
animation, corruption, and excessive dimensions. The full native Rust library
suite passed 339 tests with eight ignored; the new GIF PDF test was run separately.
A desktop-rendered EPUB fixture with
an inserted static GIF passed EPUBCheck 5.4.0 with no errors or warnings, and a
native PDF worker rendered a static GIF; the rasterized first page was inspected.
The Linux browser/MCP export fixture includes a distinct 17×13 GIF and verified
its exact EPUB bytes and manifest, accepted the PDF, and rejected animated GIFs.
The captured EPUB passed EPUBCheck 5.4.0 with no errors or warnings, and the
captured PDF's image list included the 17×13 image. A RustSec scan against the existing 2026-11-21 advisory database
reported the same RSA advisory and maintenance/soundness warnings as the prior
lockfile; this is not a fresh advisory-database scan. Remote URLs,
repository-relative resources and animated PNG/GIF remain unsupported.

Both hosted test runs and the clean ARM64 build passed for
`643e9d625654528e424e6a97885d4a5c5abd62a7`. The downloaded archive checksum
and revision were verified. Its server binary (SHA-256
`af845ed72538101b8d93026fcba9269fbf3233c574f3304cd53ca0fb53f3ea4b`)
was layered onto the previous runtime with unchanged non-Rust inputs, producing
derived image `sha256:110f280d717e2c1d02d38fecba88cc738fad5100649be5738c7ee67518f7f05c`,
not the complete hosted image. The candidate passed 45 browser tests with one
skipped, the PDF outage check and 57 workflow tests. A checked database backup
and prior image were retained; product, MCP, mobile, PDF and persistence passed
across restart, as did browser-origin MCP, real local 7B MCP coding, synthetic
MCP speech and continuous browser voice. A disposable product on the deployed
branch exported an EPUB containing the exact GIF bytes and a PDF through MCP;
the product was archived. The branch endpoint was `127.0.0.1:55288`. This does
not establish Mac integration, VPS staging, physical audio or full parity.

### Saved binary workspace downloads

Browser workspace trees can download saved binary or text files up to 8 MiB,
and MCP exposes both the action and first-class operation. The open-buffer
download remains separate and includes unsaved edits. Browser requests carry the
selected workspace root; MCP clients can supply it. Cooperating workspace updates
are serialized while the root is checked and the file is read. On Unix, the
file is opened relative to a directory descriptor without following symlink
components, and hard links and non-regular files are rejected. Non-Unix uses a
weaker canonical-path fallback. An external writer can modify a file while it
is read; the operation does not promise an immutable snapshot. The native Rust
suite passed 339 tests with seven ignored; 136 frontend tests, 69 local browser
tests, the frontend production build and terminology check passed. A disposable native browser/server fixture verified
binary bytes, both MCP names, authorization, stale root and the 8 MiB boundary.
The native workspace-edit and code-editor fixtures passed. Physical desktop and
complete parity remain open.
The first Linux browser regression run found that the new flex rows stayed
visible after filtering. A scoped CSS rule corrected their hidden state; a
native browser fixture confirmed matching and nonmatching rows after the tree
loaded. The same fixture downloaded an 8 MiB saved file byte-for-byte in the
browser and verified that a larger file was rejected.

Both hosted test runs and a clean ARM64 build passed for
`342edf668c06c612d4749bbf98214fdbb5226a75`. The downloaded archive checksum and
source revision were verified; the extracted server binary (SHA-256
`f8d54d9345d6cc9b6e954b2669e42bc4b502dfb6bacec0cf77c5daba7aa828f1`)
was layered onto the preceding runtime with unchanged non-Rust inputs to create
derived image `sha256:c7009a02bf948d14b5ff88483e1a0365cdcb4272030dcafee9f3ea37c70a1540`,
not the complete hosted image. Its isolated browser suite passed 45 tests with
one skipped, including filtering, binary/MCP access, the 8 MiB download and
over-limit rejection; the PDF outage check and all 57 workflow tests passed.
After a verified SQLite backup and retention of the prior image, product, MCP,
mobile, PDF and persistence checks passed across restart, as did browser-origin
MCP, real local 7B MCP coding, synthetic MCP speech and a synthetic continuous
browser voice turn. The branch endpoint was `127.0.0.1:55288`. These checks do
not establish Mac integration, staging or physical desktop parity.

### Short continuous voice turns

Continuous browser voice previously required 500 ms of above-threshold capture
buffers, so a short answer in one 256 ms buffer could be discarded. The threshold
is now 200 ms of detected buffers; a native disposable-server browser fixture
sent a simulated 200 ms answer to transcription and chat and separately verified
that an all-silence capture was discarded. Four related browser tests and a
native debug server build passed. Detection remains a simple per-buffer RMS
heuristic, not a speech classifier: short loud noises may be transcribed, quiet
speech may be missed, and the actual resolution depends on the audio buffer and
sample rate. Physical microphones and broader noise conditions remain unverified.

Both hosted test runs and the clean ARM64 image build passed for
`e48b7092d11a614a247829a5392d45802fd8412d`. Its archive checksum and source
revision were verified. The extracted server binary (SHA-256
`715c3c7a142febdcfc2da1dc5031b5b5fe62a23d5ec4ab406b245b5f807b66ca`)
was layered on the previous runtime with unchanged non-Rust inputs, producing
derived image `sha256:8a4e6951cd7f0b28af4369e88f83956a7d61faf99c5a577e179876d4fa1254ae`,
not the complete clean hosted image. The candidate passed 57 isolated workflow
tests, 45 browser tests with one skipped, and the PDF outage check. After a
verified SQLite backup and retention of the previous image, product, MCP, mobile,
PDF and persistence checks passed across restart, as did the published-port MCP
origin check, real local 7B MCP coding, synthetic MCP speech and a longer
synthetic continuous browser voice turn. The branch endpoint was
`127.0.0.1:55288`. Three additional deployed-browser turns using synthetic
"Yes" reached real Whisper and the coding model: two transcripts were "Yes"
and one was "Best". This is not integration or staging acceptance.

A separate headless browser probe used the running branch server with only this
threshold substituted in the served page, synthetic Piper "Yes" audio, real
Model Host Whisper and a real local coding model. One turn was transcribed as
"Yes" and reached chat; a second was transcribed as "this" and failed the
expected-word assertion. Two direct MCP transcriptions of the same generated
phrase returned "Yes". The runs do not establish a cause or reliable short-phrase
recognition and did not use the updated Linux server image or a real microphone.
For one captured clip Whisper returned "Best" on three repeats while its Piper
source returned "Yes" on three repeats. Trimming the captured clip's leading
silence yielded "Yes" on three repeats; trimming only trailing silence did not.
In three additional captures, the untrimmed transcripts were "Yes", "Yes" and
"Less"; retaining about half a second of leading silence yielded "Yes" for all
three. This is a small synthetic sample, not evidence that automatic trimming
is generally safe: a quiet start to speech could be removed. No trimming was
added, and the sources of recognition errors remain unverified.

### Short browser voice diagnostic

With the deployed `37ffe58` runtime and real Model Host Whisper, the short
synthetic phrase "Say hello in one sentence" transcribed correctly in three
direct MCP requests. Four separately captured browser recordings all contained
the full voiced interval; when independently sent through MCP, three produced
the expected transcript and one did not. This demonstrates variability in the
tested path but does not establish whether browser audio processing or model
inference caused it. The fixture uses synthetic audio, and it does not validate
physical microphone input or recognition reliability across speakers.

### Desktop IDE workspace snapshots

The desktop IDE now opens a file with a backend-captured workspace root and
content snapshot. Saving checks both under the same SQLite workspace write lock
used by MCP and rejects a changed root or changed file. The editor retains newer
edits made during an earlier save and ignores a completion for a closed and
reopened tab. For Copilot patch mode, the desktop captures the root before model
generation, requires it during each preview, alias check and patch application,
and verifies open buffers' roots before refreshing them. A changed workspace
rejects review or application even when files have the same hash. Multi-file
application still writes files one at a time and now warns if a later failure
may have left earlier writes applied. Older Tauri commands and payloads remain
available for compatibility and do not gain a required root guard.

The SQLite reservation coordinates cooperating Studio processes, including
workspace updates; it cannot stop external filesystem writers or make a
filesystem write transactional with the database. Content is checked immediately
before writing but a non-cooperating writer can still race that check. Root and
content conflict tests, a concurrent database-lock test, Tauri mock-IPC checks
and mocked desktop UI checks passed. The frontend build and 136 frontend tests
passed, as did 69 browser tests and 338 Rust library tests (seven ignored). The
first full Rust run exposed a fixture using a noncanonical macOS temporary path;
the fixture was corrected to use registered paths and the full suite passed.
Physical native-window interaction remains unverified.

Both hosted test runs and the clean Linux ARM64 image build passed for
`e4f8613e54600fa17b33ea87682fd194d321eb92`. The archive checksum and source
revision were verified. Its server binary (SHA-256
`cf92733bcc4d263a5c876316d4a81c7c346c1f00bc80bbac3b23480e07f31a5b`)
was layered onto the preceding runtime with unchanged non-Rust inputs, producing
derived image `sha256:7f0d3761fba496f456212440fb244901940f5fe71e6d324c3cee26041c05601f`;
this is not the complete clean hosted image. The candidate passed 56 isolated
workflow tests, 45 browser tests with one skipped, and the PDF outage check.
After a verified SQLite backup and retention of the prior image, product, MCP,
mobile authorization, PDF and persistence checks passed across a restart. The
published-port MCP origin test, real local 7B MCP coding, synthetic MCP speech,
and continuous synthetic browser voice with real Whisper and a coding model also
passed. The worktree endpoint was `127.0.0.1:55288`. These results do not establish
complete desktop parity, physical audio behavior, Mac integration or VPS staging.

### Shared workflow topology

Desktop and web now consume one repository-owned workflow topology resource.
The desktop build imports it; Rust embeds it in the served browser page, escaping
characters that could terminate the JSON element. The existing workflow behavior
continues to be supplied by server APIs. A CI guard checks node and lane identity,
runtime-stage compatibility, link validity, acyclicity and lane membership.
It rejected synthetic missing-node, cyclic and duplicate-lane fixtures. The
desktop production build and 128 frontend tests passed; a disposable native
Studio and Chromium fixture passed workflow selection, history, artifact and
diagram checks using the server-supplied data. On the final source, all 67 browser
tests and 334 Rust library tests passed (seven ignored). The native fixture
included a label-fit assertion and desktop/mobile screenshot review. Focused Rust tests verified the rendered
JSON and escaping of a script-closing label. Physical native-window comparison
is still open.

Both hosted test runs and the clean ARM64 image build passed for `37ffe58`,
including the Docker frontend resource copy. The downloaded archive checksum
and source revision were verified. Its server binary (SHA-256
`ad63af4ba3964204a7f8abbbc152c30388d692bdb6f0072c56654edf835b3c0b`)
was layered onto the prior runtime to produce derived image
`sha256:d057feef085e46424d100b420259e04b2a148f1a78eb64ba150fa2e0c5cee923`,
not the full clean artifact. It passed 56 isolated workflow tests, 45 browser
tests with one skipped, and the PDF outage check. A checked database backup and
the prior image were retained. Product, MCP, mobile and PDF checks passed across
restart, along with browser-origin MCP, real local 7B MCP coding, MCP speech and
continuous browser voice using synthetic audio with real Model Host Whisper and
the local coding model. The branch endpoint was `127.0.0.1:55288`; physical
audio and general recognition reliability remain unverified.

### Connected browser workflow diagram

The browser stage review now offers an optional connected diagram using the
desktop workflow's intake, planning split/merge, execution, verification
split/merge and delivery topology. Selecting a stage in the diagram updates the
existing stage details; the existing labeled buttons provide keyboard and
screen-reader access. An optional focused view follows the selected runtime
stage, including scrolling it into view at mobile widths. Current and recorded
entry colors do not assert completion; planning branches still share one runtime
stage, while their selected diagram node remains distinct; the visual topology is explanatory. The later shared topology checkpoint
replaces the separate presentation definitions with one repository resource.

A disposable native Studio server and Chromium fixture verified 27 connections,
diagram and keyboard selection, focus behavior, unknown stages, stage history and
artifact isolation. The mobile test checked that the page does not widen and
the focused node is visible. Desktop and 390-pixel screenshots were reviewed;
the first layout and focus failures were corrected and the fixture rerun. The
frontend build and 128 frontend tests passed; the Rust library suite passed 333
tests with seven ignored, and all 67 local browser tests passed. Both hosted
test runs and a clean ARM64 build passed for `c28e337`. The archive checksum and
revision were verified; its server binary (SHA-256
`3ace41f7daa48deb2a8c01bd3c590f7ff1dccb031f22dc7723a499748e5633fb`)
was layered onto the prior runtime to produce derived image
`sha256:d803e3f524719ac6022ea0e23f0fd410f30f5d7b977be07abce6bd2d2a300e4e`,
not the full clean artifact. The candidate passed 56 workflow tests, 45 browser
tests with one skipped and the PDF outage check. A verified database backup and
the prior image were retained; product, MCP, mobile and PDF acceptance passed
across restart, along with browser-origin MCP, real local 7B MCP coding, MCP
speech and manual browser transcription checks. Continuous browser voice reached the local coding model but a
short synthetic greeting was misrecognized in two of three runs. A revised
fixture with a two-second silent lead-in and a longer sentence recognized both
expected words and received a model reply in two consecutive runs. This does not
establish general speech-recognition reliability or physical audio behavior.
The branch endpoint was `127.0.0.1:55288`. This is not full desktop workflow
parity or a physical native-window comparison.

### Manual browser microphone cleanup

Leaving the Voice tab or hiding the page now discards an unfinished manual
recording and stops its microphone. A pending microphone permission request can
finish after navigation; its returned stream is closed and cannot affect a new
recording. Pending transcription is aborted on navigation and its result is not
submitted. Once a transcript has already been submitted to chat or the planner,
this change does not cancel the model request. The existing manual review and
automatic-submit behavior remain available. Fourteen isolated browser cases
passed across manual and continuous sessions, including navigation, delayed
permission, restart, transcription cancellation and page hiding. The frontend
build and 128 frontend tests passed. A rebuilt native Studio server with a
simulated provider passed the existing manual review/submission and continuous
voice browser flows, as well as a navigation-and-discard check. Physical microphone and browser/device behavior remain
unverified. At `ca879db`, the complete local browser suite passed 67 tests,
the Rust library suite passed 333 with seven ignored, and the terminology check
passed. Both hosted test runs and the clean ARM64 build passed. The archive
checksum and revision were verified; its server binary (SHA-256
`b2567de6b94c528aec1d2fc59d89f8a579b86a85800283a50fdf5f0318668aa8`)
was layered onto the prior runtime to produce derived image
`sha256:95a6e192fcfc6f86e8d578f3b18c1e5bcf209bbd167ba47235e0debe13608250`,
not the full clean artifact. It passed 56 isolated workflow tests, 45 browser
tests with one skipped, and the PDF outage check. A verified database backup and
the prior image were retained. Product, MCP, mobile and PDF acceptance passed
across restart, as did published-port origin checks, real 7B MCP coding, real
MCP speech, synthetic browser transcription and continuous browser voice through
real Model Host Whisper and the local coding model. The branch endpoint was
`127.0.0.1:55288`; physical audio was not tested.

### Continuous browser voice conversation

The browser Voice screen now offers a continuous voice-chat session alongside
manual recording and transcript review. It records up to 18 seconds per turn,
detects a speech pause using a fixed audio threshold, transcribes through the
configured Studio service, submits to chat, and waits for device speech to end
before listening again. This session explicitly sends transcripts without review
and targets voice chat, independently of the manual recorder's target and review
settings. Ending the session or leaving Voice stops capture, aborts pending browser
requests, cancels browser speech and discards late results; aborting the browser
request does not prove a model server stopped processing it. A microphone permission
prompt cannot be cancelled programmatically, so a late stream is closed on return.
Speech-recognition thresholds, noise and physical devices need real-world testing;
this does not establish complete desktop voice parity.

A disposable native Studio server, simulated OpenAI-compatible transcription and
chat provider, and headless Chromium exercised a full turn, reply playback completion,
restart of listening and cleanup, and also passed the existing manual recording,
review and submission regression test. Nine isolated browser cases cover repeated
turns, speech waiting, late microphone permission, cancellation during transcription,
transcription failure, navigation and stopping while speaking. The frontend build,
128 frontend tests, and Rust library suite (333 passed, seven ignored) passed; the
full Rust run preceded the final browser-only cancellation adjustment. The new button
was visually inspected at mobile width without horizontal overflow. Neither fixture
uses physical audio or a live external provider.

Both hosted test runs and a clean ARM64 build passed for `cecec05`. The archive
checksum and source revision were verified; its server binary (SHA-256
`ed53dea6b22dca4ed778b38f586e55fd9cdb7dbbece45f3e381878769f6fd8cd`)
was layered onto the prior branch runtime to produce derived image
`sha256:6b6e4c09b31ac364926b232a48084c6d5fd82ba4b9b3a87130abb8b752c8330f`,
not the full clean artifact. This candidate passed 55 isolated workflow tests,
including continuous browser voice through a simulated provider, 45 browser
tests with one skipped, and the PDF outage check. A checked database backup and
the previous image were retained. Product, MCP, mobile and PDF checks passed
across restart, as did published-port origin checks, real 7B MCP coding, real
MCP speech and manual browser transcription. The deployed continuous browser
session also sent synthetic Piper audio through real Model Host Whisper to the
local 7B coding model; the recognized greeting and a nonempty reply were checked.
The branch endpoint was `127.0.0.1:55288`. Audio was synthetic and no physical
microphone or speaker was verified.

### Desktop Voice Chat transcription configuration

Voice Chat now asks the backend to resolve its transcription provider and
model before opening the microphone, and sends only its legacy `en-US` locale
fallback when transcribing. Server environment and saved configuration therefore
take precedence, including the official OpenAI model default. The preflight
checks disabled providers, incompatible protocols, synthesis-only selectors and
configured language mode locally; it cannot prove a remote model is available.
The displayed model is identified as the value resolved at session start; each
transcription resolves configuration again. A capture or transcription failure
ends the session instead of repeatedly opening the microphone. Stopping a
session discards pending capture or transcription results, including after a
new session starts; already-submitted model streams and native speech are not
cancelled by this change.

The frontend build and 128 frontend tests passed, as did six mocked Voice Chat
browser tests and four existing capture tests. The full Rust library suite passed
333 tests with seven ignored; focused command coverage includes legacy and new
Tauri IPC payloads and environment precedence.
These tests do not validate a native desktop window, microphone, speaker or a
live third-party account. Both hosted test runs and the clean ARM64 image build
passed for `6ebe923`; the later browser voice checkpoint records deployment of
a subsequent revision that includes it.

### Desktop Planner transcription precedence

Planner previously sent saved speech settings and a default `en-US` as explicit
request fields, which could mask the server's environment overrides. It now
lets Rust resolve configured provider, model and locale first; inferred Planner
provider/model values and the prior `en-US` locale are supplied only as
fallbacks. A fallback model is used only with its corresponding provider.
Explicit Tauri arguments retain highest precedence; an explicitly blank locale
environment setting still suppresses the saved value. A configured provider
also works when the frontend cannot infer any speech selection. The focused
Rust tests and mocked desktop voice tests pass for environment precedence and
fallback selection. A Tauri mock-IPC test also confirmed both legacy payloads
without the new fallback fields and the new camel-case fallback fields reach
the command, and the environment fixture covered both stale Planner fallbacks
and no frontend selection. The frontend suite passed 128 tests and its build,
four mocked desktop voice tests passed, and the full Rust suite passed 333
tests with seven ignored. Both hosted test runs and the clean ARM64 build passed
at `ef2e5c9`; the archive checksum and source revision were verified. Its server
binary (SHA-256
`eed30fc1f98fc8152c0c91d67e2bfd99cd405b8996b14c065c4522e1ea3e5e3e`)
was layered onto the prior runtime, creating derived image
`sha256:d8e6621f7263fc025eb5967c44eea93d834199f129e45a674956b54ee180cd66`,
not the full clean artifact. The candidate passed 54 isolated workflow tests,
45 remote browser tests with one skipped and PDF outage checks. A checked
database backup and prior image were retained; product, MCP, mobile and PDF
checks passed after restart, as did published-port origin and real local 7B MCP
coding checks. A separate disposable fixture saved server speech defaults and
used them through the browser and MCP for real synthetic Model Host transcription.
The branch endpoint was `127.0.0.1:55288`. This does not validate a native
desktop window, physical audio devices or live OpenAI access.

### OpenAI transcription default migration

OpenAI's documented file-transcription path now recommends `gpt-transcribe` and
states that `whisper-1` shuts down on February 26, 2027. When no transcription
model is configured or registered, Studio now selects `gpt-transcribe` only for
the official OpenAI HTTPS API root or `/v1` endpoint; compatible proxies and
local providers retain the existing `whisper-1` fallback. Explicit and
registered models still take precedence. The desktop Planner no longer sends a
hard-coded fallback model, so the same server choice applies to desktop, web and
MCP. In the shared client, automatic official `gpt-transcribe` locale hints such
as `en-US` are reduced to `en`; supported Chinese regional hints are preserved.
Other providers and explicit format overrides keep their original hints. See
[OpenAI's transcription guide](https://developers.openai.com/api/docs/guides/speech-to-text)
and [deprecation guidance](https://developers.openai.com/api/docs/guides/transcription).
The packaged client passed 66 tests; the Studio speech tests passed 15 with one
local-model test ignored, the frontend passed 128 tests and its production build,
and four mocked desktop voice-capture tests passed. The mock confirms Planner
omits the fallback model and delegates selection to Rust. The independent consumer
was pinned to `1d8df226a22e7c4e0ddd21c3e46a654c410ca21f`; its Linux offline
contract suite passed, and its non-root, read-only probe passed real Model Host
discovery, completion, streaming, token-limit handling and synthetic
`piper-ljspeech` / `whisper-tiny-metal` speech against `qwen-05b-comparison`.
The test's exact disposable Docker cache entries were removed afterward to
recover space; running images and data volumes were retained. Linux branch
validation used a clean ARM64 build at `f9bdb3e` and the later test fixture at
`f523688`; both hosted test runs passed. Its archive checksum and source revision
were verified. The extracted server binary (SHA-256
`f7c638cbb764f3d1071a90913cd08e5dc9997cc5a3bde26607496979feb0582f`)
was layered onto the prior runtime, producing derived image
`sha256:6047abf6602cdf8bd9cd4d6a95c17f27fd945e9e396cff18a7b611fed8923694`;
this is not the full clean artifact. The candidate passed 54 isolated workflow
tests, including a compatible-provider fallback through the browser API and MCP,
45 remote browser tests with one skipped, and the PDF outage check. The native
Rust library suite passed 330 tests with seven ignored. A checked database backup
and prior image were retained; product, MCP, mobile and PDF acceptance passed
after restart, as did published-port origin checks, a real local 7B MCP coding
request, an MCP Piper/Whisper round trip and a headless browser recording using
synthetic Piper audio. The branch URL was `127.0.0.1:55288`. Physical audio,
live OpenAI access and actual OpenAI account/model availability remain unverified.

### Workflow map stage indicators

The browser map labels the current stage, stages entered according to recorded
transition history, and stages without recorded entry. These labels do not
assert completion or prove an unrecorded stage never ran; planning labels share
one runtime stage and do not establish that individual planning branches ran.
Map selection is exposed through `aria-pressed` and has a visible focus-style
outline. The native server build and disposable browser fixture passed for
current/entered/unrecorded states, mouse and keyboard selection, workflow
isolation, and all map controls at a 390-pixel viewport. A headless browser
capture was visually reviewed at that width and map spacing was increased;
a desktop-width capture was also reviewed. This is not a complete layout audit.
Both hosted test runs and the clean ARM64 build passed at `1a34cbf`; the archive
checksum and source revision were verified. Its extracted server binary (SHA-256
`3197c3ffb0594fd0f36378194eb0b89716a7abac670b14b78b8e683d1c6b03a5`)
was layered onto the prior branch image to produce derived image
`sha256:394d98e8d6563641e02bd5ccaedc59fad27b09fe3eb1bf2c940ce9de05725da7`,
not the full clean artifact. The candidate passed 53 isolated workflow tests,
45 browser tests with one skipped, and the PDF outage check. A checked database
backup and prior image were retained. After deployment, product, MCP, mobile and
PDF checks passed across restart, as did the published-port origin check and a
real `qwen25-coder-7b-q4` MCP coding request. The branch endpoint was
`127.0.0.1:55288`. The desktop SVG connections and focused-node layout remain open.

### Browser workflow map

The recorded-stage review now includes an explanatory workflow map with the
desktop's intake, planning, execution, verification and delivery lanes. Its
stage buttons select the corresponding recorded-stage details, including stages
with no recorded events; structural split nodes are labeled as explanation,
not evidence of execution. Multiple planning labels share the `planning`
runtime stage, as on desktop. The native server build and disposable browser
fixture passed, including navigation to a stage with no recorded events. The selected-stage view also
groups recorded model calls by their stage or associated agent run; the native
fixture verified the selected workflow's call and excluded the other workflow's
call. Hosted tests and the clean ARM64 build passed for `ba058cd`; the archive
checksum and revision were verified. Its server binary (SHA-256
`4e34cae630373a437f3c33809748ab3d376b0d063513df8bf293b5b9d1dbd444`)
was applied to the prior branch image, producing derived image
`sha256:d126dd21b740db55f86e7a8c583bbb1c02397612305efa304226f3894c362fb7`;
this is not the full clean artifact. The candidate passed 53 isolated workflow
tests, 45 browser tests with one skipped, and PDF outage checks. A checked
database backup and prior image were retained; product, MCP, mobile and PDF
acceptance passed after restart, as did published-port origin checks and a real
`qwen25-coder-7b-q4` MCP coding request. The branch endpoint at this checkpoint
was `127.0.0.1:55288`. This map does not yet reproduce the desktop SVG
connections, stage status colors or focused-node layout.
A 390-pixel-wide native browser fixture also confirmed that the Coding map
control fits the viewport; it is not a comprehensive mobile layout audit.

### Workflow stage review

The browser can request transition history and agent runs for the selected
workflow, select a recorded stage, and view that stage's transitions, runs and
associated work-item artifacts. The history endpoint uses the same repository
query as desktop and MCP and requires the mobile token. A disposable native
fixture verified authentication, MCP/HTTP agreement, workflow isolation,
stage selection, and reading an associated artifact. The native Rust suite
passed 327 tests with seven ignored. Hosted tests and the clean ARM64 build
passed at `58d39ec`; its archive checksum and source revision were verified.
The extracted server binary (SHA-256
`0386d12c395bbac68ae4af90610ba53bedc6bb85c6f8b51693ec8fe76af0e413`)
was layered onto the preceding branch image, yielding derived image
`sha256:c5f2aaf59ccf17d8335bdf31943cd107af30c52bab127b2f9262fd03a9ed23f1`;
this is not the full clean artifact. The candidate passed 53 isolated workflow
tests, 45 browser tests with one skipped, and PDF outage checks. A checked
database backup and prior image were retained. The deployed branch passed
product, MCP, mobile and PDF acceptance across restart, published-port origin
checks, and a real `qwen25-coder-7b-q4` MCP coding request; it was available
at `127.0.0.1:55288` at this checkpoint. This is a recorded-stage view, not yet a replacement
for the desktop's explanatory split/merge diagram. The history query, like the
desktop query, is unpaginated.

### Workflow usage and agent-run visibility

The workflow-call browser control also retrieves the selected workflow's agent
runs and summarizes input/output tokens, failures and duration. When no
per-call records exist, it labels available agent-run token totals as legacy
telemetry instead. The corresponding authenticated HTTP route uses the same
agent-run query as desktop and MCP. The native server build and disposable
browser fixture passed for both per-call and legacy totals. Hosted tests and the
clean ARM64 build passed at `ac2144d`; the archive checksum and source revision
were verified. Its server binary (SHA-256
`97598f3cfd8e66d3cbd4e67edea5d470bd99873637a8116a3e2d1244d3d4adc9`)
was layered onto the preceding branch image, creating derived image
`sha256:0a057f8ba93cebc8196aadd40bfa411438c0893c457cfcf13b60824c40a50877`.
This is a derived image, not the full clean artifact. The candidate passed 53
isolated workflow tests, 45 browser tests with one skipped and PDF outage
checks. A checked database backup and prior image were retained; the deployed
branch passed product, MCP, mobile and PDF acceptance across restart, published
port origin checks, and a real `qwen25-coder-7b-q4` MCP coding request. Its URL
was `127.0.0.1:55288` at this checkpoint. This does not add the desktop's full workflow diagram
or stage-by-stage artifact review. The desktop diagram contains structural
split/merge nodes as well as actual runtime stages; its selected-stage panel
associates runs and artifacts and shows recent transition history. MCP already
provides `get_workflow_history`; the newer stage-review checkpoint above adds
browser history and stage selection. A follow-up must distinguish structural nodes
from recorded runtime events and keep the selected workflow's runs, transitions
and artifacts scoped together rather than presenting the diagram as proof of
execution.

### Workflow-call branch deployment

The browser now displays recorded model-call summaries for the selected work
item's latest workflow, and MCP exposes `list_agent_model_calls_for_workflow`.
A disposable native fixture verified two-workflow isolation, authentication,
MCP/HTTP agreement and the browser display. The isolated Linux simulated-provider
workflow suite passed 53 tests, including the new check; the remote browser suite
passed 45 with one skipped, and its PDF outage check passed. The native Rust
library suite passed 327 tests with seven ignored; frontend tests passed 128 and
the frontend production build passed.

Hosted tests and the clean Linux ARM64 build passed for `de9c626`. Its archive
checksum and source revision were checked, and the extracted server binary
(`a847c10b02aeac7c33090146fee2ea3c2e39ae24f1024c8039233f7e7743a018`)
was layered onto the prior branch image, yielding derived image
`sha256:e93edfb0d9985fc8baa927011a8b66e42490653501cf62dea3558602adcf8091`.
This is a derived image, not the full hosted artifact. A checked database backup
and prior image were retained before deployment. Product, MCP, mobile, PDF and
persistence acceptance passed across restart; the published-port origin test
and a real `qwen25-coder-7b-q4` MCP coding request also passed. The branch is
available at `127.0.0.1:55288` at this checkpoint. Model-call retrieval uses the
existing unpaginated desktop query, and this summary is not complete desktop
workflow-review parity. Mac integration and VPS staging remain unverified.

### Current real-model workflow revalidation

On the deployed branch image derived from runtime `a850602`, a disposable
existing-module workflow used the real `qwen25-coder-7b-q4` Model Host model,
JSON-object coding mode, an alternate work-item workspace, and a 4,096-token
non-coding budget. Headless Chrome approved both the plan and test-review gates.
The generated edit passed the workflow syntax test, independent behavioral and
duplicate-declaration checks, and was delivered to a disposable Git remote.
The product's default workspace was untouched. The coding trace confirmed the
duplicate-definition guidance reached the model; it also recorded a rejected
repeat replacement before the model completed. This is one successful sample,
not a guarantee of model quality, physical desktop behavior or staging readiness.
The fixture containers and volumes were removed; the branch remained healthy.

A separate new-module run on the same image and 7B model, with the same JSON
mode, workspace override, token budget and browser approvals, also passed syntax
and independent `sumEven` behavior assertions before delivery to its disposable
Git remote. The default workspace remained untouched. This is one successful
new-module sample and does not erase the earlier incomplete-function failure or
establish general coding reliability.

### Historical image archive and Docker headroom

To restore working space without removing the current branch image, immediate
rollback image, containers or volumes, 14 older Studio-only validation image
records (27 tags) from a separate, unused image chain were exported and then
removed from Docker. Before removal, all tags and their root filesystem layer
identities were checked against the archive, and no container referenced those
images. Afterward all 94 OCI blob content hashes and the archive checksum were
verified. The private archive, checksum and tag-to-layer inventory are in
`~/.local/share/work-environments/aruvi-studio-worktree-0e3d3e51014c/image-archives/`.
The archive `historical-studio-20261121.tar.gz` has SHA-256
`4bb1e65b23b5e2c37a1853ec2456cc65063f2e97512bd1c6b7a51f6e0f0d7b7d`;
`docker load -i <archive>` restores its archived tags and layers when needed.
Historical checkpoints below mentioning those tags describe their earlier state;
the inventory identifies which are now archived. Docker VM free space increased
from about 642 MiB to 2.4 GiB, and the branch app and PDF service remained
healthy. The active image and `pre-a850602` rollback image remain in Docker.

### Browser and MCP workspace editing

Browser Workspaces and `aruvi_repositories.update_repository` now share the
desktop backend operation for name, path, remote URL and default branch updates.
A changed browser path must be an accessible Git working repository, matching
the browser registration constraint; MCP and desktop retain their existing path
validation. Both remote interfaces require a repository snapshot and reject stale changes;
the desktop command remains compatible without one. Workspace changes and
inherited work-item branch updates commit together. Active/paused workflows or
running CLI operations associated with the workspace block path, remote or
branch changes. Registration and workspace creation use the same SQLite write
lock to coordinate duplicate path checks. This protection requires cooperating
versions sharing a database; legacy/direct writers and external filesystem
changes are outside it. MCP write protection requires clients to supply the
opened root. The later desktop IDE workspace snapshots checkpoint supersedes
the original desktop-buffer limitation below.

Historical desktop IDE finding: the original Tauri file-read command returns content but
not the opened workspace root, and its save command fetches the repository's
current path and writes without comparing the buffer's original content. A
workspace-path change or external edit can therefore redirect or overwrite a
stale desktop buffer. Reviewed desktop patches check the file hash/existence but
also resolve the current workspace path without an opened-root check. A complete
fix needs an atomic server-side snapshot of root and content at open, guarded
save and patch operations coordinated with workspace updates, and tests for path
changes, external content edits, concurrent updates and older IPC clients. This
was the desktop data-integrity gap addressed by the later checkpoint. The older
commands remain available for compatibility and retain their original behavior.

A disposable native browser/MCP fixture tested stale snapshots and preserved
drafts, duplicate and concurrent registrations, active/paused workflow and CLI
guards, atomic rollback, propagation of default but not custom branches, and
rejection of an open file save after changing its workspace path. The same
fixture ran the new remote Playwright case on a native server. A Rust endpoint
test and existing native editor, Copilot and root-guard fixtures passed. The
native server and frontend build passed, as did all 128 frontend tests and 327
Rust library tests (seven ignored) at `a797d7d`. The later changed-path Git
validation passed the focused Rust and native browser/MCP tests, including
non-Git and bare repositories; the Linux browser case also checks rejection of a
non-Git path. Its full hosted checks remain pending. The clean
ARM64 image and both hosted test runs passed for `a797d7d`, but its isolated Linux browser suite found an
ambiguous workspace-name label in an existing registration test: 44 passed,
one skipped and one failed. The initial replacement label still contained the
registration label as a substring, which the existing Playwright selector
matches. The edit field now uses a non-overlapping label; updated native
workspace and editor browser fixtures passed, including a check using the same
non-exact registration selector. The final runtime revision `a85060285f9cf418101fa4a0d180233b2971a68e` passed
both hosted test runs and a clean ARM64 image build. Its archive checksum and
revision matched. The server binary (`sha256:d24d9b11a0261c82852c21eb78e428b42ea5e38d38a80f3ec5dee095ca40a897`)
was layered onto the previous branch runtime to create derived image
`sha256:232d46fa3392d460c7f2aab4f5b9dc53a286d8cdb2b4dcd2b38c45c372423208`;
this is not the full hosted image. It passed 45 Linux browser tests (one skipped),
the PDF outage check and all 53 workflow tests. After a checked SQLite backup
and retaining the previous image, the derived candidate was deployed to the
branch. Product, MCP/mobile authorization, PDF and persistence acceptance passed
across restart, along with browser MCP-origin checks and real 7B general and
coding requests. A branch browser edited a uniquely named unattached workspace;
MCP verified the changes and rejected a stale snapshot, and the fixture record
was deleted. A browser catalog import was also verified through MCP and its
fixture product archived. The previous image is tagged
`aruvi-studio-worktree-backup:pre-a850602` and the checked backup is in
`/private/tmp/aruvi-workspace-a850602`. Docker VM free space was approximately
643 MiB after validation. Physical desktop acceptance and staging remain
pending.

### Browser workspace root guard

Browser file saves and reviewed patch applications now carry the workspace
path captured when it was opened. Before writing, the server checks that path
under a SQLite write lock, coordinating with database updates from other
processes using the same database. A stale browser buffer or reviewed patch is
rejected if the workspace path changed, even when the destination file has the
same contents. Reads and patch previews also check the expected path, but their
check and filesystem operation are separate; this is not a complete snapshot
or protection against external filesystem changes. MCP file reads return the
registered root; callers can pass it as `expected_root` to file writes and both
patch application actions. Those actions hold the same SQLite write lock through
the mutation. Older API callers can omit the path and retain their former
behavior. Desktop buffers and external filesystem changes are not covered.

A disposable native browser test used a separate process holding a SQLite write
lock to change the registered path while a save waited; it verified conflict,
unchanged files, rejection of a stale reviewed patch, a valid current-root
patch, and a legacy save. The fixture also checked MCP read metadata, stale
writes and patches, a valid write, and an MCP write waiting on a separate
process that changes the path. A disposable two-server Linux fixture also
verified stale browser-API and MCP writes after a path change, including an MCP
write waiting for a separate SQLite writer; it passed twice on the deployed
branch image. A Rust endpoint test and native editor and general Copilot
regression fixtures passed. The server build and full Rust library suite
passed (326 tests, seven ignored). Linux container and branch-deployment checks
remain pending, and workspace editing has not yet been exposed through the
browser or MCP.

### Remote catalog bulk import

The browser Products screen and `aruvi_catalog.submit_inline_bulk_import` can
submit UTF-8 JSON or CSV without a server-side file path. Requests carry at
most 1 MiB of content; the backend records the source as `<inline>` and uses
the existing asynchronous import jobs. Existing path-based imports continue to
work. Import is an upsert: matching IDs can change existing records, and a
failure after a committed batch can leave earlier batches applied. The browser
asks for confirmation and displays job errors; it does not provide an atomic
preview or rollback. The authenticated browser endpoint and MCP share the
same parser and persistence implementation.

A disposable native server and headless Chrome fixture verified JSON and CSV
submissions, persisted products, the legacy path import, malformed input,
size limits, unauthorized access and error status; it also ran the remote
Playwright import test against the native server. The Rust bulk-import tests,
server build and frontend build passed; the full Rust library suite passed 325
tests with seven ignored, and all 128 frontend tests passed. Both hosted tests
and the clean ARM64 image build passed for `b09491f01f530062cf6a6828ce90d2603e18e590`.
The archive checksum and revision matched. Its server binary was layered onto
the prior branch runtime, producing derived image
`sha256:f021d9aabbab22fcfca222e0ab2d971e9f205f9484875c8bc5921d7c678cf980`;
this is not the full hosted image. The candidate passed 44 Linux browser tests
(one skipped), the PDF outage check, and 53 workflow tests. After a checked
SQLite backup and retaining the previous image, it was deployed to the branch;
product, MCP/mobile authorization, PDF and persistence acceptance passed across
restart, as did MCP-origin checks and real 7B general and coding requests. A
headless browser imported a uniquely named fixture into the branch; MCP verified
the resulting product and then archived it. An initial cleanup used the wrong
MCP argument name; that fixture was subsequently archived as well. The prior
image is tagged `aruvi-studio-worktree-backup:pre-b09491f`, and the checked
backup is in `/private/tmp/aruvi-import-b09491f`.

### Browser workspace file copies and Copilot tabs

The browser workspace can download the open UTF-8 file copy, including unsaved
edits, without writing to the repository. Consistent CRLF files retain their
line endings; read-only mixed-line-ending files download their original bytes.
This is a snapshot of the open buffer, which may differ from a later disk change;
it does not reveal the server folder or support binary and oversized files. A
fix also preserves the general Copilot transcript when closing an active tab
while other file tabs remain open. A disposable native server and headless
Chrome test verified these cases, the unchanged disk contents, and existing
simulated Copilot streaming and patch flows. A separate disposable native
server test also passed the same browser flow with the optional Monaco editor,
including downloads, unsaved tabs, guarded saves and line endings. The test
refocuses the editor before invoking its save shortcut after a download. Linux
image and branch-deployment validation for this change subsequently passed as
follows.

The clean hosted ARM64 build of `b704d5b2f7f53e6026db7f709945eb3ef00027db`
and both hosted test runs passed; the later `d67c01e` commit changes only tests,
the test entry point and this checkpoint, and its two hosted test runs passed.
The hosted image archive passed its checksum and source-revision checks. Its
server binary (`sha256:95e5fe962748d8829a84f5ced8ce67c77e6fe483f799dd453aba7c8c78cdbff6`)
was overlaid onto the existing worktree runtime, producing derived image
`sha256:fe656b9d4cfd2aea46f3ab491539aa80758326180ccc1edcf6af90c161d0b806`;
this is not the complete clean hosted image. The candidate passed 43 Linux
browser tests (one intentionally skipped), PDF isolation and outage checks,
and 53 workflow tests. After a checked SQLite backup and preserving the prior
image, the branch app and PDF services were deployed with the derived image.
Product, MCP/mobile authorization, PDF and persistence checks passed across a
restart, as did browser MCP-origin checks and real 7B general Copilot and coding
requests. An authenticated headless browser also streamed a real 7B coding
answer from this deployment, and both the MCP Piper-to-Whisper round trip and
the browser synthetic-microphone transcription passed against Model Host. These
checks do not establish physical microphone or audible speaker behavior.
The previous image is tagged `aruvi-studio-worktree-backup:pre-b704d5b`
and the checked database backup is in `/private/tmp/aruvi-browser-b704d5b`.
Docker VM free space was approximately 759 MiB after tests. Staging and native
window acceptance remain outstanding.

### Browser IDE Copilot without a file

The general Copilot HTTP (buffered and streaming) and MCP actions now share
server-side request limits: at most 100 messages and 256,000 Unicode
characters, a nonblank user message, supported chat roles, temperature 0–2 and
`max_tokens` 1–32,768. The browser already applies smaller history limits.
Direct general-Copilot requests outside these limits, which were previously
accepted, now fail before contacting the provider; the separate general model
chat operation is unchanged. Native boundary tests and authenticated HTTP/MCP
tests covered the validator. A disposable native browser fixture passed its
simulated-provider chat and patch flows, and both browser and MCP general
Copilot received a nonempty reply from the real 7B Model Host. The native Rust
library suite passed 323 tests with seven ignored. Native-window acceptance
remains pending.
The native fixture also sent invalid token limits, temperatures, roles and
oversized messages through buffered HTTP, streaming HTTP and MCP, and verified
that none reached its simulated provider. Equivalent Linux container tests and
checks against the deployed worktree rejected the same invalid cases through all
three interfaces.

For runtime revision `c88773fda2de69a1726b15065c72dbb0fa68d25e`, both hosted
test runs and the clean Linux ARM64 image build passed. The image archive's
checksum and revision matched; its server binary was layered onto the previous
unchanged worktree runtime, producing derived image
`sha256:b9ff10932cebc416558b497ce6e9fb9fbb9b31241ad45e54eb8e1d2f0c88f8a9`,
not the complete hosted image. Its disposable Linux browser suite passed 43
tests (one skipped), the workflow suite passed 53, and the PDF outage check
passed. The branch deployment passed product, mobile/MCP authorization, PDF
and persistence acceptance across restart, MCP-origin checks and real 7B
coding and general-Copilot requests. A checked database backup and prior image
were retained before deployment. This is not staging or physical desktop
acceptance.

The clean hosted ARM64 build and both hosted test runs for
`6d23c1d3e4acc8e068af8dddf0fd5bd54ebea9a6` passed. Its downloaded image archive
passed its checksum and revision checks. The extracted server binary was layered
over the unchanged previous worktree runtime, producing derived image
`sha256:f9e9b4217734878d242aafbaf8f796416ea5710fa0b8c954cbae5e873c4d6d9f`;
this is not the complete hosted image. In disposable Linux containers the
browser suite passed 43 tests (one skipped), including general MCP Copilot and
no-file patch review, concurrent-change rejection and streaming; 53 workflow
tests, PDF outage isolation and artifact confinement/paging also passed. After
a checked SQLite backup, the candidate was deployed to the worktree. Product,
MCP, mobile authorization, PDF and persistence acceptance passed across restart,
as did browser MCP-origin checks and real 7B coding and general-Copilot MCP
requests. The prior worktree image was retained for rollback. These checks do
not establish staging or physical desktop parity.

The desktop IDE can chat with Copilot without selecting a file. The browser now
also offers a separate general conversation, including streaming and reset, and
restores it when the last open file is closed. General requests send the prompt,
instructions and bounded history rather than a repository path or file content.
They use authenticated browser IDE endpoints and are recorded as IDE calls.
With a workspace selected, the browser can also propose a patch without an
open file. The server supplies the patch format instruction; review previews
each file and guarded application checks the previewed base. File conversations
remain separate, and an open file must be saved before proposing a patch.

A disposable native server and headless browser exercised both completion modes,
authentication, conversation history and switching into and out of a file using
a simulated provider (`bash scripts/test native-general-copilot`, after building
the native server). A mock-browser fixture and an Anthropic protocol fixture
also covered the new paths. The fixture additionally exercised buffered and
streamed proposals without an open file, rejection after a file changed between
review and application, and the existing open-file path. Application of a
multi-file proposal is still sequential and may stop after partial success.
The native Model Host fixture with `--browser` also exercised general Copilot
without a file using the real `qwen25-coder-7b-q4` host, after an MCP coding
completion; it checked that the browser received a nonempty answer, not its
correctness. MCP now also exposes `aruvi_models/run_general_copilot`, including
the server's patch-format instruction and IDE activity recording. A simulated
Anthropic test checked the instruction and telemetry; the native fixture also
received a nonempty response through this action from the real 7B host. This
does not establish native-window, live cloud-provider,
container deployment or complete IDE parity.

### Shared artifact reading

Desktop, MCP and browser artifact text reads share a confined reader. The
full-text API has a 2 MiB UTF-8 limit; separate 64 KiB pages provide access to
larger text artifacts. Browser test results keep their smaller 256 KiB full-read
limit and work-item/type checks. This closes a difference where desktop and MCP followed
stored paths outside the configured artifact directory. Unix opens walk from an
artifact-directory descriptor and reject symlink components, including a
parent swapped after path resolution; non-Unix retains a canonicalize/open
race. The page version is metadata-based rather than a content hash: ordinary
file changes are rejected, but it is not a snapshot against a malicious writer.
Hard links and in-place content changes are not prevented. Existing records
outside the current directory and non-text files require separate recovery.

The desktop artifact modal and browser Work view can now read a large text
artifact in bounded pages; MCP exposes `read_artifact_page`. A first page
returns a version and each subsequent request must supply it. A page ends on a
UTF-8 boundary and detected changes require a restart. The existing full-read
APIs and their limits are unchanged. Desktop's paged view displays one page at
a time; its full-content trace timeline still requires a full read. The
version is derived from file metadata, not a content hash or an immutable
snapshot, and non-Unix metadata offers weaker change detection. A native
desktop IPC test, a desktop-modal browser fixture, and a disposable native
server/headless browser test exercised paging, including a 2 MiB-plus file and
a changed-file rejection. Real native-window interaction remains unverified.

For `8abf3ba0145bdb971496d80aa7dce9390f3ceb43`, the native Rust suite passed
322 tests (seven ignored), the frontend passed 128 tests and its build, and
both hosted test runs and the clean Linux ARM64 build passed. The hosted image
archive checksum and source revision were verified; its server binary was
layered onto the unchanged previous runtime to produce derived image
`sha256:a5556abfea7279ce7c22ebcedb0862d3eda00a02a70496c88f3d54d99e53b088`.
The disposable Linux tests reconstructed a text artifact larger than 2 MiB via
MCP, paged it in a browser, and rejected a same-size edit between pages. The
workflow and remote browser suites passed (43 browser tests, one skipped), as
did the PDF outage check. The worktree deployment passed restart acceptance,
MCP origin and authorization checks, and a local coding-model fixture. A
checked SQLite backup and the previous image were retained before deployment.
These results do not establish staging readiness or native-window parity.

An existing parallel Rust test failure was traced to a wildcard model-response
queue shared between unrelated test databases. Test-only wildcard responses are
now scoped to their SQLite pool; the previously interfering tests passed
together and a focused pool-isolation test passed. This changes no production
model routing.

The final macOS library suite passed 321 tests with seven ignored; both hosted
test runs and the clean Linux ARM64 build of
`d72db2e198ad06374859dd960cf097ed5c6a2769` passed. The image archive checksum
and source revision were verified. Its extracted server binary (SHA-256
`3c619237a4190fe52ebe12152b3901d2b988b0e050ba1fa11ec29384bce047f9`)
was layered over the unchanged previous branch runtime, yielding derived image
`sha256:db5a852f728518337d9d56043fa6a6c58e43748047fa15f3f7d0db13fad1ee42`;
this is not the complete hosted image. The candidate passed 53 browser/workflow
scenarios and the two-container transition and Git-delivery races. A disposable
Linux fixture checked valid, outside-directory, symlink and oversized artifact
reads through browser and MCP; the preceding image failed that fixture by
allowing the outside-directory MCP read. The fixture is available as
`bash scripts/test container-artifact-boundaries` and can select a candidate via
`ARUVI_TEST_APP_IMAGE`.

After deployment, product, MCP/mobile authorization, PDF and persistence
acceptance passed across restart, as did browser MCP-origin and real 7B MCP
coding checks. A checked SQLite backup and the prior image are retained. A
read-only compatibility count found no artifact records in this worktree
database, so it does not establish compatibility with historical user data.
The branch endpoint after acceptance was `127.0.0.1:55273`, subject to change
on restart. Staging, non-Unix race behavior and complete desktop parity remain
unverified.

### Current independent client, voice and dependency revalidation

The current worktree provider inventory contains the two Model Host entries and
the seeded LM Studio entry, with no configured OpenAI, Anthropic or DeepSeek
provider. The LM Studio connectivity check failed from the container using its
saved endpoint; this does not establish whether LM Studio is running on the Mac.
A separate TCP probe found that Mac loopback port 1234 was not accepting
connections at the time. Live LM Studio and third-party provider behavior
remain unverified.

After the Copilot branch deployment, the running container again completed a
real Model Host `piper-ljspeech` to `whisper-tiny-metal` round trip through MCP.
Headless Chrome also recorded synthetic Piper audio and sent it through the
browser transcription flow to Whisper. These checks do not test a physical
microphone or audible output. Desktop Execution settings now state that the
saved Docker host and maximum retry values are not currently used or enforced;
configured test commands run as the Studio server user. Implementing actual
retry policy and execution isolation remains open.

At `6d23c1d`, the shared-client pin/source check, running worktree MCP-origin
check, npm audit, and SQLx vendor-provenance check passed again. A refreshed
RustSec scan at database commit `55e1c3dfbd834237a05bbbf7b50ba3b5be27b662`
again reported `RUSTSEC-2023-0071`, 14 unmaintained warnings and two unsound
warnings. These are lockfile findings and retain the release-review limitations
described below. The Mac console reported locked during this revalidation.

On 2026-11-21, the independent consumer's manifest, lockfile and source-pin
checks passed; the pinned client source and manifest match Studio's current
crate. The Linux consumer rebuilt with 31 offline contract tests passing. Against
the running native Model Host integration environment, the consumer exercised
`qwen-05b-comparison` discovery, completion, streaming and token-limit errors,
and a synthetic `piper-ljspeech` / `whisper-tiny-metal` round trip. The running
Studio branch separately passed the real MCP speech round trip and a headless
Chrome recording of synthetic Piper audio followed by Whisper transcription.
These do not establish physical microphone or speaker behavior. An attempted
combined probe against the separate coding-validation host reported that the
voice models were not advertised there; the integration host advertises the
models used for the successful combined probe.
The Mac's console again reported a locked screen, so native-window acceptance
could not be repeated. The consumer build temporarily reduced the shared Docker
VM's available space below 1 GiB; its four identified build-cache records were
removed by ID, restoring approximately 1.9 GiB without changing the running
Studio containers or volumes.

`npm audit` reported no vulnerabilities, and `bash scripts/test sqlx-patch`
verified the vendored patch's pinned-source provenance. Cargo-audit 0.23.0 against
the Studio lockfile and RustSec commit
`55e1c3dfbd834237a05bbbf7b50ba3b5be27b662` reported the existing
`RUSTSEC-2023-0071` RSA lockfile vulnerability, 14 unmaintained and two unsound
warnings. The separately pinned consumer lockfile had no advisories or warnings.
The `chrono` unmaintained warning, `RUSTSEC-2026-0543`, is newly reported in
this scan. Studio uses chrono directly for timestamps, EPUB metadata and local
quiet-hours evaluation; a migration must preserve timestamp and timezone
behavior, including daylight-saving transitions. Cargo's all-target,
all-features tree selected chrono only through Studio and did not select RSA;
this is not a binary-level proof or coverage of other manifests. The local SQLx
patch remains outside cargo-audit's source review. These findings remain open
release-review items.

### Quiet-hours migration investigation

A native and Linux comparison of chrono 0.4.44 with Jiff 0.2.38 found that
the proposed replacement is not a drop-in change: with an invalid `TZ`, chrono
used the machine's configured local zone while Jiff fell back to UTC, and a
100 ms UTC timestamp formatted with three fractional digits in chrono but one
in Jiff. Valid New York DST transition examples and the tested hour/minute
strings agreed. The comparison was limited to those cases and is not a general
compatibility proof. The dependency has therefore not been replaced.

Quiet-hours evaluation now has native regression coverage for inclusive start,
exclusive end, midnight crossing, equal or missing boundaries and invalid
times. A separate process with an explicit POSIX timezone verifies both
occurrences of 01:30 during fall-back and the spring-forward gap. This protects
the tested existing behavior; Windows and other timezone configurations remain
to be validated when selecting a maintained replacement.

The macOS Rust library suite on `938391c0f8fb53e623013e25cc430b80a2b76f69`
passed 319 tests with seven ignored; both hosted test runs and the clean Linux
ARM64 container build passed. The archive checksum and source revision were
verified. Its extracted server binary (SHA-256
`583976fd3da24afae97a1e6e0f73fa73b3f0ce4e95c75893b50674da511ebe76`)
was layered over the unchanged preceding branch runtime, producing derived
image `sha256:835a7b810ecb947dc3e2b36fc2298e826fea5e91ad0b24249c952952662c27bd`;
this is not the complete hosted image. The candidate passed 53 workflow
scenarios, including browser quiet-hours configuration and enforcement, plus
the two-container workflow-decision and Git-delivery races. After deployment,
product, MCP/mobile authorization, PDF and persistence acceptance passed across
restart, as did browser MCP-origin and real 7B MCP coding checks. A checked
SQLite backup and the prior image are retained. The branch endpoint after
acceptance was `127.0.0.1:55261`, subject to change on restart. This does not
establish staging, complete desktop parity or a replacement for chrono.

### Real-model code review and test scope

Two consecutive disposable `qwen25-coder-7b-q4` extend-module workflows with
a work-item workspace override, prompt template and 8,192-token non-coding
budget reached test review. Both passed the configured JavaScript syntax check,
and the prompt template and edit guidance reached the model. Independent
network-isolated behavioral assertions rejected both: one omitted the existing
export and the other exported a function it had not defined. The disposable
remote remained unchanged, and the product's default workspace was untouched.
These are two failed samples, not a general measurement of the model.
A subsequent run used the same 7B model, extend-module task and workspace
override with JSON-object output enabled for the coding agent, no prompt
template, and a 4,096-token non-coding budget. It passed the syntax gate and
independent network-isolated behavioral assertions, preserved the default
workspace, and delivered the verified file to the disposable Git remote. The
configuration differs in several respects, so this single success does not
establish that JSON mode caused it or that it will reliably succeed. JSON mode
is an explicit per-agent boundary and depends on model support.

Browser Work now explains that a passing command covers only its checks and
that syntax alone does not verify behavior. Test review repeats this guidance;
Routing explains that automatic test-review approval depends on the configured
command. The setting's behavior is unchanged. The fixture's behavioral review
runs generated code in a separate network-free container. Studio's configured
workflow test command still runs as the server user with access to its files and
network; it is not an equivalent sandbox. Review and meaningful project tests
remain necessary before delivery.

On the guidance change, a disposable native server and headless Chrome checked
configuration, pending review and automatic-approval guidance. Both hosted test
runs and the clean Linux ARM64 image build of
`c8890530f5e42caaff20eae730e77554f474204a` passed; the later `0f78e5f`
commit adds a browser assertion without changing the runtime. The archive
checksum and revision were verified. The server binary (SHA-256
`3f575324a3ac51db6f45272e26895ec95f4b69c7873fd615f3ad50f8007508d4`) was
layered over the unchanged prior runtime to create derived image
`sha256:b0b21861165fc1db109c49bf8482656588978faddf5ef67fa518cabbf71340df`;
this is not the full hosted artifact. The candidate passed 53 workflow and 43
general browser tests; the separately covered token-rotation case was skipped
in the latter. PDF isolation and outage checks passed. After deployment,
product, MCP/mobile authorization, PDF and persistence checks passed across
restart, as did browser MCP-origin and real 7B MCP coding checks. A checked
SQLite backup and the previous image are retained. The branch endpoint after
acceptance was `127.0.0.1:55265`, subject to change on restart. These checks do
not establish staging or complete desktop parity.

### Database override restart validation

The native fixture now reconstructs a migration-52 database from a freshly
created database, adds a legacy channel binding, backs it up, and starts the
server to apply migration 53. The product and binding survived; integrity and
foreign-key checks passed. This is one reconstructed migration scenario, not a
test of all historical user databases or staging.

The expanded browser test exposed a race in which a delayed database-settings
response erased a path draft. Routing now tracks edits and ignores stale reads,
preserving a draft made before or during refresh and while a save is completing.
The test reproduced the original failure against the older binary and passed
with the native fix, including stable-origin restart and migration checks. The
running branch Docker image has not yet been rebuilt with this UI change.

The disposable native server fixture `scripts/test native-database-override`
now checks the authenticated database settings API across restarts. It verified
that an override takes effect only after restart, each temporary database keeps
its own products, clearing the override returns to the original database, and
`ARUVI_DB_PATH` takes precedence. Fresh databases reported applied migrations;
unauthenticated access was rejected. That initial run did not test a browser
session over restart, migration of an existing database, or staging.

The fixture was then extended with an optional persistent headless Chrome
session. It passed save and clear through Routing, checked the active path after
each server restart, and showed the environment-precedence message. Each
restart used a new loopback port, so the fixture re-entered its synthetic token
for that origin. A later run reused one dynamically chosen loopback port across
all restarts and passed the same checks after browser reloads without re-entering
the saved token. Existing-database migration and staging remain unverified.

### Isolated build filesystem cleanup finding

After the `e07ea27` host-backed Linux build, the loop device and build
container were gone, but macOS `lsof` still showed Docker Desktop's shared
Virtualization process holding the deleted 12 GiB sparse image open. Host free
space fell by roughly 3 GiB during that build and had not recovered when
checked; the exact allocated space held by the open descriptor was not measured.
The shared VM was not restarted because it also runs other projects.

A separate 64 MiB disposable ext4 probe wrote data, unmounted cleanly, then
truncated its backing file to zero inside the guest before unlinking it. The Mac
reported zero size and allocated blocks and no loop device remained. Future
isolated builds should truncate their owned backing image only after successful
unmount and confirmed loop release, before removing the host file. This probe
does not recover the already-deleted image or establish enough capacity for a
clean current Dockerfile build.

### Host-browser CI fixture

`bash scripts/test ci-host-fixture` runs the disposable Docker application and
simulated CI socket with host Playwright/Chrome, avoiding the browser-container
dependency installation. Against the current worktree image, its CI browser/MCP
test passed, including authenticated artifact download, streamed save with a
simulated picker, byte/digest verification and unauthenticated rejection. The
PDF renderer isolation check also passed. The CI service and save picker in this
fixture are simulated; real native-service and large-transfer evidence is
recorded separately below.

### Native real-browser PDF tests

At `806ee55`, the three ignored PDF tests were run explicitly on macOS with
the installed Chrome and local Playwright: desktop PDF export, database-backed
Product Book PDF generation, and blocking external fetches and page scripts all
passed. This uses a real headless browser and native worker; it is not a native
window interaction, actual reader compatibility check, staging acceptance, or
the network-isolated PDF container test.

### Reusing a worktree image without rebuilding

`bash scripts/env worktree up --no-build` now validates the worktree with the
shared launcher, requires the configured image locally, and starts it with
Compose build and pull disabled. It refuses configurations requiring database,
migration or seed hooks rather than silently skipping them. A fake-Docker test
covered image selection, scoped configuration, missing images, unsafe ports and
credential output; a live invocation left the existing app and PDF container
IDs and image unchanged and healthy. It does not establish that the selected
image matches the current source or replace a clean Dockerfile build.
At `c84bfe1`, a second disposable worktree started with this command alongside
the original, with distinct loopback ports, credentials and Compose volumes.
A product created in the disposable worktree was absent from the original.
After destroying the disposable project and removing its worktree, the original
services remained healthy and its authenticated product API responded. The
fixture image tag and private temporary state were removed.

### CI artifact and context-guard branch deployment

Source `e07ea27` built as an optimized Linux ARM64 server in a disposable
host-backed ext4 filesystem. The server SHA-256 was
`42291f46cf34dc87f9df92c026a085d50f97329a28d7dfb0a94299b6c4e2e3a4`.
The filesystem unmounted and was removed; the binary and build log are retained
in the private worktree artifact directory. The frontend artifact matched the
unchanged tracked frontend source. Layering the server on the previous worktree
image produced image ID
`sha256:6643b6bf13d69a02889f5be4d843586e66799f30bb122167c20b4117858264f1`.
This is a derived image, not a clean Dockerfile build or staging artifact.

Before replacement, 41 host-browser remote tests, PDF isolation and outage
checks, and 51 workflow tests with repository post-checks passed against the
candidate. The worktree database had no workflow, CLI or import rows. After a
graceful stop, no container mounted the data volume and no SQLite WAL or journal
was present; an offline copy passed `quick_check` and `foreign_key_check` using
immutable read-only access. The copy is retained with the build artifacts, and
the prior image is tagged `aruvi-studio-worktree-backup:pre-ci-artifact`.

The shared launcher attempted a full build on `worktree up`; it was interrupted
before startup because Docker storage was low. The same worktree Compose project
was then started with the tested image using `--no-build`. Both services are
healthy. Authenticated catalog and new CI MCP discovery, published-origin and
token rejection, the served hash asset, database quick-check, and a real 7B
Model Host coding request with token-limit rejection passed. Chrome checked all
13 remote sections at phone and desktop widths without page errors or document
overflow. Hosted run `44893429786` also passed for `e07ea27`. Docker's shared
filesystem still had about 218 MiB free after deployment; a clean image build,
actual CI service integration, native-window comparison and staging remain open.

### Agent repository-context symlink check

On Unix, context-file reads now use descriptor-relative `openat` with
`O_NOFOLLOW` for each component, reject hard-linked or non-regular files, and
bound reads even if a file grows. Candidate manifest entries are checked through
the same path. Two native tests passed for external symlinks and hard links and
for directory/file replacement before opening. Directory enumeration itself is
still path-based, and concurrent mutation can affect which files are seen; this
is not a filesystem sandbox. The non-Unix fallback retains canonical-path checks
and has not been validated against replacement races.

Automatic agent repository-context collection previously followed symlinked
files and directories, potentially including content outside the workspace in
a model prompt. It now skips symlink entries and checks canonical paths before
directory traversal and snippet reads. A native test confirmed that ordinary
external file and directory symlinks are excluded while an in-workspace source
file remains visible. The later descriptor-based Unix changes are described
above. The running branch Docker image does not yet contain these changes.

The running worktree's authenticated MCP repository list contained zero
registered repositories when checked; this does not inspect other environments
or unregistered workspaces.

### Workspace dependency-directory regression

The hierarchy terminology migration had incorrectly changed the filesystem
name `node_modules` to `node_product_areas` in the new-workspace `.gitignore`
and agent repository path filter. New workspaces now ignore the real dependency
directory, and agent context and tool paths again exclude it. The shared
workflow test helper was corrected too. Targeted native tests passed for the
agent path guard and for an MCP-created workspace's actual Git ignore behavior;
the terminology guard also passed. Existing workspaces are not modified by this
change and may need their `.gitignore` corrected separately. The running Docker
image has not yet been rebuilt with this fix.
The terminology guard now also rejects that malformed dependency directory in
scanned source. A temporary negative fixture was rejected, and the two targeted
workspace and agent path tests passed again.

### Current Studio native Rust library checks

At Studio branch revision `1c16562`, `cargo test --locked --lib` passed on the
Mac: 291 tests passed and seven were ignored. Ignored cases include tests
requiring configured browser or live model infrastructure. This exercises the
current native library, not the older running Docker image or staging.

### Model Host scoped-token branch revalidation

At Model Host branch `codex/scoped-inference-integration` revision `1302b93`,
`cargo test --locked --offline --lib --bin aruvi-model-host --test lifecycle`
passed ten Rust unit tests and 18 simulated lifecycle cases on macOS, including
scoped-token denial of protected routes and simulated streaming/media. Draft
[#12](https://github.com/vivasaayi/aruvi-model-host/pull/12) now records this
result. No deployed host was changed, and this does not replace a merged build
and integration acceptance.

### Hosted terminology guard correction

Hosted run `44891200558` at `9dde6f4` failed its terminology guard because the
vendored upstream SHA-256 library uses `typeof module` in its CommonJS wrapper.
That run reported zero statuses for the other five test/build suites. The guard
now permits only that exact expression in that exact vendor file. It passes
locally and a temporary product-source `module_id` fixture was rejected.
Newer hosted checks and a full current-revision run still need to finish.
Hosted run [44892301702](https://github.com/vivasaayi/AruviStudio/actions/runs/44892301702)
subsequently passed at `f41fbdf`; the run for `200427c` was still in progress
when checked. Neither is a check of the later guard change.

### Current host package and frontend checks

At branch revision `2409402`, the desktop frontend `npm run build` passed and
`npm run test:frontend` passed 128 tests. The independently packaged Rust model client passed all 65
tests offline using its generated package lockfile. An initial direct
`cargo test --locked` on the library source could not run because that library
does not maintain its own lockfile; the package test supplies one. These checks
do not validate live third-party providers, the native desktop window, the
currently deployed older Docker image or staging.

### Branch build capacity check

The running worktree app and PDF renderer were healthy, but the Docker shared
filesystem had about 300 MiB free and the Mac reported about 12 GiB free. A
targeted cleanup selected only unshared BuildKit records for this project's
older server-copy step; three records were reclaimed, leaving roughly 433 MiB
free in Docker. The remaining selected records were retained by BuildKit. No
other project cache, runtime data or image was removed. This remains inadequate
headroom for a full Docker build, and the running image still predates the CI
artifact changes. The branch's hosted checks were still installing dependencies
at this checkpoint.

### CI artifact parity investigation

For browsers implementing the File System Access API, CI now offers a streaming
save that hashes bounded chunks incrementally with vendored MIT-licensed
js-sha256 1.1.0 and closes the temporary writable file only on digest match.
The native Studio and Aruvici fixture passed a multichunk Chrome test with a
simulated save picker, including abort on changed content. The real picker and
deployed service have not been tested. A separate synthetic browser check
verified 268,435,457 bytes in 4,097 writes without retaining output in browser
memory; both its provider responses and save picker were simulated. Browsers
without that API still have the 256 MiB buffered-download limit.

A subsequent disposable native debug Studio and Aruvici test attempted to
stream a real 268,435,457-byte file through the CI socket. It exceeded the
five-minute browser test timeout and did not establish completion; the fixture
and temporary file were removed. The JSON byte-array chunk path's performance
needs investigation, including comparison with optimized builds. The test now
reports periodic progress and timeout byte counts for a future run.

The protocol branch now buffers socket writes, uses blocking accepted sockets,
and offers an optional 512 KiB base64 chunk; Studio falls back to the legacy
64 KiB byte-array method. A repeat with native debug binaries successfully
streamed and verified the real 268,435,457-byte file through the socket in 513
writes, and the synthetic legacy fallback also passed. The save picker remained
simulated. The 11 Aruvici CI API tests passed. This does not validate the deployed
CI service, actual picker, Docker image or staging.

A separate disposable fixture sent a full 512 KiB artifact chunk through a
second native Studio server, the authenticated loopback relay and the Aruvici
protocol-branch service. It verified the decoded bytes and rejected an invalid
relay token and a disallowed deploy request. This exercises the relay path, but
not a deployed container-to-host relay or a full large transfer through it.

The separate Aruvici protocol branch now has draft PR
[#1](https://github.com/vivasaayi/aruvici/pull/1). At `33e5a08`, it also
requires chunk paths to belong to the artifact's owning run. Its
`cargo test --test ci_api` passed all eleven tests on the Mac, including a
cross-run artifact rejection, guarded reads and retry policy. This is a
reviewable dependency, not a merged or deployed service.
The real foreground-service test also verified a complete 512 KiB base64
response over the Unix socket; `cargo test --test ci_api --test ci_service`
passed all 12 tests.

The original buffered browser CI artifact download uses authenticated chunk
requests, verifies length and SHA-256 before saving, requires HTTPS or localhost,
and buffers at most 256 MiB. A native Studio and real Aruvici protocol-branch fixture passed a Chrome
download of a 76,800-byte file, rejected modified bytes and denied an
unauthenticated chunk request. The later streaming option above addresses larger
files on supporting browsers; the deployed service and staging remain unverified.

MCP now exposes artifact metadata and bounded chunk reads. A freshly built
native Studio server and the Aruvici protocol-branch binary passed a disposable
76,800-byte multi-chunk transfer with byte, length, offset and SHA-256 checks;
the fixture also rejected a negative offset. Deployed service validation remains
open. The native build emitted existing warnings.

The desktop can reveal a verified CI artifact, whereas the browser and MCP
previously exposed readiness but not its bytes. Aruvici supports bounded artifact
chunks, and the Studio relay allows that operation. The Studio
`promotion_readiness` protocol extension is in Aruvici branch
`codex/studio-ci-protocol`, not the inspected local `main` checkout.
The running service's version
and staging compatibility still need verification. See the parity audit.

### Repeatable host-browser fixtures

The disposable remote and workflow fixtures now have supported host-browser
entrypoints that share their setup and post-checks with the container tests.
Against the branch image described below, host Chrome passed 41 remote tests,
the PDF outage check, and 51 workflow tests with repository post-checks. The PDF
container's isolation settings were also verified. A port-conflict check failed
cleanly without displacing the existing listener and removed its fixture
resources. These tests use a mock provider; they do not establish a clean image
build, staging acceptance or complete desktop feature parity.

### Reference-management branch deployment

Source revision `cdca020` was compiled as an optimized Linux ARM64 server in a
disposable ext4 filesystem with the existing project Rust image. The binary
SHA-256 was `6dfd08da1b391c12a69f15f91f3d545ca5b902e6bae5ab97b238c6a8cdca5484`.
The filesystem unmounted cleanly and was removed. Layering the binary onto the
preceding branch runtime produced image ID
`sha256:7bb772361e9946da8ea8a96cb29c9b66256de5947edfe278e986291cbc14ce7f`;
this derived image is not a clean Dockerfile build or staging artifact.

The usual browser-container fixture filled the nearly full shared Docker store
and was stopped; its temporary containers and volumes were removed. A subsequent
fixture used host Chrome and the local Playwright installation with disposable
containers and a loopback mock provider. After correcting a missing fixture file
and its host/container networking, all 41 remote tests passed. A similarly
adapted fixture passed 51 workflow tests and repository post-checks. A separate
no-network, read-only PDF fixture generated a PDF and failed closed when its
renderer stopped. These adapted tests are not the unmodified container test
script; Docker's shared store remained low on space.

With no active workflow, import or CLI run, the SQLite backup passed
`quick_check`; the previous image is retained as
`aruvi-studio-worktree-backup:pre-reference-management`. After deployment, image
identity, authenticated product/MCP and PDF checks, a real local coding-model
request and browser-origin/authentication checks passed. The backup and build
log are stored in the private worktree artifact directory.

### Product-area purpose parity

The browser can now set and edit product-area purpose, matching the desktop
form. Updates compare the previously displayed purpose when supplied; older
name/description-only requests leave it unchanged. A disposable browser/MCP
hierarchy test passed creation, a concurrent purpose conflict, refresh and
successful editing, along with the existing capability detail checks. The
running branch image does not yet include this change.

### Browser reference management

The browser reference view now creates and deletes references at product, area,
capability and feature scopes. Creation checks product ownership and node kind in
the insert; deletion requires the displayed reference snapshot and rechecks
product ownership. A disposable browser/MCP fixture passed capability-scoped
creation and deletion, authentication, wrong-product and stale-delete rejection.
It also retained the earlier safe-link and pagination checks. The subsequent reference-management branch deployment is recorded above. Generic MCP and desktop reference actions
retain their existing behavior.

### Browser product reference viewing

The browser product overview and hierarchy now expose on-demand, authenticated
reference lists for product, product-area, capability and feature scopes. The
server verifies product ownership and node kind, and returns pages of 50. The
browser renders content as text and links only HTTP(S) URLs without credentials.
A disposable browser/MCP test covered product and capability references,
unauthorized and cross-product/wrong-kind requests, unsafe URL rendering and
52-item pagination. Offset paging can shift if records change between requests;
creation and deletion were subsequently added as recorded above. The native server built,
and the subsequent reference-management branch deployment is recorded above.

### Product editor branch deployment

Source revision `49fba35` was compiled as an optimized Linux ARM64 server in
a disposable ext4 filesystem with the existing project Rust image. The binary
SHA-256 was `6121df5085d9cff3ca3932a64480ba6a288abc779792778381606a5d7bc6c73d`.
The filesystem unmounted cleanly and was removed. The binary was layered onto
the prior branch runtime, producing image ID
`sha256:ed806bebdbd99bbbdb1e82ee30c30e088bb255aad40500a47086126e5965608f`.
This derived image is not a clean Dockerfile build or staging artifact. It
passed 40 browser tests, PDF isolation and outage checks, and 51 workflow tests.
With no active workflow, import or CLI run, the SQLite backup passed
`quick_check`; the previous image is retained as
`aruvi-studio-worktree-backup:pre-product-editor`. After deployment, image
identity, authenticated product/MCP and PDF checks, a real local coding-model
request and published-port origin/authentication checks passed. The backup and
build log are stored in the private worktree artifact directory.

### Concurrent partial product updates

Shared product updates now write only explicitly supplied fields in a single
SQL statement, avoiding the previous read-then-rewrite race between partial
MCP, desktop or planner updates. A native MCP test queued two different-field
updates behind a SQLite write lock and verified that both values survived; the
product-focused suite passed 33 tests with four ignored. Conflicting updates
to the same field remain last-write-wins outside the snapshot-checked browser
editor. The running branch image has not yet been rebuilt with this change.

### Browser product detail editing

Browser Products now edits the desktop product detail fields through an
authenticated, snapshot-checked update transaction. A disposable browser/MCP
fixture verified all fields, a concurrent update and preserved browser draft,
refresh and retry, unauthorized access, identity and status tampering, and an
empty name. The browser uses comma-separated goals and tags. Existing desktop
and generic MCP updates remain last-write-wins for the same field; partial updates
were subsequently hardened as recorded above. The native server built, but the running Docker
branch has not yet been rebuilt with this change.

### Hierarchy conversion audit

The existing shared kind-conversion operation previously validated and wrote
through separate database operations. Its reads, validation and writes now use
one immediate SQLite transaction. A native MCP test verifies that an invalid
kind conversion and an injected update failure preserve the existing child,
and that a same-kind operation succeeds. Product-related native tests passed
(32 passed, four ignored). The first proposed reparent test revealed a scope
constraint rather than reaching its write: canonical product areas accept only
capabilities and capabilities accept only features. Consequently, converting
between these kinds in a valid tree is rejected by the parent rule, and the
child-reparent branch has not been exercised. No browser conversion control
has been added; deciding whether conversion should move nodes or change the
canonical model remains open. The running branch image predates this change.

### Product hierarchy detail parity

The browser capability/feature editor now supports acceptance criteria and
technical notes, which were present on the desktop editor. The authenticated
server checks expected values and product ownership; legacy name/description
requests retain their previous behavior. The native server built and a
disposable browser/MCP test passed field editing, stale and cross-product
rejection, and missing-expected-value rejection. Other hierarchy actions remain
to be compared, and the running branch image does not yet include this change.

### Real Model Host new-module workflow revalidation

The running worktree image from `4f26c4b` completed the `new-module` coding
workflow using the native Model Host's `qwen25-coder-7b-q4` and a managed
coding prompt template. The disposable fixture passed the plan and test-review
gates, syntax checking and independent network-isolated behavioral assertions,
then delivered to a disposable local Git remote. The model initially requested
a missing directory and produced a final response before writing; the existing
workflow feedback led it to continue. This is one successful run after an
earlier failed new-module attempt, not a reliability estimate or proof of an
authenticated network Git push. The latest browser-only capability selector
was not in the running image used for this test.

### Portfolio dependency capability selection

The browser dependency form now loads named capability choices for each
selected product instead of requiring pasted IDs. A request generation check
discards late responses when the product changes, and failed loads disable
submission until retried. A disposable browser/MCP fixture verified both scoped
choices, late-response isolation, failure and retry, and the resulting
capability IDs. Existing dependency rows may still show IDs. This UI change has
not yet been rebuilt into the running branch container.

### Portfolio guard branch deployment

Source revision `4f26c4b` was compiled as an optimized Linux ARM64 server
in a disposable ext4 filesystem using the existing project Rust image. The
binary SHA-256 was `4165f372c04a74e9664dd583047f6792a04fb6db690de9e6b2d30b964fd036af`.
The temporary filesystem unmounted cleanly and was removed. The binary was
layered onto the preceding branch runtime, producing image ID
`sha256:a778fee372e60097281c59c68b64e530cf318b53e7a20552f326519a9f14bcaf`;
this is a derived image, not a fresh full Dockerfile build or staging artifact.
It passed 39 browser tests, including the portfolio guards, PDF isolation and
outage checks, and 51 workflow tests. With no active workflow, import or CLI
run, a SQLite backup passed `quick_check`; the previous image is retained as
`aruvi-studio-worktree-backup:pre-portfolio-guards`. After deployment, image
identity, authenticated product/MCP and PDF checks, a real local coding model
request, and browser-origin authentication tests passed. The backup and build
log are stored in the private worktree artifact directory.

### Branch validation against current default

At `fbc21a4`, the branch had no commits to incorporate from `origin/main` and
the PR was reported mergeable but remained a draft with CI still running. Local
checks passed the terminology guard, 128 frontend unit tests, 289 native Rust
library tests (seven ignored), and all 46 mocked-Tauri desktop browser tests.
The browser suite uses simulated desktop commands and is not a native-window
acceptance test. The subsequent portfolio-guard deployment and its container validation are
recorded above. These results are not staging acceptance.

### Standalone client package validation

At Studio commit `ca80520`, the reusable client was packaged and verified
offline with Cargo; its unpacked package then passed all 65 client tests offline
on macOS ARM64. The archive includes the crate source, example, README and
license. `bash scripts/test shared-client-package` repeats that local check
with cached dependencies; the separate Git-pinned consumer fixture and Linux
validation remain distinct. This did not publish a package or establish an
independent repository, release policy, live third-party compatibility or voice
device acceptance.

### Product strategy link conflict protection

Browser link and unlink actions submit the product's displayed link set. The
server requires it and compares it inside an immediate SQLite write transaction
before changing any link or primary assignment. Legacy desktop and MCP calls may
omit the optional snapshot and remain last-write-wins. Backend tests cover stale
link and unlink requests and verify the primary link is preserved. A disposable
browser/MCP fixture passed stale primary-assignment and unlink conflicts, followed
by successful refresh and retry. The subsequent portfolio-guard deployment is recorded above.

### Strategy subtree deletion guard

Browser strategy deletion now confirms the number of loaded descendant nodes
and linked products. The server requires that subtree and link snapshot, then
compares it and deletes in one immediate SQLite write transaction. A browser
fixture exercised a concurrent descendant addition, rejected the stale delete,
then refreshed and successfully deleted the confirmed subtree. A backend
regression covers both new descendants and new links. Legacy desktop and MCP
callers can still delete without snapshots; guarded MCP calls are optional.
Browser product-link operations were subsequently guarded as described above.
The running branch container does not yet include these changes.

### Portfolio branch deployment

Source commit `765a128` was compiled as an optimized Linux ARM64 server in a
disposable 18 GiB ext4 filesystem, using the existing project-owned Rust build
image. The binary SHA-256 was
`530670f1bff05889cd92ebf6ce568ab7256e64f8a1f6c85c615e89d642ad4737`.
The build completed; cleanup initially returned an unmount error because the
working directory was inside the mount. The build container exited, no loop
devices remained, and the temporary filesystem was removed. The frontend build
passed. This was a separate server build, not a fresh complete Dockerfile build.

The binary was layered onto the preceding branch runtime image. The candidate
image ID is `sha256:d44fb01481f69f16dbc459a69900b37bd4b1182e998f682e766e31c9fb29d30b`.
It passed 39 isolated browser tests, PDF isolation and outage checks, and 51
workflow tests. With no active workflows, CLI runs or imports, the SQLite
backup passed `quick_check`; the previous image is retained as
`aruvi-studio-worktree-backup:pre-portfolio`. The candidate was deployed to
the isolated worktree. After deployment, its image identity, product and PDF
acceptance, a real local Model Host coding request through MCP, and published
port origin/authentication checks passed. The backup and build log are in the
worktree environment's private artifact directory. This is not staging or a
release artifact; the derived image is distinct from the earlier clean OCI build.

### Strategy edit concurrency

Strategy creation and updates now validate hierarchy inside an immediate SQLite
write transaction, and browser strategy edits submit their displayed node as an
expected snapshot. The native backend regression and a disposable browser/MCP
fixture verified that a stale browser edit is rejected without losing the draft,
and that refresh permits a new edit. Desktop and MCP callers that omit the optional expected snapshot remain
last-write-wins; browser subtree deletion and product-link operations were
subsequently guarded as recorded above. This is not complete concurrency
protection. The subsequent portfolio branch deployment is recorded above.

### Browser portfolio management

Products now includes browser controls for strategy nodes, product links and
dependencies through an authenticated endpoint restricted to portfolio actions.
Dependency capabilities must belong to their respective products; strategy edits
reject cycles and incompatible child kinds. Tests cover authorized and denied
API actions, both wrong-product capability sides, valid references and invalid
hierarchy edits. A disposable browser fixture exercised strategy creation,
product linking, dependency creation and confirmed deletion via the browser,
with dependency reads checked through MCP. Editing and reparenting use the
existing last-write-wins backend; users should refresh before editing, and
concurrent hierarchy writes are not serialized. Capability selection was subsequently improved as recorded above. The subsequent portfolio branch deployment is
recorded above.

### Portfolio strategy MCP gap

A source audit found that the desktop Portfolio strategy hierarchy, product
links and dependencies were absent from the web/MCP parity inventory. The
`aruvi_catalog` namespace now exposes those shared backend operations; primary
strategy-link replacement is transactional. A disposable MCP-dispatch test
covers creation, editing, linking, dependency creation, deletion and validation
failures, including rollback of an invalid primary replacement. A disposable
native server also passed authenticated HTTP MCP discovery and strategy creation,
with unauthenticated access rejected. The full native Rust library suite passed
289 tests with seven ignored. The browser management interface and capability/product scope checks remain to be done.
The subsequent portfolio branch deployment is recorded above. See
`web-parity-audit.md` for the remaining scope.

### Deployment acceptance image identity

The environment acceptance script now verifies that the app and PDF containers
run the same Docker image ID and can require an explicit full expected ID,
checking it again after an optional restart. An intentionally incorrect ID was
rejected before creating any fixture. Against the running worktree, the expected
derived image ID matched and the authenticated MCP, mobile-read, PDF and
fixture-cleanup checks passed. This run did not restart the services or test
external ingress. An image ID must still be matched to a separately verified
source revision and target-platform artifact; this is not staging acceptance.

### Model registration form comparison

The desktop and browser forms both expose provider name, protocol/profile, base
URL and credential, plus model provider, name, context window, tags, notes and
enabled state when editing. Browser model registration now also offers the four
desktop model presets. Unlike the desktop shortcuts, these only fill model fields
and leave the selected provider unchanged; users must select a compatible
provider. A headless Chromium check loaded the updated HTML against the running
branch origin and verified all four presets, their fields and provider selection.
The rebuilt native server passed the browser model-configuration regression in
a disposable database, including all presets, model creation, editing and
conflict handling. It did not test third-party availability. The subsequent portfolio branch deployment is recorded above. Other management
operations and native-window behavior remain to be compared.

### Clean Dockerfile build and shutdown finding

At branch commit `7143479`, a no-cache Linux ARM64 build of the actual
Dockerfile succeeded using a temporary BuildKit worker and an isolated ext4
filesystem image on the Mac; the shared Docker store had less than 1 GiB free.
The resulting OCI manifest was
`sha256:cc06e802bfd20a52911e319bbed0c804946337166a29e8a197a8d61da85605a7`.
In a disposable OCI runtime fixture, the clean image started as its configured
non-root user, authenticated browser navigation and product creation passed,
and the separately launched PDF renderer generated a valid PDF. The fixture
retained its product after a forced restart; authenticated MCP work creation,
PDF export and unauthenticated-read rejection passed afterward. This was a
fixture, not a Compose deployment, staging acceptance, or a release artifact.

The restart check found that the server process, running as PID 1, remained
alive after SIGTERM and needed SIGKILL. Commit `e9d4b74` adds headless HTTP
graceful shutdown for SIGTERM and SIGINT. The native Rust suite passed (288
passed, seven ignored), including an in-flight HTTP response regression; the
headless process regression also passed both signals and verified SQLite and
product persistence after restart. Background workflows, imports and external
subprocesses are not drained by this HTTP shutdown path; check active work
before restarting.

A second no-cache Dockerfile build from `e9d4b74` produced Linux ARM64 OCI
manifest `sha256:cfd94c81e84812234435b5d1a42d58a0ac1c1ef9da0072d67f6187c6727458a8`.
The retained OCI archive has SHA-256
`fc31913e6e76f8442aacd58e7819eef603d6a746619c338a17199c9655d5298f`.
In an isolated OCI runtime fixture, eight browser scenarios, PDF export,
SIGTERM as PID 1, persistence after restart, authenticated MCP work creation
and unauthenticated access rejection passed. This clean artifact is retained in
the worktree environment's private artifacts directory; it is not a staging or
release artifact.

Because Docker Desktop's shared store lacked room to load the clean OCI image,
the branch deployment uses a derived image containing its verified server binary
on the prior branch image (image ID
`sha256:550de0b970369f053353b97393e1d83a77045220b34dcde8f55bf30e0031e690`).
The derived candidate passed 38 remote-interface and 51 workflow tests, PDF
isolation and outage checks, and a Docker PID 1 SIGTERM test with exit code 0.
Before deployment, active work was checked, a SQLite backup passed
`quick_check`, and the prior image was retained as
`aruvi-studio-worktree-backup:pre-signal-fix`. The branch Compose services are
healthy. The clean OCI fixture and derived branch deployment are distinct and
neither constitutes staging acceptance.

### Scoped Model Host candidate revalidation

Model Host [PR #12](https://github.com/vivasaayi/aruvi-model-host/pull/12)
remains a draft based on the current remote default branch. Its separate
candidate worktree now derives scoped-credential denial checks from all
protected router declarations and tests seven HTTP methods, with explicit
positive coverage for the five allowed inference method/path pairs. The check
also requires review if the router gains composed or nonliteral routes.
The refreshed macOS host build passed ten Rust unit tests, 18 simulated lifecycle
tests and seven native adapter tests. Disposable native and Docker fixtures using
the current Studio branch passed scoped MCP completion and management denial;
the watcher fixture retained its provider across a token change before restart
and recovered when the restarted host accepted it. No live host was changed.

The original Model Host main checkout still has its pre-existing uncommitted
environment work. A fresh comparison found those files retained in the candidate;
the differing README, native adapter and adapter test include the scoped-token
changes. The candidate is pushed through `1302b93` but has not been merged or
deployed. The current host still requires the management-capable token; use of
an inference-only credential remains contingent on a merged host revision and
integration acceptance under the environment contract.

### Anthropic stream initial-content guard

The shared client previously ignored `message_start.message.content`, so a
proxy could send initial text or a tool-use block followed by a text delta and
the client would report only the delta as a complete answer. A regression
fixture reproduced this. Initial content must now be absent, null, or an empty
array; a nonempty or malformed value fails the stream before dropping content.
Nested initial-message errors also fail without exposing provider details.
The native Claude API stream begins with an empty content list, as shown in the
[Anthropic streaming reference](https://platform.claude.com/docs/en/build-with-claude/streaming).
Some nonstandard proxies may now need to send content as block events instead.
The standalone shared-client suite passed 65 tests. The independent Git consumer
was updated to `dc711d0c7e5e869133544de17a811d6afdb560d3` and passed 30 native
tests and the same 30 tests as a non-root Linux user with networking disabled
after vendoring. A separately built, read-only non-root Linux probe of that pin
passed real Model Host discovery, completion, streaming and token-limit checks
against `qwen25-coder-7b-q4` and `qwen-05b-comparison`, plus a synthetic
`piper-ljspeech` to `whisper-tiny-metal` round trip. Studio's native library
suite passed 287 tests with seven ignored. The Linux ARM64 release binary from
source commit `dc711d0`, packaged on the previous worktree image rather than
built from the Dockerfile, passed 38 remote browser tests, PDF isolation and
outage checks, and 51 workflow tests; the workflow fixture confirmed the browser
reports the malformed Anthropic stream. Image
`sha256:356698a34954bc1963f37ac0fe24ecbd70ae56f47a928cd744bfc56cee5373c5`
was deployed to the isolated worktree after confirming no active CLI, import or
workflow jobs and taking a consistent database backup that passed `quick_check`.
The previous image remains tagged `aruvi-studio-worktree-backup:pre-initial-stream`.
Both services were healthy after restart; a real Model Host coding completion,
token-limit error and browser-origin MCP check passed. The loopback port is
dynamic. No live Anthropic credentials were configured, and this is not staging
acceptance or a clean Dockerfile build.

### Current real Model Host revalidation

On the branch deployment at source commit `67ecacd`, the real
`qwen25-coder-7b-q4` model returned an MCP coding completion that passed
independent JavaScript assertions; a one-token request produced the expected
truncation error. Authenticated browser streaming chat also returned real model
output, and the published-port MCP origin fixture rejected missing credentials
and the tested cross-origin requests. A synthetic `piper-ljspeech` to
`whisper-tiny-metal` round trip passed through Studio MCP.

The disposable real-model `extend-module` workflow now supports assigning a
managed coding prompt template and verifying its prompt artifact. The first
attempt reached coding but generated JavaScript rejected by the configured
syntax gate; the workflow stopped before its delivery approval. The first
version of the fixture did not independently check the remote on that error
path. The fixture was extended to check the prompt and remote on failure. A
second attempt verified the template in the coding prompt, passed the syntax
gate and independent behavioral assertions, and delivered the verified file to
the disposable local Git remote. A deliberate invalid-syntax control initially
failed its own remote check because it incorrectly expected the pre-existing
file to be absent. After fixing the fixture to compare the original file, a
repeat verified the template, confirmed the test gate rejected the invalid file,
and confirmed the disposable remote remained unchanged. The fixture containers
and their volumes were removed. These attempts are examples, not evidence of broad model reliability,
live third-party providers, physical audio, or native-window acceptance.

### Agent prompt templates

The existing template table was unused, and the branch database's nine seeded
agent references had no matching templates. Browser and MCP now manage versioned
templates, while shared agent execution applies only explicit `template:<id>`
references; older references retain their previous inactive behavior. A template
matches the agent role or `*`, and missing or mismatched templates fail a stage
instead of silently changing its behavior. Instructions are limited to 1,000
characters and retained during subsequent coding turns. Tool permissions and
execution boundaries remain independently enforced. An assigned template cannot
be deleted; concurrent template edits require the current version. The native
agent execution fixture verified the instructions in initial and later coding
turns, and the management fixture checked authorization, role mismatch, legacy
references, stale edits and assigned-template deletion. The Rust library suite
passed 287 tests with seven ignored; 128 frontend tests, the frontend build and
terminology check passed. The Linux ARM64 release binary from source commit
`67ecacd`, packaged on the previous image rather than built from the Dockerfile,
passed 38 remote browser tests, PDF isolation and outage checks, and 51 workflow
tests. The browser fixture also assigned a template to an agent and checked the
deletion guard. Image
`sha256:1ab28f89376d7e0c6a73c60dc75860ae9bc4d97eeb3484c5124f0404341b1115`
was deployed to the isolated worktree after confirming no active CLI, import or
workflow jobs and taking a consistent database backup that passed `quick_check`.
The previous image remains tagged `aruvi-studio-worktree-backup:pre-prompt-templates`.
Both services were healthy after restart; template UI controls, MCP discovery and
an authenticated template-list call passed. The loopback port is dynamic. This
is not staging acceptance or a clean Dockerfile build.

### Browser work-item ordering

The browser can drag or use move buttons to reorder an unfiltered product
backlog. A guarded browser/MCP move validates the current contiguous interval,
then normalizes product order in one transaction, retaining the relative order
of unloaded items. The old desktop/MCP reorder now commits its writes together,
but remains last-write-wins and does not validate product scope. Moves are
limited to 1,000 loaded rows at a time. Backend tests exercise authorization,
cross-product and stale conflicts, rollback, MCP, and a page-boundary move;
a native browser fixture exercises drag, buttons, filter restriction and stale
conflict. A separate in-memory SQLite check reordered 50,000 synthetic rows in
approximately 0.07 seconds on this Mac. The native Rust suite passed 286 tests
with seven ignored; 128 frontend tests, the frontend build and terminology check
passed. A Linux ARM64 release binary from source commit `3726819`, packaged on
the prior worktree image rather than built from the Dockerfile, passed 37 remote
browser tests, PDF isolation and outage checks, and 51 workflow tests. Image
`sha256:ca9973e87e7711f0518b67df33f95f54679e7b7c8195246bb8a6349efae2d35f`
was deployed to the isolated worktree after confirming no active CLI, import or
workflow jobs and taking a consistent database backup that passed `quick_check`.
The prior image is tagged `aruvi-studio-worktree-backup:pre-work-order`. Both
services were healthy after restart; browser controls, MCP move discovery and an
authenticated catalog call passed. The loopback port is dynamic. This is not
staging acceptance or a clean Dockerfile build.

### Browser backlog batch decisions

The Work view now filters by status and supports selecting up to 100 loaded
items for approval or rejection. The browser and MCP use one transactional
service that checks every full snapshot, product scope and active execution;
a conflict rolls back the entire batch. Automatic starts are requested after
commit according to the saved policy. A native browser fixture exercised the
filter, stale conflict, rollback and successful decisions. The Rust library
suite passed 285 tests with seven ignored; 128 frontend tests, the frontend
build and terminology check passed. The Linux ARM64 release binary from source
commit `81a49ad`, packaged on the previous worktree image rather than built
from the Dockerfile, passed 36 remote browser tests, PDF isolation and outage
checks, and 51 workflow tests. Image
`sha256:a5e98d3b33ad8fe6c40c062600e413de2e61f7a5c54205bc113deb3d0d9c272a`
is deployed to the isolated worktree. Before restart there were no active CLI,
import or workflow jobs, and a consistent database backup passed `quick_check`.
The previous image remains tagged `aruvi-studio-worktree-backup:pre-batch-decisions`.
After restart both services were healthy; browser controls and an authenticated
MCP catalog call passed. The loopback port is dynamic. At that checkpoint drag ordering, a clean
Dockerfile build and staging acceptance remain open.

### Browser work-item decisions

The browser Work view now supports individual approval and rejection as well
as the existing explicit approve-and-start action. Approval follows the saved
automatic-start policy; rejection requires a reason and returns the item to
draft. Browser decisions compare the full displayed work-item snapshot and
reject active workflow or CLI conflicts. The desktop, MCP and browser task
decision paths now update status and insert the approval record atomically.
Desktop and MCP retain their existing automatic-start behavior.

An injected database failure verified rollback through mobile API and MCP paths;
the native browser and isolated container browser fixtures exercised approval,
stale rejection and rejection after refresh. The native Rust suite passed 284
tests with seven ignored; 128 frontend tests, the frontend build and terminology
check passed. A host-backed Linux ARM64 release binary packaged onto the prior
worktree image passed 35 remote browser tests, the PDF outage check and 51
workflow tests. At that checkpoint, bulk decisions, status filtering and drag ordering remained open;
this is not a clean Dockerfile build or staging acceptance.
After source commit `c76ead8`, image
`sha256:fa1d7a23f1b314b5ac563fd53d02316d898f1a2603d2b3317e68702dac8bbc40`
was deployed to the isolated worktree. A consistent database backup passed
`quick_check` after confirming no active jobs; the previous image remains as
`aruvi-studio-worktree-backup:pre-task-decisions`. App and PDF health, the new
browser controls and authenticated MCP catalog access passed after restart.
The published loopback port is dynamic.

### Multi-process startup recovery

Starting a second Studio process against the same SQLite database previously
marked a live external CLI run and a running bulk import as interrupted. Unix
processes now hold a shared database-specific startup lock; only the first
cooperating process performs recovery. CLI recovery's event insertion and state
update are transactional. A native fixture reproduced the original bug, then
passed with two processes, a live fake CLI, a synthetic running import, and
simulated interrupted records after both processes stopped. A Linux ARM64
fixture passed the same checks using two containers and a shared named volume.
Lock takeover, symlink rejection and transactional rollback tests passed; the
native library suite passed 283 tests with seven ignored. The locking and
orphan-process limitations are described in `headless-server.md`.
The Linux candidate was built with host-backed storage and packaged on the
previous worktree image; it passed 34 isolated browser tests, the PDF outage
check and 51 workflow tests. This is not a clean Dockerfile build or staging
acceptance.
After source commit `9b11ceb`, image
`sha256:b7b6bb7dcbd72fb8e32b40b5c873f0c5e1be04720c4e4912fa0baec365068501`
was deployed to the isolated worktree. The previous image is retained as
`aruvi-studio-worktree-backup:pre-cli-recovery`; a consistent database backup
passed `quick_check` after confirming no active workflow, CLI run or import.
The app and PDF sidecar became healthy, authenticated MCP catalog access
passed, and the new lock file was present. The loopback port is dynamic.

### External CLI browser and MCP migration

The work item External CLI tab now has opt-in browser and MCP operations using
the shared Rust launcher. Remote execution requires an operator-supplied CLI
home and does not inherit server environment variables. Output and run history
are bounded, and same-item active runs block conflicting launches, workspace
changes, deletion and new workflows. This is not a sandbox or coordination
between different items that share a workspace. The image still has no actual
CLI executables or provider credentials; see `headless-server.md`.

A disposable fake-CLI fixture passed through native and Linux container browser
and MCP paths, including scope override, disabled mode, authentication,
output limits, failure and restart persistence. The final native library suite
passed 278 tests with seven ignored. The frontend suite passed 128 tests, and
the frontend build and terminology check passed. A host-backed Linux ARM64 release
binary was packaged on top of the previously built worktree image; that
candidate passed 34 remote browser tests, the PDF outage check and 51 workflow
tests. This is not a clean Dockerfile rebuild, real CLI-provider acceptance or
staging validation. The shared Docker disk remained near capacity.

The candidate was then deployed to the worktree as image
`sha256:d44c18821350ee96a39c685e058532953e232baac43effd063d3db36e3a1cc78`
after source commit `dee2555`. The prior image was retained as
`aruvi-studio-worktree-backup:pre-external-cli`, and a consistent SQLite
backup passed `quick_check` before the switch. App and PDF services became
healthy; the updated browser UI and authenticated MCP action discovery passed,
and an authenticated launch request confirmed remote execution is disabled by
default. The published loopback port is dynamic. This worktree deployment does
not establish real CLI-provider integration or stable staging acceptance.

### Integration adapter scoped-token preparation

The scoped-integration worktree's existing native candidate binary was tested
again with the current `c88773f`-based Studio worktree image and a temporary
copy of the real `qwen-05b-comparison` model. A fresh inference-only token was
denied Model Host management, while discovery, Studio MCP completion and
general Copilot, browser API streaming and headless browser general Copilot
streaming passed. The fixture now exercises both general-Copilot paths as well
as chat. Its temporary host, model state and Studio container were removed;
neither deployed service was changed. This is one small model and does not
establish production readiness or deployed scoped-credential support.

The existing untracked Model Host `deploy/compose.integration.yaml` now passes
the optional `MODEL_HOST_INFERENCE_TOKEN` into the app, matching the candidate
worktree, staging and production adapters. A temporary Compose configuration
check confirmed that a supplied inference token and the management token are
passed separately, and that an omitted inference token defaults to empty. This
is a configuration check only: the integration adapter and other host checkout
changes remain uncommitted, and the scoped-token host branch has not been merged
or deployed. No running service was changed. Reconcile and review the host
changes together before building and testing the merged integration environment.

A later disposable three-way reconciliation of host candidate `ffb4cfb` and
the host main checkout's tracked changes applied cleanly except for one README
conflict. The temporary resolution kept the newer integration/staging status
and the scoped-token instructions; the two untracked adapter/document files
were copied into the snapshot. Seven native adapter tests, the integration
Compose configuration check and 17 simulated-worker lifecycle tests passed.
The lifecycle test used the existing candidate host binary rather than rebuilding
the combined tree. The snapshot was removed; neither host checkout was merged
or committed, and this does not establish a deployed integration service.

The same reconciliation was subsequently prepared in the separate Model Host
worktree `aruvi-model-host-scoped-integration` and pushed as
`codex/scoped-inference-integration` at `0336d34`. It incorporates the existing
main-checkout environment changes without changing or clearing that checkout.
Seven native adapter tests and 17 simulated lifecycle tests passed there, again
using the existing candidate host binary. The native integration plan preserved
the legacy service identity; the command was read-only. Review the combined
branch and complete integration acceptance before deployment. A subsequent
fresh offline macOS ARM64 build of `0336d34` passed ten Rust unit tests and 17
simulated lifecycle tests. Disposable native and Docker Studio MCP fixtures
passed with a scoped credential and denied host management. A disposable host
using the freshly built executable and real `qwen-05b-comparison` CPU model
passed scoped discovery, management denial, MCP completion, browser API
streaming and headless browser streaming. This is one text model and does not
establish deployed integration acceptance. The branch has not been merged,
and no running service was changed.

The same freshly built host subsequently passed the disposable scoped-token
rotation fixture: Studio preserved its provider while the new credential was
not yet accepted and recovered after the host restarted. A real
`qwen25-coder-7b-q4` GPU fixture passed scoped discovery, management denial,
Docker Studio MCP completion, browser API and headless-browser streaming; the
generated JavaScript function also passed the fixture's isolated assertions.
This is one coding prompt and does not establish general model reliability.

### Studio inference-credential opt-in

`scripts/configure-native-model-host --credential-scope inference` now reads
only `MODEL_HOST_INFERENCE_TOKEN`, never silently falls back to the management
credential, and requires a 403 from `GET /api/models` before configuring Studio.
The check uses a bounded child process, does not follow redirects, and does not
print credentials or provider bodies. It checks one management route and does
not by itself prove the entire host policy. Eighteen helper tests passed; a
disposable candidate host accepted the inference token for discovery and denied
management while the helper rejected the management token. Against the currently
running host, the helper failed closed because no inference token is configured;
it made no provider change. A failed check leaves any previous provider credential
in place; it does not remove or revoke a management token. Default helper behavior
remains management-token compatibility until a scoped host is deployed and
explicitly selected. The independent-client probe accepts the same scope option;
it passed discovery, completion, streaming and token-limit checks against the
candidate with a simulated worker, and fails closed against the currently
running host when the scoped credential is absent. Its default compatibility
mode still passed real 7B-model discovery, completion, streaming and token-limit
checks against the running host.

### Candidate inference-only Model Host credential

The candidate has now been applied to an isolated Model Host worktree based on
`6edb84979f0b670c304192600052f98533a86439`, committed as `a927792` and pushed
on `codex/studio-inference-scope`. Seven Rust unit tests, six native adapter
tests, 17 simulated lifecycle tests and a disposable native Studio MCP test
passed; the latter verified completion with the inference token and denial of
host management. The Studio fixture required `PYTHONPATH` pointing to the host
worktree. The running host was not changed. The main host checkout still has
uncommitted changes, including an integration Compose adapter that is not in
this branch; reconcile those changes and independently review authorization,
configuration and deployment before using the scoped credential in the live
service. This candidate is not a deployment or a substitute for TLS.

The candidate branch was advanced to `ffb4cfb` to make all four cross-project
fixtures directly runnable without a `PYTHONPATH` workaround and to document
their required environment. Native Studio, Docker Studio, token rotation, and
the independent Docker client each passed against a simulated scoped host. The
rotation test verified that Studio retained its provider until the restarted
host accepted the new credential. These remain synthetic fixtures; deployment
and reconciliation with the host's separate integration adapter remain open.

The Model Host source at `6edb84979f0b670c304192600052f98533a86439` currently
uses the same bearer credential for inference and management. A candidate patch
at `docs/integration/model-host-inference-token-candidate.patch` adds an optional
separate credential accepted only on the explicit `/v1` model-listing, text,
audio and image inference routes. The management token remains required and
the two values must differ. Without the new credential, existing authorization
is retained. This controls API access, not inference resource consumption, and
does not replace TLS on an untrusted network.

The context-bearing patch applies to the committed host revision with `git apply`;
review the exact base revision before applying it. A disposable snapshot
passed 17 simulated lifecycle tests, seven Rust tests and six native-adapter
tests; worker fixtures verified credentials do not enter worker environments.
The scoped token also exercised streaming, transcription, speech and image
inference with simulated workers. A route matrix checked every currently
registered `/api` management method and rejected method mismatches on inference
routes; this must be maintained as the host API changes. The independent Docker
consumer also passed its scoped-token probe against a simulated worker. A separate
watcher fixture changed the private token file before restarting the candidate
host: Studio kept its existing provider and credential while the new token was
rejected, then updated the same provider after the host restarted. MCP completion
passed before and after rotation. This used synthetic credentials and simulated
workers; it did not restart the deployed host. The three tracked Compose adapters passed
synthetic configuration checks. Native and Docker Studio fixtures completed MCP
inference through the candidate host with the scoped token; the native fixture
verified management was denied, and the Docker fixture exercised idempotent
configuration through Studio's scope-checking helper. Those lifecycle and cross-project tests used synthetic models and credentials.
A separate temporary host built from the candidate then copied the installed
`qwen-05b-comparison` model into its own state, ran it with CPU inference, denied
management with a fresh scoped token, and passed Docker Studio MCP completion
and browser API streaming twice. A subsequent run with `--browser` also passed
through a headless Chrome chat session using the same scoped credential. No live
host deployment or data was modified; the temporary host and Studio container
were stopped. This tests one model and
prompt, not broad model quality or a deployed scoped host. The reusable
`scripts/test-scoped-real-host` command accepts explicit candidate-host binary,
worker binary, model file and Studio image paths. The snapshot's other probes require `MODEL_HOST_TEST_BIN` plus `ARUVI_STUDIO_TEST_BIN` or
`ARUVI_STUDIO_TEST_IMAGE` and `ARUVI_STUDIO_ROOT` respectively. Applying the
patch to the exact base reproduced all 15 candidate files byte for byte.

On 2026-11-14, the same isolated fixture also passed with the real
`qwen25-coder-7b-q4` model and GPU inference. It denied management access,
completed MCP and streaming requests, and exercised browser chat. The MCP
response generated a JavaScript function whose behavior passed two independent
checks in a network-isolated container. This is one coding prompt, not a broad
quality evaluation; the scoped host remains an undeployed candidate. The fixture
supports `--coding`, `--memory-mb`, `--gpu-layers` and `--install-timeout` for
larger models.

This remains a **candidate**, not a host commit or deployment. The host's main
checkout contains unrelated uncommitted changes, including a separate untracked
integration Compose adapter; those changes were not modified or incorporated.
The managed isolated checkout request timed out at the app tool; no new checkout
was found in Git's worktree list or chat attachments. Before adopting the
patch, reconcile it with that work, add the inference token to the integration
adapter, independently review authorization and validate the intended deployment. The running
Studio branch still uses the existing management-capable host credential.

A temporary snapshot combining the candidate with the current uncommitted host
files exposed a zero-context patch hazard: Git reported a clean application but
inserted a native-adapter test assertion before the variable it used. The patch
was first corrected and later regenerated with context in every hunk. On the exact
committed base, all 15 patched files still match the previously tested candidate
byte for byte and all seven native-adapter tests passed. Against a fresh snapshot
of the current local changes, the context-bearing patch correctly rejects the
README hunk; applying the other hunks passed the seven native-adapter tests.
The README needs manual reconciliation. A previously manually reconciled snapshot
also passed seven Rust tests and added the integration Compose token setting;
that setting is not part of the candidate patch because the adapter is currently
untracked. Review the full diff before adoption.

The manually reconciled snapshot was then built as a native host binary. All 17
simulated lifecycle tests passed. Disposable native Studio and Docker Studio
fixtures completed MCP requests using the inference-only credential; the Docker
fixture also exercised Studio's scope-checking configuration helper. A separate
watcher fixture retained its provider while a rotated credential was not yet
accepted, then recovered after restarting the disposable host. These used
synthetic workers and credentials, not the live host or real-model inference.

The reconciled snapshot was also built in release mode and tested with a
temporary copy of the real `qwen25-coder-7b-q4` model. Its scoped credential
was denied management access; disposable Docker Studio completed MCP coding,
independent JavaScript assertions, streaming API and headless browser chat.
The host source matched the earlier candidate's server source. This is one real
model and coding prompt in temporary state; neither the live host nor its data
was modified.

On 2026-11-14, a disposable copy of the untracked integration Compose adapter
was rendered with `MODEL_HOST_INFERENCE_TOKEN: ${MODEL_HOST_INFERENCE_TOKEN:-}`
added alongside its existing management-token setting. Docker Compose preserved
both synthetic credentials and rendered an empty inference value when unset. No
host file or deployment was changed. This validates configuration rendering only;
the adapter still needs reconciliation and runtime testing with the candidate host.

A subsequent Docker runtime check built the candidate host binary for Linux and
placed it in a disposable image based on the local host image. The current
integration adapter was copied to a temporary Compose project and given the
proposed inference-token setting. With synthetic credentials, scoped discovery
succeeded, management returned 403, the management credential succeeded, and
an unauthenticated management request returned 401. Docker's Linux filesystem
was full, so the first run failed initializing its named data volume; the
successful retry used a temporary in-memory `/data` mount and does not validate
the integration adapter's persistent-volume lifecycle. The fixture and its
volumes were removed, as were this test's temporary image and its identified
941 MB build cache entry. The remaining Docker filesystem was still nearly full.
`scripts/test-scoped-host-compose` can repeat the check with an explicit adapter
and candidate image; `--tmpfs-data` selects the storage substitution. The host
repository and deployed host were not changed.

### Current branch build and security checks

Agent model calls now re-read the selected model and provider before each call.
Disabled models or providers stop the next call, as do changes to the selected
model's name, provider or context window. This is a pre-request check, not an
atomic lock: an edit can race a request already in flight. The native regression
test verifies rejection and recovery across successive queued calls; all 260
native Rust tests passed with seven ignored. All 49 isolated workflows passed,
and a disposable real 7B `extend-module` workflow passed its syntax and
independent generated-code assertions. That run did not change the model during
execution and does not prove cancellation of an in-flight request.
An additional native coding-stage fixture used a synthetic HTTP provider that
disabled the selected model after its first response. The next call was rejected,
the agent run was marked failed, only one model call was recorded, and a staged
file was not synchronized to the repository. Coding failures before repository
synchronization now clean up their workspace when `keep_workspace` is false.
Failures after synchronization begins retain it for recovery even with that
setting; `keep_workspace=true` also retains failed workspaces. The native
fixture verified all three cases and confirmed a sync conflict left the original
repository file unchanged and retained the generated candidate. Cleanup failures
are logged without replacing the original execution error. Workspace creation
now exclusively creates its generated directory and attempts to remove it if the
repository copy fails, without deleting an existing directory on collision.
Native workspace tests covered failed copy, collision and successful copy; all
49 isolated workflows passed. Abrupt cancellation or a failed cleanup can still
leave a partial workspace.
After re-enabling the model, a separate new workflow completed with a queued
no-change response; automatic retry of the failed workflow was not tested.
All 260 native Rust tests passed with seven ignored, as did all 49 isolated
workflows; the rebuilt worktree was healthy.

The OpenAI-compatible client now handles full `message` content in SSE without
silently dropping it or duplicating an accumulated response. It emits a
message-only answer once, accepts a matching final message after deltas, and
rejects a conflict or later delta. All 61 native client tests passed. A
disposable native Studio and synthetic-provider browser fixture passed matching
and conflicting streams. After Docker's Linux filesystem fell to about 265 MB,
27 additional unshared Studio build-step caches were identified by this task's
completed logs and removed, restoring about 1.4 GB. The already-built branch image
was started without rebuilding and is healthy. All 49 isolated Docker workflows
passed, including matching and conflicting full-message streams. Real 7B MCP
coding, browser-origin MCP, and synthetic Piper-to-Whisper MCP checks passed
against the refreshed worktree. Disk space remains limited.
The independent consumer pins `873617965bdf455f4cd89accea64cb1b3b69931b`; all
27 native and non-root Linux offline tests passed, including streamed and
buffered full-message handling. Linux probes passed real 7B coding-host text and
integration-host text plus a synthetic Piper/Whisper speech round trip. The
integration-host probe first failed for an unclassified reason, then passed on
one retry; the original failure output was not retained, so reliability is not
established. Host-mounted temporary build files were removed.

Desktop transcription choices and planner auto-selection now follow the
backend's explicit `stt`/`asr` capability ranking and synthesis exclusions.
The reserved DeepSeek synthesis selector cannot be auto-selected for
transcription even if it has a conflicting tag. When a speech provider is saved
without a model, desktop planner fallback now uses `whisper-1` instead of an
empty string. The native ranking test, 128 frontend tests, frontend build and
13 mocked desktop provider tests passed. The rebuilt branch also passed the
synthetic Piper-to-Whisper round trip through MCP. Native-window and physical
audio acceptance remain open.

Studio's speech service now rejects using the DeepSeek transcription selector
for synthesis or the synthesis selector for transcription before making a
provider request. A native service test covers mixed-case selectors and remote
and local provider types; all 49 isolated workflows passed, including browser
API and MCP rejection checks and the existing simulated DeepSeek paths. The
rebuilt worktree also passed a real synthetic Piper-to-Whisper speech round trip
through MCP. Physical audio and live DeepSeek remain unverified.

The OpenAI-compatible SSE parser now validates both `message` and `delta`
fields. Previously, a later SSE message could contain tool calls or refusal
after an earlier text delta without causing the stream to fail; buffered SSE
fallback could also return message text without checking those fields. Sixty
native client tests passed, including malformed and non-text message fixtures.
All 49 isolated Studio workflows passed, including a browser stream that marks
the partial response incomplete when a later message contains tool calls.
Live third-party provider behavior remains unverified.
The independent Git consumer now pins `c4cac799d99ffef77e6199711c07b85d4db6fd1a`;
all 26 native offline tests passed, including streamed and buffered SSE tool
messages following partial text. On Linux ARM64, the same 26 tests passed as a
non-root user in a read-only container with networking disabled after vendoring
the pinned sources. To avoid Docker's nearly full filesystem, the temporary
vendor and build directories were bind-mounted from the Mac and then removed.
An independently built non-root Linux probe of that pin also passed real
`qwen25-coder-7b-q4` Model Host discovery, completion, streaming and token-limit
checks. A separate non-root Linux probe of the same pin passed a synthetic
`piper-ljspeech` to `whisper-tiny-metal` round trip and `qwen-05b-comparison`
text discovery, completion, streaming and token-limit checks against the
existing integration host. No release image was built; physical audio and live
third-party services remain unverified.

After the planner voice change at `2a7e433`, the isolated Docker workflow
suite passed all 49 cases on 2026-11-14. It covers simulated OpenAI-compatible
and Anthropic streaming, provider error and usage handling, DeepSeek voice,
browser voice, and MCP paths; it does not validate live third-party providers
or physical audio devices.

Named planner voice selection and expand/collapse now accept mixed-case node
types and retry a reference without one final period when its original spelling
finds no match. An existing punctuated node name takes precedence and ambiguous
matches still return an error. A native shared-service test exercised selection,
tree commands and a node whose name ends in a period. All 21 native planner-turn
tests passed; physical microphone and native-window testing remain open.

At revision `040092f`, the native macOS ARM64 Rust library suite passed 256
tests with seven ignored, and desktop, server and MCP debug binaries built. The
standard unit wrapper passed after setting the native Cargo environment, including
126 frontend tests; the terminology check and TypeScript/Vite build passed. The
Rust integration-test wrapper reported no integration tests in `src-tauri/tests`;
the separately recorded isolated browser/MCP workflows provide different
integration coverage. The wrapper previously failed silently when Cargo was not on
`PATH`; it now reports the spawn error. A deliberate missing-Cargo check confirmed
the message, followed by the successful configured run.

`npm audit --audit-level=high` reported zero vulnerabilities. Against locally
cached RustSec database commit `4ef2df8e806a65e2f1ecc14f56f51249062b23d6`,
Studio's lockfile still reported `RUSTSEC-2023-0071` and 15 maintenance or
soundness warnings. The pinned independent-consumer lockfile reported no
advisories. Cargo audit could not open the local crates.io index, so these runs
did not check yanked status. The Studio all-features, all-targets dependency
tree selected no path to `rsa`; this does not remove the lockfile advisory or
establish safety for other manifests. Native-window acceptance, ignored cases,
live providers and release review remain open.

### Current real coding-host revalidation

After rebuilding Studio at `2a7e433` on 2026-11-14, the configured real
`qwen25-coder-7b-q4` host again generated JavaScript through Studio MCP that
passed three independent assertions in a network-isolated container. A
one-token request produced the expected truncation error. The browser-origin
MCP check passed on the newly assigned worktree port and rejected missing
credentials and the tested cross-origin requests. This is one coding fixture,
not a broad quality or full browser-workflow evaluation.

At Studio revision `ac0774a321525b36fd2bdaffe64f3568aea0c2c0`, the running
worktree used `qwen25-coder-7b-q4` for an MCP coding completion that passed
independent JavaScript assertions; a one-token request produced the expected
truncation error. An authenticated browser received a streamed coding response.
In disposable Studio and Git fixtures, browser and MCP file Copilot discussed
an unsaved file, reviewed and applied a patch, and MCP reviewed and applied a
two-file proposal. A separate real-model `extend-module` workflow reached test
review, passed its syntax gate and independent behavioral assertions, and
completed delivery to a disposable local Git remote. These are individual
fixture runs, not broad model-quality, live cloud-provider or remote Git
acceptance. The running worktree records telemetry for the MCP and browser checks.

### Direct browser contact actions

The browser contact form offers direct WhatsApp and voice actions alongside
planner routing. Direct actions bypass planner policy and quiet hours, which the
form and confirmation state explicitly. Provider acceptance is shown as submitted,
not confirmed delivery. The mobile API validates input and authentication and
uses the existing channel services. The 28 isolated browser tests passed,
covering cancellation, both simulated actions, authentication, invalid requests
and an unconfigured server. Actual Twilio delivery remains unverified; no real
message or call was made. The branch image restarted healthy.

### Outbound channel transport

The shared Twilio transport now rejects redirects, bounds connection time to
15 seconds and the full request to 30 seconds, and reports failure status without
returning provider bodies or request URLs. `TwilioConfig` debug output shows only
presence flags. These are observable error and timeout behavior changes for
browser, desktop and MCP. Native tests used loopback fixtures to verify success,
HTTP errors, redirect refusal, connection redaction and debug redaction; they did
not send a real message or call. All 49 isolated workflows passed, the branch
image restarted healthy, and real Model Host coding and truncation checks passed
through MCP afterward. Live Twilio behavior remains unverified.

### Browser Twilio configuration

Routing now edits the desktop's Twilio account, sender and webhook settings and
can keep, replace or clear the stored auth token without returning it through the
browser API. Environment overrides are indicated without exposing their values.
A keyed, process-local token revision and transactional comparisons reject stale
browser saves after an MCP or desktop setting change; a restart or a different
server process requires refresh. A stored malformed or credential-bearing
webhook URL is not echoed and must be corrected outside this browser form.
The auth token remains in the existing settings database (which desktop and generic
MCP settings can read); this change does not encrypt or migrate that storage, and
clearing it does not revoke it or override an environment-provided token. Refresh
or revisiting Routing clears an unsaved token input. Live Twilio delivery has not
been tested. The isolated 49-case workflow suite passed before a subsequent
button-label correction; after that correction the 28-case browser suite passed.
A disposable container verified environment override indicators without returning
synthetic values. The branch deployment restarted healthy. No messages were sent.

### Browser planner contact

The browser also edits the desktop's saved contact destination and opening
message through authenticated endpoints. Updates compare both previous values
in one transaction so an MCP edit triggers a conflict without a partial save.
The user explicitly applies saved values to the contact form; refresh leaves an
unsent contact draft intact. Refreshing the defaults themselves replaces edits
in that defaults form. All 48 isolated workflow tests passed and the rebuilt
worktree passed its browser-origin MCP check.

The Routing page now provides a confirmed planner-contact form backed by the
existing Rust contact policy. It supports channel preference and explicit quiet
hours override, and reports blocked or sent outcomes. The API requires the mobile
token and bounds inputs; provider failures avoid returning provider details and
warn that delivery may be uncertain. The isolated browser test mocks outbound
routing and verifies cancellation, request fields and blocked feedback; it also
checks authentication, invalid inputs and an unconfigured server. All 28 isolated
browser tests passed on the final image; the worktree deployment restarted healthy
and passed the browser-origin MCP check. Actual Twilio delivery, provider-error handling and actual direct sends remain
unverified. A separate browser-to-server fixture configured voice-only routing
and verified quiet hours blocked the fallback, with outbound HTTPS disabled.
No external message or call was made in validation.

### Candidate Aruvici CI protocol

A candidate patch against Aruvici `5851f25` is saved at
`docs/integration/aruvici-ci-protocol-candidate.patch`; it applies cleanly to
that revision. It adds target repository and approval metadata, retries of
failed, blocked, cancelled or interrupted runs with current approval and the
original plan digest, and artifact ownership and content verification. The
candidate always reports promotion eligibility as false because a promotion
policy has not been implemented; it does not authorize deployment. Symlink
checks and file opens are separate operations and can race a local filesystem
change. A disposable source copy passed all 59 native tests, including eight CI
API tests, plus its doc tests. No pipeline was queued during the Studio probe.

Native Studio and the candidate service passed MCP health, target and run
listing, browser API health and target binding. The optional
`bash scripts/test native-ci-service STUDIO_BINARY ARUVICI_BINARY --audit-protocol --exercise-protocol`
uses a disposable Git repository, a temporary approval and synthetic failed-run
and artifact database records. It verified artifact integrity via MCP and the
authenticated browser API, rejected unauthenticated access and tampered content,
and queued a retry with the original commit and context through MCP. The test
holds the temporary worker lock until the service stops, so no build executes.
This does not establish actual build execution, native UI behavior or promotion
readiness. The original Aruvici revision still fails the protocol audit. The
candidate is not committed to or deployed from Aruvici; its isolated checkout
request remains pending. Docker transport remains open.

The candidate has since been applied in the isolated Aruvici worktree
`/Users/rajanthegoat/work/aruvici-studio-ci-protocol` and pushed as branch
`codex/studio-ci-protocol`, commit `c2efef3`. Artifact readiness and chunk
reads open path components relative to directory descriptors with no-follow
flags and reject hard-linked regular files, reducing the earlier symlink
check/open race. The candidate passed 60 Rust tests, formatting and clippy;
the disposable native Studio fixture again passed health, target binding,
artifact integrity and guarded retry with worker execution locked. Promotion
eligibility remains false. The running Aruvici service was not changed; an
actual build, container-to-host transport, shared workspace identity and review
remain open. The patch in `docs/integration` reflects this branch.

The native fixture now has an explicit `--execute-build` mode. Against the
isolated Aruvici candidate `c2efef3` and a native Studio binary, it created a
temporary Git repository, approved its fixed Rust/Docker plan, and queued a
build through Studio MCP. The real gitleaks, formatting, clippy, Rust test,
OCI packaging and package-verification stages passed; the browser API reported
the passed run and the candidate verified the OCI artifact's integrity while
remaining ineligible for promotion. This used a minimal dependency-free Rust
fixture and a scratch image, not the Studio application or a native window.
Gitleaks 8.30.1 was obtained temporarily from its official release and checked
against that release's checksum; the binary was removed after testing. No image
was loaded or deployed. The fixture can be repeated with
`bash scripts/test native-ci-service STUDIO_BINARY ARUVICI_BINARY --audit-protocol --execute-build`
when gitleaks, the Rust toolchain and Docker Buildx are available on PATH.
The Docker-to-host CI transport and shared-workspace identity remain open.

An opt-in local CI relay now forwards a bounded allowlist of requests from a
token-authenticated TCP connection on host loopback to the private Aruvici Unix
socket. Studio accepts an explicitly configured local relay and does not fall
back to its socket if relay configuration fails. A disposable real Aruvici and
Docker Studio fixture passed MCP and authenticated browser API status reads;
incorrect credentials and a disallowed deploy method were rejected. The existing
simulated Unix-socket CI test and focused Rust socket tests passed. This is a
plaintext trusted-host transport, not TLS or an access boundary against Docker
administrators. It is not installed or deployed. The subsequent checkpoint
below covers the host/container mapping and a container-initiated build.

Studio now supports an explicit host/container repository-root mapping for CI.
It confines mapped target paths to the configured roots, resolves the container
path and checks it on binding and before queueing. A disposable Docker Studio
fixture mounted a real host Git repository read-only, used the authenticated
relay and candidate Aruvici service, bound the target and queued a real minimal
Rust/OCI build. All expected scan, formatting, lint, test, packaging and artifact
verification stages passed, and the browser API read the result. Unit tests
cover mismatches, traversal and symlink escape. An opt-in worktree Compose
override and `scripts/ci-shared-worktree-up` provide the read-only mount; its
rendered configuration was checked. The operator must ensure the roots are the
same files: path translation is not independent proof of shared identity. Live
CI deployment, stable-environment mounts, real product builds and writable
workspace delivery through this mount remain open.

The disposable container-to-host fixture was rerun with a real headless Chrome
browser against the completed minimal build. The CI page showed the target,
commit and passed run, exposed all expected stages, displayed a real Rust-test
log and requested OCI artifact verification. `scripts/test native-ci-service`
accepts `--browser` with `--execute-build`, and optionally
`--browser-executable` to use a local Chromium installation. This exercises
inspection, not cancellation or a deployed CI service. A follow-up run exposed
that the browser hid mapped targets by comparing host and container paths as
strings. The target selector now leaves identity validation to the backend, which
checks mapping and attachment during assignment and queueing. Chrome selected a
second commit and queued a distinct real build through the relay; it passed and
reported the selected commit. The simulated browser fixture also verified that a
mismatched target is rejected. Live deployment and other target types remain open.

### Disposable native Aruvici connection

Studio revision `f90987b` and Aruvici revision `5851f2594bbbd83193e259a566004088ac28c52e`
were built natively on macOS. A disposable Aruvici process with an empty temporary
registry and private socket and a disposable native Studio process passed MCP
CI health, target and run listing plus browser API health. No pipeline was
queued. `bash scripts/test native-ci-service STUDIO_BINARY ARUVICI_BINARY`
repeats the check; `--docker-image IMAGE` also probes the temporary socket from
a network-isolated container as UID 10001. On this Mac, that Docker Desktop
probe returned `ENOTSUP`. This is one socket-mount observation, not proof about
all Docker configurations. The running Docker branch still lacks a real CI
transport; real targets, builds and browser rendering remain unverified. Both
temporary services and their temporary state were removed after the check.

The optional `--audit-protocol` fixture additionally revealed that this real
Aruvici version omits the repository metadata required by Studio's safe target
binding and does not implement Studio's retry or artifact-readiness methods.
Binding was rejected and no build was queued. A separate temporary TCP probe
reached Mac loopback from the branch image, but no relay was deployed: the
protocol and shared-path gaps need resolution first. See `web-parity-audit.md`.

### Shared guarded PDF export

On the development Mac, Playwright's default browser for the installed package
was absent. Without an explicit browser override, the native PDF worker now
tries installed Google Chrome or Chromium if the default launch fails. The
guarded native PDF test passed with no PDF-specific environment variables and
blocked its attempted external requests. The worktree image built and 27
isolated browser tests passed, including PDF export. An explicitly configured
browser does not fall back. Packaged runtime dependencies and other operating
systems remain unverified.

At revision `e0a572a`, the broad native Rust suite passed 253 tests with seven
ignored, and 43 mocked-desktop browser tests passed. The new guarded desktop PDF
test also passed separately with the macOS development defaults for Node and
Playwright and an explicitly selected installed Chrome. This does not exercise
the native window, a packaged application or Windows.

Desktop Product Book PDF export now uses the server's guarded renderer and image
validation while retaining the requested page dimensions, margins and header
labels. The obsolete separate Playwright export script was removed. A native
Chrome/Playwright test passed, including an attempted external stylesheet fetch
and script, and produced a tagged 432-by-648-point PDF. A native test rejected
remote images before rendering. The worktree image built and 27 isolated browser
tests passed, including browser/MCP exports and PDF sidecar failure handling.
This is not native-window acceptance: macOS development still needs available
Node, Playwright and Chromium, and packaged native dependencies and Windows
behavior remain unverified.

### Running branch model routing and inference

At revision `596c095`, the running worktree's nine active agents all had explicit
bindings to the advertised `qwen25-coder-7b-q4` on the native coding Model Host.
An authenticated MCP request returned coding output that passed independent
network-isolated JavaScript assertions; an intentional one-token completion
returned the expected truncation error. An authenticated Chrome session also
received a streamed coding answer through the running browser app. These checks
used the branch's persistent telemetry and prove only the tested fixture, not
general model quality or every provider. LM Studio remains a separate configured
provider and was not validated by these Model Host checks.

### Model Host watcher recovery

The watcher also tracks the process ID reported by native host status, so a
same-port, same-token restart between polls triggers revalidation when the ID
changes. The original two-value connection helper remains compatible with
other scripts. Thirteen isolated helper tests passed, including a simulated PID
change, and the running validation host reported a valid process ID. No live
host was restarted for this check. Older status formats without a PID, PID
reuse, and restarts not reflected in status can still evade this detection.

The foreground native-host watcher now rechecks Studio's provider and the host's
advertised model after a detected outage, including when the host returns with
the same port and token. It does not rotate an unchanged credential. Eleven
isolated helper tests passed, including a simulated same-endpoint outage and
recovery. This does not prove every host restart is detected between polls or
make the optional watcher start automatically.

### Current branch regression checks

At `dbcd245`, five of the six default-ignored native tests were also run
individually: local Whisper transcribed a macOS-generated synthetic English WAV
using the checksum-pinned Tiny.en model; native Chrome/Playwright rendered the
PDF and passed its external-fetch/script-blocking check; and freshly captured
mocked-Tauri Product Book fixtures passed embedded-renderer parity and EPUB
generation. EPUBCheck 5.4.0 reported no errors or warnings. The initial browser
fixture capture failed because Playwright's video recorder was unavailable; it
passed with lightweight mode, which disables video and tracing. These captures
do not prove native desktop-window behavior, physical audio, or broad speech
accuracy. The ignored live calculator test was not run; the separate disposable
Model Host workflow evidence is recorded below.

At revision `e844cd3`, the isolated native macOS Rust library suite passed 252
tests with six ignored. The ignored cases require configured Chromium/Playwright,
captured desktop Product Book fixtures, a local Whisper model and synthetic WAV,
or a live model provider. The frontend terminology check, 126 frontend tests,
and TypeScript/Vite production build passed; `npm audit --audit-level=high`
reported zero vulnerabilities. An isolated browser/MCP test against a simulated
CI socket passed. Recent branch checks separately covered 27 remote-interface
and 47 browser/MCP workflow cases; these do not establish native window or live
third-party acceptance. The previously documented RustSec findings remain open.

### Current pinned client against both Model Hosts

The independent consumer pinned to `c130a4bc1af205d64f1ea37df897ccd4193aee66`
passed 26 tests in Linux with build networking disabled after vendoring, including
an embedded Anthropic stream-error fixture. It also passed non-root, read-only
Linux probes against both existing native hosts. The
coding worktree's `qwen25-coder-7b-q4` passed discovery, completion, streaming,
JSON-object completion and token-limit handling. The integration host's
`qwen-05b-comparison` passed discovery, completion, streaming and token-limit
handling, and `piper-ljspeech` to `whisper-tiny-metal` passed a synthetic English
speech round trip. Neither host was reconfigured. Physical audio, live
third-party providers and broad model quality remain unverified.

### Browser workspace editor buffers

The initial browser patch guard compared path strings, so a hard link or other
alias could bypass protection for an unsaved tab. The browser now asks the
authenticated server to compare filesystem identity before applying reviewed
patches and invalidates matching clean tabs after each applied patch. The
isolated browser test verified an unsaved hard-link alias blocks application,
authorization is required, and a clean alias is invalidated after a partial
application; 27 browser and 47 workflow tests passed. Identity checking and file
writes are separate operations, so a non-cooperating process can still change
filesystem identities between them.

The subsequent worktree restart initially failed with SQLite disk I/O because
Docker's 128 GiB disk image was full. Removing only the rebuildable
`aruvistudio-cargo-target` build cache recovered 4.5 GB; the worktree restarted
healthy and its authenticated MCP provider listing succeeded. No data volume was
removed. Docker still had approximately 4.2 GB free, so future image builds
may require additional capacity; rebuilding the removed cache will take longer.
Subsequently, 36 obsolete unshared runtime cache chains identified by this
repository's Dockerfile steps were removed by explicit cache ID, in dependency
order. Docker then reported approximately 11 GB free; the worktree stayed
healthy and authenticated MCP provider listing still succeeded. Running images,
data volumes and other projects' images were not removed. Docker usage is
shared and may grow again during future builds.

The browser now keeps up to 25 open files per workspace with separate unsaved
buffers, dirty indicators and close confirmation. It blocks workspace changes
while any buffer is dirty, keeps the existing stale-content save check, and
refuses a reviewed patch if another affected open file has unsaved edits. Clean
affected tabs are invalidated after patch application. The worktree image built,
47 isolated workflow tests and 27 browser tests passed; browser cases cover two
unsaved files, switching, close cancellation, workspace protection, stale saves,
and a patch targeting an unsaved tab. Buffers are in memory and do not survive
page reload; the browser requests unload confirmation when any buffer is dirty.
Native window acceptance and other IDE parity gaps remain open.

### Browser workspace tree filtering

The browser can also refresh the workspace tree without clearing its open file
or unsaved editor content. An isolated browser/MCP case created a file through
MCP, refreshed the tree with an unsaved browser edit, verified both states, and
discarded the edit; all 27 remote browser tests passed. Refresh rebuilds the
displayed tree and does not preserve expanded folder state.

The browser workspace now filters its already loaded, bounded file tree by
case-insensitive name or relative path and opens matching ancestors. The worktree
image built and 27 isolated browser tests passed, including opening a nested
matching file, no-match feedback and returning to the editor after clearing the
filter. This closes one IDE navigation difference, not the full parity audit.

### Provider usage debug redaction

The shared client retains provider usage metadata in fields and serialization,
but its debug output now prints only whether usage is present. This prevents
arbitrary nested provider usage values from being copied into debug logs; other
metadata and application telemetry still require care. All 58 native client
tests passed and the Studio worktree image built. An independent consumer pinned
to `1c02a8d09738b89cfc82b8d6fbf18d2d42e7de27` vendored its dependencies and
passed 25 offline Linux tests, including the redaction and retained-data case.
The earlier real Model Host probe used the preceding pin.

### Current branch real Model Host coding revalidation

At branch revision `bf42f28`, the disposable Studio container ran the
`extend-module` coding workflow through MCP against the running native
`qwen25-coder-7b-q4` Model Host with JSON mode enabled. It reached review,
passed the configured syntax check and independent network-isolated behavioral
assertions, and delivered to a disposable local Git remote. This is one run;
earlier failures and variability remain relevant. The host deployment was not
modified, and live remote Git delivery and other models remain unverified.

### Browser outbound contact policy

Subsequent routing inspection found that a WhatsApp-to-voice availability
fallback occurred after the quiet-hours and destination checks. The final channel
is now checked again before I/O, preventing calls during quiet hours and calls to
WhatsApp-formatted destinations through that fallback. A native guard test and
47 isolated browser/MCP workflows passed, including a real MCP routing decision
with synthetic credentials. The fixture forces HTTPS through an unreachable
loopback proxy; no call or message was delivered. Live channel delivery remains
unverified.

The Routing page now edits the channel preference, ambiguity escalation and
quiet hours consumed by the existing server policy. Writes use a transaction
and compare the previously read values, including against changes made through
MCP. The isolated worktree image built and 46 browser/MCP workflows passed,
including authorization, invalid time ranges and rollback on a concurrent MCP
edit. Quiet hours use the server's local timezone. No real outbound call or
WhatsApp message was sent; live channel validation and other parity gaps remain
open in `web-parity-audit.md`.

### Optional OpenAI-compatible stream usage

The shared client now offers `with_stream_usage(true)` to request a terminal
usage event on compatible streaming endpoints. It defaults off so existing
Model Host, LM Studio and other compatible configurations retain their request
shape; providers may reject the option or omit usage. Studio exposes the option
per OpenAI-compatible provider in desktop and browser model settings and MCP.
The browser uses a revision check to reject stale updates; desktop and MCP writes
are last-write-wins. Deleting a provider removes its setting. A focused Rust
gateway test, 12 simulated desktop provider tests and 39 isolated browser/MCP
workflow tests passed; these tests use fixtures, not live third-party endpoints.
The refreshed worktree deployment became healthy and its MCP coding fixture and
token-limit error check passed against the real `qwen25-coder-7b-q4` Model Host
model with stream usage left at its default. Model routing checks also passed.
All 56 shared-client tests passed in Linux,
including an HTTP fixture that checks both request shapes and returned usage.
The Studio Docker build and all 38 isolated workflows passed with the option
disabled. The independent consumer pinned `dd614f4a38a10e49017b09dc71f7140dce3a5452` and passed 23 offline
tests after vendoring, including a usage-event fixture. The same pin passed
real Model Host discovery, completion, streaming and token-limit checks with the
option disabled. LM Studio's configured endpoint was unreachable during this check; no live
OpenAI or DeepSeek credential was used.

### GTK and rand advisory investigation

At branch revision `53eeffa` on 2026-11-14, `cargo tree --locked --offline
--target all` traced `glib` 0.18.5 through Tauri's Linux GTK/WebKit graph and
`rand` 0.7.3 through `phf_generator` and `selectors` build dependencies. The
feature tree, including `--all-features` for this manifest, did not show the
`rand` 0.7 `log` feature. [RUSTSEC-2026-0097](https://rustsec.org/advisories/RUSTSEC-2026-0097.html)
requires that feature and other conditions; this observation applies only to the
inspected dependency graph and is not a blanket safety claim.

A textual scan of `.rs` files in the 693 packages returned by `cargo metadata`
found no `array_iter_str` or `VariantStrIter` references outside `glib` itself.
That is not a reachability proof: aliases, generated code, native calls, other
features, targets or future versions could change the result. [RUSTSEC-2024-0429](https://rustsec.org/advisories/RUSTSEC-2024-0429.html)
identifies the affected iterator and lists 0.20 as patched. The current Tauri
GTK3 dependency chain constrains the older version; a coordinated upstream
upgrade or independently reviewed backport and cross-platform validation are
still needed. These findings remain visible release review items.

### SQLx SQLite patch provenance

On 2026-11-14, the vendored SQLx SQLite 0.8.6 tree was compared with the
published crate after verifying its SHA-256. Its only non-whitespace source
change is the documented `libsqlite3-sys` dependency pin; the patch notes are
an additional local file. `bash scripts/test sqlx-patch` now repeats this check,
including offline operation with `--archive`; a disposable tampering fixture was
rejected. This proves provenance, not compatibility or safety.

The [published SQLx SQLite 0.9.0 manifest](https://docs.rs/crate/sqlx-sqlite/0.9.0/source/Cargo.toml)
still caps `libsqlite3-sys` below 0.38, while [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0459.html)
lists 0.39 or later as patched. The [upstream development manifest](https://github.com/transact-rs/sqlx/blob/main/sqlx-sqlite/Cargo.toml)
now permits versions below 0.40. A published, tested compatible upgrade and
cross-platform validation remain necessary before removing the local patch.

### Isolated live calculator workflow

On 2026-11-14, the previously ignored live calculator workflow passed one
iteration through completion against `qwen25-coder-7b-q4` (73.59 seconds). It
used a disposable database and repository. The test asserts its workflow stages
and a coding trace; it does not independently prove generated application
behavior. The test container received no Model Host token and ran on a Docker
internal network. A separate short-lived proxy received the token through
standard input, could reach the native host, and accepted only model discovery
and chat-completion routes. Probes from the test network could not connect to
the host's model port or an external address or resolve an external DNS name;
the proxy rejected a management route and a query-bearing route. The proxy and
network were removed afterward. This is evidence for these probes and Docker's
isolation on this machine, not a formal security proof or validation of other
network configurations.

### Follow-up on ignored Rust cases

Five cases ignored by the broad Linux Rust run passed separately on 2026-11-14:
the embedded Product Book renderer matched a fixture captured from the mocked
desktop browser, that fixture generated an EPUB, two real Chromium PDF tests
passed, and local Whisper transcribed synthetic Piper audio. EPUBCheck 5.4.0
reported no errors or warnings. The PDF tests ran as a non-root user in
read-only, network-isolated containers with dropped capabilities and Chromium's
own sandbox disabled; they are not evidence of the production sandbox. The
renderer fixture uses mocked Tauri calls and is not native-window acceptance.

The live calculator case was initially deferred over credential and network
isolation concerns; the subsequent isolated proxy run above exercised one
iteration without placing the host token in the workflow container.

### Current broad regression run

At branch revision `b448186` with the test-only fixes in this checkpoint, the
Linux Rust library suite passed 246 tests with six ignored; the frontend build
and frontend tests passed, and `npm audit --audit-level=high` reported no
vulnerabilities. The isolated UI command passed its deployed smoke test, 27
remote tests, one CI fixture test and 38 workflow tests. A separate host Chrome
run passed 42 mocked desktop browser tests. Those mocks do not validate a native
window; ignored Rust cases include native fixtures, browser-backed PDF, local
Whisper and live-model workflow tests.

The initial UI run revealed two stale test assumptions: a tree selector chose a
new collapse button rather than a node, and Playwright's `setChecked` raced an
intentional conflict rollback. The tests now target tree nodes and assert the
conflict/rollback directly. The terminology guard now permits CommonJS
`module.exports` while still rejecting legacy `module_id`, as checked with a
disposable fixture. None of these test changes changes application behavior.

### Native host synchronization timeouts

The optional foreground native-host watcher now bounds host plan/status commands
to 15 seconds and each Studio MCP subprocess to 30 seconds. It catches timeouts,
retries in watch mode, and avoids logging captured subprocess output. A timed-out
MCP request may already have completed on the server, so its outcome can be
uncertain. HTTP discovery now runs in a child with a 25-second total deadline;
the bearer token travels on stdin and is not included in process arguments.
Ten `bash scripts/test native-model-host-sync` fixture tests passed, including
slow-response cancellation, size limits, timeout recovery and credential
redaction. Bounded host discovery and MCP provider lookup also passed against the
running worktrees without changing configuration. No Model Host restart was
performed; the watcher remains foreground and does not start automatically.

### Agent model inspection in Studio

The browser Models page and MCP `aruvi_agents` action `inspect_agent_model`
now inspect the model actually selected by the workflow's shared Rust selection
logic, including role-based fallback. The result distinguishes advertised,
not-advertised and unknown discovery, with a 15-second bound and pagination
limit. It does not run inference or guarantee a model is healthy, and concurrent
configuration changes can make any inspection stale. Browser request ordering
prevents an earlier check from overwriting a later agent selection or saved binding.
All 38 isolated workflows passed, including explicit binding, fallback,
unauthorized access, missing model, browser and MCP checks against fixtures. On
the running branch, MCP reported the coding agent's explicit `qwen25-coder-7b-q4`
binding as advertised by the real Model Host. This is a discovery check, not
a new inference test.

### Agent model routing preflight

`python3 scripts/check-model-routing` checks active agents' explicit primary
bindings, enabled model/provider configuration, and provider model discovery
through the running worktree's authenticated MCP interface. It reports unbound
agents as needing review instead of guessing the role-based fallback, bounds
pagination and treats failed discovery as unknown. It performs no writes or
inference; discovery does not prove the model is healthy or suitable for a task.
`bash scripts/test model-routing` exercises pagination, missing models, disabled
providers, voice-only selectors, ambiguous priorities and discovery failure with
fixtures. On 2026-11-14, the running branch reported all nine active agents bound
to the advertised `qwen25-coder-7b-q4` Model Host model; these bindings are local
worktree data, not defaults for other deployments.

### Browser database settings

The authenticated browser Routing page now reads the active server database path,
SQLite migration history, saved path override, and whether `ARUVI_DB_PATH` takes
precedence. It can save or clear the override through the same Rust services used
by desktop and MCP, with a confirmation explaining the restart effect. A mobile
API token now permits these operations; protect it accordingly. Paths refer to the
server filesystem. Like desktop and MCP, concurrent override writes are last-write-
wins and the new path is not validated by opening or migrating it when saved.

All 37 isolated workflow tests passed, including unauthorized and invalid input,
missing path, browser save/clear, migration display, unchanged active database and
Docker environment precedence. The test did not restart into a new database or
exercise an actual migration. Native UI acceptance remains open.

### Current Model Host and RSA advisory revalidation

At branch revision `c9d704d`, the running worktree passed the MCP coding
fixture with `qwen25-coder-7b-q4`, including independent JavaScript assertions
and a token-limit error. MCP also generated synthetic speech with
`piper-ljspeech` and transcribed it with `whisper-tiny-metal`; the browser
recorded synthetic Piper audio and transcribed it with the real host. These do
not test physical audio or live third-party providers.

The Studio lockfile still includes `rsa` 0.9.10 through SQLx's optional MySQL
dependency. On 2026-11-14, `cargo tree --locked --offline --target all -i rsa`
and the same command with `--all-features` produced no selected dependency path
for this Studio manifest. This is dependency-resolution evidence, not a binary
audit or a guarantee for other manifests, feature selections or toolchains.
[RustSec RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html)
now lists `rsa >= 0.10.0` as patched; the lockfile's 0.9.10 remains affected.
A direct update to 0.10 cannot be assumed to satisfy SQLx's 0.9 dependency, and
upstream compatibility and remaining advisories still require review.

### Single-answer client integrity

The shared OpenAI-compatible client rejects multiple choices and a supplied
choice index other than zero in both buffered and streaming completions. This
avoids presenting a discarded or mixed choice as a complete answer. An absent
index remains accepted for compatible providers; earlier stream chunks can
already have been delivered when an invalid later event fails. All 55 shared-client tests passed in Linux, using an offline-resolved temporary
lockfile. A separate consumer pinned to `a81f2a155bee2a8f52652aeb8a7d531503f4f0d2`
passed 22 tests after vendoring with network disabled, including an ambiguous
choice fixture. Its non-root container also passed real Model Host discovery,
completion, streaming and token-limit checks on `qwen25-coder-7b-q4`. All 36
isolated Studio workflows passed with the modified client.

### Browser planner voice view commands

The Rust planner voice endpoint recognizes the desktop trace and conversation
view phrases without calling a model, persists the exchange, and returns an
optional view hint. The browser opens a planner trace panel or returns to the
conversation accordingly. The panel shows the latest available trace in this
browser session and clears it when a new planner session is started; it is not
a persisted trace history. The isolated Docker build and all 36 workflow tests
passed, including a staged-design browser voice scenario for both view commands.
A focused Linux Rust test passed without a configured model. The browser also
supports expanding and collapsing the staged tree through individual branch
controls, global controls and desktop-equivalent voice phrases; selection is
preserved. Its isolated staged-design voice scenario covers both directions and
the global controls. A subsequent browser scenario verifies that “show draft”
opens the staged design and a spoken node selection reveals the selected node
inside collapsed ancestors. Targeted `expand`, `collapse` and `close` commands
now resolve a node in Rust, return its ID separately from the selected node, and
update that browser branch without changing the selection. All 36 isolated
workflow tests passed, including targeted expansion and collapse. Named-node
commands do not strip speech-added punctuation. This does not validate physical
microphones, native-window voice interaction, or every desktop voice command.

### Browser planner voice destination

The browser Voice tab can now send a reviewed or automatic transcript to the
planner voice endpoint as well as direct voice chat. Planner voice uses the
product scope and selected draft node from the Planner tab, updates the draft
tree, and displays the reply in both views. Direct voice chat remains the
default. All 36 isolated workflow tests passed, including a simulated browser
workflow that stages a design, selects a node and sends its product and node
with a `show draft` voice turn; the response retains that selection. The suite
also covers the existing synthetic microphone/direct-chat flow. Native view
switch commands, physical microphone input and live-provider voice quality
remain unverified.
The running branch also passed `bash scripts/test host-voice-browser --planner`
with synthetic Piper audio and real Model Host Whisper: the browser recorded and
transcribed the audio, then a corrected review transcript reached Planner. The
short command was misrecognized in one run, so this is not evidence of accurate
hands-free command recognition. An initial fixture also looped the short audio;
the test now pads it with silence. The existing longer synthetic recording
probe passed separately. Neither probe uses a physical microphone.
Exact planner voice commands now accept one trailing period, including apply
and clear commands, while question marks and named-node references are left
unchanged. The frontend build, six mocked desktop planner checks, five focused
native voice tests and all 36 isolated workflow tests passed; the browser case
uses `Show draft.` with a selected node. This does not improve recognition of
incorrectly transcribed words or validate physical microphones.

### Running branch Model Host revalidation — 2026-11-14

After the voice-only selection guards at branch revision `02ba802`, the running
worktree passed an MCP coding request to `qwen25-coder-7b-q4`, independent
JavaScript assertions, and a one-token truncation check. Authenticated browser
streaming chat also returned real coding-model output. A separate Studio MCP
round trip generated synthetic speech with `piper-ljspeech` and transcribed it
with `whisper-tiny-metal`. These checks exercised the configured native Model
Host environments without changing host configuration; they do not prove broad
coding reliability, physical audio, or native-window interaction.

### Broad regression and dependency scan — 2026-11-14

At branch revision `8715d9c`, the native Studio Rust library suite passed 242
tests with six ignored, and the frontend suite passed 125 tests. `npm audit`
reported zero vulnerabilities. `cargo-audit` scanned the Studio lockfile using
RustSec commit `4ef2df8e806a65e2f1ecc14f56f51249062b23d6` (updated
2026-11-13) and reported RUSTSEC-2023-0071 for `rsa` 0.9.10, 13 unmaintained
warnings and two unsound warnings (`glib` and `rand`). The current selected
feature set produced no `cargo tree --target all -i rsa` path; this does not
establish safety for other feature sets or inspect the locally patched SQLx
source. The independent consumer lockfile scan reported no advisories or
warnings. The scanner could not open its local crates.io index. Ignored native
tests, physical hardware, native-window acceptance and live external providers
remain separate checks.

### Current requirement audit — 2026-11-14

The shared client now exposes structured timeout, connection, request, body
and other transport categories while retaining its previous error text and URL
redaction. MCP, browser streaming and desktop stream events expose the category
as optional metadata. Native Tauri event tests and six mocked desktop chat UI
tests passed; the UI still displays the text rather than using that category.
Buffered browser errors retain their plain-text bodies and expose optional
`x-aruvi-provider-transport-kind` or `x-aruvi-provider-http-status` headers;
MCP file Copilot preserves the corresponding structured provider error. Isolated
connection-failure and HTTP 429 fixtures verify both paths and provider-detail
redaction, and validation errors do not acquire a transport header. The worktree
image build, 45 browser/MCP workflow tests and 27 remote-interface tests passed.
The new `ClientError` variant
requires exhaustive-match consumers to
update when they opt into this revision; the category alone does not establish
retry safety. All 57 native client tests, a native MCP error test and 45 isolated
Studio workflows passed. The independent consumer pinned to
`56542efcbcc5089c1c595bb0af4f777e809b2745` passed 25 vendored offline tests,
including connection and stream-timeout classification. Its lockfile audit had
no reported findings; a non-root Linux probe also passed real Model Host text and
synthetic Piper/Whisper speech checks.

The shared DeepSeek voice client now implements the common `ModelGateway`
interface with transcription and WAV synthesis capabilities. It rejects
unsupported language hints, speed, output formats, discovery, health and text
operations rather than claiming support. Its generic request model field is not
sent because these voice endpoints do not accept one. Studio routes its existing
DeepSeek voice paths through the interface and continues to omit locale for
automatic language detection. All 57 native shared-client tests and 45 isolated
Studio workflows passed against fixtures; live DeepSeek voice remains unverified.
The native Studio Rust suite also passed 250 tests with six ignored by default,
and native ARM64 desktop, server and MCP debug binaries built successfully.
The previous independent consumer was pinned to
`6539f1613a7d1b71fb61d09f42509c419f56f82c`; all 24 consumer tests passed after
vendoring with build networking disabled, including a trait-object DeepSeek
voice check. Its non-root, read-only Linux probe passed real Model Host text,
streaming, token-limit and synthetic Piper/Whisper speech checks. Its lockfile
audit reported no vulnerabilities or warnings against the database below.

At branch revision `7215aaa`, a fresh npm audit reported zero vulnerabilities.
Cargo audit against RustSec advisory database commit
`4ef2df8e806a65e2f1ecc14f56f51249062b23d6` reported one vulnerability
(`RUSTSEC-2023-0071`, RSA 0.9.10), 13 unmaintained warnings and two unsoundness
warnings (`glib` and `rand`) in Studio's lockfile. The database commit matched
RustSec's remote `main` when checked. `cargo tree --locked --offline --all-features
--target all -i rsa` found no selected dependency path for this manifest; this
does not prove safety for different manifests or future features. The pinned
independent consumer lockfile had no reported vulnerabilities or warnings.
The SQLx vendor provenance check passed again, but cargo audit does not assess
the locally patched source and the existing release review items remain open.

At revision `fdccc96` with the planner test-fixture corrections in this
checkpoint, the native macOS ARM64 Rust library suite passed 250 tests with six
ignored; desktop, server and MCP debug binaries built as ARM64 executables.
The frontend suite passed 126 tests. Five ignored cases passed separately: two
real-Chrome PDF checks, the generated desktop-renderer comparison, an EPUB
fixture export, and local Whisper transcription of synthetic speech with the
checksum-verified Tiny.en model. A newly generated EPUB passed EPUBCheck 5.4.0
without errors or warnings. Browser UI checks used mocked Tauri and installed
Chrome, not a native desktop window. The live calculator test was not rerun in
this pass; its earlier isolated proxy run is recorded below. Physical audio,
live external providers and release acceptance remain open.

The independently vendored consumer pinned to
`dd614f4a38a10e49017b09dc71f7140dce3a5452` passed a real Model Host integration
probe against the native `integration` environment at revision
`01f934e378f9e07a8a2dcca94b1d5742e63966ae`. `qwen-05b-comparison` passed
discovery, completion, streaming and token-limit checks; `piper-ljspeech` and
`whisper-tiny-metal` passed a synthetic English speech generation/transcription
round trip. The client ran in a read-only, non-root Linux container with the
host token passed on stdin. This does not verify microphone capture, playback,
other languages, model quality in general or live third-party providers.

Planner model calls now revalidate the session's exact provider/model binding
before each request, including repository analysis and later tool-loop calls.
All 45 isolated workflows passed; a simulated provider confirmed that disabling
the model or provider, or renaming the model, stopped subsequent requests, and
that re-enabling the model allowed the existing session to continue. A change
after validation cannot cancel a request already in flight.

Planner defaults are now constraints rather than fallback hints: a configured
provider/model pair that does not resolve to one enabled text model returns an
error instead of silently choosing a different provider. Environment values
override the corresponding saved fields; explicit session selections retain
precedence. With no configured default, a sole eligible model is still selected
automatically. The focused Rust resolution test and all 44 isolated workflows
passed, including invalid saved defaults and explicit overrides through browser
API and MCP. `bash scripts/test planner-env-routing` also passed six disposable
server cases covering valid, invalid, partial and blank environment overrides
and explicit session precedence. Those checks stop at session creation; live
external channel delivery was not exercised.

Automatic transcription selection ranks explicit transcription/STT/ASR tags
above generic audio names and ignores clear synthesis-only names or tags, unless
the model also explicitly advertises transcription. Manual model choices remain
unchanged. The focused Rust selection test and all 43 isolated workflows passed,
including browser API and MCP requests verified against a simulated provider.
Generic name heuristics and the historical `whisper-1` fallback cannot establish
actual provider support; configure an explicit model when capability is known.

Explicit transcription model IDs now pass through desktop, browser and MCP
without requiring a naming heuristic; the selected provider still determines
whether the model is supported. Automatic selection continues to use enabled
speech-tagged or recognizable models. A simulated provider checked the exact
custom ID through the browser API, MCP and a focused desktop-command Rust test;
all 42 isolated workflows passed. This does not establish live third-party
support, native-window interaction or physical microphone capture.

For mobile/browser chat API calls without a provider ID, a registered model name
now selects its unique enabled text provider. Duplicate enabled registrations
require an explicit provider; a registered model with no enabled binding fails
instead of being sent elsewhere. Explicit provider selection retains precedence.
An unregistered model name can use the sole enabled provider; with multiple
providers the caller must select one explicitly, preventing an ambiguous prompt
from being sent to the first provider. The focused native Rust test and all 45
isolated workflows passed, including buffered and streaming rejection before
either simulated provider received a request. A model-only
mobile request to the real `qwen25-coder-7b-q4` Model Host also returned a
response, and the completed-call ledger recorded the Model Host provider.

The browser Workspaces page can now create a workspace for its selected product
or area in a specified absolute server directory, attach it as default and
retain existing attachments. The full 40-test isolated workflow suite passed,
including browser creation and repeat rejection, unauthorized and relative-path
requests, foreign-area rejection, and the created Git branch. The default
`/repositories` parent is the worktree container's persistent volume; other
deployments must select a suitable server path. Browser work-item-specific
workspace creation and native dialog behavior have not been compared here.

The workspace parity audit found that desktop and MCP workspace creation could
overwrite files in an existing destination and remove a previous default
repository attachment. Workspace creation now refuses existing destinations,
including symlinks, checks the product-area scope, retains old attachments, and
initializes a new Git repository on `main`. The isolated workflow suite passed
40 tests, including existing-file preservation, mismatched scope, empty slugs,
new repository creation and retry, attachment preservation, and branch checks.
Workspace provisioning can still leave a newly created partial directory after
an I/O or database failure; an operator must inspect it before retrying.

At branch revision `aba6e547aadf8573ea0c3b07920c26348d6862b6`, the current
shared-client source passed all 56 tests on native macOS ARM64 with Rust 1.99.1.
The source was copied to a temporary directory and tested offline using a lock
derived from Studio's lockfile; every resolved package/version/source was
present in that lockfile. The native `stream_probe` example then streamed a real
response from the loopback Model Host's `qwen25-coder-7b-q4` model, receiving
nine text chunks. Its token was passed on stdin. This is one local model stream,
not live validation of the cloud providers or physical voice hardware.

The model-call parity audit found that MCP previously required an already-known
call ID to read a snapshot. MCP now lists recent calls and retrieves call details
using the same ledger as the desktop and browser. The isolated workflow suite
passed all 39 cases, including discovery and comparison of MCP ledger results
with a browser workflow record and its snapshots. MCP list results remain bounded
to 500. The refreshed worktree
deployment was healthy and its live MCP list action passed a one-record check.

MCP `list_model_calls` additionally accepts an exact `source_kind` and a paired
`before_created_at` and `before_id` from the last returned call to continue in
descending creation-time/ID order. Existing requests and the returned array are
unchanged. A database fixture covers timestamp ties and invalid cursors; the
isolated workflow compares filtered MCP pages with the existing ledger. A cursor
is a position rather than a snapshot: new calls before that position are not
included in subsequent pages. The browser Activity view now loads older calls in
100-call pages and pauses auto-refresh while browsing history; Refresh returns to
the latest page. Its filters apply to loaded calls, not the whole ledger. An
isolated browser fixture covered failed-page retry and refresh, and an authenticated
API fixture compared filtered pages. All 29 isolated remote and 49 workflow tests
passed. Desktop now also loads 100-call pages, pauses refresh during history
browsing and filters loaded calls. The frontend build and mocked desktop browser
test passed, including failed-page retry and return to latest. A native Tauri
mock-runtime IPC test verified cursor arguments, timestamp ties and legacy calls
without cursor arguments. Native-window acceptance remains open.

A read-only `scripts/test-host-model-call-pages --model qwen25-coder-7b-q4`
check compared an older source-filtered page from the running worktree's
authenticated browser API and MCP ledger. The same ten records were returned
and the page included existing real-model calls. This checks API results, not
browser interaction or a snapshot-consistent view during concurrent writes.
`node scripts/test-host-model-call-ui.mjs` subsequently used a headless browser
against the running worktree, loaded 27 older records from its real ledger,
observed the paused-refresh state, and returned to the latest page. It did not
create calls or test native-window behavior.

This table summarizes the current evidence; dated sections below are historical
and may describe issues that were subsequently fixed. A passing fixture proves
only the stated scenario. Unchecked checkpoints remain open until their full
scope is reviewed, not merely until an example passes.

| Requirement | Current evidence | Remaining work |
| --- | --- | --- |
| Reusable Rust library | `crates/aruvi-model-client` is consumed by Studio and a separate fixture pinned to `484cce1f698be34c7ae901717640e6ad299deb95`. Its consumer tests passed on macOS, ARM64 Linux and hosted AMD64 Linux; real-host text passed on native AMD64, and text and synthetic Piper/Whisper probes passed on macOS, ARM64 Linux and emulated AMD64 Linux. The pin check confirms the current client sources and manifest match. | Validate native AMD64 speech, and decide independent ownership, versioning and migration for other projects. The current pin is a checkpoint, not a published release. |
| OpenAI-compatible and Anthropic protocols | Shared clients cover text, streaming, discovery and error handling; OpenAI-compatible voice is implemented. Contract fixtures cover both protocols and the reasoning request profile. | Live third-party OpenAI, Anthropic, DeepSeek and LM Studio sessions remain unverified; compatibility with each model and provider cannot be inferred from adapter capabilities. |
| Local coding integration | The isolated 7B Model Host passed real MCP completion and an extend-module workflow through code review and a disposable local Git remote. A later new-module attempt produced a missing function definition; independent behavior checks caught it before delivery. | Investigate reliability on broader coding tasks and actual authenticated network delivery; syntax-only checks do not establish correctness. |
| Speech and local fallback | Real Model Host speech generation and transcription and checksum-pinned local Whisper have been exercised with synthetic audio; browser and MCP fixtures exist. | Physical microphone permission/capture, audible playback, other languages and recognition quality remain unverified. |
| Desktop, browser and MCP parity | Browser and MCP support many model, planner, agent, repository and product workflows; the detailed action inventory is in `web-parity-audit.md`. Recent native Rust, frontend and isolated web suites passed. | Complete action-by-action comparison, especially native IDE/dialogs, runtime management, settings and CI. A locked Mac prevented native window interaction; simulated Tauri tests are not native acceptance. |
| Data, configuration and credentials | The branch has isolated Docker data and a loopback endpoint; the model-host setup stores its token outside Git. Inspected Model Host source uses the same token for inference and management. Migration 053 passed backup, integrity and foreign-key checks. | Inference-only host credentials are not established; review host restart operations, cross-platform behavior and upgrade paths. Existing external-channel bindings remain unscoped until explicitly migrated or replaced. |
| Security and release evidence | On 2026-11-21, independent client and npm scans found no advisories; the Studio lockfile scan found an RSA advisory and maintenance/soundness warnings, including a newly reported chrono maintenance warning. | Review those advisories and the locally patched SQLx dependency; verify target platforms and complete release acceptance. No release or master merge is authorized by this goal. |

The currently running branch app is a worktree deployment. Its port is dynamic;
use `bash scripts/env worktree status` to identify it rather than relying on a
historical checkpoint address. Staging deployment has been requested and remains subject to the shared
integration and promotion gates. Production promotion and release remain
outside this work until separately requested.

- [x] Inspect the model-host API, deployments and installed models, and the
  current AruviStudio provider and speech paths.
- [x] Decide and implement a genuinely shareable library location and versioning
  mechanism that works both for other repositories and Docker builds. Record
  dependency provenance and reproducible builds; avoid an unpublished dependency
  that only works on this Mac.
- [ ] Define a provider-neutral client API with explicit capabilities, errors,
  bounded timeouts, configuration and credential handling. Preserve response
  metadata and existing Studio behavior. Specify streaming and cancellation.
- [ ] Implement and test OpenAI-compatible text/model discovery (including local
  model host, LM Studio and DeepSeek), native Anthropic protocol, and any other
  provider protocol the inventory shows is actually required. Cover protocol
  differences, malformed responses, authentication and provider failures.
- [ ] Implement and test supported remote voice transcription and speech output,
  model-host-specific format and capability constraints, and applicable native
  fallbacks. Assess image generation separately rather than assuming parity.
- [ ] Integrate the shared library into Studio's chat, agent, planner, speech,
  provider management and MCP paths without changing product-owned workflow,
  secret-store or telemetry semantics. Preserve existing configurations.
- [ ] Provide safe, documented configuration for the local model host in the
  branch Docker environment and native desktop. Do not copy host secrets into Git
  or expose them to unrelated processes. Verify networking and restart behavior.
- [ ] Validate real text inference through Studio and MCP against an available
  model-host model; verify actual response, error handling and telemetry. Test real
  voice where fixtures are available. Record model IDs and quality limitations.
- [ ] Run library tests, Studio Rust/frontend/build/browser/MCP/workflow checks,
  plus simulated external-provider contract tests. Record skipped live services,
  remaining desktop parity gaps and any limitations with evidence.
- [ ] Document integration, provider setup, client versioning and migration for
  other projects; leave the branch deployment running. Prepare release evidence,
  without publishing a release or changing other projects' deployments.

## Discovered model tasks

The desktop and browser model selectors show a provider-reported `task` from
discovery metadata alongside the model ID. This helps distinguish Model Host's
text, speech, transcription and image entries before registration. The label
is informational: provider task vocabulary is not standardized, and it does not
automatically assign capabilities or establish that Studio supports the task.
Missing or non-string task values are ignored, and long labels are bounded.
Desktop browser tests cover paging, labels and the selected model ID; the remote
workflow tests cover the label, selection and stale discovery responses.
On 2026-11-14, `npm run build`, all 6 desktop model-provider Playwright tests,
and all 23 isolated remote Playwright tests passed. The rebuilt worktree app and
its PDF service passed their health checks; its dynamic endpoint was
`127.0.0.1:55079` at this checkpoint.

## Web model definition fields

The browser now creates and edits the desktop model definition fields: context
window, capability tags and notes. An authenticated browser workflow verified
creation, editing and a tag-only concurrent MCP edit returning a conflict while
preserving the browser's draft. Older API clients that omit tags continue to
leave them unchanged; they do not receive tag conflict detection. The isolated
remote suite passed 23 tests on 2026-11-14, and the rebuilt branch services were
healthy at `127.0.0.1:55080`. Provider/model parity as a whole remains open.

## Unsaved file-aware Copilot chat

The web workspace can ask Copilot about the current unsaved editor buffer, as
the desktop can. The backend verifies the saved file's original hash first,
bounds the submitted buffer, labels it as unsaved and truncates the excerpt
sent to the provider. Conversation history resets when editor content changes.
The request and response remain subject to the model-call Activity ledger.
Patch proposals still require a saved file and reject unsaved content at the
API; asking about a buffer does not write it. The isolated remote suite passed
all 26 cases with a simulated provider. A separate disposable browser fixture
used the real `qwen25-coder-7b-q4` Model Host to identify a function present
only in the unsaved buffer, discarded the edit, then reviewed and applied a
saved-file patch. Real web and MCP saved-file follow-ups and patch previews
also passed. This is one fixture, not a general coding-quality guarantee. The
rebuilt branch was healthy at `127.0.0.1:55087` on 2026-11-14.

## Web Copilot generation controls

Web and MCP file Copilot now accept a file-context switch, bounded context
budget, additional system instruction, temperature and output token limit.
The server retains its own instruction and validates these values. When file
context is disabled, neither the file path nor its contents are sent in the
model messages. The browser resets conversation history when these settings
change. The isolated remote suite passed 26 cases using a simulated provider,
including inspection of outgoing requests, MCP context truncation and rejection
of an invalid budget. Defaults preserve previous behavior. Provider-specific
limits may be narrower than the server's accepted bounds. The rebuilt branch
was healthy at `127.0.0.1:55089` on 2026-11-14. The existing real 7B Model
Host browser and MCP Copilot workflow also passed with default settings.

## Desktop Copilot patch safety

The native IDE no longer refreshes a patched open file over unsaved editor
content. It checks every target before starting and checks each target again
between patches. If the user edits a file while its patch is being applied,
the editor preserves that buffer and reports that the disk patch must be
reconciled. Multi-file application can still be partial if a later target
changes or another operation fails. Four frontend regression tests cover the
dirty-before-start, dirty-during-apply, later-target and clean-refresh cases;
the frontend build, all 106 frontend tests and three mocked desktop navigation
checks passed. Native window interaction remains unverified. The isolated
worktree app remained healthy at `127.0.0.1:55095` on 2026-11-14.

## Desktop Copilot prompt construction

Desktop Copilot now sends structured history, mode, settings and optional
editor content to a Rust command that builds the model messages and uses the
existing streaming and telemetry path. File context is bounded to 2 MiB, the
context budget to 200,000 characters, and truncation is Unicode-safe; very
large context requests that the old frontend accepted are now rejected. A
native test checked message construction and a second used a simulated
streaming provider to verify events and the `desktop_ide` Activity record. A
mocked desktop browser test exercised the structured command and patch output;
the frontend build and all 106 frontend tests passed. The browser/MCP Copilot
prompt builder is still separate, and native-window interaction remains
unverified. The rebuilt worktree was healthy at `127.0.0.1:55097` on 2026-11-14.

## Automatic speech model selection

When the browser sends no transcription model, the server now selects the
first enabled registered transcription model for the chosen provider using
the same name/tag predicate as desktop and MCP; if none exists, it retains the
`whisper-1` fallback. Blank saved model and provider values are treated as
unset by all three paths. Explicit browser model IDs continue to be forwarded
as before. A disposable browser recording and MCP transcription test passed
with a registered synthetic speech model and an empty saved model setting;
all 31 isolated workflow cases passed. The rebuilt branch was healthy at
`127.0.0.1:55091` on 2026-11-14. The native speech-focused run passed five
tests and ignored its installed-model fixture.

## Web server transcription defaults

The Voice screen can now edit server-wide transcription provider, model and
locale together. The authenticated endpoint uses optimistic checks in one
transaction; browser-specific selections and the documented server environment
variables can override the saved values. A disposable browser/MCP fixture
verified a concurrent edit rolls back all three fields and that a recording
with no browser overrides uses the server's registered speech model and locale.
All 31 isolated workflow tests passed. A separate browser test recorded synthetic
Piper audio and transcribed it through real Model Host Whisper. Physical
microphone input and recognition quality remain unverified. The rebuilt branch
was healthy at `127.0.0.1:55092` on 2026-11-14.

`bash scripts/test host-speech-defaults` additionally starts a disposable
Studio fixture, configures its defaults through the browser, generates synthetic
Piper audio and transcribes it using the real native Model Host Whisper model.
The browser checked both omitted and explicit per-browser settings, and MCP
transcribed using the saved defaults. The fixture passed on 2026-11-14 and
removed its own container and volumes; it did not alter the branch database
or the Model Host deployment.

When a client explicitly chooses a different provider from the configured
speech default and omits a model, desktop, browser and MCP now ignore the
other provider's default model and select an enabled registered speech model
for the chosen provider. An explicit model remains authoritative; a model-only
default remains usable if no default provider is configured. A native unit test
and all 31 isolated workflow tests passed, including browser and MCP requests
with different configured and selected providers. The real Model Host speech
defaults fixture also passed. The rebuilt branch was healthy at
`127.0.0.1:55095` on 2026-11-14.

## External planner defaults in the browser

Routing now exposes the server-wide provider ID and model name for external
planner sessions. Both settings are saved in one transaction with optimistic
checks; the disposable browser/MCP workflow verified authentication, persistence,
and rollback of both fields when an MCP edit makes one value stale. The 24-test
isolated remote suite passed on 2026-11-14. Environment variables
`ARUVI_PLANNER_PROVIDER_ID` and `ARUVI_PLANNER_MODEL_NAME` take precedence in
external channel resolution; browser session settings remain separate. This
does not validate a live WhatsApp or voice-channel session.

## External planner webhook authentication

The WhatsApp and voice-gather routes share signature validation. Previously,
either missing the Twilio auth token or missing the configured webhook base URL
silently disabled signature verification. They now reject requests until both
values are configured, and verify the decoded signature with the HMAC verifier.
This changes existing deployments that relied on unsigned channel webhooks:
configure `ARUVI_TWILIO_AUTH_TOKEN` and `ARUVI_WEBHOOK_BASE_URL` (or their
corresponding settings) before enabling external channels. The Twilio voice
entry route and other channel behavior are separate from the gather callback.
On 2026-11-14, the native signature unit test and all 25 isolated remote tests
passed; the HTTP fixture covered missing configuration, an invalid signature
and a valid signature. The 7B coding fixture and token-limit error also passed
through Studio MCP, and browser speech generation loaded real Model Host WAV
audio before this webhook-only change. Native window and physical audio checks
were unavailable because the console was locked. The rebuilt branch was healthy
at `127.0.0.1:55083`.

## External channel product scope

An end-to-end signed callback test found that external planner turns previously
stopped at the product-selection prompt before calling the configured model.
Routing now offers an explicit default product for new external conversations.
Migration 053 stores the selected product on the channel binding, so later
default changes do not redirect existing conversations. Existing unscoped
bindings remain unscoped; deleting the bound product clears the binding's
product reference. No product is selected implicitly. The browser, signed
WhatsApp and signed voice-gather fixture exercised the configured provider,
model and product with a simulated model, and checked that an existing
conversation retained its original scope after a default change. Live Twilio
and live model behavior through these channels remain unverified.

Before applying migration 053 to the branch, a SQLite online backup was saved
to `/tmp/aruvi-before-053.db` and passed `quick_check`. Afterward the worktree
database reported migration 53 successful, `quick_check` OK and no foreign-key
violations. The backup is local and is not a release artifact.
The final rebuilt branch was healthy at `127.0.0.1:55085`; all 26 isolated
remote tests passed after the product dropdown was added.

## Current integration revalidation

On 2026-11-14, the current native macOS ARM64 desktop and server debug binaries
built with locked dependencies. A separately configured native Studio server
discovered and queried the real 7B coding host through MCP and generated and
transcribed synthetic speech through the native Model Host integration
environment. The host setup and validation scripts now accept the integration
environment name. This does not verify the native desktop window or physical
audio; the Mac console was locked during this check.

On 2026-11-14, the isolated real-model `extend-module` workflow ran on the
current branch image with `qwen25-coder-7b-q4`. It reached plan approval,
inspected the existing JavaScript module, generated the requested extension,
passed the workflow syntax gate and independent network-isolated behavioral
assertions, reached `done`, and delivered the verified file to a disposable
local Git remote. This is a single task and does not establish general coding
reliability or validate an authenticated network Git push.

On 2026-11-14 the native Rust library suite passed 224 tests with six ignored;
the frontend suite passed 102 tests. `npm audit --omit=dev --audit-level=high`
reported no vulnerabilities. The independent Git consumer built from its pinned
client revision with network disabled after vendoring and passed 20 tests. Its
non-root, read-only Linux probe also passed real Model Host discovery, completion,
streaming and token-limit checks. Studio's MCP coding fixture passed against the
same running 7B model.

The normal `host-shared-client` script initially could not query the older
Model Host validation checkout because its staging reservation had changed.
The checkout's local `deploy/product.json` was updated from staging port 20680
to the current reservation 21680; this is an uncommitted adjustment in the
detached validation checkout and does not move or restart its running worktree.
Afterward native worktree status and the standard `host-shared-client` command
passed against the live 7B model. Studio's six native-host synchronization
unit tests passed. The Model Host main checkout and deployed services were not
changed. The Studio branch app remained healthy at `127.0.0.1:55085`.
An additional native migration test upgraded a pre-053 database containing a
legacy channel binding, confirmed it remains unscoped, rejected an invalid
product reference, and verified product deletion clears the reference.

## Managed local model installation

- Local Whisper providers support transcription, not agent text completion.
  Browser model cards now select them for transcription without replacing the
  browser's chat model, and they are excluded from the browser agent selector.
  The shared binding repository rejects local Whisper assignments from browser,
  desktop or MCP without removing existing bindings. New browser-created local
  models use the same speech capability tags as desktop. Native Rust passed
  222 tests with six ignored; 23 remote UI and 31 isolated workflow cases
  passed, including actual local Whisper transcription with synthetic audio and
  MCP rejection preserving the previous binding. Remote provider capability
  labels do not prove the selected endpoint or model supports a task.
- Migration 052 closes indirect paths around that guard: a bound text model
  cannot be moved to a local Whisper provider, and a provider with bound agent
  models cannot be changed to local runtime. Direct binding inserts and model
  changes are guarded too. An upgrade test preserved an existing invalid legacy
  binding and allowed it to be repaired; it is not repaired automatically.
  Native Rust passed 223 tests with six ignored, and all 31 isolated workflow
  cases passed, including browser and MCP rejection and real local transcription.
  The backed-up branch database upgraded to migration 52 with integrity and
  foreign-key checks passing; nine Model Host bindings remained, and real MCP
  coding and token-limit checks passed.
- The desktop agent selector now marks local Whisper models as transcription
  only and disables their selection; it also disables binding while provider
  data is unavailable. Six mocked desktop browser cases, 102 frontend unit
  tests and the frontend build passed. The real native window remains untested.

- Branch runtime routing checkpoint: all nine seeded agents were bound to
  `deepseek-coder` on the container-local LM Studio endpoint, which failed its
  connectivity check. After confirming these were untouched default bindings,
  all nine were changed to `qwen25-coder-7b-q4` on the configured native Model
  Host and read back through MCP. A disposable workflow using the same model
  for all stages extended an existing module, passed syntax and independently
  executed behavior checks, and delivered to a disposable Git remote. This is
  evidence for that fixture, not a general quality guarantee. These branch-only
  bindings are persistent runtime data, not established by a Git commit or
  applied to other environments. Reconfigure individual agents if different
  provider models are desired.

- Native Model Host setup now only accepts an installed model advertised for
  text, explicitly restores the standard completion profile, and checks the
  existing provider's host, port and URL shape before updating it. Fixed setup
  errors are actionable without echoing credentials. Four helper tests passed;
  the helper refreshed the real 7B host provider and subsequent MCP coding,
  token-limit handling and browser streaming checks passed. The helper does not
  assign agent bindings or start automatically after a host restart.
- Native host discovery now rejects HTTP redirects instead of forwarding its
  bearer token to the redirect destination. A two-server fixture verified the
  redirect target received no request; five helper tests passed. The updated
  helper then refreshed the real 7B provider, and its MCP coding and token-limit
  checks passed. The stable native staging host advertises speech, transcription,
  image and small text fixtures, but not the validated 7B coding model; the
  current coding provider uses the dedicated native worktree and its dynamic port.
- The optional host watcher now updates a changed port without rotating an
  unchanged token; a changed token still rotates the credential. Six helper
  tests cover retry, redirection and both change types. A real host refresh
  preserved the Studio credential revision and the MCP coding fixture passed.
  The watcher remains opt-in and does not survive a machine restart by itself.

- Desktop and MCP now share the same managed installer. It rejects paths in
  model filenames, refuses symlink destinations and symlink model directories,
  bounds downloads to 8 GiB and one hour, and publishes a nonempty file only
  after the download finishes. Failed downloads are removed; an existing
  nonempty regular file is reused. Download URLs can still access endpoints
  reachable from the server and follow redirects. Checksums were not checked at
  that checkpoint; the later preset checksum change is described below.
  Installations refer to the server's filesystem.
  Native Rust passed 222 tests with six ignored, including interrupted download
  and MCP path checks. The rebuilt container passed 29 isolated workflow cases,
  including MCP install, rejection and idempotent reuse with a fixture server.
- Browser model setup now registers an existing server-side Whisper file using
  the same Rust operation as desktop and MCP. It rejects directories and makes
  the container path requirement explicit. Native Rust passed 222 tests with
  six ignored, and 30 isolated workflow cases passed, including browser
  authentication, registration, invalid path, secret-reference omission and
  repeat registration. This does not upload a local browser file.
- The browser also offers the three desktop Whisper presets through a fixed
  server-side allowlist and the shared installer. The isolated suite passed
  31 workflow cases, including authentication, invalid preset rejection and
  repeated installation using a pre-existing synthetic file. Actual preset
  downloads were not exercised in this test; the shared installer separately
  passed success and interrupted-download fixture tests. Browser file upload
  remained open at that checkpoint.
- Desktop and browser presets now pin Hugging Face revision
  `5359861c739e955e79d9a303bcbc70fb988958b1` and the upstream LFS SHA-256 for
  each file. The shared installer verifies downloaded and existing preset files,
  reports mismatches without deleting existing files, and publishes new files
  only after verification. MCP custom installs may supply `expected_sha256`;
  custom installs without it and manually registered files are not verified.
  Native Rust passed 222 tests with six ignored, and five mocked desktop
  browser tests passed. Two 31-case isolated workflow runs passed: one rejected
  a corrupt existing file, while the other downloaded the real Tiny English
  preset and verified reuse. Source metadata was checked against the
  [upstream model repository](https://huggingface.co/ggerganov/whisper.cpp/tree/5359861c739e955e79d9a303bcbc70fb988958b1).
  The test covers that preset, not transcription quality or all three downloads.
- The SHA-256-verified Tiny English preset also transcribed a synthetic Piper
  sentence through Studio's native local Whisper fallback. Repeat with
  `bash scripts/test local-whisper-preset /path/to/ggml-tiny.en.bin`; the check
  verifies the preset hash, generates audio through the configured native
  staging Model Host, and runs the ignored native Whisper integration test.
  An invalid model was rejected before inference. This checks synthetic English
  audio, not physical capture or broad transcription accuracy.
- The same check with `--container` copies the verified preset and generated
  WAV into disposable fixture containers. All 31 isolated workflow cases passed,
  including preset registration and real local Whisper transcription through
  the browser Voice screen with synthetic media, the authenticated browser API,
  and MCP. This exercises Linux CPU inference and synthetic audio; it does not
  establish physical microphone behavior.

## Product Book export data

- Browser/MCP EPUB and PDF, and native EPUB, now support embedded PNG and JPEG
  data images. Images are decoded with strict count, dimension and byte limits;
  EPUB assets are deduplicated. The real browser/MCP fixture covered both image
  types and a duplicate, passed EPUBCheck 5.4.0, and produced a PDF containing
  both image types. Repository paths, remote image URLs, animated PNG and other
  image formats remain unsupported and fail explicitly for EPUB/PDF.
  RustSec reported no advisory for the added image decoder; the existing RSA
  advisory and other warnings remain, and the crates.io index refresh failed.
  Native and Linux Rust suites each passed 214 tests with six ignored, and the
  isolated browser/MCP suite passed 23 tests. EPUBCheck reported no findings;
  the generated PDF was inspected for both embedded image types. Native desktop
  UI and actual EPUB reader compatibility have not been validated for images.
- Worktree PDF rendering now runs in a separate network-disabled, read-only,
  non-root container with no app data, repositories or API tokens; the only
  shared resource is a private Unix socket. Its own Chromium sandbox remains
  disabled due to the Mac Docker namespace restriction. The isolated suite
  verifies the container settings and that a stopped renderer fails closed;
  staging and production sidecar support remain unverified.
  Native and Linux suites each passed 212 tests with six ignored, and isolated
  browser/MCP, workflow and CI suites passed 23, 23 and one case respectively.
  Two worktree environments were run concurrently with distinct
  ports, credentials, database volumes and PDF socket volumes. A product created
  only in the second was absent from the first, and its PDF export succeeded;
  destroying the second environment left the first healthy.
- Browser and MCP Product Book exports now include PDF through a bounded
  Chromium worker. The isolated browser suite downloaded PDFs in all three trim
  sizes and invoked MCP PDF export. Captured PDFs had the expected dimensions,
  tags and searchable, product-scoped text; an A5 chapter was visually checked.
  Native real-browser tests verified external requests and scripts are blocked.
  At that checkpoint PDF and EPUB rejected books containing images. The worktree's Chromium
  sandbox is disabled because this Mac's container runtime rejects its required
  namespace operation; the image defaults to sandboxing. The legacy desktop PDF
  writer is not yet unified with this worker. These are release limitations.
  The native and Linux Rust suites each passed 211 tests, with six ignored;
  two real Chromium PDF tests passed separately, as did the 23-case remote suite.
- The authenticated browser and `aruvi_catalog.export_product_book` can now
  produce Docs HTML, Book HTML and EPUB from the shared backend. MCP returns
  base64 bytes; browser responses are attachments. The real browser download
  and MCP tests checked product isolation and missing authentication, and a
  captured EPUB passed EPUBCheck 5.4.0. The backend also rendered a 2,102-item
  HTML book. At that checkpoint image packaging and browser/MCP PDF export
  remained open. Native and Linux suites
  each passed 210 tests with four ignored, and the remote suite passed 23.
- Desktop Product Book exports now invoke the shared Rust backend renderer
  before using the existing native HTML, PDF and EPUB file writers. A Tauri mock
  IPC test exercises the actual command and database with camel-case frontend
  arguments; desktop UI tests cover all formats, selected PDF trim dimensions
  and rendering failures. This does not establish actual window, file reveal,
  or reader behavior. The shared renderer and browser/MCP artifact gaps remain
  tracked in `docs/product-book-migration.md`. Native and Linux Rust suites
  each passed 209 tests with four ignored; 94 frontend unit tests, 11 focused
  desktop UI cases and the renderer parity harness passed. The captured EPUB
  fixture also passed EPUBCheck 5.4.0, and the isolated remote suite passed
  23 cases against the rebuilt branch image.
- The Rust backend can render Docs or Book HTML from a consistent product
  snapshot using the existing renderer in an isolated, resource-limited embedded
  JavaScript engine; MCP exposes `aruvi_catalog.render_product_book`. A
  501-item fixture compares desktop and backend output for Docs, web Book, EPUB
  and print modes, excluding generation timestamps. This is shared rendering,
  not completed web/desktop/MCP export parity; see the Product Book checklist.
  RustSec reported no advisory for the added QuickJS bindings; the previously
  documented RSA advisory and other warnings remain. The scanner fetched its
  advisory database but could not refresh the crates.io index.
  Native and Linux Rust suites each passed 208 tests (four ignored); the
  501-item renderer parity harness and all 94 frontend tests passed. The
  isolated container suite passed 23 tests, including authenticated MCP
  rendering, all trim presets, isolation, and invalid argument handling.
- A 501-item book generated by the desktop renderer and packaged by the Rust
  EPUB service passes EPUBCheck 5.4.0 with no findings. This caught and fixed
  broken archive links for repository-relative references. The repeatable
  `scripts/test-product-book-epub` harness exercises the renderer, packager and
  validator; image packaging and actual reader compatibility remain open.
- Desktop EPUB packaging now uses a shared Rust archive service instead of a
  system `zip` process and temporary directory. A real archive structure test
  checks its mimetype, contents, nested navigation and escaped metadata. The
  service packages already-rendered XHTML; complete renderer and reader checks
  remain open. The 2026-11-13 RustSec scan of the updated lockfile reports the
  existing RSA advisory and 15 warnings, with no ZIP advisory; its crates.io
  index refresh failed, although the advisory database was fetched.
  With the patched ZIP dependency, both native and Linux Rust suites passed
  207 tests, with two live tests ignored in each suite. The isolated remote
  UI and MCP suite passed 23 tests against the rebuilt image.
- Desktop exports now read the product, hierarchy, product-scoped references and
  all work items through one SQLite snapshot. The same source is exposed as the
  authenticated MCP catalog action `get_product_book_source`. A concurrent-write
  database test covers snapshot consistency and reference isolation. This does
  not yet provide browser or MCP Product Book artifact exports; see
  `docs/product-book-migration.md` for the remaining renderer and download work.
  Validation: native and Linux Rust suites each passed 206 tests (two ignored),
  the mocked desktop suite passed 10 tests, and the isolated remote suite passed
  23 tests, including MCP authentication and cross-product reference isolation.
- The desktop Product Book previously passed an empty work-item array to its
  view and exports. A product-scoped Rust query now returns all work items,
  including child tasks, and is available through desktop and MCP. The view
  loads delivery items on request and indicates when they are not loaded;
  exports fetch them automatically and report read failures rather than
  producing an incomplete file. A 2,102-item database fixture and mocked
  desktop HTML/EPUB/PDF request checks cover the source data and product scope.
  Very large products can consume substantial memory when explicitly loaded or
  exported, and the separately loaded product tree, references and work items
  do not form one consistent snapshot. The browser/MCP Product Book renderer
  and artifact exports remain open; see [the migration plan](product-book-migration.md).

## Anthropic stream validation

- The shared client rejects malformed Anthropic event envelopes and non-object
  message/delta payloads after partial text, and validates an explicit stop
  reason in a message-start payload. Unknown named event types remain ignored,
  consistent with Anthropic's streaming guidance. The macOS client suite passed
  43 tests; the Linux Studio suite passed 204 with two live tests ignored. All
  23 isolated workflow cases passed, including a simulated Claude stream that
  fails after emitting text. The independent consumer now pins
  `d46befd707d8fc1defd156bdef251e5ea9ce3157` and passed 16 offline tests,
  including the malformed Anthropic stream; its separate local Model Host probe
  also passed. Live Anthropic validation remains open.

## OpenAI-compatible stream validation

- The shared client rejects malformed choice containers, message/delta objects
  and content types rather than silently discarding malformed stream data after
  earlier text. Missing optional fields and null intermediate content remain
  supported. The standalone macOS client passed 42 tests, including buffered
  and incremental malformed-stream cases; the Linux Studio suite passed 204
  tests with two live tests ignored. All 23 isolated workflow cases passed,
  including a browser stream that records an error after partial output. The
  real 7B Model Host browser and MCP Copilot fixture also passed. The public
  independent consumer now pins `abd7eb31a544b599e2ebe10f84a98d5311508b0d`;
  its 15 offline tests include malformed buffered and streaming responses, and
  its separate real-host probe passed discovery, completion, streaming, JSON
  mode and token-limit handling.

## Browser workflow automation settings

- The browser Routing screen now exposes desktop's auto-start, plan approval,
  and test-review approval settings. Reads preserve the backend's existing true
  defaults and boolean parsing; a save compares the raw value so a concurrent
  desktop or MCP change returns a conflict. The mobile API permits only these
  three settings. All 23 remote UI cases passed, including authorization,
  allowlist, unchanged neighboring settings and an MCP-versus-browser conflict;
  all 23 isolated workflow cases passed. macOS and Linux Rust suites each passed
  204 tests with two live tests ignored.

## Real browser voice revalidation

- Current-branch macOS ARM64 desktop and server debug binaries built with the
  locked dependencies; the native window remains untested because the console
  was locked. `scripts/test native-model-host BINARY HOST_WORKTREE --model ID`
  starts an isolated native server with a temporary database and private
  credential file, confirms the listener belongs to the started process, and
  checks discovery and coding completion through MCP. An initial shorter prompt
  produced one unclassified completion failure; after increasing its token
  budget and making the output instruction explicit, two separate runs passed.
  With `--speech-host HOST_CHECKOUT --speech-environment staging`, the same
  native fixture also generated Piper audio and transcribed it with Whisper on
  the deployed native host. The audio was synthetic English. This is not a
  model-quality, physical-device or native-window validation.

- On the current branch after the provider-profile migration, real Model Host
  `piper-ljspeech` generation and `whisper-tiny-metal` transcription passed as
  an MCP round trip. A separate browser check recorded synthetic Piper audio at
  16 kHz and transcribed it with the real host. This does not verify a physical
  microphone, audible playback or model quality for other languages.

- Manual desktop chat and planner recording now stop after 30 seconds or
  the corresponding sample count, even if timers are delayed. The captured
  audio follows the same transcription flow as a manual stop, and the UI shows
  the limit. Shared capture tests verify a bounded 48 kHz input produces a
  30-second 16 kHz WAV. All 102 frontend tests passed; four desktop-style
  browser cases covered manual and automatic stops, single transcription and
  track cleanup in chat and planner. These use mocked audio and Tauri; real
  native-window and physical microphone behavior remains unverified.

- Desktop PCM capture now releases microphone tracks if context setup or
  audio-node connection fails. Manual stop, silence and timeout share one
  finalization result; automatic close failures reject Voice Chat completion
  instead of leaving it pending. Planner displays voice errors in its composer.
  Five mocked audio lifecycle tests, 99 frontend tests, a desktop-style browser
  error/cleanup test, frontend build, and 23 isolated browser/MCP cases passed.
  The browser test uses a mocked Tauri bridge and microphone; real native-window
  behavior and physical hardware remain unverified. Manual desktop recording
  was uncapped at that earlier checkpoint; the later limit is described above.

- Browser recording now requests a 16 kHz AudioContext so a 30-second
  recording remains within the existing 600,000-sample cap. If the browser
  cannot create that rate, it uses its default and displays the actual shorter
  duration (12.5 seconds at 48 kHz). The isolated workflow suite passed 25
  cases, including automatic stopping, 48 kHz WAV contents, rate fallback,
  bounded payload size and track cleanup. A real headless Chrome capture used
  16 kHz synthetic Piper audio and Model Host Whisper transcribed it. Physical
  microphones, other browsers and speech recognition quality remain unverified.

- After the dependency update, the running branch passed real Model Host Piper
  speech generation in Chrome and a Piper-to-Whisper transcription round trip
  through MCP. A new `bash scripts/test host-voice-browser` check also drives
  browser recording using a synthetic Piper WAV as Chrome's fake microphone and
  verifies `whisper-tiny-metal` returns the expected `fox` and `dog` anchors.
  It uses a temporary audio file and cleans it up. These are synthetic English
  fixtures; physical microphone capture, audible playback, other languages and
  recognition quality remain unverified.

## Dependency advisory update

- Rechecked on 2026-11-14 against RustSec commit
  `4ef2df8e806a65e2f1ecc14f56f51249062b23d6`: the independent consumer
  lockfile had no vulnerabilities or warnings. Studio still reports
  RUSTSEC-2023-0071 for `rsa` 0.9.10, 13 unmaintained warnings, and the
  unsound warnings RUSTSEC-2024-0429 (`glib` 0.18.5) and RUSTSEC-2026-0097
  (`rand` 0.7.3). `cargo tree --locked --target all -i rsa` found no selected
  path under the current feature configuration. This does not rule out other
  feature combinations; the local SQLx patch is outside the scanner's source
  review. Full `npm audit` reported zero vulnerabilities. These findings
  remain release review items rather than a claim of complete safety.

- On 2026-11-14, cargo-audit 0.23.0 refreshed RustSec to commit
  `4ef2df8e806a65e2f1ecc14f56f51249062b23d6` (database update timestamp
  2026-11-13) and scanned the current lockfiles. The independent consumer had
  no vulnerabilities or warnings. Studio reported RUSTSEC-2023-0071 (`rsa`),
  13 unmaintained warnings and two unsound warnings: RUSTSEC-2024-0429 (`glib`)
  and RUSTSEC-2026-0097 (`rand` 0.7.3). `cargo tree --locked --target all -i
  rsa` found no selected path for the current features; target/feature changes
  can change that. The old `rand` is in Tauri's build dependency chain, and
  Linux ARM64 selects `glib` through GTK/Tauri. These are not proof of either
  exploitability or safety. The scanner does not audit our locally patched SQLx
  source. A fresh `npm audit` reported zero advisories. Review these findings
  and the patch provenance before release.

- On macOS ARM64, revision `0275579` passed 204 Studio Rust library tests with
  two live tests ignored, and the independently Git-pinned consumer passed 14
  tests. Both native Studio desktop and server debug binaries built with the
  locked dependencies and were identified as ARM64 Mach-O executables. The
  toolchain, build target and test data were isolated in temporary directories.
  The native desktop window was not launched or interactively tested, and the
  binaries are debug builds rather than release artifacts.
- Updated Studio's lockfile to `anyhow` 1.0.103, `event-listener` 5.4.2,
  `rustix` 1.1.6 and `rand` 0.8.6, addressing four previously reported
  unsoundness warnings. The locked update also changes some Windows transitive
  bindings; Windows builds were not rerun in this environment.
- A fresh `cargo-audit` 0.23.0 scan of the final lockfile reported one RSA
  vulnerability, 13 unmaintained warnings and two unsound warnings: `glib`
  0.18.5 and `rand` 0.7.3. `cargo tree --locked --target all` showed the old
  `rand` in Tauri's build-dependency chain and `glib` in GTK/Tauri; the pinned
  RSA has no selected path for the current feature set across targets. Different
  feature combinations may differ. The scanner does not audit the locally
  patched SQLx source. `npm audit` reported no advisories.
- Linux Rust passed 204 tests with two live tests ignored; the rebuilt image
  passed 22 remote UI cases, 23 workflow cases and a real 7B Model Host browser
  and MCP Copilot fixture. These results do not prove exploitability or its
  absence, and the remaining advisories require review before release.

## OpenAI-compatible completion parameters

- The shared client can explicitly select `max_completion_tokens` instead of
  `max_tokens`, and independently omit `temperature`, for ordinary, JSON and
  streamed completions. Existing defaults remain unchanged for Model Host and
  DeepSeek. A simulated HTTP server verifies the fields for all three paths.
  The [OpenAI reference](https://developers.openai.com/api/reference/resources/chat/subresources/completions/methods/create)
  says `max_tokens` is incompatible with o-series models; the
  [DeepSeek reference](https://api-docs.deepseek.com/api/create-chat-completion/)
  specifies `max_tokens`. Model-specific support for JSON, streaming and other
  parameters remains the endpoint's responsibility. Studio stores a per-provider
  completion profile: `standard` preserves existing requests and
  `openai_reasoning` selects `max_completion_tokens` and omits temperature.
  The desktop and browser forms expose the profile as a provider type, and MCP
  `aruvi_models` create/update actions accept `completion_profile` with either
  value. The reasoning profile requires an OpenAI-compatible provider and
  protocol. Migration 051 defaults existing providers to `standard`; a migration
  test checks existing providers, models, bindings, credentials and foreign
  keys. An isolated simulated endpoint checks ordinary and streamed browser
  calls and MCP completion requests. No live OpenAI call was run.
  The client passed 46 tests; Studio passed 219 native tests with six ignored
  and 27 isolated workflow cases. Real Model Host coding and token-limit
  handling passed through MCP using the unchanged default request shape.
- Provider profile integration checkpoint: the client passed 46 tests; Studio
  passed 220 native tests with six ignored; frontend passed 102 tests, isolated
  browser UI passed 23 cases, and isolated workflows passed 28 cases including
  profile creation, edits, conflict handling and simulated reasoning completions.
  The branch database upgraded to migration 51 with integrity and foreign-key
  checks passing; all three existing providers retained the standard profile.
  The real Model Host coding and token-limit MCP fixture passed again after the
  branch deployment. The OpenAI reasoning endpoint was simulated, not called live.
- Desktop provider profile checkpoint: a real Tauri mock-runtime IPC test now
  exercises camel-case create/update arguments, persisted profile reads, legacy
  defaults and rejection of incompatible protocol changes. Four Chrome tests
  of the desktop provider page passed with a mocked Tauri bridge, including
  creating the reasoning profile and restoring it when editing. These tests do
  not exercise a native window or a live OpenAI endpoint.

## Structured provider HTTP errors

- The Anthropic adapter marks its API-key header sensitive, preventing it from
  appearing in request debug formatting. Invalid HTTP header values are rejected
  at client construction without echoing the key. The standalone client passed
  47 tests, including redaction and authenticated requests; the Studio simulated
  Anthropic MCP and browser integration test also passed. The rebuilt branch
  passed all 28 isolated workflow cases, including simulated Anthropic streaming,
  and the real Model Host coding/token-limit MCP fixture. This does not guarantee
  redaction by external proxies or provider services; live Anthropic was not used.

- Reqwest transport errors now omit request URLs, protecting proxy paths and
  discovery cursors from those error messages while retaining the error category.
  The configured provider URL is still stored and displayed by Studio and may
  appear in its telemetry; this change does not protect secrets placed there.
  A regression test first reproduced the leak, then passed for text, streaming,
  discovery, health and voice operations across both transports. An isolated
  MCP fixture also verifies error text. The client passed 45 tests, Studio
  passed 217 native tests with six ignored, and all 26 isolated workflow cases
  passed. Real `qwen25-coder-7b-q4` coding and token-limit behavior passed via
  MCP on the rebuilt branch. Live third-party services remain unverified.

- Non-success provider HTTP responses now expose a numeric status via
  `ClientError::Http` and `http_status()` for completion, streaming, discovery,
  transcription and speech. Existing error text is retained; provider error
  bodies are not stored. Health checks still return a boolean, and the existing
  unsupported-transcription special case remains unchanged. Other failures may
  have no status; callers must not assume a status alone makes retries safe.
  This adds an enum variant, so exhaustive consumer matches must be updated.
  The independently recommended Git pin was subsequently advanced to this
  change and tested as documented in the independent consumer checkpoint.
  The shared client passed 44 native tests including simulated 429 responses
  across both provider protocols and the supported operations; Studio passed
  214 native Rust tests with six ignored, and 23 isolated browser/MCP cases
  passed. The branch Docker deployment rebuilt
  and both its app and isolated PDF service passed health checks.

## Repeated coding edits

Two fresh 7B `extend-module` workflow attempts reached planning and coding but
failed the syntax gate before delivery. In the captured second trace the model
repeated the same successful line-range replacement three times, duplicating code.
The coding tool loop now rejects an identical successful replacement until the
file is reread or another edit changes it, and gives the model an actionable
observation. A simulated tool-loop regression verifies the repeated call is not
applied; the check does not detect all semantically duplicate edits or guarantee
model correctness. Line-range replacement now treats a terminal newline as a
line terminator instead of adding a blank line; focused start/middle/end and
coding-loop tests passed. Mixed line-ending preservation remains unverified.
After rebuilding, a fresh 7B `extend-module` run passed its syntax
and isolated behavioral checks and delivered to the disposable Git remote. The
model did not repeat its edit in that run, so the guard itself was exercised by
the simulated regression, not the successful live run. The two preceding failures
remain evidence of nondeterministic coding reliability.
A subsequent 7B run after the newline fix passed the syntax and behavioral gates
and delivered, but the generated replacement duplicated an existing `sumEven`
function declaration. The gates did not detect that code-quality defect, so this
is not evidence of clean code or general coding reliability. The full native Rust
suite passed 236 tests with six ignored on 2026-11-14.
The disposable evaluator now checks for repeated named `sumEven` and `clamp`
function declarations before approving delivery. Its negative control supplied
behaviorally correct code with a duplicate and verified rejection with the Git
remote unchanged. This is a fixture-specific textual check, not a general parser,
product-level quality gate, or proof against duplicate code in other forms.
The coding tool now rejects a range replacement that exactly repeats a
substantial immediately adjacent line, with feedback to adjust the range or set
`allow_adjacent_duplicate=true` when intentional. A simulated coding-loop test
covers both rejection and override. This is a heuristic: it can require an explicit
override for legitimate duplication and cannot detect semantic duplicates or
nonadjacent context. It is not a general quality gate.
In a subsequent real 7B run, syntax passed but the independent behavioral
check rejected the generated module because it omitted the `sumEven` export;
the run stopped before delivery. Its trace included malformed tool-call envelopes.
The live run did not demonstrate the adjacent-overlap guard, and broader coding
reliability and malformed-output recovery remain open.
The coding-loop parser still refuses malformed flat tool calls, but for an
unambiguous allowed call it now provides a bounded corrected envelope as a
suggestion; only a later model response can trigger an action. Multiple actions,
including mixed flat and valid envelopes, are rejected. Parser and simulated
coding-loop tests confirm the malformed call itself is not executed. This does
not guarantee that a model follows the correction.
A subsequent real 7B `extend-module` run passed syntax, behavior and the
fixture-specific duplicate check and delivered to its disposable remote. The
model did not emit a malformed envelope in that run, so recovery remains
verified by deterministic tests only.

## Independent client revalidation

- The independent Git consumer now pins
  `5d49cfd5bd0cf55294cccdabba81f9121be9051e`, including the Anthropic
  credential-header fix. All 20 consumer tests passed offline on macOS and in
  a network-disabled Linux build after vendoring. A separate non-root,
  read-only container used that pinned client against the real 7B Model Host
  and passed discovery, completion, streaming and token-limit handling. The
  Anthropic credential behavior was simulated, not tested against live Claude.

- The independent consumer pins `0496499073bcd0a6771a485a02b326ab05fcad27`
  and passed 19 network-disabled vendored tests, including explicit completion
  request fields. A separate live Model Host probe passed discovery, text,
  streaming, JSON-object mode and token-limit handling using the default mode.
  The new OpenAI request mode was tested against a simulated server only.

- At the previous checkpoint the independent consumer pinned `bc8bfaa1df483a8eae380c34931c1b8d0966f5b8`
  and passed 18 vendored, network-disabled tests, including the URL-redaction
  regression. A separate live Model Host check passed discovery, completion,
  streaming, JSON-object mode and token-limit handling with
  `qwen25-coder-7b-q4`. This does not validate live third-party providers.

- At the earlier checkpoint the independent consumer pinned `89a63f60ac41ca78d304d6a517bf394a79f3d146`.
  Its clean vendored, network-disabled test passed all 17 cases, including a
  simulated 401 that checks numeric status and response-body privacy. A separate
  live Model Host probe passed discovery, ordinary and streamed completion,
  JSON mode and token-limit handling on `qwen25-coder-7b-q4`. This does not
  validate live third-party services.

- At the previous checkpoint, the independent consumer and documented dependency
  pinned public commit `8a0b3fa422ee77d66f4d04519826854e47b112cf`, incorporating the later
  malformed-response validation fixes. Its clean container vendored the
  locked dependency and passed all 16 tests with networking disabled during
  the test build. A separate container tested the pinned client against the
  running native `qwen25-coder-7b-q4`: discovery, completion, streaming,
  JSON-object mode and token-limit handling passed. This validates one local
  model and does not establish live third-party provider compatibility.

- The public Git-pinned consumer at `ecad3179607859044ffeca6de2139f70e0cb9236`
  was tested at that checkpoint. Its clean vendored, network-disabled build
  passed 14 tests. Its
  separate container then used the native `qwen25-coder-7b-q4` Model Host for
  discovery, text completion, streamed completion, JSON-object mode and a
  token-limit error. The live probe now checks the requested answer and verifies
  that concatenated stream callbacks equal the final response. This is one local
  model and does not validate live third-party providers or general quality.

## Browser model discovery

- Authenticated MCP `aruvi_models.get_provider_transport_capabilities` and the
  browser provider card expose the shared client's text, streaming, discovery,
  transcription, speech and JSON-object transport flags. These describe the
  client adapter, not the actual endpoint or a particular model, and they do not
  contact the provider. Creating the selected transport still requires its normal
  configuration and credentials; disabled providers are rejected.
  The Linux Rust suite passed 204 tests with two live tests ignored. The 22
  remote UI cases passed with synthetic OpenAI-compatible and Anthropic
  configurations, comparing the MCP and browser response and checking that
  unauthenticated access is rejected. These are adapter checks, not live provider
  capability discovery.

- Model discovery now invalidates in-flight requests when the provider changes
  or configuration reloads. Only the current request may populate results,
  report an error or re-enable controls. All 22 isolated remote UI cases passed,
  including a deliberately delayed response across an A → B → A selection and a
  subsequent discovery against the simulated OpenAI-compatible provider. This
  tests browser request coordination, not every provider's discovery behavior.

## Browser work-item parity

- The browser work-item editor now covers the desktop editor's status field.
  When a client supplies status, the update compares both its original status
  and the other editable fields in one SQL statement; older clients that omit
  status retain it unchanged. Changing a status does not execute or approve a
  workflow. The 22 remote UI cases passed, including invalid status, concurrent
  MCP status changes, retained unsaved edits and older-client compatibility; the
  Linux Rust suite passed 204 tests with two live tests ignored.

## Browser file-aware Copilot

- Browser file Copilot can optionally stream questions and patch proposals,
  with a stop control. The streaming route shares file hash, context, provider
  and history validation with buffered requests and records the `mobile_ide`
  Activity source. Only completed streams enter conversation history or become
  reviewable proposals. The 22 remote UI cases passed, covering authentication,
  stale hashes, invalid history, successful streaming, failure, cancellation,
  and streamed patch review. A headless browser streamed and applied a simple
  proposal from real `qwen25-coder-7b-q4`; the Linux Rust suite passed 204 tests
  with two live tests ignored. MCP file Copilot remains buffered. The branch
  container was healthy on port 55030 after this validation.

- A disposable real Model Host test now asks `qwen25-coder-7b-q4` for a
  one-line JavaScript change through both the browser API and MCP, previews and
  applies each proposal through its corresponding API, and checks the result. A
  headless Chrome run also generates, reviews and applies that change in the UI.
  With `ARUVI_TEST_MULTI_FILE_PROPOSAL=1`, a real model generated an existing-file
  edit and a new text file, and both were previewed and applied through MCP.
  The first prompt produced an invalid array-shaped patch with incorrect hunk
  counts; an explicit JSON string example and hunk-count guidance fixed this
  fixture. These checks cover simple synthetic changes with one model and do not
  establish general model reliability. Repeat via `bash scripts/test
  host-file-copilot` with the validation host running; the browser test requires
  Playwright and Chrome on the Mac.

- Browser Copilot can request and review multi-file patch proposals, preview each
  patch against the repository, and apply the reviewed patches sequentially.
  MCP `run_file_copilot` supports `patch_mode`; callers can preview and use
  `apply_reviewed_repository_patch` with the reviewed hash and existence flag.
  File existence and hash are checked before each write. Application is not an
  atomic multi-file transaction and can race external filesystem writers; the
  browser reports how many files were applied if a later patch fails. Review
  validates the active file's original hash, while other files are based on
  their contents at preview time. Model output remains untrusted. The 22 remote UI cases passed with a simulated provider,
  covering review without writes, stale files, existence conflicts, partial and
  successful application, new-file creation and MCP generation; the Linux Rust
  suite passed 204 tests with two live tests ignored. That checkpoint used a
  simulated provider; see the real-model test above.

- Patch previews are shared by the authenticated browser API and MCP
  `preview_repository_patch`: they validate the target and patch without writing
  and return the existing-file flag, original and resulting hashes, and resulting
  text. Existing and resulting files are limited to 2 MiB. The preview is not a
  transaction: external changes may race a later write, and a hash alone cannot
  distinguish a missing file from an existing empty file; the reviewed apply
  action also requires the existence flag.
- The Linux Rust suite passed 204 tests with two live tests ignored; all 22
  isolated remote UI cases passed, including matching browser and MCP previews
  of an existing file and an MCP preview of a new file with no writes. The
  rebuilt worktree container is healthy on port 55020.

- The shared repository patch parser now validates both hunk ranges and line
  counts, rejects out-of-bounds or overlapping edits, preserves uniform CRLF and
  trailing spaces, and handles explicit no-final-newline markers. The existing
  SHA-256 precondition still applies; this does not make multi-file patching
  atomic or protect against non-cooperating external filesystem changes.
  At this earlier checkpoint, browser patch proposals remained open.
- The Linux Rust suite passed 203 tests with two live tests ignored, including
  malformed-count and position rejection, multiple hunks, newline handling,
  CRLF preservation and verification that rejected edits leave files unchanged.
  All 22 isolated remote UI cases passed, including an authenticated MCP test
  that rejects a malformed patch without changing the file and applies a valid
  insertion. The rebuilt worktree container is healthy on port 55019.

- Browser and MCP file Copilot now accept follow-ups with at most ten
  user/assistant pairs and 24,000 history characters. The browser keeps history
  only in the current page for the same saved file and provider/model, resets it
  after a save or explicit reset, and excludes failed turns. MCP callers supply
  and scope their own history. The server rejects invalid role ordering and
  oversized history before model access. At that checkpoint it was non-streaming.
- The 22 remote UI, 23 workflow and one simulated CI cases passed; the Linux Rust
  suite passed 198 tests with two live tests ignored. Browser checks cover model
  changes, reset, failed turns and oversized transcript handling. A disposable
  real `qwen25-coder-7b-q4` fixture passed web and MCP follow-ups. Other models
  and live third-party providers remain unverified.

- The workspace browser can ask questions about the selected
  saved file using an explicitly selected provider and model. The server confines
  the read to the registered repository, checks the saved file's SHA-256 against
  the opened version, and sends the question, relative path and at most 12,000
  file characters as untrusted context. Unsaved edits disable the action. The
  request and response are recorded in Activity; users must review the selected
  file and provider before sending. Prompt-injection resistance is not guaranteed.
- The 22 remote UI cases cover authenticated use, a changed-file conflict, path
  confinement, exclusion of an absolute path, context truncation, and telemetry;
  the simulated CI case and 23 workflow cases passed. The Linux Rust suite passed
  198 tests with two live tests ignored. A disposable real Model Host fixture
  identified a function using `qwen25-coder-7b-q4` through the new API. This is
  not a general model-quality or live third-party-provider guarantee.
- MCP `aruvi_models` action `run_file_copilot` uses the same file and model service
  with a distinct Activity source. Authenticated browser and MCP tests cover
  matching hashes, stale-file rejection and telemetry; a disposable real 7B
  Model Host fixture passed both interfaces. The 22 remote and 23 workflow cases
  passed, and the Linux Rust suite passed 198 tests with two live tests ignored.
  This was not full desktop IDE parity at that checkpoint.

## Browser planner node review

- The clean hosted ARM64 build and both hosted test runs for runtime revision
  `4afc0ee6ed97904446c69602118aea0b909d40d6` passed. Its archive checksum and
  revision matched. The extracted server binary was layered onto the previous
  unchanged worktree runtime, producing derived image
  `sha256:f8326af7a230b73d81de96d8779cae7694a13b2490ac160a8d0205edbca8f972`,
  not the complete hosted image. Disposable Linux tests passed 43 browser cases
  (one skipped), including HTTP/MCP scope matching, 53 workflow cases and the
  PDF outage check. After a checked SQLite backup, the worktree deployment
  passed product, authorization, PDF and persistence acceptance across restart,
  MCP-origin checks, a deployed scoped-match request and real 7B coding and
  general-Copilot MCP requests. The prior image was retained. To make space,
  two superseded downloaded archives (`1e5d3e5` and `c889053`) were removed;
  their candidate images and the current rollback image remain. This does not
  establish staging or physical desktop acceptance.
- The shared recent-action matcher can now use selected-node ancestors supplied
  by desktop, browser or MCP to reject explicit product/area conflicts, and
  checks a known parent capability when matching newly created child nodes.
  Callers that omit ancestors retain the earlier name-only behavior. Missing
  scope is still ambiguous; renamed ancestors can hide older matches, and
  equal names within the same scope may still match. This remains a page-session
  aid, not durable identity or an audit log. A Rust matcher test covers matching
  and conflicting product, area and parent names, normalized scope comparisons
  and legacy calls; authenticated HTTP and MCP return the same result. A
  simulated browser fixture and six mocked desktop planner tests verify the
  clients send ancestor scope. A disposable native server and headless browser
  selected two identically named nodes in different product areas, verified
  each displayed its own scoped action plus an ambiguous unscoped action, and
  checked the same result through MCP (`bash scripts/test native-planner-matches`
  after building the native server). The native Rust library suite passed 325 tests
  with seven ignored before the final scope-comparison normalization; focused
  matcher and HTTP/MCP tests passed again afterward. The frontend build and
  128 frontend tests passed. The later Linux deployment is recorded above;
  physical desktop acceptance remains open.
- Desktop and browser now use a shared Rust matcher for plan actions associated
  with the selected node, also exposed as MCP `match_planner_actions`. The
  browser shows the latest plan held by the current page; this is not durable
  history. Matching preserves the desktop's name-based rules, so duplicate node
  names can be conflated and results should not be treated as an audit record.
  The Linux matcher unit test, 90 frontend tests, five mocked desktop planner
  cases, and 22 remote UI cases passed. The remote suite compared authenticated
  web and MCP matches and checked the browser rendering of a draft edit.
- Suggested prompts now come from one Rust service used by the native desktop
  command, authenticated browser API and MCP `suggest_planner_prompts` action.
  Selecting a browser suggestion fills the composer without submitting it. The
  browser ignores responses for a previously selected node. Legacy product-area
  metadata is now classified before generic product metadata.
- The Rust suggestion test, 90 frontend unit tests, 22 remote UI cases and five
  mocked desktop planner cases passed. Browser and MCP responses were compared
  in an authenticated fixture, and the running branch MCP action returned the
  expected result. The desktop harness mocks the native command; actual native
  window interaction remains unverified.
- The browser displays the selected draft node's path, type, summary, source,
  confidence and evidence as text. A response explicitly clearing the selected
  node now clears both the browser state and persisted selection instead of
  retaining a stale node for a subsequent turn. The concurrency guidance in
  the UI reflects the existing cooperating-process lock limitations.
- The 22-case isolated remote UI suite passed, including safe rendering, cleared
  selection, and details from an authenticated draft edit. The rebuilt worktree
  started healthy. A disposable browser repository-analysis flow used the real
  `qwen25-coder-7b-q4` Model Host and confirmed its staged draft through MCP
  (one model call, no format retries). Other repositories and model behavior
  remain unverified.

## Mixed provider content validation

- The shared client rejects malformed or unsupported OpenAI-compatible content
  parts and multipart streaming deltas instead of silently returning incomplete
  text. Anthropic responses reject invalid or unsupported content blocks and
  deltas; documented thinking blocks remain omitted from text-only responses,
  and tool use remains unsupported. A stream may have delivered partial text
  before returning an error.
- All 41 shared-client tests and 23 isolated workflow cases passed, including
  simulated malformed responses through both web and MCP. The rebuilt worktree
  is healthy; real 7B Model Host browser streaming returned coding output. These
  tests do not establish live Anthropic or other third-party behavior.
- The independent consumer pins `ecad3179607859044ffeca6de2139f70e0cb9236`;
  its clean Docker build passed 14 tests with networking disabled during tests,
  including rejection of a mixed-content response through the public gateway.
- Anthropic's [Messages reference](https://platform.claude.com/docs/en/api/messages/create)
  describes the text, thinking, redacted-thinking and tool content blocks.

## Real coding workflow revalidation

- On the current branch, a real `qwen25-coder-7b-q4` JSON-mode extend-module
  workflow reached test review and passed its configured syntax check, but the
  independently sandboxed behavioral assertions failed because the generated
  module did not export the existing `sumEven` function. The fixture did not
  approve delivery. A second run of the same task preserved both exports, passed
  syntax and independent behavioral assertions, and delivered the verified file
  to the disposable Git remote. These two runs show model variability, not a
  general reliability guarantee.
- `--verify-behavior-rejection` substitutes deliberately invalid exports only
  for the independent sandbox review and verifies that review rejects them before
  approval and the disposable remote remains unchanged. A real 7B new-module
  run passed this negative control. A syntax-only configured test does not prove
  functional behavior; use meaningful tests and review before delivery.
- `npm audit` reported zero advisories for the current lockfile. Other previously
  recorded Rust advisory and live-provider limitations still apply.

- Desktop chat now offers Stop and cancels its shared-client future; timeout
  and navigation also request cancellation. Cancelled and failed exchanges
  show an incomplete marker and are excluded from subsequent model history.
  Completed exchanges remain in history. Active stream IDs cannot be reused;
  cancellation is recorded as a failed model call, consistent with web streams.
  A native HTTP fixture verified upstream disconnect, partial telemetry and
  duplicate-ID rejection. Six desktop-style browser cases covered completion,
  errors, Stop, timeout and navigation races with a mocked Tauri bridge. The
  native suite passed 219 tests with six ignored, all 102 frontend tests and
  23 browser/MCP cases passed, and the frontend build passed. A real coding
  model streamed through the web browser; real desktop-window cancellation
  remains unverified.

## Browser chat streaming

- A simulated Anthropic Messages endpoint now verifies browser streaming with
  API-key and request-shape checks, incremental output, token-limit failure and
  recorded input/output usage. All 22 isolated workflow cases passed; this does
  not establish behavior against a live Claude account. The current Linux Rust
  library suite passed 196 tests with two live tests ignored.
- After a Mac restart, the branch container and the dedicated native Model Host
  validation worktree were restarted. Studio's configured provider was refreshed
  to the host's new dynamic port, and the real 7B coding and token-limit MCP
  checks passed again. The helper's watch mode is still opt-in.
- Browser chat has an opt-in streaming mode with a Stop control. The authenticated
  server uses the shared provider client and records completed, failed and
  cancelled calls in the existing model-call ledger. Partial replies are visibly
  marked incomplete and excluded from history; the client requires an explicit
  terminal event. A bounded event queue fails a stream rather than dropping text
  if the browser cannot keep up. Closing the browser response cancels the upstream
  request. Ordinary browser chat and voice remain non-streaming.
- The isolated browser fixture covers authentication, incremental text, token-limit
  failure, cancellation observed at the simulated provider, and telemetry for all
  three outcomes. The browser smoke, 21 remote, one simulated CI and 21 isolated
  workflow cases passed. On the rebuilt worktree,
  `ARUVI_CODING_TEST_MODEL=qwen25-coder-7b-q4 bash scripts/test host-coding-ui --stream`
  returned real coding output through the browser. This is one model and prompt,
  not a quality guarantee or validation of live third-party services.

## Browser provider credential detachment

- New remote provider URLs are validated consistently before desktop or MCP
  credential storage and again at the shared persistence boundary. HTTP(S)
  URLs containing user-info, a query or a fragment are rejected without
  echoing their contents; local-runtime file paths remain supported. Existing
  invalid legacy URLs are not migrated automatically and can still be disabled
  or renamed through the shared repository path; replacing the URL or type
  requires a valid value. Secrets in URL paths cannot be detected by this
  validation and provider URLs remain visible in settings and telemetry.
  The native Studio suite passed 218 tests with six ignored; 27 isolated
  workflow cases passed, including web/MCP rejection and a rejected edit that
  left an existing credential usable. Real `qwen25-coder-7b-q4` coding and
  token-limit behavior also passed through MCP after the branch rebuild.

- MCP now exposes `get_provider_credential_state` and
  `detach_provider_credential` with the same revision check used by the browser.
  An isolated cross-interface test rotates through the web API, rejects a stale
  MCP detach, and confirms a current MCP detach prevents authentication. All 20
  isolated workflow cases passed; the rebuilt worktree server is healthy and
  advertises both actions through MCP discovery.
- Browser provider management can explicitly detach a key and disable legacy
  provider/global fallback keys for that provider. It retains stored credentials
  because references can be shared; this does not revoke keys. Setting a new key
  restores credential use. A random database revision changes on credential
  reference updates, so a stale browser cannot detach a concurrently rotated key.
  External changes to a secret's value at an unchanged reference are not detected.
- Migration 050 was applied to the existing branch worktree database; its server
  started healthy. The isolated workflow test checks authentication, stale writes,
  browser detachment and preservation of a shared credential. The Linux targeted
  fallback test passed, as did the browser smoke, 21 remote, one simulated CI and
  20 workflow cases. Real Model Host coding and token-limit checks passed via MCP.

## Speech response container validation

- The OpenAI-compatible client rejects WAV responses missing a format chunk or
  nonempty data, truncated chunks, and inconsistent declared RIFF lengths. It
  accepts common unknown-length streaming sentinels. This verifies container
  structure, not codec decodability or speech quality.
- Linux shared-client tests passed 39 cases. The worktree release image rebuilt
  and started healthy; real `piper-ljspeech` browser generation and the MCP
  Piper-to-`whisper-tiny-metal` speech round trip both passed. Physical audio
  and other providers and codecs remain unverified.
- The independent consumer is pinned to client revision
  `bb31ba263e86ab635397f57b5c18d1f06f5975e9`; its clean Docker build passed
  13 tests with networking disabled during the test step.

## Remote transcription input validation

- The shared OpenAI-compatible transport rejects an empty model name or empty
  audio before network access. It does not impose a provider-wide file-size or
  format policy. Web and MCP tests verify empty audio is reported as invalid;
  the real Piper-to-Whisper Model Host round trip still passes.
- The client suite passed 38 tests, the macOS Studio suite passed 195 with two
  live tests ignored, and the isolated workflow suite passed 20 cases. The
  worktree image rebuilt and started healthy. Running server SHA-256:
  `68b196271d7b6a3259cd1e5e55b1c39c38448a8da3b6b904d0b83f91d24f01c1`.
- OpenAI's [file transcription guide](https://developers.openai.com/api/docs/guides/speech-to-text)
  deprecates `whisper-1` and recommends `gpt-transcribe` for new OpenAI usage.
  No generic provider default was changed; Model Host and other compatible
  services need their own supported model names. The independent consumer now
  pins `8a6b7d209a2af6555afb960f8e3d59d3fea227f9`; its network-isolated Docker
  build passed 13 tests, including empty-audio validation, and its separate
  Docker probe passed real 7B Model Host discovery, completion, streaming and
  token-limit checks.

## Parity inventory reconciliation

- Updated the leading findings in `web-parity-audit.md` to reflect the later
  real Model Host browser and MCP checks, repository analysis, hierarchy placement
  and two-process planner fixture. Older dated results remain historical evidence,
  not current deployment status. Native interaction, physical audio, third-party
  live services and real Aruvici integration remain open.

## Atomic planner conversation exchanges

- Local voice-command responses (including clear and draft selection), text
  clarifications and reports now persist the resulting session state and both
  conversation entries in one SQLite transaction. Injected assistant-entry
  failures verify that voice clear/selection and text clarification/report leave
  no partial exchange or session-state change. Model proposals use the same
  transaction helper. Input selection and draft seeding before a model call remain
  separate, and action side effects are not claimed to share this transaction.
- The macOS Rust suite passed 195 tests with two live tests ignored. The rebuilt
  worktree image passed the two-process planner fixture, a real 7B Model Host
  planner proposal and confirmation, and browser suites (one smoke, 21 remote,
  one CI, 20 workflow). Running server SHA-256:
  `7c10582cde217a627c85890b00a03f10d1bc57b79204a21b734bd8adaac55642`.

## Atomic model-driven planner proposals

- Text-turn proposals, confirmation-requiring plans and repository-analysis
  proposals now persist the pending plan, draft, selection and both conversation
  entries in one SQLite transaction. An injected assistant-entry failure rolls
  all of those writes back; a retry test verifies the complete proposal is saved.
  If applying model actions to the draft fails, the user entry is no longer saved
  alone. Selection and draft seeding before the model call, clarification/report
  paths, voice-only handling and immediate external actions remain separate steps;
  this is not a claim that every planner turn is crash-atomic.
- The macOS Rust suite passed 193 tests with two live tests ignored. The rebuilt
  worktree image passed the two-server planner fixture, browser suites (one smoke,
  21 remote, one CI, 20 workflow), and real 7B browser repository analysis and
  MCP confirmation. The live model made two calls with one format retry. Running
  server SHA-256:
  `98512849317912c4cd4d2b9b7876c18bdd194b69867916f6fbf3d1d916423937`.

## Atomic manual planner edits

- Rename, add and delete draft operations now save the draft, selection and
  pending-plan removal in one SQLite update. An injected database failure test
  verifies all three operations preserve the original plan, draft and selection.
  This covers manual draft edits; model-driven turns still have separate
  persistence steps and are not claimed to be fully crash-atomic.
- The macOS library suite passed 192 tests, with two live tests ignored. The
  rebuilt worktree image passed the two-server planner fixture, browser suites
  (one smoke, 21 remote, one CI, 20 workflow), and a real 7B Model Host planner
  proposal and confirmation through MCP. Running server SHA-256:
  `aa891322671708d66bbeec44d1a7184e79caaacb3ce6817a7616a67595ae5bd9`.

## Planner coordination across Unix processes

- Cooperating macOS and Linux Studio processes running as the same OS user and
  sharing a SQLite database now take a per-session advisory file lock before
  planner reads or mutations, then reload the session from SQLite. This prevents
  an old process-local snapshot from overwriting a completed edit. Locks are held
  through model turns, so other requests to that session wait; unrelated sessions
  remain independent. The lock directory is private and rejects symlinks and
  non-regular lock files. Cancellation and process termination release locks.
- `bash scripts/test planner-multiprocess` creates two disposable Linux servers
  sharing one volume, primes both caches, concurrently adds two draft areas,
  checks both views, and confirms once while ensuring the second server cannot
  duplicate the apply. The previous image failed this fixture; the new image
  passed it five times. The macOS suite passed 189 tests with two live tests
  ignored before the final lock-open hardening; subsequent macOS tests covered
  killed-process release and symlink rejection. Linux passed the two subprocess
  lock and killed-process tests. The final image passed browser suites (one smoke,
  21 remote, one CI and 20 workflow) and real 7B planner proposal/confirmation.
- Guarantees require a writable shared database directory, working filesystem
  advisory locks, the same OS identity, and all participants using this version.
  Direct database writers, mixed old/new Studio versions, and Windows processes do
  not participate. This does not make every multi-statement planner operation
  crash-atomic; the separately implemented design apply and clear operations are
  transactional. Running server SHA-256:
  `fe6df8dab7d555cf71cb7e6a6df934d7860103a40a56751a798971cc3470318f`.

## Planner sessions after service restart

- Updating model settings or clearing a persisted planner session now loads it
  when the current service has no cached copy. Clearing pending and draft state
  uses one database update, and both operations update the in-memory cache only
  after the database write succeeds. Tests use a fresh service instance and
  injected write failures to verify restart recovery and preservation of both
  pending plan and draft. This does not solve concurrent edits from separate
  server processes, which can still hold stale cached snapshots.
- The macOS Rust suite passed 184 tests with two live tests ignored; the enhanced
  failed-clear case passed separately. The rebuilt worktree image passed browser
  suites (one smoke, 21 remote, one CI, 20 workflow) and a real 7B Model Host
  planner proposal and confirmation through MCP. Running server SHA-256:
  `808f24dbb08a53e170e733542531fdb595bb8a30deedeb6498de1cc174f6bf00`.

## Streaming cancellation contract

- A transport-level regression test now holds an incomplete response open,
  receives a text delta, drops the client future and verifies that the server
  sees the HTTP connection close. It passed for both OpenAI-compatible and
  Anthropic transports on macOS and Linux; all 37 shared-client tests passed on
  macOS. This checks client-side connection cancellation, not whether a remote
  provider immediately stops its own inference or billing after disconnection.
- The change adds only test code and test dependency features. The independent
  consumer's previously verified runtime pin remains unchanged.

## Dependency audit revalidation

- On 2026-11-13, `npm audit` reported no advisories. `cargo-audit` against
  Studio's current lockfile reported `RUSTSEC-2023-0071` for `rsa` 0.9.10, plus
  13 unmaintained and six unsound warnings. `cargo tree --locked --offline
  --target all -i rsa` showed no selected dependency path for the current
  manifest features; this does not cover other feature combinations. The
  separately pinned consumer lockfile reported no vulnerabilities or warnings.
- The advisory database reported its last update as 2026-11-13 13:33:03 +01:00.
  Audit results do not assess the locally patched SQLx SQLite source or prove
  exploitability. The native desktop UI remains inaccessible to computer control;
  this is not evidence of desktop parity.

## Native local Whisper inference

- On 2026-11-13 Studio's local transcription service loaded the existing native
  `whisper-tiny-metal.bin` model read-only and transcribed a synthetic English WAV
  generated by Model Host Piper. The recognized text contained the fixture's
  `fox` and `dog` anchors. This exercised base64 decoding, WAV parsing,
  resampling and actual local Whisper inference on macOS; it did not exercise the
  desktop window, a microphone, or large recordings.
- The opt-in Rust test `local_whisper_transcribes_synthetic_fixture` is ignored
  by default. Set `ARUVI_LOCAL_WHISPER_MODEL` to an installed compatible model
  file and `ARUVI_LOCAL_WHISPER_AUDIO` to a synthetic WAV of “The quick brown
  fox jumps over the lazy dog”, then run it with `cargo test --manifest-path
  src-tauri/Cargo.toml --lib local_whisper_transcribes_synthetic_fixture --
  --ignored`. Local model and fixture files are not included in this repository.
  Recognition is nondeterministic and this fixture does not establish accuracy
  for other voices, languages or environments.

## Local Whisper input-size bounds

- Local Whisper now rejects base64 audio over a decoded 32 MiB limit, checking
  encoded length before allocating decoded audio and checking decoded length
  again for base64 padding edge cases. WAV parsing now borrows the decoded bytes
  rather than copying the full file. The existing ten-minute duration limit also
  applies. Remote provider upload limits are unchanged.
- The size boundary, invalid base64 and existing WAV checks passed in the macOS
  Rust suite: 181 tests passed, one live test ignored. The worktree image rebuilt
  and started healthy; real remote Piper-to-Whisper MCP speech still passed.
  Actual local Whisper inference and unusually large recordings were not run.
  Running server SHA-256:
  `e241bb7da1b044073a0bef92203a6a646496109ed977c91587178f5569c6b9e8`.

## Local Whisper WAV bounds

- Local Whisper rejects zero sample rates and recordings longer than ten minutes
  before resampling. This prevents a low-rate WAV from expanding into an
  unbounded 16 kHz allocation. The limit is specific to Studio's local Whisper
  path and is an intentional change for longer recordings; remote transcription
  continues to follow its provider's limits.
- Crafted WAV and resampling tests cover invalid rates, excessive duration and
  normal 8/16 kHz input. The macOS Rust suite passed 180 tests with one live test
  ignored. The rebuilt worktree container remained healthy and passed the real
  remote Piper-to-Whisper MCP round trip. A local Whisper model was not loaded for
  these crafted-file checks. Running server SHA-256:
  `59ff6ee9727e5039544ba3ccc8ffd6c653ffe4f42189c83e2c7359fe8c9cfd15`.

## Planner draft-action repair

- Repository analysis now also validates proposed actions against a scoped,
  annotated draft copy and can request correction or clarification. Its
  existing three-model-call limit includes both format and action retries.
  The simulated MCP fixture verifies a successful correction, three-call
  exhaustion, unchanged catalog before confirmation and confirmed persistence.
  The native suite passed 217 tests with six ignored, and all 25 isolated
  workflow cases passed. A real `qwen25-coder-7b-q4` browser repository
  analysis created and confirmed a draft on its first response; it did not
  exercise action repair. Provider and model output remain variable.

- Model-generated draft actions are now checked on a clone of the selected
  session draft, after the same product scoping used for application. When
  validation fails, the model receives the error and may return a corrected
  proposal or ask for clarification. At most two action repairs are allowed
  within the existing six-step limit. Nothing is persisted or executed by
  the validation pass; repeated failures return an error. This checkpoint
  initially covered text planner turns; repository analysis was added later.
- A simulated provider test verifies correction, bounded repeated failures and
  unchanged draft state. The isolated MCP workflow fixture verifies a repaired
  proposal, no catalog mutation before confirmation, and persistence after
  confirmation. Studio passed 217 native tests with six ignored, 23 browser/MCP
  cases and 24 isolated workflow cases. A real `qwen25-coder-7b-q4` planner
  turn produced and confirmed the requested draft after one format retry; it
  did not exercise the new action-repair retry in that run. Model behavior
  remains variable and the earlier failed attempt remains historical evidence.

## Disabled agent model bindings

- An explicitly bound agent model is now checked for both model and provider
  enablement before the agent run starts. Disabled bindings fail with a clear
  validation error rather than silently selecting another shared model. The
  existing first-priority binding policy remains unchanged. At this older
  checkpoint, a model disabled after selection was not rechecked between calls;
  the current checkpoint above records the subsequent revalidation change.
  A database test covers disabled model, disabled provider, recovery and the
  presence of an enabled fallback; 216 native Studio tests passed with six
  ignored. The isolated workflow suite passed 23 cases, including a failed
  MCP workflow start that makes no provider request followed by a successful
  workflow after re-enabling the model.
- The real-model coding, planner and file-Copilot fixture scripts now supply
  the private PDF-socket volume required by the current test Compose file,
  check for name collisions and clean up their own volumes. These changes do
  not configure a PDF worker for fixtures that do not need PDF export.
  The disposable coding workflow reached plan and test review with the real
  `qwen25-coder-7b-q4`, passed its syntax gate and separate network-disabled
  generated-code assertions for the new-module JSON-mode scenario. This is
  one model and task, not a general model-quality guarantee.
  The file-Copilot fixture also passed real web and MCP patch proposals and
  follow-up questions. The real planner fixture started, but its text-turn
  test failed after a format retry: the model requested a capability under a
  product area that was not present, and Studio rejected the draft mutation.
  Planner recovery for this case remains open; this failure does not establish
  a general conclusion about other models or prompts.

## Disabled shared model providers

- Studio now rejects disabled OpenAI-compatible and Anthropic providers at
  shared gateway creation, before credentials are resolved or a request is
  made. This covers desktop, MCP, planner, agent and web paths that construct
  that gateway. Connectivity testing through the remote gateway also requires
  the provider to be enabled; existing local-runtime connectivity inspection
  remains separate. Disabling does not cancel in-flight requests or prevent a
  request that already loaded an enabled provider from continuing.
  Native Studio passed 215 tests with six ignored. The isolated workflow suite
  passed 23 cases, including disabled web/MCP transcription, disabled MCP chat
  and successful MCP chat after re-enabling the provider. On the rebuilt
  branch, real `qwen25-coder-7b-q4` coding and a token-limit error passed
  through MCP. This does not prove native window interaction or live third-party
  provider behavior.

## Disabled transcription providers

- Transcription now rejects disabled providers at the shared Studio service
  boundary before decoding audio, contacting a remote endpoint or loading a local
  Whisper model. Desktop, web and MCP use this boundary; enabled providers are
  unaffected. A Rust test covers both provider types and an isolated workflow
  test covers rejection through the web API and MCP.
- The macOS Rust suite passed 178 tests with one live test ignored; the isolated
  workflow suite passed 20 tests. The rebuilt worktree container passed the real
  MCP Piper-to-Whisper speech round trip and remained healthy. Its server SHA-256
  is `9760104441b96b115529d2826bfc7971ef509dbf0b3eb71f320787a94d15b0c7`.

## Real speech and browser coding checkpoint

- On 2026-11-13 the standard worktree image generated real `piper-ljspeech`
  WAV audio in the browser and returned real `qwen25-coder-7b-q4` coding output
  in authenticated browser chat. `bash scripts/test host-speech-cycle` now
  exercises a synthetic English phrase through MCP speech generation and
  `whisper-tiny-metal` transcription, validates WAV structure, and checks the
  recognized words with a 70% sequence-similarity threshold and required "fox"
  and "dog" anchors. Provider and model names can be overridden with the
  `ARUVI_SPEECH_TEST_PROVIDER`, `ARUVI_SPEECH_TEST_VOICE_MODEL`, and
  `ARUVI_SPEECH_TEST_STT_MODEL` environment variables.
- The real speech round trip passed for the test sentence. A separate phrase
  containing the product name was misheard, so this is a connectivity and fixture
  check, not a claim of general transcription quality. Exact matching failed in
  repeated runs; the thresholded test passed five consecutive runs. Physical microphone input,
  audible playback, other languages, and native desktop interaction remain open.

## Standard Docker and Linux revalidation

- On 2026-11-13 Docker's shared disk became available again (46 GiB free after
  these checks). The standard `bash scripts/build worktree` built source revision
  `c20e1bcfa8f5951b604ac6914cdcbf4b7713695e`. Its worktree image
  `sha256:d60ac3e0a2c4cd5236265a0f8367c4ed11129866cb10832d35e15f0ac4d7ffde`
  was started healthy, retaining the existing volume. The prior validated image
  was retained as a rollback tag. Running server SHA-256:
  `82a02ef1ab1b2ecdb4d25cb8b0a42ae7e7d0a116ffa956d9ce6464b63b77c5bd`.
- The Linux library suite passed 177 tests with one live test ignored. Against
  the standard image, browser tests passed one smoke, 21 remote, one CI and 19
  workflow cases; a real 7B Model Host coding completion and token-limit check
  also passed through Studio MCP.
- The independently pinned consumer passed all 12 tests in the repository's
  normal clean Docker build with vendoring and network-disabled tests. A separate
  probe built from that consumer contacted the native 7B Model Host from Docker
  and passed discovery, completion, streaming and token-limit handling. Physical
  desktop interaction and the other previously recorded limitations remain open.

## Current worktree deployment checkpoint

- On 2026-11-13 the frontend and locked Linux release server were built from
  `feac4c22f063df36f318b7e05504c9be190e937b`. Because Docker's shared virtual
  disk was nearly full, the Linux toolchain and Cargo artifacts were mounted from
  the Mac; the resulting binary was packaged into the existing worktree runtime
  image. The binary SHA-256 is
  `668e4eac48f52f5e0c6dc6e103e947d2787d9a021e2e8301020095ddbef52f5a`
  and matched the running container. The previous image was retained for rollback.
  The worktree container is healthy; its loopback port is dynamically assigned.
- The macOS Rust suite passed 177 tests with one live test ignored using the
  default stack. Browser tests passed one smoke, 21 remote, one CI and 19 workflow
  cases. Through Studio MCP, the real `qwen25-coder-7b-q4` model passed coding
  completion and token-limit handling and staged and confirmed a planner design
  (two model calls, one format retry). Model-generated behavior is nondeterministic.
- The Docker disk still has less than 1 GiB available. This was a worktree-only
  build and deployment; staging, production, physical desktop interaction and
  the independent consumer's Docker build were not revalidated here.

## Buffered SSE compatibility checkpoint

- Buffered OpenAI-compatible completions now share the bounded SSE parser used
  by live streams, including BOM and CR-only line support. The buffered response
  retains its 8 MiB HTTP limit and compatibility with an omitted final blank
  separator; a `[DONE]` marker is still required. The 36 shared-client tests
  passed, including an HTTP response exercising the buffered fallback.
- The independent consumer and documented Git dependency pin now target
  `dced95c2204580d79ee1eb627aa94f938a64eae3`. Its 12 native, offline tests passed,
  including a CR-delimited buffered HTTP fixture. Running the pinned consumer on
  macOS against the native `qwen25-coder-7b-q4` Model Host passed discovery,
  completion, streaming (two chunks), and token-limit checks. The independent
  Docker build remains unverified for this revision because Docker is nearly full.

## Streaming parser checkpoint

- The shared streaming client now processes SSE bytes in linear time across
  network chunks, accepts CR, LF and CRLF line endings, strips an initial UTF-8
  BOM, and handles empty `data` fields. The 2 MiB total stream limit and explicit
  provider terminal-event requirement remain. See the [SSE parsing standard](https://html.spec.whatwg.org/multipage/server-sent-events.html#parsing-an-event-stream).
- On 2026-11-13 all 35 standalone shared-client tests passed, including an HTTP
  fixture with a BOM and CR-delimited events and parser tests with one-byte
  fragments and an oversized stream. Three Studio desktop stream-adapter tests
  also passed. This has not yet been rebuilt in the
  worktree container or independently re-pinned and tested by the sample consumer;
  Docker's shared virtual disk remains nearly full. The buffered completion SSE
  fallback was subsequently unified as noted above.

## Progress — completion response metadata

- The shared client preserves provider response ID, model, native finish/stop
  reason and usage in successful ordinary and streamed completions. Anthropic
  streaming usage is merged across events. Metadata is optional when absent;
  incomplete and failed responses still return errors. Desktop stream completion
  events expose the metadata without changing telemetry storage. Existing JSON
  without metadata remains compatible, while Rust struct literals require the
  new field or `..Default::default()`.
- The client suite passed 28 tests, including OpenAI-compatible and Anthropic
  metadata fixtures, fragmented streams and legacy JSON. Both native desktop
  stream adapter tests passed with metadata and unchanged usage telemetry, and
  the frontend production build passed. These are simulated-provider checks;
  the updated branch container was subsequently rebuilt and validated below.
- The independent consumer now pins `bf759c5a69c693252306c7946bd5d5f35738d9e8`;
  its eight network-isolated tests passed, including a public-API metadata
  assertion. A previously hanging oversized-response fixture now has a bounded
  server write timeout on macOS. The pinned client also passed real discovery,
  completion, streaming and token-limit checks against the isolated
  `qwen25-coder-7b-q4` host.
- The branch release server was rebuilt and its running binary hash verified.
  Linux Studio tests passed 151 with one live-provider test ignored; UI checks
  passed 1 smoke, 20 remote, 1 CI and 19 isolated workflow cases. Real MCP
  coding and token-limit checks, browser coding chat and generated voice audio
  passed against Model Host. Docker storage filled during the rebuild; removing
  only identified Aruvi consumer-test cache restored space and the branch
  container is healthy again on its Docker-assigned port.

## Progress — model request timeout configuration

- Studio supports `ARUVI_MODEL_CONNECT_TIMEOUT_SECS` and
  `ARUVI_MODEL_REQUEST_TIMEOUT_SECS` for its shared gateway, with unchanged
  15-second and 300-second defaults. The settings cover chat, discovery, agents,
  streaming and remote voice for both supported protocols; they are service-wide,
  not per-provider. Invalid, zero, inconsistent and over-24-hour settings are
  rejected. Compose propagates explicit values across its three configurations.
- Three native gateway tests passed, including a stalled HTTP response with a
  one-second timeout. Both native streaming adapter tests still passed, and a
  Compose configuration check verified custom value propagation in all three
  environment files. The locked Linux release server was rebuilt, its deployed
  binary hash matched, and the worktree container was healthy. Its defaults were
  present in the process environment; real 7B MCP completion and token-limit,
  authenticated browser chat, and browser voice generation passed. Staging and
  production deployments were not changed or exercised.

## Progress — Anthropic server tool blocks

- Anthropic messages can contain server-side tool calls and tool-result blocks
  even in a completed turn. The text-only adapter now rejects these blocks in
  ordinary and streamed responses instead of silently discarding them; a stream
  may already have delivered partial text. The shared client passed 29 tests,
  including fixtures for client and server tool calls and result blocks. See
  [Anthropic streaming](https://platform.claude.com/docs/en/build-with-claude/streaming)
  and [server tools](https://platform.claude.com/docs/en/agents-and-tools/tool-use/server-tools).
  The independent consumer now pins `78095c0173cd7f8b58fba21db96bc0f484ca0616`
  and passed nine offline native tests, including a completed server-tool turn.
  A native desktop stream adapter test verified an error event and failed
  telemetry after partial text; both existing stream success tests also passed.
  The locked Linux server was rebuilt and its deployed binary hash verified.
  The healthy branch passed real 7B MCP coding and token-limit checks and
  authenticated browser chat.

## Progress — real model workflow revalidation

- The independent consumer pinned at `78095c0173cd7f8b58fba21db96bc0f484ca0616`
  passed real native Model Host discovery, completion, streaming and token-limit
  handling with `qwen25-coder-7b-q4`. The probe used the private token over stdin;
  this run was native rather than the non-root container probe.
- Against the rebuilt branch, a disposable product-to-code-to-Git workflow
  passed with the 7B model: the generated JavaScript passed isolated assertions
  and the same file was present in the disposable Git remote. A preceding run
  generated the requested file but failed before test review due to a truncated
  model response. The original failure lacked enough ledger detail to attribute
  its stage or token budget. The fixture now prints safe stage, status and token
  budget diagnostics on that failure path, without prompts or credentials. One
  pass and one failure are not a general reliability estimate.

## Progress — coding tool feedback and native verification

- The isolated host had both `qwen25-coder-7b-q4` and `qwen25-coder-15b-q4`
  workers ready. Two 15B new-module workflows before the change and one after it
  failed to produce a valid completed coding tool loop within eight steps. The
  traces showed malformed or multiple JSON responses, repeated reads of a missing
  file and false completion claims. These runs did not establish 15B reliability.
- The tool prompt had shown mutually exclusive read ranges in one example. It now
  gives alternatives and explains how to handle missing files. Workspace reads
  use repository-confined path checks and return a relative missing-file message,
  without exposing the internal absolute workspace path. Symlinked and hard-linked
  files are rejected; as with the existing confinement checks, this is not a lock
  against concurrent filesystem changes. Existing model tool permissions remain
  enforced. A 7B workflow after the change generated code that passed isolated
  assertions and reached the disposable Git remote, using forced finalization
  after the eighth tool step. This single pass does not prove model reliability.
- The full native Rust suite initially had one CI socket test fail because macOS
  temporary paths exceeded the Unix socket length limit. A shorter test-only name
  fixed it; the complete rerun passed 158 tests with one live test ignored. The
  rebuilt worktree server passed the remote UI smoke, 20 remote, one CI and 19
  isolated workflow tests. The running binary hash matched the release build.

## Real coding workflow test-gate checkpoint

- The disposable real-model workflow now configures `node --check src/math.js`
  as its in-workflow test instead of checking only whether the file exists. It
  copies the Node executable from the existing Node fixture image to an
  executable temporary path in the disposable container; syntax checking does
  not execute generated JavaScript. Separate behavior assertions still execute
  the generated code in a network-disabled container without the Studio fixture
  credentials. The script checks that the workflow test artifact reports success
  before it performs those assertions and approves delivery.
- A real 7B JSON-mode workflow passed syntax checking and independent behavioral
  assertions, then pushed the verified file to its disposable remote. With
  `--verify-gate-rejects-invalid`, a separate 7B run fed a deterministic invalid
  JavaScript file to the workflow test gate; the test artifact reported failure
  and the script verified that the generated file was absent from the remote.
  A 15B run exhausted its coding steps before reaching the test gate. This is
  a fixture-specific JavaScript syntax check, not a general guarantee that
  generated code is correct or safe.

## Coding model repair feedback checkpoint

- When a single coding response fails the tool/final schema, Studio now includes
  a bounded, JSON-quoted excerpt in the next observation and, only when writing
  is permitted, tells the model how to submit an intended file using the write
  tool. It does not execute the malformed response. Ambiguous multiple-action
  responses remain rejected without feeding back their content. Focused tests
  cover the bound, tool permissions, ambiguous output and no accidental write.
- A real 15B JSON-mode workflow with 7B on other stages previously exhausted
  its steps after missing reads and malformed finals. With the feedback it
  reached test review and wrote a file, but the generated JavaScript contained
  literal newline escapes and failed isolated execution. The fixture was stopped
  before approval or delivery. This is an observed failure, not evidence of 15B
  reliability; in that run the fixture's in-workflow command only checked file
  existence, so its later executable assertions provided the code-quality check. A 7B
  JSON-mode control run generated executable code, passed assertions, and
  delivered it to the disposable Git remote.
- macOS and Linux suites each passed 171 Rust tests (one live test ignored);
  browser suites passed one smoke, 21 remote, one CI and 19 workflow cases.

## Progress — ambiguous coding actions

- The coding response parser now rejects multiple complete action-shaped JSON
  objects rather than accepting the first fenced action. It gives the model a
  retry instruction and skips the legacy-file fallback for that response. A
  fixture verifies that neither the first write nor a legacy file block is
  executed, then successfully continues with a later valid action. Single-action
  responses, nested JSON, quoted braces and ordinary legacy code blocks have
  regression coverage. This guard does not repair arbitrary malformed JSON.
- Focused native parser and workflow tests passed; the Linux suite passed 161
  tests with one live test ignored. The branch browser suites passed one smoke,
  20 remote, one CI and 19 isolated workflow cases. The release binary hash
  matched the deployed worktree server. A real 7B workflow generated code that
  passed isolated assertions and reached a disposable Git remote. A 15B retry
  still failed after repeating missing-file reads and producing malformed final
  responses; the model's tool-loop reliability remains unresolved.

## Progress — coding recovery and JSON-mode investigation

- The coding prompt now sorts the allowed tool list, distinguishes final-step
  guidance when no edits exist, and gives bounded, permission-aware feedback for
  missing-file reads. Focused tests passed on macOS; the Linux suite passed 163
  with one live test ignored. The rebuilt branch passed one remote smoke, 20
  remote, one CI and 19 isolated workflow cases. A 7B coding workflow generated
  code that passed isolated assertions and was delivered to a disposable Git
  remote. A 15B run still exhausted eight tool steps with repeated reads and
  malformed output; this does not establish reliable model behavior.
- A direct synthetic request to the isolated 15B Model Host using
  `response_format: {"type":"json_object"}` returned a parseable JSON object and
  a successful finish. This is a single protocol probe, not proof of schema
  adherence or full workflow support. At that checkpoint, OpenAI-compatible
  JSON mode was not yet exposed by the shared client or Studio. JSON validity
  alone cannot ensure safe or correct tool actions.

## Progress — opt-in coding JSON-object mode

- The shared gateway offers a separate `run_json_completion` operation. The
  OpenAI-compatible adapter sends `response_format: {"type":"json_object"}`
  and rejects responses that are not JSON objects. Ordinary completions remain
  unchanged. The default trait implementation, including Anthropic, reports an
  explicit unsupported operation; incompatible remote models may reject the
  parameter. JSON syntax is not action-schema or permission validation.
- Studio permits `json_object_output: true` in a coding agent's execution
  boundaries. It applies only to tool-loop and forced-final coding calls and
  defaults off; it does not change planning, ordinary chat or other agents.
  Both desktop and remote agent editors display the option. The simulated
  end-to-end provider test verified the actual coding request format and that
  non-coding calls did not receive it. The client suite passed 30 tests, the
  macOS and Linux Studio suites each passed 163 with one live test ignored,
  the frontend built, and the browser suites passed one smoke, 20 remote, one
  CI and 19 isolated workflow cases.
- With JSON mode enabled, a real 7B workflow generated code that passed isolated
  assertions and reached the disposable Git remote. A 15B coding run used 7B
  for other stages; its JSON responses still repeated reads until the step
  limit. Two additional all-15B attempts failed during planning with token-limit
  errors before JSON mode applied. These examples do not prove general model
  quality. The branch server's binary hash matched the locked release build.
  The independent consumer pins `20e92bd275d5ac4beb5999ab4ed56acf3313c0ba`;
  ten tests passed offline on macOS and with networking disabled in Linux. Its
  separate dependency audit found no vulnerabilities or warnings. A non-root,
  read-only container built offline from that pin successfully invoked JSON mode,
  discovery, completion, streaming and token-limit handling on the real 15B
  host. This confirms transport behavior, not reliable tool-loop behavior.

## Image capability assessment

- The deployed Model Host advertises an image model (`sd-v1-5-metal`) and
  documents `POST /v1/images/generations`, which returns PNG data as base64 and
  supports host-specific size, step and seed controls. The isolated coding host
  currently advertises only its two text models. These are discovery results,
  not an image-generation test by Studio.
- No Studio image-generation UI, MCP action or existing desktop image workflow
  was found, and the shared Rust client currently has no image operation. Thus
  image generation is a new capability rather than a demonstrated desktop
  parity regression. Adding it requires its own API and security/size limits;
  do not assume Model Host controls or response fields apply to all providers.
  For example, OpenAI's current image API returns base64 for GPT image models
  and does not accept the legacy `response_format` parameter for those models.
  See [Model Host image contract](https://github.com/vivasaayi/aruvi-model-host/blob/main/docs/images.md) and
  [OpenAI image generation](https://developers.openai.com/api/reference/resources/images/methods/generate).

## Initial evidence — 2026-11-13

- Native model-host staging is healthy at `127.0.0.1:20680`, revision
  `583b730d85853b361585959a35d6ec3deb94ab59`; its separately deployed Docker
  worktree is healthy on a dynamic port. Neither is production acceptance.
- Both expose authenticated `/v1/models`, `/v1/chat/completions`,
  `/v1/audio/transcriptions` and `/v1/audio/speech`. The Studio container reached
  native staging at `host.docker.internal:20680` and received HTTP 200 for an
  authenticated model-list request. No token was printed or copied to Git.
- Native staging has installed `smol-metal-test` (text, 135M test fixture),
  `whisper-tiny-metal` (transcription), `piper-ljspeech` (speech), and an image
  fixture. These do not establish that a suitable local coding model is installed.
- A real native text request succeeded, but the small test model gave an
  irrelevant answer to a greeting. Studio's worktree now has a separately named
  native-staging provider and `smol-metal-test` model definition; its MCP provider
  connectivity check and an MCP text completion (32 output tokens) succeeded.
  This uses the existing Studio gateway, not the planned shared client. The test
  model has not been assigned to agents. The model-host bearer token has broad
  service authority, so credential scope and rotation still need design.
- Studio currently has an application-specific OpenAI-compatible Rust gateway,
  separate remote transcription implementation and local Whisper/native speech
  fallbacks. Its provider enum does not currently implement native Claude HTTP.
  The existing default LM Studio endpoint was unreachable from the container.
- Existing Studio MCP and UI tests cover simulated model workflows. They are a
  baseline, not evidence of shared-library integration or real model inference.

## Progress — shared client extraction

- A standalone crate at `crates/aruvi-model-client` now owns the existing
  OpenAI-compatible completion client and data types; Studio adapts its error
  type and retains its existing credential and telemetry handling. The crate's
  current location is provisional, not the final distribution decision.
- The crate's two independent tests passed, covering an authenticated local HTTP
  completion request, token usage parsing, structured content parts and buffered SSE
  fallback. The worktree Docker image built using the locked dependencies.
- Studio's Rust library suite passed 147 tests with one live-provider test ignored.
  The branch UI suite passed 19 remote UI tests, one simulated CI test, and 18
  isolated workflow tests; simulated providers do not verify external services.
- After deployment of this extraction, Studio MCP invoked the real native model
  host and received a non-empty response and token counts using `smol-metal-test`.
  This validates transport, not coding quality or all provider capabilities.
- Remote multipart transcription now uses the shared client while local Whisper
  retains its existing path. An authenticated MCP request through Studio to the
  native `whisper-tiny-metal` model correctly transcribed a synthetic English WAV.
  Four client tests and 18 isolated workflow tests (including simulated browser
  transcription) passed. Physical microphone and other languages remain untested.
- The shared client now generates size-limited WAV speech, exposed through Studio's
  mobile API, browser Voice controls and `aruvi_speech` MCP action. A real native
  `piper-ljspeech` request returned WAV through MCP; Chrome generated and loaded
  audio using the same provider. English fixture playback quality, physical sound
  output and other languages remain unverified. `bash scripts/test host-speech`
  repeats the browser check against the configured native-staging fixture. Six
  shared-client tests, 147 Studio Rust tests (one ignored), 19 remote UI tests,
  and 19 isolated workflow tests passed after this change.
- Native Anthropic is implemented in the shared crate for text, with simulated HTTP tests
  for request mapping, usage, unsupported roles and redirect credential protection.
  Studio now routes non-streaming MCP, web chat, planner, agent and desktop
  completion calls through a protocol-selected gateway. An additive protocol column
  preserves existing providers, models, secrets and agent bindings without rebuilding
  the tables; an upgrade test and 148 Studio Rust tests passed (one live test
  ignored). After upgrading the branch container, MCP connectivity and a real
  `smol-metal-test` completion still succeeded. MCP and the web provider form can
  create an Anthropic provider; a simulated Messages endpoint verified MCP and
  authenticated web chat, including Anthropic headers and token usage. A browser
  test created and removed an Anthropic provider; the current run passed 149 Rust
  tests (one ignored), 20 isolated remote UI tests, one CI test and 19 workflow
  tests. MCP also completed another real request to the native Model Host.
  Claude requires an explicitly configured key. The shared client now supports
  Anthropic text streaming with bounded responses, explicit stream errors,
  truncation detection, token usage and cancellation by dropping the future.
  Event handling follows the [Anthropic streaming reference](https://platform.claude.com/docs/en/build-with-claude/streaming).
  Simulated tests cover fragmented UTF-8 and SSE, error and tool-use events;
  a Tauri mock-runtime test verifies desktop stream events and telemetry. A
  browser mock test checks desktop Anthropic provider setup. OpenAI-compatible
  desktop streaming now uses the shared bounded event reader and Studio adapter.
  Simulated tests cover fragmented streams, usage, errors, truncation and the
  desktop event bridge. A separate container running the crate's probe received
  20 text chunks from the native Model Host's `smol-metal-test`. Physical desktop
  and live Claude tests, durable versioning, and broader voice
  validation remain open.
- The streaming extraction passed 13 client tests, 150 Studio Rust tests (one
  ignored), and a separate OpenAI desktop adapter test. After rebuilding the
  branch image, real MCP completion and 20 remote UI, one CI and 19 isolated
  workflow tests passed. These fixture tests do not replace a physical desktop run.
- The library is independently consumable from the public Studio Git repository
  using a full commit pin. The separate `validation/model-client-consumer` fixture
  pins `d2560cfe561e625a2658f233ac5e4feb4b8d2beb`, commits its dependency lock,
  vendors the dependency graph, and tests authenticated completion and discovery
  inside a network-disabled Docker build. `bash scripts/test shared-client-consumer`
  repeats this check. Cargo's package listing includes the applicable license;
  there is no registry release. A separate repository and release policy remain
  open decisions rather than prerequisites for consuming this pinned snapshot.
- Model discovery now uses the shared client for OpenAI-compatible providers
  and Anthropic, including bounded responses and explicit Anthropic pagination.
  Provider-specific metadata is preserved without assuming client capability.
  MCP, desktop setup and authenticated web setup expose discovery separately
  from model registration. Simulated provider tests cover authentication,
  pagination, malformed and oversized responses; desktop browser tests exercise
  selecting models across pages. Live MCP discovery returned the native host's
  `smol-metal-test`, `whisper-tiny-metal`, `piper-ljspeech` and `sd-v1-5-metal`
  fixtures without registering them. The client suite passed 17 tests; the
  Studio suite passed 151 (one ignored), plus targeted simulated Anthropic
  MCP/web pagination tests, 20 remote UI tests, one CI test and 19 workflow tests.
- An isolated native Model Host worktree now runs the pinned Qwen2.5-Coder 1.5B
  and 7B Q4 fixtures, with the 7B worker currently loaded. Studio's separate
  `Aruvi Model Host (Studio Coding Validation)` provider and model definitions
  use this host; no agent bindings were changed. The staging host remains on its
  original four ready workers. The 1.5B and 7B each generated a small JavaScript
  function through MCP that passed isolated assertions; authenticated browser
  chat also returned real coding output. The host's dynamic port changed on
  restart and `scripts/configure-native-model-host` refreshed Studio's provider
  without duplicating it. This refresh is manual, not automatic.
- A disposable real-model workflow exposed false success when malformed output
  was treated as a legacy file-block response, and when an agent claimed it had
  changed files without recording a write. Coding now retries both cases and
  accepts an explicit reasoned no-change result. Tests cover those paths, and
  missing-directory tool feedback explains that writing creates parents. The
  Initial 1.5B and 7B workflow runs produced no file, invalid JavaScript, or
  exhausted the tool-step limit. The
  independent sandbox assertions and meaningful fixture check caught those
  failures. Do not treat the short function check as workflow-quality approval.
  After these changes, 151 Rust tests passed (one ignored), along with 20 remote
  UI tests, one CI test and 19 simulated workflow tests. At that checkpoint, the
  real coding workflow acceptance check was still failing.
- The agent now receives a bounded preview of content it submitted for a
  successful edit, without acquiring extra repository read access. The 7B model
  subsequently completed three disposable product/work-item workflows and passed
  generated JavaScript assertions; the latest run also verified that the checked
  file reached its disposable Git remote. These runs exercised one small task,
  and the model still repeated directory checks or writes in some traces, so
  broader coding quality and reliability remain unproven. The workflow fixture
  checks file existence inside Studio and runs functional assertions in a separate
  network-isolated container before approving test review. This change passed 151
  Rust tests (one ignored), 20 remote UI tests, one CI test, 19 simulated workflow
  tests, and real MCP and browser chat checks.
- OpenAI-compatible completion and transcription responses now have explicit
  byte limits, including chunked transfers; provider error bodies and malformed
  response previews are not propagated. Redirects and base URLs containing
  credentials, queries or fragments are rejected, and HTTP client initialization
  does not silently fall back to an unbounded client. Tests cover oversized
  advertised and chunked responses, error-body redaction and redirect refusal.
  The independent consumer passed three tests from the pushed commit, including
  rejection of credential-bearing URLs. After rebuilding the branch image, 151
  Studio Rust tests passed (one ignored), the browser suites passed (20 remote,
  one CI and 19 workflow cases), and real MCP coding, authenticated browser chat,
  and browser speech generation passed. One further disposable 7B coding
  workflow passed generated-code assertions and delivery; this remains a narrow
  example rather than a general coding reliability assessment.

- OpenAI-compatible buffered SSE now requires a terminal event and rejects
  malformed or error events and tool calls instead of returning partial text.
  JSON completions likewise reject provider errors, missing choices or text,
  refusals and tool calls; live streams reject refusals and empty output. Empty
  tool-call arrays remain compatible. The shared-client suite passed 22 tests,
  including these cases. The independently pinned consumer passed four tests
  in its network-disabled build, including an incomplete buffered stream. After
  rebuilding Studio, real Model Host coding passed through MCP and browser
  chat; the simulated browser suite passed 20 remote UI, one CI and 19 workflow
  tests.

- Existing provider protocol can now be edited from desktop, web and MCP while
  preserving provider IDs, models and credentials. The web editor rejects stale
  protocol edits; invalid protocol/type combinations are rejected. Desktop and MCP
  credential updates now write a new reference before changing the provider, so a
  rejected update cannot replace the active credential; unused keys may remain.
  Studio's Rust suite passed 151 tests (one ignored), the focused mocked desktop
  provider tests passed, and the browser/MCP test switched a disposable provider's
  protocol and rejected a stale edit. The full browser suites passed (20 remote,
  one CI and 19 workflow cases), as did a real Model Host coding request through
  MCP. Native desktop and live Claude service behavior remain unverified.

- Both shared HTTP clients accept explicit connection and total request timeouts
  through `ClientOptions`, while the existing constructors retain their 15-second
  and five-minute defaults and redirect refusal. Invalid or unbounded settings
  are rejected. The shared-client suite passed 24 tests, including stalled
  response bodies for both provider protocols. An independent consumer passed
  five tests from the pinned revision in a network-disabled build. Studio rebuilt
  and passed real Model Host coding through MCP and browser speech generation;
  Studio now exposes service-wide timeouts; per-provider settings remain open.

- The native-host setup helper supports an opt-in foreground watcher, which
  retries outages and refreshes the same Studio provider when a worktree's port
  or token changes. The isolated native coding host was stopped and restarted;
  its port changed from 50165 to 57470, the watcher updated the provider, and a
  real 7B coding request then passed through Studio MCP and isolated JavaScript
  assertions. Two Python regression tests cover retry, change detection and
  secret-free logs. Native staging remained untouched. The watcher is not
  installed as a login service, and staging currently has no suitable coding
  model; this does not establish an always-on centralized coding deployment.

- Anthropic responses now reject reported truncation, paused turns, refusals,
  tool-use stops and unknown stop reasons in non-streaming and streaming paths.
  A stream can deliver text callbacks before a terminal error, so consumers must
  inspect its final result. For compatibility, absent stop reasons are accepted
  and cannot establish completeness. The shared-client suite passed 25 tests;
  a simulated Studio integration test verified MCP and authenticated web chat
  report truncation as an error. An independently pinned consumer passed six
  tests in its offline build, including the Anthropic truncation case. The rebuilt
  branch deployment passed a real Model Host coding request through MCP.
  Behavior follows the [Anthropic stop-reason reference](https://platform.claude.com/docs/en/build-with-claude/handling-stop-reasons).

- OpenAI-compatible clients now reject reported token truncation, content filtering,
  tool calls and unknown finish reasons for JSON, buffered SSE and live streams.
  Missing or null reasons remain accepted for compatible hosts. This follows the
  [OpenAI Chat Completion reference](https://developers.openai.com/api/reference/resources/chat).
  All 26 shared-client tests passed, including partial stream callbacks; the
  pinned independent consumer passed seven offline tests. After rebuilding the
  branch, the real 7B Model Host returned normal coding output and a one-token
  request produced a truncation error through Studio MCP. `bash scripts/test
  host-coding` now checks both behaviors.

- The shared `ModelGateway` now supports streaming, transcription and WAV
  speech through an object-safe interface, with explicit adapter capabilities
  and unsupported-operation errors. Adapter capabilities do not claim that an
  endpoint or model supports an operation. Both OpenAI-compatible and Anthropic
  streams and OpenAI-compatible voice are exercised through trait objects in
  the 27 passing client tests. Studio chat, desktop streams and remote speech now
  construct transports through the same provider/credential selection function.
  The full Studio suite passed 151 tests with one ignored on rerun; an initial run
  failed an unrelated external-CLI log assertion. Mock desktop tests verified
  stream events and usage for both protocols. After the branch rebuild, 20 remote
  UI, one CI and 19 workflow tests passed, as did real 7B coding and speech
  synthesis. A real Piper-to-Whisper MCP round trip returned a nonempty transcript
  but misheard “host” as “hopes”; this verifies the path, not recognition quality.
  The separate pinned consumer passed eight offline tests. The unused private
  Studio adapter has since been removed.

- The external-CLI session log append now flushes Tokio's pending file write
  before returning, addressing a plausible cause of the intermittent immediate-
  read failure. The regression test checks 40 immediate reads after append. The
  complete Studio Rust suite then passed 151 tests with one live test ignored,
  without the prior dead-code warnings. Flush does not claim durable disk sync.

- The independently pinned Git consumer now has an offline-built host probe
  using `Box<dyn ModelGateway>`. In a read-only non-root container it reached
  the isolated native `qwen25-coder-7b-q4` host and passed authenticated model
  discovery, completion, streaming and token-limit handling. The host token
  was provided through stdin, not command arguments or image layers.
  `bash scripts/test host-shared-client /path/to/host --model MODEL_ID` repeats
  this check. The eight simulated consumer tests also passed offline. This is a
  single small-model integration check, not proof of broader coding quality.

- A native macOS ARM64 debug binary was built from the branch with Rust 1.99.1
  and a separate temporary toolchain and application data profile. Its own
  authenticated MCP endpoint registered a disposable provider and returned a
  real `qwen25-coder-7b-q4` completion from the native Model Host. Real Piper
  synthesis and Whisper transcription also passed through that native process;
  the short transcript was approximate. Two native mocked Tauri stream-event
  tests passed, one per protocol. The Mac was locked during the attempted UI
  inspection, so actual desktop window interaction, physical audio devices and
  desktop feature parity remain unverified. The native test app, Vite server
  and private test data are temporary; the branch Docker deployment is separate.

- The isolated real-model workflow fixture now also tests editing an existing
  tracked JavaScript module. A `qwen25-coder-7b-q4` run preserved the original
  `sumEven` behavior, implemented and exported `clamp`, passed boundary and
  invalid-range assertions in a separate network-isolated container, and delivered
  the verified file to a disposable Git remote. This is one additional task, not
  a general reliability claim. `bash scripts/test host-coding-workflow --scenario
  extend-module` repeats it; set `ARUVI_CODING_TEST_MODEL` for the installed model.

## Progress — SQLite security backport

- A temporary, locally vendored copy of the published SQLx SQLite 0.8.6 driver
  changes only its `libsqlite3-sys` dependency to 0.39.1 (bundled SQLite 3.54.1),
  addressing the version affected by RUSTSEC-2026-0459. Provenance, upstream
  licenses and the maintenance/removal plan are in `vendor/sqlx-sqlite`.
  This dependency combination is not supported upstream; Windows and other
  untested targets require validation before release.
- Full Rust suites passed on macOS and Linux: 159 tests each, with one live test
  ignored. A runtime SQL query test verifies SQLite is at least 3.54.0. A fresh
  cargo-audit no longer reports the SQLite advisory; it reports one RSA advisory
  in the lockfile, 13 unmaintained, 10 unsound and three yanked warnings. Cargo
  audit does not independently review the locally patched SQLx source.
- The worktree data volume was stopped and backed up to a private, owner-only
  archive before upgrading. After deployment, the database passed integrity and
  foreign-key checks; provider, agent, product and work-item counts matched the
  backup. The binary hash matched the locked release build. The browser suites
  passed one remote smoke, 20 remote, one CI and 19 isolated workflow cases;
  real 7B MCP coding and browser speech checks passed. Existing deployments
  retain their previous SQLite until rebuilt; staging and production were not
  upgraded. The branch build used the existing host-mounted Linux toolchain and
  Docker runtime stage to accommodate Docker Desktop's limited free space.

## Progress — Git dependency security update

- Updated `git2` from 0.19.0 to 0.21.0 and preserved both HTTPS and SSH build
  features explicitly, since the newer crate disables them by default. Adapted
  reference, status-path and commit-summary handling to the changed APIs while
  retaining existing fallbacks. A runtime feature test passed on macOS and Linux;
  actual authenticated remote SSH and HTTPS pushes were not tested.
- `cargo-audit` no longer reports the three `git2` soundness advisories
  RUSTSEC-2026-0008, RUSTSEC-2026-0183 and RUSTSEC-2026-0184. It still reports
  RUSTSEC-2023-0071 for RSA in the lockfile, 13 unmaintained, seven unsound and
  three yanked warnings. `cargo tree --target all -i rsa` found no selected
  dependency path; disabling SQLx default features in an isolated experiment did
  not remove its optional RSA dependency from the lockfile. This does not prove
  safety under every possible feature configuration.
- Native Rust tests passed 159 with one ignored, plus the new Git transport
  feature test. Linux Rust tests passed 160 with one live test ignored. The
  rebuilt branch passed one remote smoke, 20 remote UI, one CI and 19 isolated
  workflow checks, including commit and push to a disposable local Git remote.
  Real 7B MCP completion and browser chat passed. A real 7B workflow generated
  code that passed isolated assertions and reached its disposable Git remote.
  These are limited checks, not a general model reliability claim. Windows and
  other untested target builds remain open.

## Progress — async runtime and yanked dependency updates

- Updated the locked Tokio version from 1.49.0 to 1.54.1, addressing
  [RUSTSEC-2026-0386](https://rustsec.org/advisories/RUSTSEC-2026-0386.html),
  and updated the yanked `async-executor`, `spin` and `uds_windows` releases to
  1.14.1, 0.9.9 and 1.2.1 respectively. The Tokio upgrade also updated its
  compatible macro, system and socket dependencies. The final audit reports no
  yanked packages, one RSA vulnerability in the lockfile, 13 unmaintained and six
  unsound warnings. The scanner does not review the local SQLx patch itself.
- The full macOS and Linux Rust suites each passed 160 tests with one live test
  ignored. The worktree release binary hash matched the deployed binary; the
  browser suites passed one remote smoke, 20 remote, one CI and 19 isolated
  workflow cases. Real 7B MCP coding and browser speech checks passed. Windows
  builds and `uds_windows` runtime behavior remain unverified.

## Dependency security checkpoint — 2026-11-13

- `npm audit --json` reported no npm advisories. `cargo-audit` 0.23.0
  against Studio's committed `src-tauri/Cargo.lock` reported 23 vulnerabilities
  and additional unmaintained/unsound warnings. The separately pinned consumer's
  lockfile reported no vulnerabilities. These scans describe dependency
  advisories, not confirmed exploitability in this application.
- The Studio lockfile update resolves 21 of those vulnerability reports by
  upgrading `h2`, `libz-sys`, `openssl`, `plist`, `quick-xml`, `rustls` and
  `rustls-webpki` within existing manifest constraints. A repeat audit reports two
  remaining vulnerabilities and 23 unmaintained/unsound warnings; do not treat
  the result as release-ready.
- [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459.html)
  concerns the bundled SQLite version when opening an attacker-controlled database
  and WAL pair. The previous Studio build reached `libsqlite3-sys` 0.30.1 through SQLx
  0.8.6; the advisory's fixed bundled version is 0.39.0 or later. Verify the
  actual database trust boundary and a compatible upstream upgrade or other
  mitigation before release. As checked on 2026-11-13, the latest published
  SQLx 0.9.0 still requires `libsqlite3-sys <0.38`, so that upgrade alone would
  not reach the fixed version. SQLx supports dynamic SQLite linkage, but that
  requires a patched system library on every target and has not been adopted or
  verified here. See [SQLx SQLite linkage](https://docs.rs/crate/sqlx-sqlite/0.8.6).
  A feature-tree check confirmed the previous build selected `libsqlite3-sys/bundled`,
  whose source declares SQLite 3.46.0. `bootstrap` opens `ARUVI_DB_PATH`, then
  the saved desktop override, then the application data directory, and enables
  WAL mode. In the running worktree container `/data` is owned by `aruvi`, mode
  0755, so other container users cannot write the database directory; Docker
  administrators and the owning service account still can. The isolated native
  test data directory is mode 0700. These observations do not establish the
  permissions of a user's desktop override or any other deployment, and they do
  did not fix the bundled SQLite vulnerability. Do not open untrusted database/WAL
  pairs; protect both the database directory and override configuration.
- [RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html)
  reports an RSA timing issue. `rsa` 0.9.10 appears in the lockfile, but `cargo
  tree --target all -i rsa` printed no path for Studio's selected features. This
  is not a claim about every possible build configuration.
- Docker Desktop's shared filesystem had approximately 1.2 GiB free, so compiler
  artifacts were stored on the Mac filesystem using the same pinned Linux Rust
  toolchain and build dependencies. The first test run put temporary test data on
  the Mac-shared mount and failed an atomic-rename secrets test; with test data on
  Docker's native filesystem, 151 tests passed and one live test was ignored.
  The release binary built with `--locked`, its frontend assets matched the normal
  container build, and the matching binary was packaged with the existing runtime
  dependencies and deployed to the isolated worktree Compose project. The browser
  suites passed (20 remote, one CI, 19 workflow cases), as did real Model Host
  coding and browser speech checks. Native desktop and Windows dependency paths
  remain unverified. No other products' data were pruned.

## Complete staged packet details checkpoint

- Review packets now include every staged node's full details in the human
  readable change section and in `draftNodes` in the structured change set.
  These remain available when manual edits clear the latest pending model plan.
  Pending model actions are labeled separately. The packet explicitly says the
  draft is not a complete catalog snapshot and that missing nodes do not imply
  deletion; it does not claim to reconstruct an exact database diff.
- Tests cover manual edits, preservation of node details, HTML escaping and the
  warning against inferred deletion. The persisted catalog remains unchanged by
  export; approval is still a separate operation. macOS and Linux each passed
  174 Rust tests (one live test ignored), all browser suites passed, and a real
  7B browser repository-analysis and packet-download fixture passed.

## Shared desktop review packet checkpoint

- Active desktop planner sessions now request the same backend packet used by
  browser and MCP, then use the existing native file save/reveal flow. The
  request includes the visible draft and selected node; the service rejects a
  changed tree or missing selection instead of exporting a stale packet.
- The packet now has section links, readable action summaries, and a self-contained
  SVG hierarchy plus the full accessible tree. The diagram shows at most 100
  nodes, while the full tree remains in the document. The older frontend renderer
  is retained only for export without a session. Its Mermaid layout and historical
  action summaries are not byte-for-byte identical to the shared output.
- The frontend build, 90 frontend unit tests, four headless planner flows, and
  174 Rust tests each on macOS and Linux passed (one live test ignored). A real
  7B browser workflow generated and downloaded the packet before MCP confirmation.
  The native desktop UI remains unverified because the Mac was locked.

## Browser and MCP design-review packet checkpoint

- The Rust planner service can generate a standalone HTML review packet from a
  staged session. The authenticated browser downloads it, and MCP action
  `export_planner_review_packet` returns the filename and HTML. It includes the
  staged tree, bounded current catalog context, validation issues, pending
  actions, and review/approval sections. Export does not apply changes or write
  a server file. User-provided content is HTML-escaped; no external scripts are
  loaded. If manual edits have cleared the pending plan, the tree remains present
  and the packet explicitly notes that pending actions are unavailable.
- Desktop now uses the shared backend renderer for active sessions and retains
  native file/reveal behavior. A stale visible tree or missing selected node is
  rejected before export. The old frontend renderer remains as a no-session
  fallback. The shared renderer adds an offline SVG hierarchy, section navigation
  and readable action summaries, but it differs from the older Mermaid styling
  and cannot reconstruct pending action details after manual edits clear the plan.
  Native UI verification and complete removal of the fallback remain open. A real 7B browser fixture
  analyzed a disposable repository, downloaded the packet, and confirmed the
  staged design through MCP. Tests cover authorization, missing drafts, HTML
  escaping, MCP output, browser download and unchanged catalog before apply.
- macOS and Linux each passed 174 Rust tests (one live test ignored); the browser
  suites passed one smoke, 21 remote, one CI and 19 workflow cases. A real 7B
  coding and token-limit MCP check passed on the rebuilt branch.

## Shared planner validation checkpoint

- The Rust planner service now computes draft readiness, node counts, duplicate
  sibling warnings and empty-branch warnings using the existing desktop rules.
  `aruvi_planner` exposes `validate_planner_draft`, and the authenticated browser
  can request and display the result. The browser marks its result stale after
  its own draft changes; another client can change a session after validation.
- Tests cover empty and duplicate trees, authentication, persisted draft state,
  matching HTTP/MCP results and the browser interaction. The desktop frontend
  now requests the shared Rust validation command for its displayed tree, with
  its existing local calculation as a fallback while the command is pending or
  unavailable. Headless desktop-frontend tests cover both the command result
  and existing planner workflows; native UI verification remains open because
  the Mac was locked. Design-review packet export and other parity gaps remain
  open. The desktop command accepts legacy tree nodes without evidence and uses
  the same metadata fallback as the previous frontend calculation.
- For the desktop integration checkpoint, macOS and Linux each passed 173 Rust
  tests (one live test ignored); 90 frontend tests and four headless desktop
  planner flows passed. The rebuilt branch passed a real 7B coding MCP check.
- At the earlier web-validation checkpoint, macOS and Linux each passed 172 Rust tests (one live test ignored); browser
  suites passed one smoke, 21 remote, one CI and 19 workflow cases. The real 7B
  browser repository-analysis and MCP confirmation flow also passed.

## OpenAI-compatible request validation checkpoint

- Ordinary, JSON-object and streaming completion calls now consistently reject
  blank model IDs, empty message lists, non-positive explicit token limits and
  non-finite temperatures before network I/O. Tests use an unreachable endpoint
  to verify that each mode returns input errors rather than sending the request.
  Provider-specific finite temperature ranges remain provider-validated.
- The client suite passed 32 tests; Studio passed 171 tests each on macOS and
  Linux (one live test ignored). The independent Git consumer pinned to
  `b460a7f77ee2ed835d2ebc486504eeef71475889` passed 11 tests on macOS and in
  network-disabled Linux with vendored dependencies. The rebuilt branch passed
  a real 7B Model Host coding and token-limit check through MCP.

## JSON mode capability checkpoint

- The shared `ModelGateway` trait now exposes
  `supports_json_object_completion()`. It defaults to false for existing custom
  implementations and returns true for the OpenAI-compatible transport. This is
  transport support only; an endpoint or model can still reject JSON-object mode.
  Anthropic reports false and continues returning `UnsupportedOperation`.
- The crate's 31 tests passed. An independent Git consumer was repinned to
  `fcd94c6a2490689436da800da5c870cb0a7b64bd` and its 10 locked, offline macOS
  tests passed, including trait-object capability checks for both providers. The
  same independent consumer passed on Linux with vendored dependencies and
  networking disabled. Studio's Linux and macOS suites each passed 170 tests
  (one live test ignored). This snapshot remains a provisional Git pin, not a release. Real 7B Model Host
  coding MCP and browser repository-analysis/confirmation tests passed after
  rebuilding the branch image.

## Planner action validation checkpoint

- Planner responses reject unknown action types and reject a mixture of staged
  draft changes with workflow operations or status reports. Previously the draft
  application path could silently skip those other actions. Repository analysis
  additionally rejects action types outside its supported design operations.
  Bounded correction requests include the validation error, and no partial plan
  is staged from an invalid response. Tests cover mixed actions, supported
  report-tree combinations and model correction of unsupported actions.
- Validation: macOS and Linux each passed 170 Rust tests (one live test
  ignored), all browser suites passed, and the real 7B browser repository
  analysis and MCP confirmation fixture passed.

## Repository snapshot privacy checkpoint

- Repository analysis no longer sends the configured remote URL or absolute
  local path to the model, its request trace, or request snapshot. A simulated
  provider asserts that a URL containing credentials and a query token, and the
  local fixture path, do not appear in the actual request. Preferred files are
  selected from the existing non-hidden, non-symlink tree instead of following
  a preferred filename symlink into a hidden file. A regression test covers a
  README symlink to a hidden file.
- The browser identifies the data categories sent to the configured model.
  File paths, README excerpts, manifest summaries and product/draft content can
  still contain sensitive information; these changes are not general secret
  detection or a guarantee against a concurrently modified filesystem. The model
  prompt treats repository text as untrusted, but prompt injection is not proven
  impossible. Review the workspace and provider before analysis.
- On 2026-11-13 the macOS and Linux suites each passed 169 tests (one live test
  ignored), all browser suites passed, and the disposable real 7B browser
  repository-analysis and MCP confirmation flow passed with the reduced snapshot.

## Real Model Host repository analysis checkpoint

- `bash scripts/test host-planner --repository --browser` drives an actual
  headless browser against a disposable Studio container and synthetic inventory
  repository. It uses the local 7B model, checks a staged inventory area is shown,
  verifies the catalog is unchanged before confirmation, confirms through MCP,
  and checks the resulting persisted area. The API-only variant is
  `bash scripts/test host-planner --repository`; each test removes its fixture.
- Two initial 7B attempts returned draft-node objects with nested action types.
  The old parser silently discarded those actions. It now rejects a response if
  any action lacks a top-level type, preventing partial or empty success, and
  repository analysis asks for a corrected envelope at most twice. A mock
  provider test covers recovery and draft persistence. The prompt includes a
  concrete action example; subsequent real API and browser runs both passed on
  their first model response. These are narrow, nondeterministic observations,
  not a quality guarantee for other codebases, models, or partial plans.
- macOS and Linux Rust suites each passed 168 tests, with one live test ignored.

## Repository analysis parity checkpoint

- The browser planner can load registered workspaces and request repository
  analysis for its selected product and draft node. The UI states that a snapshot
  is sent to the configured model. The authenticated server operation is the same
  Rust service used by MCP and desktop; it stages results for review rather than
  immediately changing the product catalog.
- An isolated simulated provider test exercises authorization, a missing
  repository, successful draft persistence, and the unchanged product catalog.
  Browser tests cover product selection and disabling controls while analysis is
  pending. Repository scanning or model failures now keep the cached planner
  session aligned with already persisted seed/selection state. Native desktop
  interaction remains unverified.
- Validation on 2026-11-13: macOS and Linux suites each passed 167 tests
  (one live test ignored); browser suites passed one smoke, 21 remote, one CI,
  and 19 workflow cases. A real 7B Model Host planner proposal and confirmation
  also passed through MCP after the rebuild.

## Real Model Host planner checkpoint

- `bash scripts/test host-planner` creates a disposable Studio fixture, binds the
  registered `qwen25-coder-7b-q4` Model Host provider/model explicitly, creates
  a product, requests an inventory product area through MCP, checks a model
  completion and staged draft, verifies no area exists before confirmation, then
  confirms and checks the stored area. It removes its fixture and socket volume.
  The host can be selected by the optional path argument; `ARUVI_CODING_TEST_MODEL`
  selects an installed model. This is a nondeterministic real-model test, not a
  guarantee of planner quality or evidence for every model and operation.
- On 2026-11-13 the first 7B run returned a malformed final envelope, and 15B
  hit the 1,800-token limit. Studio now retries malformed planner envelopes at
  most twice within the existing six-step limit, asking the model to correct its
  own response; it does not invent or commit actions. A mock provider checks both
  successful recovery and the retry bound. After the change, two 7B runs staged
  and confirmed the requested area; the second recorded two model calls and one
  format retry. A token-limit error is still reported, not retried or accepted.
- Explicit planner provider/model choices now fail validation if unavailable or
  ambiguous instead of silently using another default provider. Regression tests
  exercise valid and invalid explicit selections; defaults still apply when no
  explicit choice is supplied. This avoids accidentally sending prompts to an
  unintended provider. Existing configurations with an unregistered or disabled
  explicitly selected pair now need to select an enabled, registered model.
- The rebuilt worktree image passed 166 Rust tests on each of macOS and Linux
  (one live-provider test ignored), the browser smoke, 20 remote, one CI and 19
  workflow tests. The real planner checks above use a separate disposable database.

## Planner concurrency checkpoint

- Browser, MCP and native planner mutations sharing one `PlannerService` now
  serialize by session, including draft edits, settings, clear, repository analysis,
  and text and voice turns. Other sessions remain independent. A regression test
  checks that concurrent edits both persist and that an unrelated session is not
  blocked. This prevents a stale cloned draft from overwriting another request in
  the same server process.
- This is not database-level concurrency control: independently running server
  processes pointed at the same SQLite database retain separate caches and can
  overwrite each other. A multi-process revision or locking protocol, atomic
  persistence and end-to-end conflict testing remain open before claiming broader
  multi-client safety. Voice and model calls serialize other edits to that session
  for their duration.
- Validation on 2026-11-13: macOS and Linux library suites each passed 164
  tests (one live-provider test ignored). The rebuilt isolated worktree container
  passed the browser smoke, 20 remote, one CI and 19 workflow cases; the real
  Model Host 7B coding MCP smoke also passed.

## Iterative workflow execution checkpoint

- Automatic workflow stages now return the next stage to an iterative driver
  instead of recursively polling the entire preceding stage chain. Coordinator
  review retains its one-stage bypass and approval gates still stop execution.
  This avoids a reproducible default-stack overflow during the twelve-stage
  automatic test-review and Git-delivery workflow. Repository preflight errors
  mark the actual current stage failed; a targeted regression test verifies this.
- On 2026-11-13 the macOS Rust library suite passed 176 tests with one live
  test ignored using the default test-thread stack. The existing end-to-end
  workflow test reproduced the overflow before the change and passes afterward.
- The worktree container remains on the preceding image: Docker's shared virtual
  disk has under 1 GB available. Rebuild and browser/MCP workflow validation of
  this change remain necessary once sufficient space is available. Other projects'
  containers, volumes, and caches were not removed to make room.

## Atomic planner application checkpoint

- Applying a staged planner design now uses one SQLite transaction for product,
  area, capability and work-item changes, conversation entries, and clearing the
  staged session. The cached session changes only after the database commit.
  Failure-injection tests cover a late hierarchy error and a failed assistant
  conversation insert, verifying catalog changes roll back and the draft remains
  available for retry.
- This fixes partial application within a single server request; it does not solve
  stale planner caches or concurrent writers in separate server processes. Existing
  catalog matching and the creation of new child nodes are unchanged.
- On 2026-11-13 the macOS Rust library suite passed 176 tests with one live
  test ignored using `RUST_MIN_STACK=16777216`. A default-stack run aborted in a
  workflow test with stack overflow; it is not evidence of a passing default run.
  A real `qwen25-coder-7b-q4` Model Host planner proposal and confirmation
  passed over MCP in an isolated fixture (two model calls, one format retry).
  Browser suites passed one smoke, 21 remote, one CI, and 19 workflow cases.
- Rebuilding filled Docker's shared virtual disk and the worktree server initially
  failed with a SQLite I/O error. Removing only obsolete AruviStudio build-cache
  records restored free space; the existing worktree volume was retained and the
  rebuilt container restarted healthy. The dynamically assigned port can change.

## Independent client revalidation

The separate consumer fixture now pins Studio commit
`0ba3aa08b2840adbb327b435042eed86b2f076b9`, including the recent shared-client
error handling. After vendoring, its network-disabled build and 20 tests passed.
Its non-root, read-only Linux probe then reached the real Model Host and passed
model discovery, completion, streaming and token-limit handling with
`qwen25-coder-7b-q4`. This verifies the pinned revision; later client changes
require a new pin and revalidation. No release was published.

## Real Model Host new-module workflow

On 2026-11-14, two disposable MCP workflows used the native Model Host's
`qwen25-coder-7b-q4` to create and export `sumEven` in a new JavaScript module.
The ordinary profile wrote only an export referencing an undefined function.
Its configured `node --check` syntax gate passed, but the separate networkless
behavioral assertions failed and verified that the disposable Git remote was
unchanged. This independent review is part of the test fixture, not an
automatic general Studio workflow gate; a real workflow needs an appropriate
project test command and review before approval.

One subsequent run with the coding agent's JSON-object output enabled passed
the syntax and independent behavior checks and delivered the checked module to
the disposable local Git remote. It also modified the fixture README, which the
task-specific assertions did not evaluate. One run per profile does not prove
relative reliability or cover arbitrary generated changes. Neither run used a
real external Git service.

## Model Host credential scope review

The validation host checkout at `583b730` applies the same authorization
middleware and bearer token to `/v1` inference and `/api/models` registration,
installation, loading and unloading. The inspected main checkout at `6edb849`
also shares its middleware across inference and management routes. This is a
source review, not proof of the revision or settings of every deployed host.
Studio's setup helper stores that token, so its secret-store readers and anyone
with both the token and host network access must be trusted with host management.
Neither an inference-only token nor an independently enforced proxy has been
validated here. Host deployment and authorization were not changed.

## DeepSeek desktop presets

On 2026-11-14, the desktop model presets were updated to `deepseek-flash` and
`deepseek-v4-pro`, the model IDs in [DeepSeek's current API guide](https://api-docs.deepseek.com/).
The old `deepseek-chat` preset was listed for retirement in the provider's
[V4 announcement](https://api-docs.deepseek.com/news/news260424/); the older
coder preset is also no longer a current recommended model. Existing model
definitions and agent bindings are not migrated automatically. Users should
verify model availability, capabilities and pricing before changing bindings.
The frontend build and nine mocked desktop provider checks passed. An
unauthenticated `/models` request returned 401 at both root and `/v1`, which
does not validate either authenticated endpoint or a real model call.

## DeepSeek standalone voice client

DeepSeek's November 2026 voice APIs use dedicated `/v1/tools/asr` and
`/v1/tools/tts` routes, not the OpenAI-compatible audio routes. The shared
library now has an explicit client for multipart transcription and buffered WAV
generation, with bounded inputs/responses, sensitive bearer headers, redirect
rejection and sanitized errors. Synthetic HTTP fixtures verify request shape,
voice selection and a 429 without response-body leakage. DeepSeek's service
enforces audio codec and duration; unknown-length WAV responses cannot prove
complete synthesis. Studio selects this client through the explicit speech IDs
`deepseek-voice-transcription` and `deepseek-voice-synthesis`; these are Studio
selectors, not DeepSeek model IDs. Transcription automatically detects language
and ignores the locale hint. Synthesis supports `stella` and `tide`, and rejects
speed control. All 35 isolated workflow tests passed, including synthetic
transcription via API and MCP and synthesis via browser, API and MCP. Native
speech-service tests passed eight cases with one local Whisper case ignored.
No live DeepSeek voice call or physical audio test has been made.
Browser speech generation now offers optional voice and speed fields. An
isolated fixture verified DeepSeek `tide`, a compatible provider's voice and
speed, and DeepSeek's unsupported-speed error; all 35 workflow cases passed.
This does not establish voice availability on arbitrary providers.
Desktop model setup now includes a transcription preset, and Settings and
planner recognize the selector even without capability tags. The frontend build,
five planner selection tests and ten mocked desktop provider checks passed;
native-window and real-provider acceptance remain open.
Desktop Settings also preserves a saved speech selector while the model list
loads or when the selector is not registered locally; changing the provider
clears the unsaved model selection. The frontend build and eleven mocked
desktop provider checks passed, including delayed model loading. The provider
and model settings are saved separately.
DeepSeek voice selectors now ignore surrounding whitespace and ASCII case,
matching desktop model recognition. Its 8 MiB transcription limit is checked
before base64 decoding as well as by the shared client; other Studio
transcription retains its 32 MiB limit. Nine native speech tests passed with
one local Whisper case ignored, and all 35 isolated workflow tests passed with
mixed-case DeepSeek selectors through the simulated API and MCP fixture.
Known DeepSeek voice selectors and local Whisper providers are excluded from
automatic agent text fallback. New agent bindings reject voice-only selectors;
an existing invalid binding fails explicitly rather than silently choosing a
different model. This guard does not classify arbitrary model capability tags
as voice-only. A native test covered fallback, rejected binding and legacy
binding behavior; the frontend build, eleven mocked desktop provider tests,
and all 35 isolated workflow tests passed. MCP tool discovery now describes
the DeepSeek voice selectors and their constraints.
Planner and browser chat automatic selection also skip known voice-only
selectors; planner additionally excludes local runtime providers. Explicit
voice-selector text requests are rejected in buffered Studio model calls,
desktop streaming and browser chat. The frontend build, six planner picker
tests, native planner resolution test and all 35 isolated workflows passed,
including simulated browser and MCP chat rejection. Other models are not
classified as voice-only solely from capability tags.
When neither provider nor model is supplied to browser chat or planner chat,
Studio now prefers the first enabled provider that has an enabled non-voice
model, rather than stopping at a voice-only provider. Explicit provider and
model inputs keep their prior routing behavior. A native selection test and all
35 isolated workflow cases passed; the fallback does not prove the selected
provider is reachable or that its model is suitable for the requested task.

## Shared-client example pin

The client README's Git dependency example now matches the independent
consumer's `0cabaeb392db9c88d1aecea29f1c0296dca9254e` manifest and lockfile.
The previous example pointed to an older commit, predating some behavior
described by the current README. The three revisions were compared locally;
this documentation correction does not publish a release or retest live
providers. The independently tested pin remains provisional.

## MCP provider HTTP error metadata

Studio now preserves a shared-client provider HTTP status through its buffered
model adapter and remote speech errors. MCP tool error results include an
optional `structuredContent.provider_http_status` while retaining the existing
text and `isError` flag. The upstream response body is not included. The value
is an upstream status, not an automatic retry recommendation; provider errors
without an HTTP status omit it. Browser HTTP status behavior is unchanged; web
and desktop streaming error events include an optional `provider_http_status`
when the provider returned an HTTP error. Targeted Rust tests and all 34 isolated workflow tests
passed; the MCP provider fixture validates end-to-end 429 cases for buffered
chat, remote transcription and remote speech generation without returning the
synthetic provider body. The web stream fixture and native Tauri mock-runtime
test also verify the 429 field and body redaction; the desktop cancellation
test verifies the field is omitted without an upstream HTTP status. This is
simulated-provider coverage, not a live rate limit or native-window test.

## Independent shared-client voice probe

On 2026-11-14 the independent consumer advanced to `3b97f0aaeb9293868b7d04deb6d7aa3c60e1f989`.
All 21 tests passed in a vendored, network-disabled Docker build, including a
simulated DeepSeek voice call. A non-root read-only probe passed discovery,
completion, streaming and token-limit checks against the 7B coding worktree;
against the integration host it passed those text checks with
`qwen-05b-comparison` and synthetic `piper-ljspeech` to `whisper-tiny-metal`
speech. The initial request for voice models on the coding-only host failed
because its model list contains no voice entries; neither host was reconfigured.
The helper now classifies selected known failures without printing child output.
These checks do not establish live DeepSeek voice or physical-audio behavior.

The separate Git-pinned consumer now exercises synthetic speech generation and
transcription as optional public `ModelGateway` operations. With the client
pinned to `0cabaeb392db9c88d1aecea29f1c0296dca9254e`, its 20 offline tests
passed; a non-root, read-only Linux probe reached the existing Model Host
integration environment and passed text discovery/completion/streaming and a
`piper-ljspeech` to `whisper-tiny-metal` round trip. This uses synthetic English
audio, not a physical microphone or audible playback. The host deployment was
not reconfigured.

## Empty completion handling

OpenAI-compatible buffered text and JSON-object completions now reject an empty
text result instead of reporting it as success, matching the existing streaming
and Anthropic behavior. This changes behavior for callers that previously treated
an empty answer as valid. All 52 standalone client tests passed, including both
buffered modes. All 33 isolated workflow tests passed, including web and MCP
error reporting against a simulated empty-response provider.

## Shared-client debug payloads

Debug formatting for chat messages, speech and transcription requests, and
completion responses now reports payload sizes without printing their contents.
Serialization, fields, provider metadata and Studio telemetry are unchanged and
must still be handled appropriately by consumers. All 51 standalone client
tests passed, including synthetic redaction checks.

## Model Host setup in provider UI

The desktop quick start includes an Aruvi Model Host preset with a blank endpoint
and masked token field; the browser provider form explains that the address must
be reachable from the Studio server. Neither assumes a fixed port or configures
the host automatically. Eight simulated desktop provider checks and 124 frontend
unit tests passed; real native-window interaction remains unverified.

## Studio transcription upload bounds

Studio now applies the existing 32 MiB decoded-audio limit to remote as well as
local transcription, checking base64 size before allocation and decoded size
before upload. This is a new limit for desktop remote transcription; HTTP request
limits may be lower, and providers may impose their own limits. The reusable
client does not impose this Studio-specific upload limit. Focused tests cover
both bounds, malformed base64, and rejection before network access. A real MCP
speech generation/transcription round trip passed after the branch rebuild.

## Desktop provider key entry

Desktop provider creation and rotation inputs now mask typed credentials and
clear their input state on close; successful rotation also clears it. The
frontend build, 124 unit tests and seven simulated desktop provider checks
passed. Masking does not establish native-window or keychain behavior, which
remain separate validation items.

## Browser provider credential rotation

Browser key rotation now sends the opaque credential revision and completion
profile it loaded; the backend checks these along with the provider fields before
storing a new secret. A stale browser gets a conflict and keeps its typed input.
For compatibility, older API clients may omit the revision and therefore do not
receive this stale-credential protection. In an isolated run all 32 workflow tests
passed, including a second client rotating before the browser save. The first run
also exposed a stale synthetic voice fixture expecting `en-US`; it was updated to
verify the normalized `en` multipart field before the passing rerun.

## Browser example-catalog settings

The Routing page exposes the desktop's hide-example-products preference and
seed/repair action. Changes use authenticated Rust endpoints and compare the
previous setting value so a concurrent MCP edit is not silently overwritten;
seed/repair calls the same catalog service as desktop and MCP. The backend test
covers authentication, conflicts, persisted settings and repeat seeding. All 27
isolated browser tests passed, including an MCP edit between browser load and
save and a confirmed seed/repair action.

## Remote speech locale compatibility

Studio converts locale hints such as `en-US` and `pt_BR` to their primary
language component for OpenAI-compatible transcription, and omits `auto` or
empty hints. The reusable transport still sends its caller-provided language
unchanged. This matches Studio's existing local Whisper locale behavior and the
[OpenAI transcription API](https://developers.openai.com/api/reference/resources/audio/subresources/transcriptions/methods/create)
language-code guidance; a provider that relies on regional subtags will now
receive only the primary language through Studio. Synthetic multipart and locale
unit tests passed. Actual provider language support and transcription quality
remain provider/model-specific.
A real MCP speech round trip using `en-US`, `piper-ljspeech` and
`whisper-tiny-metal` passed on 2026-11-14 with synthetic audio.

## Shared-client embedded error handling

Anthropic streaming now also rejects a non-null error field in any event, even
when the event has another type and partial text has already been emitted. The
returned error omits the provider body. All 59 standalone shared-client tests
passed, including synthetic ping, message-delta and unknown-event failures;
a separate browser workflow then verified partial text is marked incomplete,
the error is shown without private provider details, and telemetry marks the call
failed. The full 47-case isolated workflow suite passed after correcting an initial
assertion that targeted the separate error bubble instead of the partial bubble.
This is fixture coverage, not live Anthropic acceptance. The worktree image was
rebuilt and restarted healthy; Chrome verified authenticated MCP access on its
published port and rejection of missing credentials and cross-origin requests.

Anthropic completion, both providers' model discovery and OpenAI-compatible
transcription now reject successful HTTP JSON responses that contain a non-null
provider error, even if partial text or model data is also present. Errors do not
include the provider's response body. OpenAI-compatible text and stream paths
already checked embedded errors. All 50 standalone shared-client tests passed
on 2026-11-14 with local fixtures; this is not live-provider validation.

## Desktop and MCP database settings parity

Desktop and MCP now share Rust operations for database health, active path and
path overrides. Their validation and whitespace handling are consistent. The
settings inventory in `web-parity-audit.md` distinguishes MCP coverage from
browser controls and records container path and restart limitations. This does
not establish parity for all settings or validate a real database migration.
The desktop settings tests and an MCP validation/persistence round trip passed;
the native Rust library suite passed 229 tests with six ignored on 2026-11-14.

## Desktop patch-review checkpoint

Desktop Copilot now previews each proposed file through the Rust repository
service, displays the complete patch, and applies only against the reviewed
file hash and existence state. It rejects duplicate targets and avoids applying
proposals after a workspace change. Files are applied individually, so an error
can leave earlier files applied; editor buffers with unsaved changes are still
protected. Native-window acceptance is pending access to the locked Mac.

On 2026-11-14, the frontend build and 108 unit tests passed, as did four mocked
desktop browser checks and six native repository-service tests. The mocked
browser checks are not a substitute for applying a patch in a native window.

A follow-up rejects a whole desktop proposal when any target has malformed
fields, rather than silently dropping the bad entries and presenting a partial
proposal. The frontend build, 115 unit tests and the mocked Copilot browser
check passed. Native patch application remains unverified.

Desktop review and application reject path spellings containing dot segments,
empty segments or backslashes. The backend also compares file identities against
open editor paths, covering existing symlinks and hard links; dirty aliases block
application and clean aliases are refreshed. For a new target, dirty open buffers
must be saved or closed first. Identity checks and writes are separate filesystem
operations, so external concurrent renames or replacements can still race them.
Open editor buffers in other registered repositories are included in the identity
check and refreshed through their owning workspace. Windows requires native
validation. On the Mac case-insensitive temporary filesystem, a Tauri mock-runtime
IPC test verified case variants and cross-workspace hard links, then previewed a
patch, rejected a stale base and successfully applied the unchanged base. This
is not a native-window interaction test.
On 2026-11-14, the native symlink/hard-link test, 123 frontend tests,
the frontend build and a mocked desktop Copilot browser check passed.
A cross-workspace follow-up passed the native hard-link identity fixture and all
124 frontend tests, including dirty-buffer protection and clean alias refresh.

## Open design questions

- Decide whether to move the Git-pinned client to a separately maintained
  repository, and establish release and semantic-versioning policy.
- Determine whether native model-host loopback forwarding from Docker is an
  intentional supported network path and how narrowly to provision its token.
- Establish provider-specific requirements from official protocol documentation
  before implementing them. Do not equate ChatGPT subscriptions with API access.
- Preserve the previously audited planner concurrency and parity gaps; this goal
  does not imply those have already been solved.

## Agent run failure checkpoint

On 2026-11-14, agent preparation and successful-output persistence failures were
changed to mark the already-created agent run as failed and record the error.
A database failure during that status update, process termination, or task
cancellation can still leave a running record requiring recovery. A coding-stage
fixture forces a preparation database error before any model call and an output
artifact insertion failure after execution; both produce failed runs. The full
native library suite passed (261 passed, 7 ignored). After removing 30 explicitly
identified, unshared old Studio build cache entries, the branch image was rebuilt
from commit a53fe35 and deployed to the isolated worktree. Both services were
healthy, and all 49 isolated browser/MCP workflow checks passed against the new
image. The worktree port is dynamic; obtain the current address with
`bash scripts/env worktree status`. These checks use test providers and do not
replace the outstanding native-window and physical microphone acceptance.

## Shared-client adoption pin checkpoint

On 2026-11-14, the README's consumer example was corrected to the independent
fixture's existing Git revision `873617965bdf455f4cd89accea64cb1b3b69931b`.
The client Rust source at that revision matches the current source; this is not a
published release. The independent consumer passed 27 native tests with its
locked dependencies offline, and its native probe passed discovery, completion,
streaming and token-limit checks against the real 7B coding host. The probe used
the existing management-scoped credential and did not test cloud providers.
The consumer test entry point now checks that the README, manifest and lockfile
pins agree. Temporary mismatched README and lockfile controls were rejected.

## OpenAI transcription language shape

On 2026-11-14, the shared OpenAI-compatible client was updated for the
[OpenAI transcription contract](https://developers.openai.com/api/docs/guides/speech-to-text):
`gpt-transcribe` on the official HTTPS endpoint sends a supplied language hint
as `languages[]`, while legacy models and other endpoints retain `language`.
Consumers of compatible proxies can explicitly choose either field. A simulated
multipart endpoint verified the array request and exclusive field selection;
legacy multipart coverage and all 62 shared-client tests passed. Two Studio
transcription language tests also passed. This is contract-fixture coverage,
not a live OpenAI transcription; proxy support and language codes remain the
operator's responsibility. The rebuilt worktree image passed all 49 isolated
browser/MCP workflow tests, and its services restarted healthy. The independent
consumer was advanced to `12791e9fcd018ea4847ff7a2591535d4de07914e`: 28 native
offline tests passed, including an array-format proxy request, and its native
probe passed real 7B host text and streaming. The same pin subsequently passed
all 28 Linux consumer tests with the build's test step network-disabled. A
non-root, read-only Linux probe reached the existing native integration host:
`qwen-05b-comparison` passed text discovery, completion, streaming and token
limit checks, and synthetic English speech generated by `piper-ljspeech` was
transcribed by `whisper-tiny-metal`. This does not test a physical microphone,
playback, other languages or live OpenAI transcription.

## Provider transcription language format

Studio now exposes the shared client's `auto`, `singular` and `array`
transcription language formats per OpenAI-compatible provider in browser and
desktop model controls and via MCP get/set actions. Automatic retains existing
behavior; overrides support compatible proxies. Invalid settings fail closed,
the browser detects stale edits, and deleting a provider removes the setting.
Desktop settings writes remain last-write-wins. Local Whisper and DeepSeek's
separate voice transport do not use this field.

On 2026-11-14, the native suite passed 267 tests with seven ignored, the
frontend build and 128 frontend tests passed, and all 51 isolated browser/MCP
workflows passed. A simulated provider verified the array field through the
browser and MCP; a native desktop-command test verified it from the desktop
command, and a mocked desktop UI test verified the selector. A separate real
Model Host synthetic speech/transcription check passed using automatic mode.
Live third-party transcription, physical audio and native-window interaction
remain unverified.

The first worktree restart failed with SQLite disk I/O because Docker's shared
disk was full. Removing selected unshared Studio build entries and Studio's
Rust target cache recovered space, and the app restarted healthy. A read-only
SQLite `quick_check` returned `ok`; this is not a full data audit. Docker still
reported approximately 360 MB available, so subsequent builds may fail until
capacity is increased or more authorized cleanup is performed.

## Dependency revalidation after provider configuration

On 2026-11-14 at branch revision `7329e27`, `npm audit --audit-level=high`
reported zero vulnerabilities. Cargo audit against the locally cached RustSec
database at `4ef2df8e806a65e2f1ecc14f56f51249062b23d6` reported one Studio
lockfile vulnerability (`RUSTSEC-2023-0071` in `rsa` 0.9.10), 13 unmaintained
warnings and two unsoundness warnings. The local advisory database commit
matched RustSec's remote `main` at the time of the check. The all-features,
all-targets dependency tree for this manifest selected no RSA path; this is
not a binary audit or a guarantee for another manifest or future features.
The independently pinned consumer lockfile reported no advisories or warnings.
The JSON scans explicitly skipped yanked-package checks. The SQLx vendor
provenance check passed, but the audit does not review the locally patched SQLx
source. These findings and the cross-platform review remain open for release.
The Mac console still reported locked during this check, so native-window and
physical microphone acceptance were not run.

## Transcription provider-only override

When `ARUVI_SPEECH_PROVIDER_ID` names a different nonblank provider from the
saved transcription provider and no environment model is supplied, the saved
model is no longer reused with the new provider. The selected provider's
automatic model selection applies instead. Matching providers and model-only
saved defaults without a saved provider retain their existing behavior; an
explicit environment or request model remains supported. This changes the
previous browser behavior for a conflicting provider-only override and the
newly unified desktop/MCP behavior. Operators who intentionally use the same
model name across providers can set `ARUVI_SPEECH_MODEL_NAME` explicitly.

On 2026-11-14, a focused native resolver test and a disposable simulated-provider
fixture passed for browser and MCP with provider-only and provider-plus-model
overrides, explicit requests, and a different explicit provider. All 50
isolated browser/MCP workflow checks passed; the rebuilt worktree was healthy.

## Blank transcription locale parity

On 2026-11-14, desktop and MCP transcription were aligned with the browser API
when a request supplies an empty or whitespace-only locale: each falls back to
its saved locale. A native desktop-command fixture and a simulated provider
accessed through browser API and MCP verified that a saved `ta-IN` produces the
`ta` multipart hint. All 50 isolated browser/MCP workflow checks passed, and
the rebuilt worktree services were healthy. These are synthetic requests, not
native-window or real Tamil recognition tests. Browser-only speech environment
overrides previously had different precedence from desktop and MCP; the
subsequent checkpoint below records the alignment.

## Transcription environment precedence

Browser API, desktop and MCP transcription now share the browser's existing
default precedence: explicit nonblank request values, then environment values
when present, then saved settings. A present blank environment value continues
to suppress its saved counterpart. An explicitly selected different provider
does not inherit the configured model. This changes desktop and MCP behavior
when `ARUVI_SPEECH_PROVIDER_ID`, `ARUVI_SPEECH_MODEL_NAME` or
`ARUVI_SPEECH_LOCALE` is set; deployments relying on the old divergence should
review their environment before upgrading. The current branch environment did
not define these keys when checked. Native speech playback settings are separate.

On 2026-11-14, a desktop command ran in a separate process with environment
overrides and conflicting saved settings. A disposable Linux server and a
simulated provider verified the browser API and MCP default path, explicit
overrides, and a different provider without the configured model. All 263
native library tests passed with seven ignored; all 50 isolated browser/MCP
workflow checks passed. These checks do not establish native-window interaction
or live external-provider recognition. A separate disposable fixture used the
real integration Model Host's synthetic Piper speech and Whisper transcription
through browser-configured server defaults and MCP; it did not set environment
overrides or use a physical microphone.

## Real coding retry guidance checkpoint

On 2026-11-14, the rebuilt worktree passed a real `qwen25-coder-7b-q4` MCP
coding completion with independent JavaScript assertions and a token-limit
error check; authenticated browser streaming also returned model output.
Three disposable extend-module workflow attempts did not complete delivery.
The ordinary profile failed its configured test command after the model first
returned multiple actions in one response. A JSON-mode attempt repeatedly put a
proposed tool action inside a final response and exhausted eight steps. A later
JSON-mode attempt asserted no changes were needed; its syntax check passed, but
independent behavioral assertions found the requested `clamp` export missing
and blocked delivery. These are small samples, not a comparative evaluation of
the modes. The syntax gate alone does not establish functional correctness.

Parser feedback now offers a bounded corrected tool-call envelope when a final
response contains a nested action for an allowed tool. It does not execute the
action: the model must issue a new call, which remains subject to normal tool
authorization and safety checks. A focused native test covers the correction
and omission for a disallowed tool. The later real attempt did not exercise
this particular correction, so improvement in live-model reliability remains
unverified. The native library suite passed 261 tests with seven ignored; the
rebuilt worktree services were healthy and all 49 isolated browser/MCP workflow
tests passed against that image.

## Coding work-item context checkpoint

On 2026-11-14, the coding prompt was corrected to use the actual context keys
for the work item's problem statement, acceptance criteria and constraints;
the work-item type is now included too. Previously those fields were omitted
from coding prompts despite being present in the context. An end-to-end native
coding-stage fixture checks the stored prompt for each field; a separate test
checks the existing acceptance and constraint length bounds. Long fields remain
truncated, and follow-up tool-loop turns use a bounded recap that can omit later
context in that revision; the follow-up checkpoint below improves the recap.
Inclusion is not a guarantee that a model follows the instructions.

The native suite passed 265 tests with seven ignored, and all 50 isolated
browser/MCP workflow tests passed. One disposable `qwen25-coder-7b-q4`
JSON-mode extend-module workflow passed syntax and independent behavioral
checks and delivered to a disposable local Git remote. Its task details were
also present in its description, so this single run does not establish that
the restored fields caused success or that model reliability is solved.
The worktree services were rebuilt and healthy after these checks.

## Coding follow-up recap checkpoint

The coding loop now builds a bounded recap from structured task context on each
follow-up turn, reserving space for the title, problem, description, acceptance
criteria, constraints, plan and skill instructions before adding any remaining
base-prompt excerpt. Individual fields are capped and marked when truncated;
the combined recap remains limited to 3,500 characters. This retains the start
of each field, not every detail of a long requirement, and does not guarantee
the model will obey it.

On 2026-11-14, a simulated HTTP provider verified acceptance and constraint
markers in both the first and second actual coding requests; multiline and long
context tests verified the recap and its bounds. The native suite passed 267
tests with seven ignored, the extended coding-stage test passed, and all 50
isolated browser/MCP workflows passed. One disposable 7B JSON-mode extend-module
workflow passed syntax and independent behavioral checks and delivered to a
disposable local remote. This is one model sample, not broad reliability or
proof that the recap caused success. The rebuilt worktree services were healthy.

## Coding step-limit finalization checkpoint

When the coding loop reaches its step limit after edits, its additional
finalization request now includes the same bounded task recap and asks the model
to identify unverified or unfinished requirements. A simulated HTTP provider
checked acceptance and constraint markers in the initial, follow-up and
forced-finalization requests in a two-step coding run. The native suite passed
267 tests with seven ignored; all 50 isolated browser/MCP workflow checks passed,
and the rebuilt worktree was healthy. This is simulated-model coverage. The
model can still produce an inaccurate summary; if finalization does not produce
a valid final response, the existing workflow can continue with collected edits,
which still require suitable tests and review before delivery.

The coding output now begins with an explicit no-files-changed notice when the
agent returns `no_changes_needed`, identifying it as the model's claim to
verify. The prefix remains visible in the 200-character artifact summary even
when the model supplies a long or misleading summary. The focused coding-stage
test verifies the stored artifact and the rebuilt image passed all 49 isolated
browser/MCP workflow checks; the worktree services were healthy afterward. This
does not verify the claim or force a manual review when workflow auto-approval
is enabled. Project-specific functional tests and an appropriate review policy
remain necessary.

## Resume checkpoint: 2026-11-17

The feature branch remains `codex/aruvi-web-docker`, based on pushed commit
`b955797`. The feature worktree was clean before this checkpoint. The separate
PDF-isolation checkout was left untouched. The branch Docker image rebuilt
successfully from the pinned sources. Its isolated app and PDF sidecar are
healthy at `http://127.0.0.1:55029/remote`, with separate project identity
`aruvi-studio-worktree-0e3d3e51014c` and its existing persistent data volume.
The legacy Studio Compose app on port 8787 was left running.

Docker's internal filesystem filled during startup. The failed startup did not
damage the named worktree database; a later isolated startup succeeded after
reclaiming only BuildKit caches identified as belonging to this Studio build.
The persistent volume was preserved. Docker filled again during browser/MCP
validation, and a subsequent text request failed with `No space left on device`
while SQLite attempted to write. The Docker app continues to report healthy,
but write-dependent checks against this container are unreliable until space is
freed. No machine-wide prune, other-project cleanup, or other project's
deployment change was performed. The product environment launcher rebuilds on
every worktree `up`; this resumed run started the already-built image directly
to avoid another cache expansion.

The isolated browser/MCP validation passed: the operational-section browser
check (1), the complete remote UI suite (29), CI browser/MCP flow (1), and all
workflow browser/MCP cases (51). The native Rust library suite passed 267 tests
with seven ignored; the model-client crate passed 62; and the independent
consumer passed all 28 tests against Git pin
`12791e9fcd018ea4847ff7a2591535d4de07914e`. The frontend production build,
server `cargo check`, terminology check and provider-routing tests passed. The
configured Rust integration wrapper found no tests in `src-tauri/tests`.
`npm audit --omit=dev --audit-level=high` found zero vulnerabilities.

Live local inference also passed outside Docker. The independent pinned client
used the native integration Model Host for discovery, text completion,
streaming, token-limit detection, and synthetic Piper-to-Whisper audio. An
isolated native Studio server then used the shared client through MCP to
discover `qwen-05b-comparison`, generate a `sumEven` function, and generate and
transcribe synthetic speech. The test used a temporary credential file and
database, which were removed on completion. `scripts/test-native-model-host`
now accepts `--host-environment` (`worktree`, `integration`, or `staging`) so
this validation can target the intended running host. The available integration
host currently advertises `qwen-05b-comparison`, `smol-metal-test`, Piper,
Whisper and an image model; it did not advertise a dedicated coding model at
the time of this check.

Fresh full `npm audit --audit-level=high` now reports six high findings through
`picomatch` 4.0.7, including GHSA-fc5q-39xc-vjpf. GitHub's advisory currently
marks versions through 4.0.7 affected and lists no patched version
([advisory](https://github.com/advisories/GHSA-fc5q-39xc-vjpf)). The npm registry
also currently has no 4.0.8 release. `npm audit fix --dry-run` cannot clear the
findings without a major Vitest downgrade to 3.1.4; no lockfile change was
applied. Treat the development-toolchain audit as a release blocker until an
upstream patch or a reviewed compatible dependency path is available. The
previous Rust advisory findings, SQLx vendor review, and ignored test cases
remain as recorded above.

Still open: native Tauri window acceptance and physical microphone/playback;
live third-party provider calls; broader model quality and project-level coding
validation; inference-only Model Host credentials (the deployed host still uses
its management-capable credential and the host checkout has unrelated user
changes); full Docker-backed real-model revalidation after daemon capacity is
restored; and release/dependency review. No release was created or deployed.

## Follow-up: 2026-11-18

The full `npm audit --audit-level=high` now reports zero vulnerabilities.
GitHub withdrew GHSA-fc5q-39xc-vjpf on November 18; its advisory links to an
upstream discussion and does not identify a patched picomatch release. This
withdrawal and clean audit supersede the prior scan result, but do not establish
that the reported behavior was fixed. Reassess the advisory and dependency tree
at release time.

The worktree app is unhealthy and `/health` returns 503 `database unavailable`.
Docker's internal filesystem reports zero available bytes. Removal was scoped to
identified unshared Studio build and runtime cache entries; the daemon still
reports no available space. Persistent volumes were not removed, and database
integrity has not been rechecked since this latest failure. Restore Docker
capacity before restarting the app, checking database integrity and repeating
write-dependent validation. Other services share this daemon.

## Recovery check: 2026-11-20

Docker reported 33 GB available and the existing worktree app and PDF service
were healthy. A read-only SQLite `quick_check` returned `ok` and
`foreign_key_check` returned no violations. A real Model Host text completion
and synthetic Piper-to-Whisper round trip passed through the Docker Studio MCP
endpoint. The browser-origin MCP check passed on the published port and rejected
missing credentials and tested cross-origin requests. The dedicated coding
fixture failed at its MCP call with its default model/provider; this check does
not identify the cause and coding-model validation remains open. These checks
do not establish native window, physical audio, or live cloud-provider parity.

## Staging adapter checkpoint

The staging Compose adapter now starts the same network-isolated PDF sidecar
as the worktree and connects the app to its Unix socket. A disposable local
Compose project using the worktree image reached healthy status for both
services; the app connected to the socket, and the renderer reported no network
and a read-only root filesystem. This did not test a complete export or a VPS
deployment. The fixture and its disposable volumes were removed.

On 2026-11-20, `origin/main` was `1edb9dd` and did not contain the feature
branch. The organization promotion process calls for a merged default-branch
revision and Mac integration acceptance before VPS staging. No staging
deployment has been made. The integration adapter, target platform, ingress,
real Model Host connectivity and persistent staging acceptance still need review.

In a later disposable Mac Compose run of the staging adapter using the current
worktree image, an authenticated browser API request and an MCP request each
generated a PDF with a valid PDF header. After restarting both services, the
fixture product remained present and another API PDF export succeeded. The
fixture and its volumes were removed. This checks the adapter locally; it is
not an acceptance test of the VPS staging host or its data.

## Mac integration adapter

The repository now has a separate integration Compose adapter with persistent
app data and an isolated PDF renderer. It binds loopback port 20280 on the Mac;
the organization registry reserves that port for this product's integration,
while the staging reservation applies on the VPS. Integration and staging use
separate project identities and generated credentials. The new
`scripts/test integration-ui` runs the existing section-navigation smoke test
against an already deployed integration stack; `scripts/test integration`
continues to mean Rust integration tests.

A disposable Compose project using the integration adapter and worktree image
started both services healthy, created a product and exported a PDF through the
authenticated API, then retained the product and generated another PDF after
both services restarted. Temporary credentials were distinct across integration
and staging and stored with mode 0600. This does not establish a merged revision,
real integration deployment, tailnet access or second-device acceptance. The
organization registry reservation lives in the separate `.org` checkout and
must be made available wherever that shared checkout is installed.

The production Compose adapter also specifies the isolated PDF renderer and
socket. A disposable Mac project using the worktree image started both services
healthy and generated a PDF for an authenticated test product. The fixture and
its volumes were removed; this is not a production deployment, VPS validation,
or acceptance of a release artifact.

## Default-branch reconciliation

On 2026-11-20, `origin/main` was `1edb9dd`. It already contained the earlier
Studio branch through `e35292c`; its only additional commit pinned the CI
runner to Ubuntu 24.04. The feature branch's later work had not been merged.
The CI change was merged into the feature branch without conflicts at
`3e44115`; it changed only the workflow runner configuration. The running
worktree app remained healthy. This is not a merge of the feature branch into
main, a CI result, or staging acceptance.

## Browser bridge configuration status

The browser Activity view now displays an authenticated, read-only bridge
configuration summary and derives the MCP URL from the browser's current
origin, rather than presenting the container's internal bind as an external
address. The summary identifies configured bind values and their sources,
whether an MCP token is configured, and whether configuration permits requests;
it does not return credentials. These bind values are configuration and can
differ from the active listener until restart. A native API test checked mobile
authentication and credential redaction. The deployed-branch navigation smoke,
29 remote UI tests, one simulated CI test and 51 workflow tests passed; the
browser smoke checked the actual published origin and token omission. The
worktree app and PDF renderer were healthy at port 55093. Browser editing of
bridge configuration, reverse-proxy deployment and native-window acceptance
remain open.

## Coding host recovery

The coding-validation Model Host worktree was no longer registered with
launchd; its endpoint file contained an old port. Its existing verified native
artifact was restarted on a new loopback port, and
`scripts/configure-native-model-host` refreshed the existing Studio provider
and discovered `qwen25-coder-7b-q4`. On 2026-11-20 the running Docker Studio
passed the real MCP coding fixture using that model: generated JavaScript passed
three independent assertions in a network-isolated container, and a one-token
request returned the expected truncation error. Authenticated browser streaming
chat also returned coding-model output. This addresses the earlier failed
fixture for this model and prompt; it does not establish general model quality.
The test explicitly set `ARUVI_CODING_TEST_MODEL=qwen25-coder-7b-q4`; the
fixture's default remains the separate 15B model. The validation host still
uses a management-capable token, and its dynamically assigned port can change
after a restart.

## Shared transport factory

The shared client exposes `GatewayConfig` and `create_gateway` for explicit
OpenAI-compatible, Anthropic and DeepSeek voice transport construction. Studio
now uses that factory for its text gateways while retaining application-specific
validation, credential resolution and provider settings. The config type does
not implement Debug or serialization. The client suite passed 63 tests, the
native Studio suite passed 267 with seven ignored, and all 51 isolated browser
and MCP workflow checks passed. The rebuilt branch passed real 7B coding and
token-limit checks and synthetic Piper/Whisper speech through MCP. The independent
consumer now pins `4152e1cad1836190190ebd033ff1672fd42dbe13` and its multipart
transcription fixture constructs the gateway through the new public factory.
All 28 independent tests passed on macOS and in a Linux Docker build whose test
step had networking disabled after vendoring. The live-host probes in this
checkpoint initially used Studio. The independent consumer's host probe now
also constructs its gateway through the factory. Running as a non-root user in
a read-only Linux container, it passed real `qwen-05b-comparison` discovery,
completion, streaming and token-limit handling plus synthetic Piper-to-Whisper
speech. A separate probe passed discovery, completion, streaming, JSON-object
completion and token-limit handling against `qwen25-coder-7b-q4`. The probe
uses the currently configured management-capable host credentials; scoped live
deployment and physical audio remain open.

Studio's DeepSeek voice gateway now also uses the shared factory; its existing
provider validation, secret lookup, speech selectors, and request mapping are
retained. Twelve native speech tests passed with one local Whisper fixture
ignored. The rebuilt worktree image passed all 51 isolated workflow tests,
including simulated DeepSeek speech and transcription through browser, API,
and MCP. Both app and PDF service were healthy at port 55091. This does not
validate the live DeepSeek service.

Anthropic streaming now rejects duplicate indexed content-block starts, indexed
text deltas without an open text block, stops for unopened indexed blocks, and
message termination while indexed blocks remain open. Unindexed proxy events
remain accepted and full event ordering is not enforced. The client suite passed
64 tests; the rebuilt Studio image passed all 51 isolated browser/MCP workflow
checks, including simulated Anthropic streaming. The branch services were
healthy on port 55092. Live Anthropic validation remains open.
The independent consumer now pins `b0b1087c1c0f41d77a08990d76ab31917fa728b1`;
its 29 tests passed on macOS and Linux with the Linux test step offline. The
new independent test confirms that a partial indexed stream ending with an
unclosed block returns an error after emitting its earlier text.

## Coding final-response guidance

A real 7B extend-module workflow removed the existing exports and put corrected
code only in its final response. Its syntax gate passed, but independent
behavioral checks rejected it before delivery. The coding tool prompt now
states that final-response content is a report, not a file edit, and asks the
model to preserve and update module exports in the actual file. The focused
prompt test passed. After rebuilding Studio, one repeat of the same real-model
workflow passed syntax, independent behavioral checks and delivery to a
disposable local Git remote. This is one follow-up sample; it does not prove
the guidance caused success or prevent inaccurate model claims. Project-level
behavioral tests and review remain necessary. The rebuilt worktree app and PDF
renderer were healthy on port 55085.

## Earlier agent template reference clarification

Desktop and browser agent editors now state that the prompt-template reference
is stored metadata and is not applied during execution. Seeded references have
no corresponding template resolution path at that checkpoint. The frontend build
passed and the rebuilt worktree app and PDF sidecar were healthy at the newly
assigned port `55079`; the UI text itself was not separately browser-tested.

The current branch's native desktop binary and macOS debug app bundle built on
2026-11-20. An isolated data directory and profile were used to start it, but
the Mac console reported locked and the computer interface returned
`cgWindowNotFound`; native-window acceptance was not performed. The fixture
processes were stopped and their temporary data directory removed. A successful
build is not evidence of native interaction or physical audio parity.

## Previously ignored native checks

On 2026-11-20, six of the seven ignored native library checks were run
individually and passed. Three used headless Chrome for real PDF generation,
including the desktop export command and checks that scripts and external
fetches do not run. The shared Product Book renderer matched fixture output
captured from the mocked desktop UI for Docs HTML, Book HTML, EPUB and PDF.
The EPUB fixture produced an archive from that UI capture; EPUBCheck was not
run in this pass. The native local Whisper test transcribed synthetic Piper
speech using the existing `whisper-tiny-metal` model. These are headless or
synthetic checks, not native-window or physical microphone acceptance.
The ignored multi-iteration live calculator test was not run in this pass;
separate disposable real-model coding workflows are recorded elsewhere.

## Staging browser smoke on Linux

The staging smoke launcher previously used Docker Desktop's host alias on all
platforms, which cannot reach a Linux host's loopback-bound app from the default
container bridge. On Linux it now runs the browser with host networking and a
loopback URL; Docker Desktop keeps its existing host alias. A mocked Docker
invocation checked Linux argument selection. On the Mac, the actual worktree
smoke, 29 remote browser tests, simulated CI test and 51 workflow tests passed.
This does not validate real Linux host networking, the VPS deployment, its
artifact identity or persistence. The environment contract still requires a
merged default-branch revision to pass Mac integration before VPS staging.

## Browser IDE save shortcut

The browser workspace editor now accepts ⌘/Ctrl+S while the editor is focused,
using the same conflict-checked save as its button. The rebuilt Docker image
passed all 29 isolated browser tests, including a keyboard save followed by an
MCP file readback; the PDF outage check also passed. The rebuilt worktree app
and PDF sidecar restarted healthy. At that checkpoint the browser used a plain
text area and native dialogs were unavailable; see the later editor checkpoint.

## Local speech provider editing

The browser could register a local Whisper provider but could not subsequently
edit or disable it because both the form and mobile API required an HTTP URL.
The form now accepts a server file path for local providers. The backend checks
a changed path against an existing regular file and preserves the optimistic
concurrency check, including the provider type. An unchanged missing file does
not prevent disabling a provider. The rebuilt image passed 51 isolated workflow
tests, including local provider disable/re-enable, valid and invalid replacement
paths, stale edits and existing hosted-provider URL validation. These fixtures
do not validate the replacement model's contents or physical audio. The native
Rust library suite passed 273 tests with seven ignored, and the branch app and
PDF renderer restarted healthy.

A follow-up Linux container fixture used the checksum-pinned Tiny English
Whisper model and synthetic audio generated by the configured Model Host. After
changing the local provider to a second copy of the verified model through the
browser, transcription returned the expected words through the browser Voice
screen, mobile API and MCP. All 51 isolated workflow tests passed in that run.
This checks synthetic English audio rather than physical capture or general
recognition quality.

## Browser workflow artifacts

The Work view can open generated workflow artifacts as bounded UTF-8 text. The
mobile endpoint requires authentication and matching work-item ownership, and
resolves paths within the artifact directory. Its 2 MiB limit is enforced while
reading. The Rust fixture covered invalid scope, outside paths and symlinks,
oversized and non-text files; a browser workflow opened a generated coding
artifact and compared it with MCP. All 51 isolated workflow tests passed using
the rebuilt image. Independent filesystem writers can race path checks, and
desktop/MCP artifact readers still have separate behavior.

## Browser code editor

The Docker image includes the pinned Monaco distribution and serves its assets
locally. The Workspaces view can switch between Monaco and the existing plain
editor without discarding open buffers; server-side conflict checks and mixed
line-ending restrictions remain in force. A browser fixture covered unavailable
asset fallback, JavaScript language detection, edits and undo across tabs, a
delayed file open, ⌘/Ctrl+S, concurrent-write rejection and a read-only mixed
line-ending file. A follow-up check also saved a CRLF file and verified that its
line endings remained CRLF through MCP. Requests in the fixture stayed on the Studio origin. Native
servers require an explicit asset-directory configuration; native application
packaging, other languages, mobile devices and full desktop IDE behavior remain
unvalidated. Per-file buffers still do not survive a page reload.

The rebuilt image passed 34 isolated remote-browser tests and 51 workflow
tests; the native Rust library suite passed 275 tests with seven ignored. A
subsequent worktree restart hit a SQLite disk I/O error because Docker's VM
filesystem was full. One identified AruviStudio Cargo build-cache entry was
removed, the existing database passed read-only `quick_check`, and the same
image restarted healthy without rebuilding. Authenticated MCP catalog reading
and local editor-asset delivery then passed. Docker VM capacity remained tight
at approximately 1.7 GiB free; future builds and writes need available space.

## Browser work list pagination

The Work list no longer silently stops at the first 100 work items. It uses
the existing mobile pagination metadata, retains loaded rows after a page
failure and permits retry, resets on refresh, and ignores delayed pages after
changing product. A browser fixture exercised 101 real work items, a failed
page, retry and an in-flight product switch. Offset pagination is not a snapshot;
changes to earlier rows can move or skip items until the list is refreshed.

## Work item workspace override

Desktop, browser and MCP now share a backend operation to set or clear a work
item's registered workspace and branch. Browser edits use an assignment baseline;
MCP can opt into the same comparison. A valid Git branch name is required when
provided, and assignment is rejected while a workflow is running or paused.
This changes the prior desktop behavior, which allowed editing during execution.
The choice does not check out a branch or require product attachment. Isolated
tests covered browser/MCP conflicts, clearing, invalid and missing inputs, and
active-run rejection. A simulated-model workflow selected an override different
from the product default, wrote its generated file there and left the default
workspace unchanged. Actual network Git delivery and non-cooperating database
writers remain outside this validation.

A real-model override fixture subsequently used `qwen25-coder-7b-q4` and a
disposable product default distinct from the assigned work-item workspace. Two
initial attempts stopped on truncated provider responses: one used the 7B model
throughout and the other used 15B for non-coding stages. A third used 7B with a
4,096-token non-coding-agent response budget and completed both approval gates,
syntax validation, independent network-isolated behavioral assertions, and
delivery of the verified file to a disposable local Git remote. The selected
override contained the file and the product-default workspace did not. The test
uses a management-capable credential on a temporary Studio container and synthetic
work; it is one successful sample, not a guarantee of model quality, delivery to
an authenticated network remote, or a deployed inference-only credential.
`scripts/test host-coding-workflow --workspace-override` enables this scenario;
`--non-coding-max-tokens` changes only disposable agent settings.

## Work item deletion

Browser Work now offers deletion with a confirmation explaining record and file
effects. Desktop, browser and MCP share a backend check that rejects deleting an
item or detaching a direct child while either has a running or paused workflow.
The browser compares previously loaded work-item fields; MCP can supply the
same baseline. The focused Rust test covered authorization, stale data, an
active child and retained detached child. Isolated browser and workflow tests
cover cancellation, stale MCP edits, confirmed deletion and active-run rejection.
Non-cooperating database writers and any separately retained filesystem artifacts
remain outside this check. The rebuilt image passed 33 remote UI and 51 workflow
tests; the native Rust library suite passed 275 tests with seven ignored.

## Independent browser Copilot model

Browser workspace Copilot can choose an enabled registered provider/model
without changing the Connection model, or use the Connection selection. The
choice is page-local. Refreshing the list preserves an unavailable choice and
blocks sending until the user chooses an available model. The isolated browser
fixture verified the selected model reaches a simulated provider, Connection
remains unchanged, and disabling/re-enabling the model is handled without an
implicit fallback. All 29 remote tests and the PDF outage check passed; the
rebuilt branch app and PDF sidecar restarted healthy. This is not live cloud
provider validation or complete desktop IDE parity.

## Browser MCP through a disposable TLS proxy

`bash scripts/test tls-mcp-proxy` started a separate worktree fixture and a
local HTTPS proxy preserving Host. Headless Chrome loaded the browser app and
successfully sent an authenticated same-origin MCP ping through the proxy. A
missing token returned 401, and a different hostname returned 403 even with the
token. The test uses a self-signed temporary certificate and disables browser
certificate verification; it does not validate trust or the actual VPS ingress.
The current npm audit reported zero vulnerabilities. LM Studio was not listening
on localhost:1234, and OpenAI, Anthropic and DeepSeek API keys were not present
in the current shell; this does not rule out credentials in other secret stores.

## Scoped credential with the real 7B coding model

The isolated Model Host candidate `ffb4cfb` was run with a temporary copy of
`qwen25-coder-7b-q4`, a fresh inference-only token and separate temporary data.
It denied that token on the management API and advertised the model through
discovery. Disposable Docker Studio completed an MCP coding request; the generated
JavaScript passed independent assertions in a network-isolated container. Browser
API streaming and a headless Chrome streaming session also completed. Temporary
services and data were removed. This checks one coding prompt and does not deploy
the candidate or establish general model quality; the existing live host still
uses a management-capable integration credential. GitHub Actions run 44854070337
passed for revision `3403738`; later revisions need their own completed checks.

## Existing VPS staging inspection

Read-only SSH inspection found healthy native staging and production services
on loopback ports 8788 and 8787, both at `2d1130f921e9967cc8dffa77953ebc1355802e25`.
The staging Nginx route targets the native service and does not route MCP. The
new Compose adapter uses 20280 with separate persistent volumes and is not
deployed there. The VPS is Linux x86_64 with a rootless Docker daemon; root's
default Docker context was unavailable and the default root-path organization
contract was absent. Both native SQLite databases were present. No service,
data, ingress, credential or host configuration was changed. The transition
and acceptance prerequisites are documented in `headless-server.md`; a clean
merged revision and Mac integration acceptance are still required first.

## Explicit MCP browser origins for staging

The server accepts optional comma-separated exact external MCP origins from
`ARUVI_MCP_ALLOWED_ORIGINS`, still requiring Origin to match Host and rejecting
forwarded-host headers. Any nonblank list requires an MCP token even for a
localhost-bound server. The four environment adapters pass the setting through.
Two native Rust origin tests passed; rust-objcopy reported a missing libLLVM
debug-stripping warning. An isolated container rejected tokenless localhost MCP
with an external origin configured. The rebuilt image passed 30 browser tests,
including proxy-header authorization, mismatched host and origin rejection,
and the PDF outage check. The worktree app and PDF sidecar restarted healthy.
Actual TLS ingress and VPS staging acceptance remain untested.

## CI terminology guard correction

GitHub Actions run 44852419796 failed the terminology guard because a coding
prompt used “module” for a source-code module. The same run reported 268 Rust
library tests passing with seven ignored and 46 desktop Playwright tests
passing. The guard now narrowly recognizes the source-code prompt; a disposable
fixture confirmed it still rejects the legacy `module_id` identifier, and the
full terminology check passed locally. A new CI run is needed for this revision.

## Real-model new-file workflow revalidation

With `qwen25-coder-7b-q4` on the native Model Host validation worktree, a
disposable Studio MCP workflow created `src/math.js`, reached both approval
gates, passed the workflow syntax check and independent network-isolated
functional assertions, and delivered the verified file to a disposable local
Git remote. This is a single successful new-file sample after an earlier
failure; it does not establish general coding reliability, external Git delivery,
or safety of model-generated code. The host credential remains management-capable.

## Product Book bounded serialization

The shared backend renderer now enforces its 64 MiB input limit while writing
JSON, rather than serializing the full value and checking afterward. Unit tests
covered exact byte limits, escaped multibyte content and rejection. The rebuilt
image passed 30 isolated browser tests, including browser and MCP Product Book
exports, and the PDF outage check; the worktree services restarted healthy. The
database snapshot was still loaded without a size bound at that checkpoint.

The snapshot now performs a product-scoped preflight in the same SQLite read
transaction, before loading the tree, work items and reference candidates. It
rejects more than 64 MiB of raw column values or 100,000 candidate rows without
truncation. It counts all table columns and candidate references, so it can reject
data that would be smaller after filtering; neither this check nor the JSON limit
is a strict process-memory cap. Focused tests covered byte and row limits,
product isolation and snapshot consistency; the existing 2,102-item export
passed. The rebuilt image passed all 30 isolated browser tests and the PDF outage
check. The direct work-item list query remains uncapped outside this snapshot.

## Compose-network browser smoke

The staging and integration browser smoke tests no longer rely on Docker host
networking or Docker Desktop's host alias. They check the published loopback
health endpoint from the host and run the browser on the Compose default network
against the app service. This also avoids assuming rootless Docker shares the
host's network namespace. On the Mac, the worktree smoke, 30 remote browser tests,
simulated CI test and 51 workflow tests passed. The browser portion does not
exercise published-port or external-ingress navigation, and the rootless VPS
deployment remains untested. This supersedes the earlier host-network approach.

On the VPS, a disposable fixture on the existing `dockerapps` rootless daemon
verified that a second container could resolve and reach the `app` network alias,
and that a dynamically published loopback port was reachable from the host. The
fixture used an already-cached Python-capable image, not Studio or Compose, and
was removed afterward. The existing native staging and production services
remained active. This is infrastructure evidence only; the actual rootless Studio
stack, browser, ingress and persistent staging acceptance remain untested.

## Environment product and restart acceptance

Added `scripts/test environment-acceptance PROFILE [--restart]` for worktree,
integration and staging. It creates a uniquely tagged product, area and task via
MCP, checks mobile authentication and product reads, and verifies a PDF export.
The explicit restart option waits for app and PDF health, rediscovers a dynamic
published port and repeats reads and export. The fixture product is archived in
cleanup; its records remain in the environment. Two successful worktree runs
passed after restart. An earlier run exposed a changing published port and left
a fixture active when cleanup used the old port; that specific fixture was then
archived through the current endpoint. The final script waits for both service
health checks and rediscovers the endpoint for cleanup. Real integration and
VPS staging, external ingress and model inference remain unvalidated by it.

## VPS AMD64 branch-image fixture

On the VPS, rootless Docker built the committed branch revision
`e45d63855f3213b79dee6f5a25fdb563f90c056e` for Linux AMD64 from a temporary
`git archive` source, with per-build-container resource limits of 6 GiB and two
CPU equivalents. The local image ID was
`sha256:443b6c861f892f520dedaf0cd33d11bf975bdea69976c8dac05cf3181060169e`.
A uniquely named disposable Compose project using the staging adapter started
the app and network-isolated PDF service on a dynamic loopback port. It created
a product and area via authenticated MCP, rejected unauthenticated mobile reads,
checked product reads and PDF output, restarted both services, and verified the
product and PDF again. The fixture's containers, network, volumes, temporary
source and image tag were removed. Build cache was not pruned. The existing
native staging and production services remained active.

This was a branch compatibility fixture, not a deployment or acceptance of the
stable staging environment. The image was removed and cannot be promoted. A
merged default-branch revision must still pass Mac integration, then a
target-compatible artifact from that revision needs real VPS staging, ingress,
browser, model-host and persistence acceptance.

## VPS Studio to Model Host HTTPS fixture

The VPS Model Host staging endpoint advertised `smol-test` (text) and
`sd-v1-5` (image); no coding model was advertised. The small text model returned
a nonempty completed response. A separate rootless Studio container built for
Linux AMD64 from branch revision `56bbeb28d5b4d0a7000584486807bd6da3174d67`
used the real staging Model Host HTTPS endpoint. Authenticated discovery listed
`smol-test`, MCP returned a nonempty completion, and mobile API streaming reached
its terminal event with text. The host's management-capable staging token was
used only in the disposable fixture; Studio data was on tmpfs and the container,
temporary source and uniquely tagged image were removed. Build cache was retained.
The Model Host staging container remained healthy, and native Studio staging and
production remained active. Inference may warm the existing host and record its
normal telemetry; no service configuration or deployment was changed.

This validates one real HTTPS path with a small text fixture, not a coding model,
physical browser, scoped deployed host token or stable Studio staging deployment.

## Clean branch image and CI browser origin

On 2026-11-21, an isolated BuildKit worker built the Dockerfile without cache
from committed revision `0fa6849922474837c95bfb0afc7fe308c107b32a` for
Linux ARM64. Its OCI manifest was
`sha256:e5e79ed0c14ae6f0f024a6e05c251a605f563fd1a30131b6bb1fd5a5293c3726`.
The private artifact and build log are retained under this worktree's environment
artifacts. The temporary filesystem was unmounted and truncated in the VM;
the previous branch image and a checked SQLite backup were retained for rollback.
Only unshared, reclaimable AruviStudio BuildKit records were removed to recover
capacity before this build; other products and persistent volumes were preserved.

The branch app and network-isolated PDF service started healthy using the clean
image. Product and work-item creation via MCP, mobile authorization, PDF export,
restart and persistence passed. Forty-one remote browser tests, PDF isolation
and outage checks, 51 workflow tests, and the simulated CI artifact test passed.
The published-port browser MCP test accepted an authenticated same-origin ping
and rejected missing credentials and cross-origin requests. Both hosted checks
for this revision passed. These are branch tests, not staging acceptance.

The initial combined UI test failed at CI artifact download because the
container browser used a non-local HTTP origin, where Chromium disables Web
Crypto. The CI fixture now forwards a loopback browser origin to the isolated
app and explicitly checks that the origin is secure; no application security
policy was relaxed. The corrected container CI test and the host-Chrome CI
fixture both passed. The original combined invocation did not finish; its
remaining workflow suite was run separately and passed.

The clean image predates the test-fixture and documentation changes in this
checkpoint, which do not change the runtime image. Complete desktop parity,
real-provider and device checks, Mac integration on a merged default revision,
and persistent VPS staging with ingress and Model Host acceptance remain open.

A further settings source audit found that desktop's `docker_host` and
`max_workflow_retries` values are persisted but have no backend consumers in
the current source. New workflow runs initialize their maximum to three; the
test stage executes the configured command in the server environment and the
Docker service is a stub. This is an existing behavior gap, not evidence that a
Docker sandbox or the configured retry limit is active. See the settings action
inventory in `web-parity-audit.md`; retry semantics and execution isolation still
need design and validation.

## Workflow test policy conflict protection

The browser now sends its loaded effective product test policy as an expected
snapshot. The server compares it with the current product override and inherited
default under an immediate SQLite transaction, and rejects stale changes with
HTTP 409. The browser retains its draft on conflict and offers an explicit
reload. The snapshot remains optional for existing API clients; legacy API and
generic MCP writes are still last-write-wins. A focused API test covered a
changed default, a changed product override and concurrent writes from the same
snapshot; a disposable native server and host Chrome exercised draft retention,
reload and retry. The native Rust library suite passed 293 tests with seven
ignored, and the terminology check passed. This protects policy changes but does not provide command
isolation or implement the unused Docker and retry settings noted above.

The clean Linux ARM64 Dockerfile build of commit
`b5004f779f5fc63c033af01856c0b4fdb4ad50f4` produced image manifest
`sha256:95f531d7de7625555467e55cf581d221aa2d5f0701f3f44eaccce9a5c8f52da8`.
The isolated worktree app and PDF sidecar are running that image, with the
previous image and a checked pre-deployment SQLite backup retained. The full
worktree UI command passed: section navigation, 41 remote tests, PDF isolation
and outage checks, the simulated CI test and 52 workflow tests including the
new conflict case. MCP product and work-item creation, authenticated mobile
reads, PDF export and restart persistence passed. Browser-origin MCP rejected
missing credentials and cross-origin requests, and the local 7B coding-model
fixture passed through MCP. The temporary BuildKit filesystem was released.
These checks do not establish complete desktop parity or staging acceptance.

## Workflow command child cleanup

A native regression test reproduced a successful test command leaving a
background child running. On Unix the test runner now signals the command's
process group on normal exit, timeout and future cancellation. On macOS and
Linux it observes the leader's exit without reaping before signaling, avoiding
normal-exit process-group ID reuse. Focused macOS tests cover all three paths;
the native Rust library suite passed 296 tests with seven ignored. An isolated
workflow fixture also checks for a surviving child. Processes can
change group or session, and this is not a sandbox; command execution isolation
and the unused Docker/retry settings remain open.

The clean Linux ARM64 image built from commit
`70525aa56780748cf1ce8482441d277d034e8bba` has manifest
`sha256:33e28ea9b963f0893094358784645216942a301cd82efc8d184b86cc370cde8a`.
Before deploying it, the isolated Linux workflow fixture passed 52 tests and
confirmed that a test command's delayed background child did not leave a marker.
After deployment, the app and PDF service passed product creation, authorization,
PDF and restart-persistence acceptance; 41 remote UI tests, PDF isolation and
outage checks, the simulated CI fixture, published-port browser MCP checks, and
the real local 7B coding-model MCP fixture passed. Timeout and cancellation
cleanup were tested natively on macOS; those two paths were not independently
exercised on Linux. The previous branch image and a checked database backup are
retained. An older image was removed from Docker after verifying its retained
OCI archive, and only old rebuildable Studio compiler outputs were deleted to
make build space. Staging and complete desktop parity remain open.

## OpenAI-compatible stream finish ordering

A regression fixture reproduced an OpenAI-compatible SSE stream accepting a
second choice after `finish_reason: stop`, including a later text delta or a
duplicate finish. The shared client now rejects either sequence for streamed
and buffered SSE, while allowing usage-only events followed by `[DONE]` and
still accepting compatible providers that omit a finish reason. Earlier
streaming callbacks may already have received text before a later error. All
66 standalone client tests passed, and the changed client streamed a real
`qwen25-coder-7b-q4` response from the local Model Host. This single host/model
sample does not validate other compatible services or live cloud providers.
The standalone package was built and its 66 tests passed after extraction;
Studio's native Rust suite passed 296 tests with seven ignored.

The documented independent-consumer pin now references the pushed client
commit `342520c95f4481d72646f83f9394c45134dc2864`. Cargo vendored its locked
dependencies, and a read-only, network-disabled Linux container passed all 30
independent consumer tests. The vendored client source matched the Studio
checkout. A separately built non-root, read-only Linux probe using that pin
reached the real local host and passed discovery, buffered completion, streaming
and token-limit checks with `qwen25-coder-7b-q4`. It used the existing
management-capable host credential; this does not resolve credential scope or
establish compatibility with other hosts and models.

The independent fixture subsequently added a regression case for a choice
arriving after `stop`. The full fixture passed 31 tests both on macOS offline
and in a read-only, network-disabled Linux container using vendored sources.

The clean Linux ARM64 image from Studio commit
`6e705cebeed762e3418aefbe194c68f22eaa313f` has manifest
`sha256:1db276f62096887775eb3809ddafa74d90d0e7210f49eca512bb63d2aaf55598`.
Its disposable workflow fixture passed 52 tests before the branch deployment
was refreshed. The running app and PDF sidecar passed product, MCP, mobile
authorization, PDF and restart-persistence acceptance; 41 remote browser tests,
PDF isolation/outage and simulated CI checks passed. Browser-origin MCP checks,
a real local 7B MCP coding request and authenticated real-model browser streaming
also passed. A checked database backup and the prior image were retained. This
does not establish live cloud-provider compatibility or staging acceptance.

## Real-model existing-module workflow revalidation

On the deployed `6d23c1d`-based branch image, a new disposable run used
`qwen25-coder-7b-q4`, JSON-object coding mode, a work-item workspace override,
and a 4,096-token non-coding budget. The real workflow reached plan approval
and test review; the model received the duplicate-definition guidance and its
generated edit passed the workflow syntax check. Independent assertions ran
the generated code in a network-disabled, read-only, non-root container and
checked both existing `sumEven` behavior and the new `clamp` cases, including
the invalid range. A task-specific duplicate-declaration check also passed.
The product default workspace remained untouched, and after review the
disposable Git remote contained the verified file. This single successful run
does not resolve the failures or establish general model reliability.

A second run with the same setup used headless Chrome for both the plan and
test-review approvals (`--browser-approvals`). The browser observed each gate
and completed the action against the isolated container. Independent syntax,
behavioral and duplicate-declaration checks passed before the browser approved
delivery; MCP then confirmed the workflow was done and the disposable Git
remote contained the reviewed file. An initial browser attempt failed before
approval because its test selector matched several controls; it confirmed that
the remote was unchanged. These runs are samples with a 7B model, not a claim
of general model or physical desktop reliability.

Against the refreshed branch image and real `qwen25-coder-7b-q4`, a disposable
existing-module workflow used an alternate work-item workspace and a 4,096-token
budget for non-coding agents. Its syntax test passed, but independent review
found a duplicate function declaration and stopped delivery; the product's
default workspace and disposable Git remote were unchanged. A second run with
the managed coding prompt template completed both approval gates, syntax and
independent behavioral and duplicate checks, and delivered the reviewed file
to the disposable local remote. These two samples use a management-capable host
credential and do not establish model reliability or authenticated network Git
delivery. The syntax-only test gate by itself does not detect duplicate
declarations.

The coding tool-loop prompt now asks agents to edit existing definitions in
place rather than duplicating them, and to inspect the result for duplicate
definitions and missing exports when repository reads are permitted. A prompt
test checks both the read-enabled and write-only configurations. This guidance
does not enforce correctness or replace project-specific behavioral tests and
review; its effect on real-model reliability requires further samples. The
native Rust library suite passed 296 tests with seven ignored.

On the candidate image with that guidance, a third real-model attempt showed
the guidance in the recorded coding request, but produced invalid JavaScript.
The syntax gate stopped the workflow and the disposable remote remained
unchanged. Its trace showed a successful multi-line replacement followed by a
different replacement using the original line number without a fresh read.

The coding tool loop now guards against this sequence when file reads are
permitted: after a successful write, patch or range replacement, another range
replacement on that path requires a complete, untruncated read covering the
current target lines. Reads of other files, truncated reads and unrelated line
ranges do not satisfy the check. Write-only agents retain their previous
distinct-edit behavior because they cannot perform the required read. This is
an in-process safeguard for cooperating tool calls, not protection from external
writers, model errors after a read, or every possible stale edit. A coding-stage
fixture exercises rejection of a changed replacement after an earlier write;
the native Rust library suite passed 298 tests with seven ignored.

The clean Linux ARM64 image from commit
`bf9d43f6e0f3379a98f55b1809236e6b60cadc19` has manifest
`sha256:73f264c49baded4ddb5b66a4bedd4aa8425486a0a76c125943bbae0f157c4377`.
Before deployment, 52 simulated workflow tests passed. A separate disposable
real `qwen25-coder-7b-q4` existing-module workflow confirmed that the new
guidance reached the coding model, passed syntax and independent behavior and
duplicate checks, and delivered the reviewed code to a local Git remote. The
work-item override was used and the product-default workspace stayed unchanged.
This run did not trigger the stale-line guard; its rejection path was exercised
by the deterministic coding-stage fixture. After deployment, product creation,
MCP and mobile authorization, PDF export and restart persistence passed. A
checked pre-deployment database backup and the previous image are retained. One
successful model sample does not prove general reliability or staging readiness.
The deployed image also passed 41 remote browser tests, PDF isolation/outage,
the simulated CI fixture, published-port browser MCP checks and a real local
7B MCP coding request. An additional focused guard test verified that an
offset read cannot satisfy the fresh-line requirement; that test-only change
postdates the built image.

## Database override conflict protection

Database path override changes now use a temporary file and atomic rename,
with a process mutex and an advisory file lock on Unix for cooperating Studio
processes. Browser saves compare their loaded override and preserve the draft
on conflict; an explicit discard-and-reload action retrieves the saved value.
MCP clients may supply the same expected snapshot. Existing desktop and legacy
API/MCP writes remain last-write-wins, direct file writers and older binaries
do not take the lock, and value comparison does not detect an A-to-B-to-A
change. The write still does not validate the database at the new path.

Focused tests covered stale and simultaneous API updates, MCP conflicts,
cross-process coordination and atomic reader visibility. A disposable native
server and host Chrome exercised a conflicting MCP write, browser draft
preservation and reload, then migration, override and clear across restarts and
environment precedence. The native Rust library suite passed 303 tests with
seven ignored. This does not establish Windows cross-process locking,
all historical migrations, or staging acceptance.

The clean Linux ARM64 image from commit
`029a5619d89ce60489e75430d6682835553cd13e` has manifest
`sha256:5de7577d779ae1f8d8fa560fdd039332755da3904d6c0acad1f218d4ede7fe06`.
A disposable two-container test sharing one data volume reproduced lost
updates on the prior image and verified ten concurrent guarded update pairs on
the candidate, each with one success and one conflict. The isolated browser
workflow suite passed 52 tests, including a browser draft conflicting with a
legacy MCP update. After refreshing the worktree deployment, product/MCP,
mobile authorization, PDF and restart-persistence acceptance passed, as did
41 remote UI tests, PDF isolation/outage, the simulated CI fixture, browser
MCP-origin checks and a real local 7B MCP coding request. The old image and a
checked pre-deployment database backup are retained. These are branch checks,
not validation of the stable integration or VPS staging environments.

## Docker Desktop host-local model connection

The seeded LM Studio provider in the current branch uses `localhost:1234`,
which refers to the Studio container in Docker. No LM Studio server was
listening on the Mac during this check. The browser Models form now offers an
explicit Docker Desktop host conversion for loopback HTTP(S) URLs; it preserves
the port and path, rejects credentials, queries and fragments, and only changes
the form until the user saves. Existing provider settings are not silently
rewritten. A native browser fixture checked new and existing provider forms,
IPv4/IPv6, invalid inputs and explicit save.

A disposable Docker Studio fixture created two synthetic providers against a
Mac-loopback OpenAI-compatible test service: container loopback discovery
failed as expected, while `host.docker.internal` supported model discovery and
MCP completion. This validates the Docker Desktop networking path, not a live
LM Studio server, HTTPS certificate, other operating systems or model quality.

The clean Linux ARM64 image built from commit
`7e53964a07ca39a0944b92c8271af3ddcb11de48` has manifest
`sha256:e6fd74e9591abe565a3d78b7f25f72425f9a4d2ed59cbb209930b4320a22aff3`.
The disposable Docker host fixture passed against this image, as did all 42
remote browser tests and the PDF outage check. After refreshing the worktree
deployment, product, MCP and mobile authorization, PDF and restart persistence
acceptance passed. Published-port browser MCP origin checks and a real local
`qwen25-coder-7b-q4` coding request and token-limit error also passed. A
checked pre-deployment database backup and the previous image are retained.
These checks do not establish live LM Studio compatibility, full desktop parity,
or integration and staging acceptance.

## Workflow start capacity

New workflow starts now atomically reserve the work item and team slot when
creating the assigned run. This prevents a capacity rejection from leaving a
phantom active run and prevents concurrent starts from taking the same final
slot. A SQLite fixture covered contention, rejected-run absence, slot reuse and
duplicate work-item rejection; the native Rust library suite passed 304 tests
with seven ignored. A subsequent change also checks capacity atomically when
an active run is assigned or moved to a team; a focused contention fixture
checks slot reuse. The native library suite passed 305 tests with seven ignored
after this change. Automatic stage retries and execution isolation remain open. This change has
not yet been deployed to the running worktree image or tested in staging.
An attempted clean Linux ARM64 image build from commit `5cff1f1` was stopped
when free host storage fell below the 3 GiB safety threshold. The isolated
builder exited and its scratch filesystem was unmounted and truncated; the
previous worktree image remains running. The later hosted build and its
validation are recorded below; deployment still needs Docker headroom.

## Independent client pin drift

The consumer pin check now compares the current client manifest, source file
set and license with the pinned Git revision, in addition to checking the
documented revision and lockfile. A temporary Git fixture verifies matching,
modified, added and removed source files. The current checkout matches the
independent consumer pin. The check requires that Git revision locally; it
does not replace the separate offline consumer build or live provider checks.
The normal GitHub test workflow now runs this guard. A shallow-clone fixture
verified that a missing pinned commit is reported and that fetching the exact
revision allows the checks to pass. The hosted workflow itself still needs a
completed run after this change.

## Hosted ARM64 candidate and Docker capacity

GitHub Actions run 44908077935 built commit
`b2e429737275b1f3f74d75608980aa0a4516aed0` without cache on Linux ARM64.
The downloaded archive passed its SHA-256 check and recorded that revision.
The hosted Docker image configuration was
`sha256:5e752d730adde021e49e60ad4428dd1b602c16ca306dbe9fad74b1061cdb5154`;
Docker Desktop represented the loaded image by manifest ID
`sha256:17662c938a300611f973cf3f298b718004e72b66340e6d9352994acb988560ad`.
Exporting the loaded image confirmed the same configuration digest. The
candidate passed 52 workflow tests, 42 browser tests, the simulated CI fixture,
PDF isolation/outage checks, and the Docker-to-Mac model-host fixture.

After the candidate was loaded, the shared Docker VM filesystem became full.
Both the candidate and previous image then failed SQLite startup with a disk
I/O error. The candidate image was removed from Docker, while its verified
archive was retained in the worktree artifact directory. With space restored,
the previous image `sha256:e6fd74e9591abe565a3d78b7f25f72425f9a4d2ed59cbb209930b4320a22aff3`
restarted successfully. Product, MCP/mobile authorization, PDF and restart
persistence acceptance, browser MCP origin checks, and a real local 7B MCP
coding request passed on the restored image. A checked database backup from
before the attempted deployment is retained. The candidate is not deployed;
its worktree deployment still requires sufficient Docker filesystem headroom
and acceptance. A separate derived image was subsequently deployed as described
below. This does not establish staging or full desktop parity.

## Branch deployment using the hosted server binary

The server binary was extracted from the verified hosted image archive and
installed over the previous branch runtime image. Its SHA-256 is
`ed157a11c317c8bbe208c1684d82d482d671fa6a74007e2830f84fb58ad42a82`;
the derived image's Docker Desktop manifest ID is
`sha256:089db6c1f6a4fba2f0ad2bea5419a616cc069da365420dfe6b4700bd4260fb09`.
Its source revision is `b2e429737275b1f3f74d75608980aa0a4516aed0`.
Between the previous image's source revision `7e53964` and that revision,
runtime code changes were limited to workflow service and repository files;
the Dockerfile, frontend, dependency manifests, lockfile, resources and
shared client source were unchanged. The derived image is not the clean hosted
image: it retains the previous image's runtime layers. Its Dockerfile, logs,
hosted archive and checked pre-deployment database backup are retained in the
worktree artifacts.

The derived image passed 52 isolated workflow and 42 browser tests, PDF
isolation and outage checks, and the Docker host-model fixture. After branch
deployment, product creation, MCP/mobile authorization, PDF and persistence
passed after restart; browser MCP origin checks and a real local 7B MCP coding
request also passed. Docker VM free space remained about 2.5 GiB. To recover
space after an initial derived build unpacked the base layers, one unused older
rollback image was removed from Docker after verifying its preserved OCI
archive and manifest; the current previous image is retained. Integration,
staging and complete desktop parity remain unverified.

The isolated workflow suite now also covers team capacity through MCP and the
authenticated browser API. With capacity one, it starts the first work item,
checks that a second start reports capacity without creating a workflow run,
raises capacity through MCP and starts the second item. All 53 workflow tests
passed against the deployed branch image with the simulated model provider.
This validates those interface flows; it does not establish automatic retries,
live third-party providers or staging acceptance.

The two-server Linux planner fixture now also primes one server with a staged
design, clears it through the other, and verifies the stale server's subsequent
confirmation does not apply the cleared product area. It passed three repeated
runs on the running branch image along with its existing concurrent-edit and duplicate-confirmation
checks. This is one ordered clear/confirm scenario for cooperating processes;
it does not cover every concurrent interleaving or non-cooperating writer.

## Atomic workflow transitions

The main workflow stage transitions and failure recording now update the
stage, lifecycle and history in one SQLite transaction, conditioned on the
observed stage and a running status. A conflicting or finalized run is not
overwritten. The separate advance path uses the same database operation and
marks a transition to `done` as completed. Fault-injection tests cover history
write rollback, concurrent stale transitions, failure recording and terminal
state protection. The native Rust library suite passed 311 tests with seven
ignored before the final terminal-guard fixture, which was checked separately.
This does not make agent side effects, coordinator pending-stage updates or Git
push atomic with SQLite. The advance path can perform a Git push before its
database transition and concurrent external delivery remains a separate risk.
Against a disposable native server and simulated provider, a browser/MCP
capacity workflow and a browser approval flow that changed coordinators and
reached test review both passed. Subsequent container validation and branch
deployment are recorded below.

A macOS subprocess fixture subsequently started two independent processes
against one temporary SQLite database and raced the same transition. Across
five runs exactly one process succeeded, the other received a conflict and one
history entry was recorded. This checks one transition on the local filesystem;
the later hosted Linux test run also passed. External side effects remain
separate checks.

The new `workflow-transition-multiprocess` fixture starts two disposable
Linux Studio containers against one temporary volume, holds a SQLite write lock
while both request the same gate rejection, and checks the resulting state and
history. Against the previously deployed image it reproduced two successful
decisions. The atomic-transition candidate passed five races with one success,
one rejected decision and one history entry per race.

The hosted clean Linux ARM64 build of
`68e46c9a059f6c99da26dd608367cafb6b32fa96` passed; its archive checksum and
source revision were verified. The extracted server binary (SHA-256
`c57411451542129709a081443362d7bcc2166d631d83c622b2703d17b87c5375`) was
installed over the preceding branch runtime, producing derived image
`sha256:6d5e6e0059ac96fad429b4a5d8f757cf51ba0ac181fe319dbab329b7059d527c`.
This is not the complete hosted image. In addition to the two-container race,
the candidate passed 53 workflow tests, 43 general browser tests, the dedicated
bridge-token browser fixture, PDF isolation/outage and the Docker host-model
fixture. After deployment, product, MCP/mobile authorization, PDF and
persistence acceptance passed after restart, as did browser MCP-origin and real
local 7B MCP coding checks. The verified archive, build records, checked
pre-deployment database backup and previous image are retained. Docker VM free
space remained about 2.0 GiB. Git pushes and other external effects are still
outside the SQLite transaction; integration and staging are unverified.

## Browser bridge bind settings

The browser Activity view now loads and edits the saved server bind host and
port. Its authenticated API validates inputs and atomically compares both
loaded settings before writing, preserving an unsaved draft when another client
changes either value. It explains restart, environment override and Docker port
publishing behavior. A disposable native server and headless browser exercised
a conflicting MCP edit, draft preservation, reload and successful save. A Rust
API test covered authorization, malformed input, transactional rollback and
simultaneous writes. Token administration remains a separate parity item; the
settings do not themselves change the currently bound listener. The native Rust
library suite passed 306 tests with seven ignored, and the frontend build and
terminology check passed. Subsequent branch image validation is recorded below.

`bash scripts/test native-bridge-bind <server-binary>` additionally starts a
disposable native server with temporary credentials and storage. It verified
unauthorized reads are rejected, the saved host and port persist across
restarts, environment overrides take precedence, and the server listens on the
saved port after the overrides are removed. This does not validate container
port publication or a remote network client.

The hosted clean Linux ARM64 build of commit
`7c47d8c2db46a0619c5bf3c90b6c51e922c12cb0` succeeded; its archive checksum
and recorded revision were verified. The server binary, SHA-256
`69d00c100f991cd13045fe7ec4b18742a8c9206db658fbf8e72f743aa08c41b2`,
was applied to the preceding branch runtime image to create the derived image
`sha256:8ddba210fef2a8b959b4239c66a17c79f7b8bd9a006b3f79a347d6226665879e`.
This is a derived image, not deployment of the complete hosted artifact. It
passed 43 isolated browser and 53 workflow tests, PDF isolation/outage and the
Docker host-model fixture. The refreshed worktree passed product, MCP/mobile
authorization, PDF and persistence acceptance after restart, browser MCP-origin
checks and a real local 7B MCP coding request. A checked database backup and
the previous image are retained. The Docker VM still had approximately 2.3 GiB
free; integration, staging and full desktop parity remain unverified.

## Browser bridge token administration

Activity now exposes write-only replacement and clearing for saved mobile and
MCP tokens. The authenticated API returns only configuration flags and opaque,
process-local keyed revisions; compare-and-swap rejects stale changes. Token
changes take effect immediately unless an environment token overrides them. A
browser replacing its active saved mobile token switches to the new credential;
clearing it disables browser/mobile access until an administrator configures a
token externally. The form warns before both actions and preserves a draft on a
conflict or request error. A response interrupted after a successful write can
leave the new credential active. Revisions are process-local and value-based;
they do not detect an A-to-B-to-A change, and another process or restart requires
a reload. Generic desktop/MCP setting operations still expose stored values.

A disposable native server and headless browser verified conflict preservation,
environment-provided MCP credential precedence, active mobile token rotation,
old-token rejection, persistence after restart, access removal on clear and
recovery using an environment token. The Rust library suite
passed 307 tests with seven ignored; frontend build and terminology checks
passed. The subsequent branch image and deployment checks are recorded below.

The clean hosted ARM64 build of `9a9d9c0ffa56723cd90760e79389d8d2acfb4f24`
passed and its archive checksum and source revision were verified. The server
binary (SHA-256 `b01ebbfbe762d46f3c25c6486010b6fd02678d41b05418f38f34f10e32de0941`)
was installed over the preceding branch runtime, yielding derived image
`sha256:c6918007d3051beb517d71d8cf75f2aeb4cc3abffafa47d31500ba7733bfdc03`.
This is not the complete hosted image. A disposable Docker volume, container
and headless browser verified token conflict, rotation, restart, clearing and
environment recovery; the same candidate passed 43 other browser tests, 53
workflow tests, PDF isolation/outage and the Docker host-model fixture. After
deployment, product, MCP/mobile authorization, PDF and persistence acceptance
passed after restart, as did browser MCP-origin and real local 7B MCP coding
checks. A read-only check confirmed the running branch's mobile and MCP tokens
are environment-controlled. The verified archive, build records, checked
pre-deployment backup and previous image are retained. Docker VM free space
remained about 2.2 GiB; this is not integration or staging acceptance.

## Workflow Git delivery coordination

Manual workflow advancement and the normal Git delivery stage now coordinate
through a per-run in-process lock and, on Unix with a file-backed SQLite database,
a private advisory lock beside the database. Advancement records entry to the Git
stage before delivery and completes only after the push succeeds; an error is
recorded as a failed Git stage. A persisted delivery commit permits retry after a
failed push. This changes manual advancement from push preparation to proceed
through delivery to completion in the same call. A failure from a delayed stage
executor is rejected if another request has already advanced the workflow.

Focused native tests exercised two concurrent advances against a local bare Git
remote, an unavailable delivery, and separate processes contending for the same
lock. The native Rust library suite passed 316 tests with seven ignored. The lock
requires cooperating versions and a filesystem that supports shared
advisory locks; Windows and in-memory databases have only in-process coordination.
It cannot make a remote Git push and a SQLite update one atomic operation: a
crash after a successful push may cause a retry of the same recorded commit.
These tests do not establish full parity or staging acceptance.

The final native Rust suite on `1e5d3e5677650d1f43bcea713c26c0f4fa391eb7`
passed 316 tests with seven ignored; 128 frontend tests, the frontend production
build and terminology check also passed. Both hosted test runs and the clean
Linux ARM64 image build passed for that revision. Its archive checksum and source
revision were verified. The extracted server binary (SHA-256
`c9744655773d871a5474aad3741c6ad8e650c9d9c65fe11889b77711ca1ed341`)
was applied to the preceding branch runtime, whose non-Rust runtime inputs were
unchanged, producing derived image
`sha256:dcd18b42b42845e3950d9e98215bd91ba0da575b5d5d535a68308ae14c9cbaf5`.
This is a derived image, not the full hosted artifact.

The candidate passed five two-container transition races, 53 isolated workflow
tests, 43 general browser tests and a separate token-administration browser
test, PDF isolation/outage checks, and Docker-to-host model discovery and MCP
completion against a fixture. After deployment, product, MCP/mobile authorization,
PDF and persistence acceptance passed across a restart; the published-port
browser MCP-origin checks and a real local 7B MCP coding request also passed.
The branch endpoint after acceptance was `127.0.0.1:55253`; its port can change
when restarted or recreated. A SQLite backup passed `quick_check`, and the prior image is
retained for rollback. Mac integration, staging, real external services and full
desktop parity remain unverified.

The two-container fixture was subsequently extended to hold the delivery lock
while two MCP clients advance the same workflow against a local bare Git remote.
The candidate waited and produced one delivery commit and a completed workflow;
the preceding image failed the fixture by bypassing the held lock. This proves the
tested cross-process scenario, not exactly-once delivery after a process crash.

### Workflow model-call parity (in validation)

The selected work item's latest workflow can now display its recorded model
calls in the browser. MCP exposes the same desktop query through
`aruvi_workflows` / `list_agent_model_calls_for_workflow` with a
`workflow_run_id` argument; the browser uses an authenticated workflow-specific
endpoint. The added isolated workflow test checks authorization, workflow
filtering, MCP/HTTP agreement, and the browser display. See the later deployment
checkpoint at the top of this file for the completed Linux and branch checks.
This adds call summaries; it is not proof
of complete desktop workflow-review parity. The query currently returns all
calls in the workflow, as does the desktop query, without pagination.
