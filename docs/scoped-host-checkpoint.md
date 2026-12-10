# Scoped model-host checkpoint — 2026-12-09

The scoped inference credential and environment adapter changes were merged in
aruvi-model-host PR #12 at `16a02b18eb9ac19f7a1f51bf55196c4f0ff4d54b`.
They have not been deployed to the shared model-host services or to the isolated
7B instance. The Studio integration and staging deployments remain on Studio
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

The existing isolated 7B validation host remains on image
`sha256:8e710ebdc38360da6e4388b5fa669a9c01be1a1539229f025dd73216be8e2a41`.
Studio staging currently uses its management credential for inference. Replace
that with the scoped credential only after deploying and validating a suitable
merged-revision host artifact, backing up its persistent registry, and updating
the pinned staging network reconciler. Retain the old image and credential for
rollback. Do not change shared model-host services without their own deployment
acceptance.

The native Studio parity fixture process is present, but computer use returned
`cgWindowNotFound` on 2026-12-09; the remaining native UI comparisons, physical
microphone and playback checks, and live external-provider checks remain open.
The Mac tailnet URL is HTTP, so browser microphone capture requires a trusted
HTTPS endpoint. See the main goal checkpoint for prior integration, staging,
MCP, browser and persistence evidence.
