# Scoped model-host checkpoint — 2026-12-09

## Isolated 7B staging rollout — 2026-12-09

Built the merged Model Host commit `16a02b18eb9ac19f7a1f51bf55196c4f0ff4d54b`
from a clean Git archive on the VPS. The Linux AMD64 image is
`sha256:2c6b9684f06469e3754438c0f243cdf27d93ec598b83c82a8decd4aae1e74b33`
and carries that revision label. Before rollout, the packaged image passed a
disposable test using a consistent copy of the current registry and a
checksum-verified 7B model: model discovery and real Studio MCP completion
passed, an invalid token was rejected, and the inference token was denied 20
management route/method combinations. The disposable resources and dedicated
build infrastructure were removed.

The Studio-owned `aruvi-studio-7b-validation` container now runs that image
with the existing model volume and private loopback port. Its management key
was rotated and Studio's existing staging provider was updated to a separate
inference-only key; the previous management key is rejected by the new host.
The staging network reconciler is active and pinned to the new image. Real MCP
completion passed after restarting the Model Host and again after restarting
Studio; the authenticated browser chat streaming endpoint returned a complete
real 7B response. This API streaming check is not an interactive browser or a
complete desktop parity test. Studio staging remains on its previously accepted
application image and uses its existing persistent data.

Checked SQLite backups of the Model Host registry and Studio database, plus
the previous host environment and Studio provider configuration, are stored
owner-only under `/home/dockerapps/aruvi-studio-7b-validation/backup-before-scope-20261210T031519Z`.
The previous image and stopped container `aruvi-studio-7b-validation-pre-scope-rollback`
are retained. Rollback also requires restoring the previous provider credential
and the reconciler's old image pin; the database backup is for recovery and
must not be blindly restored over subsequent staging data. The shared Model
Host staging and production services were not changed. The native window,
physical audio, live third-party providers and full action-by-action parity
remain unverified.

## Earlier candidate evidence

The scoped inference credential and environment adapter changes were merged in
aruvi-model-host PR #12 at `16a02b18eb9ac19f7a1f51bf55196c4f0ff4d54b`.
They have not been deployed to the shared model-host services. The Studio integration and staging deployments remain on Studio
revision `797357d0c96af43e7d5bbddd99c7f7594a423546`.

The model-host candidate passed macOS Rust tests, formatting and strict clippy,
simulated lifecycle and native-adapter tests, and Docker Studio credential and
rotation fixtures. A clean AMD64 image built from `583c682` passed a separate
snapshot test with the real isolated 7B model: Studio MCP completion succeeded,
an invalid credential was rejected, and an inference credential was denied 20
protected management route/method combinations. The runtime source inputs of
that image match the merged tree, but its image label records `583c682`; it is
not an artifact built from the merged commit. The local RustSec advisory database
check reported no vulnerabilities or warnings, and a crates-index check found no
yanked locked dependencies. These checks do not establish live third-party
provider coverage or full native desktop parity.

Before the rollout above, the isolated 7B validation host ran image
`sha256:8e710ebdc38360da6e4388b5fa669a9c01be1a1539229f025dd73216be8e2a41`.
Studio staging then used its management credential for inference. The rollout
above replaced it with the scoped credential. Do not change shared model-host
services without their own deployment acceptance.

The native Studio parity fixture process is present, but computer use returned
`cgWindowNotFound` on 2026-12-09; the remaining native UI comparisons, physical
microphone and playback checks, and live external-provider checks remain open.
The Mac tailnet URL is HTTP, so browser microphone capture requires a trusted
HTTPS endpoint. See the main goal checkpoint for prior integration, staging,
MCP, browser and persistence evidence.
