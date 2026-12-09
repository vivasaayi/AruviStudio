# Standalone candidate validation

On 2026-12-05, candidate `6c6efc2` was checked on macOS ARM64 with the
installed stable Rust toolchain. This is a local development checkpoint, not
a release.

- Its source files and license matched the AruviStudio subtree and root license.
- The crate passed 67 offline locked tests. `cargo package --locked --offline`
  built the package locally, and the unpacked package passed the same 67 tests;
  nothing was published.
- A disposable independent consumer resolved `6c6efc2` from this local Git
  repository, then passed 33 tests offline with its locked dependencies.
  Cargo required one initial local Git fetch before offline resolution.
- That independent consumer reached the native Model Host: the 7B coding model
  passed discovery, completion, streaming, JSON-object completion and
  token-limit handling. The separate integration host passed discovery, text,
  streaming, token-limit handling and a synthetic Piper-to-Whisper round trip.
  Existing management-capable host credentials were provided on standard input.
- A disposable copy of AruviStudio at `c0b233ec` compiled its headless server
  with a local Git dependency pinned to `6c6efc2`, then passed a locked offline
  repeat. The live Studio branch was not changed to depend on this candidate.
- A sparse crates.io index check found no yanked or checksum-mismatched entries
  among 161 registry entries in the candidate lockfile. This is not a complete
  security advisory audit and does not cover non-registry sources.

The candidate has a private GitHub remote. Existing consumers and Studio use
their prior Studio-hosted client; private dependency access for portable CI,
independent ownership, migration, versioning policy, release automation, cloud
providers and physical audio remain open. Local-path and `file://` Git dependencies are for this validation only.

## Standalone-linked Studio runtime

A disposable Studio source copy at `f4c011ae` was built as a native server with
its model-client dependency switched to local Git commit `6c6efc2`. The server
passed real 7B coding-model discovery, MCP completion and Copilot, and headless
browser Chat in buffered and streaming modes. Its first synthetic Piper-to-Whisper
transcription did not match the fixture; an immediate repeat passed. The cause
of that mismatch was not established. After freeing disk space, five additional
Studio native-server runs passed its expected-phrase check; five direct
standalone-client probes passed their less strict keyword check. These are small
samples using different criteria and do not identify the cause or establish
speech reliability. The same server then completed a disposable MCP product-to-delivery workflow;
the generated JavaScript passed syntax and isolated behavioral checks before
push to a temporary local Git origin. The live Studio dependency and deployed
branch image were not changed by this test.

## Prepared standalone CI

The candidate includes a GitHub Actions workflow for formatting, strict Clippy,
locked tests, package verification and testing the unpacked package on Linux
and macOS. The equivalent
commands passed locally on macOS in offline mode: 67 crate tests and 67 unpacked
package tests. The workflow was pushed to the private repository after this rehearsal; its
hosted result must be checked separately. It does not yet include security
advisory checks or a real-host fixture.
