# Product Book migration checkpoint

The desktop Product Book is a separate feature from the planner review packet.
Browser and MCP exports now cover Docs HTML, Book HTML, EPUB and PDF using the
shared renderer. Full parity and release readiness remain open because the
limitations and validation items below are not complete.

The current source renders Docs and Book HTML, including Book print and EPUB
modes, from typed Rust inputs without creating a QuickJS runtime. QuickJS error
types and test-only legacy comparison paths remain; the desktop renderer is a
test oracle. The Docs change passed native fixture and test coverage, clean
ARM64 and AMD64 image acceptance, and the isolated large Book browser/MCP and
PDF-content fixture on the current worktree image. Earlier checkpoints below
describe the value-container implementation as it existed at those points.

The current web source provides a Docs/Book HTML preview in a sandboxed frame
using the authenticated export endpoint. Chapter controls open the corresponding
guarded hierarchy editor, scoped Work view or Planner requests for improvements,
children and stories. The product heading opens product editing or Planner, and
work cards open or prepare improvements for the selected item after checking its product. Exported HTML now
includes the escaped work-item record IDs used for this navigation. The
frame permits same-origin access for the parent to add these controls, but does
not permit scripts; its content policy blocks external resources. A native-server
browser fixture verifies these actions, script and external-resource blocking,
stale product results and unavailable hierarchy data. Editing opens the existing
product tree form rather than an inline form. EPUB and PDF remain downloads.
On the deployed `e8604d53` image, a disposable browser fixture additionally
opened a nested task from both Docs and Book previews and staged that task's
own ID for improvement through Planner. This does not compare native-window
behavior or exercise every nested interaction.
The desktop overview's nested cards previously propagated a child click to its
parent, navigating to the parent story. A mocked-Tauri browser regression
reproduced this and now verifies that the child task opens; the surrounding
15-test desktop product suite and production frontend build passed. Actual
native-window interaction remains unverified.
The preview scenario passed against clean ARM64 and AMD64 images at revision
`4474a91`, including chapter actions and draft protection. The preview scenario
also passed against the isolated `8c672ffa` image fixture; neither used the
worktree's persistent data. Later worktree deployment evidence is recorded in
`model-client-goal.md`.

The chapter edit shortcut asks before replacing changed product-tree forms and
does not replace them if the user edits again or closes the preview while its
refresh is in flight. Product selection, manual product refresh and product
creation also ask before discarding changed tree forms; refresh and creation
preserve newer edits made while their requests are in flight. Browser reload
receives an unsaved-form warning. Hierarchy saves, creation and reorder preserve
other drafts, and deleting a node or resetting a plan asks before discarding them.
Reference forms retain newer edits made during a save and participate in product,
Work and Planner scope-change and reload warnings. Other product mutations still
need audit.

Record IDs used in Docs and Book HTML chapter, contents, reference and index
attributes are escaped by both the backend renderer and the desktop comparison
renderer. This protects exports containing unusual imported or legacy IDs; normal
generated IDs render unchanged. Native renderer tests exercise IDs containing
quotes and compare the backend with the desktop renderer. The sandboxed preview
remains sandboxed. The containing image is deployed in the worktree; the
unusual-ID checks were native renderer tests, not a deployed-data test.

## Overview action comparison

This comparison is based on the desktop overview components and controller and
the browser preview source. It is not a native-window acceptance test. The
desktop overview is an interactive React view; the browser preview is rendered
export HTML with controls added by the parent page.

| Desktop overview action | Browser preview action | Difference to validate |
| --- | --- | --- |
| Edit Book | Edit product | Desktop opens a product dialog; browser opens the separate product form. |
| Improve Book; Add Chapter | Improve product; Plan a product area | Both prepare Planner requests; compare the resulting staged scope and prompts. |
| Edit chapter or section | Edit the named hierarchy node | Desktop opens a dialog; browser refreshes the tree and opens its editor, subject to draft protection. |
| Improve chapter or section; Add Section or Child Section | Improve the named node; Plan children | Both prepare Planner requests; compare staged scope and generated results. |
| Add Story to a capability | Plan stories for the named node | Compare staged scope and generated results. |
| Open or improve a work item | Open work item; Improve work item | Browser verifies the current product before navigation or staging; compare desktop interaction and nested work cards. |

These mappings do not establish identical layout, focus behavior, dialog state,
loading behavior, or Planner results. Those require native-window and browser
interaction checks with representative products. A disposable native-server
browser fixture verified the staged product and hierarchy node IDs and prepared
prompts for the product, area, capability and story shortcuts. It did not run
the resulting plans or compare them against the native window.
The preview's area and capability improvement prompts now match the desktop
controller, including the capability's parent area; the fixture checks their
exact text and staged IDs. This source-level comparison and disposable test do
not establish model output or native-window behavior. The product-tree
capability shortcut also includes the parent area; its exact prompt and staged
ID passed a browser check against the rebuilt server.

## Existing behavior to preserve

- Docs HTML renders product narrative, hierarchy, scoped references, delivery
  stories and tasks, metrics, navigation and status labels.
- Book HTML, EPUB and PDF share a book renderer with chapter numbering, nested
  hierarchy, rich text, reference atlas, index, table of contents and front/back
  matter. EPUB has its own navigation and archive layout; PDF uses a browser
  print step. Trim presets are trade 6×9, A5 and US Letter.
- Product and reference data, area/capability ordering, parent/child work items,
  status and empty-section behavior must remain product-scoped and escaped.
  Long text, malformed markup and untrusted URLs require explicit handling.
- Native exports render through the shared backend and use Rust commands to
  write files or produce PDF/EPUB. Browser downloads and MCP access use a
  server-side artifact interface without requiring a host path.

## Work remaining

- [x] Correct the desktop view/export source: fetch complete product work items
  through a shared Rust query; expose it via MCP. The page loads delivery items
  on request, while exports load them automatically. The query does not cap
  results, so very large products can still consume substantial memory.
- [x] Implement a product-scoped snapshot containing the product, hierarchy,
  reachable references and all work items. One SQLite read transaction prevents
  concurrent changes from mixing versions. Desktop exports and the authenticated
  MCP catalog action use it. Database tests exercise concurrent writes, reference
  scope and more than 2,000 work items. A preflight in the same transaction
  rejects snapshots over 64 MiB of raw database values or 100,000 candidate rows
  before loading them; it does not truncate them. It includes all table columns
  and some reference candidates that may later be filtered out, so it can reject
  a snapshot whose final renderer input would be smaller.
- [x] Move EPUB archive packaging into a reusable Rust service and use it for
  desktop export. This no longer invokes the system `zip` utility or writes a
  temporary source tree; archive tests inspect the first uncompressed mimetype,
  book content, navigation and escaped metadata. The service currently packages
  caller-rendered XHTML in memory; real renderer output and EPUB reader
  compatibility still need end-to-end validation.
- [x] Capture an actual desktop-rendered 501-item EPUB fixture, package it via
  the Rust service, and check it with EPUBCheck 5.4.0: zero errors or warnings.
  Relative reference paths are retained as text in EPUB rather than links to
  files absent from the archive. Reproduce with `scripts/test-product-book-epub`
  and `EPUBCHECK_DIR` pointing to the unpacked [official EPUBCheck 5.4.0
  distribution](https://github.com/w3c/epubcheck/releases/tag/v5.4.0).
  This fixture does not cover image resources. Passing EPUBCheck does not prove
  reader compatibility.
- [ ] Port the Docs HTML and Book renderers to shared backend services, including
  all rich text, reference, index, numbering, layout and trim semantics. Compare
  output against desktop fixtures and inspect representative rendered pages.
  Production now calls the Rust assembly directly; the bundled TypeScript
  renderer remains a test-only comparison oracle. Docs and Book now render
  typed production snapshots without a QuickJS runtime. An authenticated MCP `aruvi_catalog` action
  `render_product_book` returns Docs or Book HTML; Book output also includes
  table of contents and trim metadata. Book supports web, print and EPUB modes
  and all three trim presets; Docs supports web mode.
  A 2,102-item fixture compares all four desktop render modes byte-for-byte apart
  from their generation timestamps (`scripts/test-product-book-renderer`).
  Bundled output is checked against source in the frontend test suite. The
  renderer limits input to 64 MiB, output to 256 MiB, execution to 30
  seconds, and simultaneous snapshots/renders to two. Serialization now stops
  at the input limit. The source snapshot also has the conservative raw-data and
  row limits described above; neither limit is a strict process-memory cap.
  Locale-aware sorting uses ICU4X in a native callback. Browser and desktop
  requests send their browser locale; MCP accepts an optional BCP 47 `locale`,
  defaulting to `en-US` when omitted. This default replaces the earlier
  codepoint ordering. ICU and browser Unicode data versions may differ, so
  identical sorting for every language and browser version is not guaranteed.
  Native allocations are not covered by a strict process-memory limit, and the
  execution deadline cannot interrupt an individual native comparison.
  Rich-text blocks, inline escaping and backtick formatting now run in Rust;
  the desktop implementation remains the comparison oracle. The native
  renderers bound their output at 256 MiB and check the shared deadline while
  rendering. Their allocations are outside a single strict process-memory cap,
  and individual native operations cannot be forcibly interrupted.
  Contents item numbering and tree construction, contents and web-sidebar HTML,
  and hierarchy-index collection and sorting now run in Rust. Index sorting
  is stable and checks the deadline between ICU
  comparisons. A single comparison and JSON serialization cannot be forcibly
  interrupted, and native copies are outside a strict process-memory cap.
  Delivery work-item sorting and parent planning also run in Rust; assembly
  attaches the original items to the native plan without a JSON round trip. Duplicate IDs or
  non-finite sort values fail rather than producing an ambiguous tree. Sorting
  uses the same ICU locale as the backend renderer. As with other native
  paths, the production top-level work-item plan now reads typed Rust snapshot
  records rather than extracting their fields from QuickJS values. Scoped
  chapter work forests also use typed records in production; Docs assembly still
  uses QuickJS objects and arrays as temporary containers.
  A 2,102-item comparison checks the typed plan and Docs/Book output against the
  existing path, including a deep parent chain; smaller comparisons cover three
  locales, size and time limits, duplicate IDs and mismatched snapshot lengths.
  The full Rust library suite passed 418 tests with nine ignored before the
  added large comparison, which also passed independently. A desktop export
  comparison and five browser/MCP Product Book checks passed against a freshly
  built native server. Clean-image and worktree deployment remain pending.
  As with other native operations, its allocations are outside a strict
  process-memory cap. A sort and
  an individual collation comparison cannot be interrupted; an expired deadline
  is reported after sorting to keep the comparator consistent. Nested delivery work-item lists now render in Rust
  for both desktop overview and Book variants. The shared excerpt truncation replaces a split UTF-16
  surrogate with U+FFFD: previously, truncating an emoji at that boundary could
  leave invalid Unicode and cause a backend export serialization error.
  Product Book reference scoping, atlas entries, URI safety decisions and
  reference HTML also run in Rust. The Book back matter (reference atlas, node
  index and export notes), Book front matter and Book product-area and nested
  capability chapters, and Docs product-area and capability chapters, render
  in Rust; desktop source remains the differential oracle. The chapter callbacks
  assemble delivery and reference scopes and traverse hierarchy iteratively.
  Docs descendant metrics preserve its legacy scope rules. Book assembly and
  its data preparation and request adaptation now run in Rust; Book no longer
  needs QuickJS assembly values. Book assembly returns its HTML and
  contents as native values without encoding and parsing an intermediate JSON
  result. A counting serializer preserves the previous exact encoded-size
  limit without allocating that intermediate string; individual serialization
  operations remain cooperative and cannot be forcibly interrupted. The full
  Rust library suite passed 419 tests with nine ignored, the desktop export
  comparison passed, and five browser/MCP checks passed against a freshly
  rebuilt native server. Clean-image run `47438817220` for revision `78a3650`
  passed on ARM64 and AMD64: each ran 67 workflow tests, 77 remote tests, one
  CI browser test and the PDF outage check. The later `e1eba60` image includes
  and deploys those changes to the Mac worktree; see `model-client-goal.md` for
  its acceptance and limits.
  Docs data
  preparation and outer page assembly also run in Rust, including contents
  traversal and numbering with the desktop's distinct node-ID rules. The
  Docs styles now come from a shared backend resource read directly by Rust.
  Book styles are assembled by Rust from precomputed templates generated from
  the desktop style oracle; the frontend test verifies those templates remain
  synchronized. Rust formats the generation timestamp, with fixed-time parity
  checked against QuickJS in UTC and New York around daylight-saving changes.
  The desktop implementation remains an output comparison oracle.
  Native callbacks bound output and
  check a cooperative deadline; serialization, sorting, a single comparison
  and some other operations cannot be interrupted. Native allocations and
  QuickJS copies remain outside a strict shared memory cap.
  Desktop HTML, EPUB and PDF exports call this same backend renderer and retain
  their native file writers. Browser and MCP HTML/EPUB/PDF exports use it as well;
  image-resource packaging and broad visual comparison remain open.
  Docs and Book HTML share the same reference URL scheme checks; unsafe URLs
  remain visible as text rather than clickable links.
  For a local worktree, request a rendered book with:

  ```sh
  scripts/mcp call aruvi_catalog '{"action":"render_product_book","arguments":{"product_id":"PRODUCT_ID","format":"book","render_mode":"epub","trim_preset":"a5"}}'
  ```
- [ ] Provide authenticated browser and MCP export interfaces for each supported
  artifact. Docs HTML, Book HTML, EPUB and PDF are available through the product
  browser and `aruvi_catalog.export_product_book`; MCP returns a filename, media
  type and base64 bytes. Artifacts over 24 MiB fail explicitly; PDF source is
  limited to 12 MiB and PDF rendering to 60 seconds. EPUB and PDF can include
  embedded PNG, JPEG, BMP, static GIF and static WebP data images, subject to count, dimension and byte
  limits (32 references, 4 MiB per image, 12 MiB total unique image data, and
  2048 pixels per dimension). Static WebP is converted to PNG for EPUB and PDF;
  orientation and the embedded ICC color profile are retained. BMP is converted
  to PNG without retaining BMP metadata. The converted
  image is also subject to the 4 MiB per-image and 12 MiB total limits; decoding
  and conversion have additional transient allocations outside those byte limits.
  GIF is a core [EPUB 3 media type](https://www.w3.org/TR/epub-33/#sec-core-media-types).
  Repository-relative paths, remote URLs, animated PNG/GIF/WebP and other image types
  fail explicitly; safe scope-aware resolution and
  broader format support remain open. HTML may reference external resources.
  The existing browser/MCP fixture includes PNG, JPEG and a duplicate PNG; the
  captured EPUB passed EPUBCheck 5.4.0 and the captured PDF contained both
  image types, with its first page visually inspected. The EPUB writer used by
  desktop shares the same image packaging code. Static GIF packaging and
  animated-GIF rejection have local Rust coverage; a desktop-rendered fixture
  with an inserted GIF passed EPUBCheck, and a native PDF worker rendered a
  GIF that was visually inspected. The Linux browser/MCP fixture verified the
  GIF's exact bytes in EPUB, rejected animated GIFs, and generated PDF. Its
  captured EPUB passed EPUBCheck without findings, and the PDF contained the
  distinct GIF-sized image. A disposable deployed-branch product also exported
  the GIF through MCP and was archived. Reader and physical desktop acceptance
  remain open.
  The export action accepts `product_id`, `format` (`docs_html`, `book_html`,
  `epub`, or `pdf`), `trim_preset` (`trade-6x9`, `a5`, or `us-letter`), and optional `locale`. For example:

  ```sh
  scripts/mcp call aruvi_catalog '{"action":"export_product_book","arguments":{"product_id":"PRODUCT_ID","format":"epub","trim_preset":"a5"}}'
  ```
  The isolated remote suite downloads both HTML variants and EPUB in a real
  browser, inspects the EPUB contents, tests MCP export and authentication, and
  checks that another product's data is excluded. A captured browser EPUB
  passed EPUBCheck 5.4.0 with zero findings. A 2,102-item backend HTML artifact
  test covers pagination and child items. Set `ARUVI_REMOTE_EPUB_OUTPUT` when
  running `scripts/test-container-remote.sh` to retain the test EPUB.
  The same suite downloads PDF in all three trim presets and exercises MCP PDF
  export. Captured PDFs had expected page dimensions, tagged structure and
  searchable product-scoped content; an A5 chapter was visually inspected. Set
  `ARUVI_REMOTE_PDF_OUTPUT_DIR` to retain those fixture files. Native real-browser
  tests also verify that scripts and external requests do not execute.
  PDF uses Chromium and Playwright with JavaScript disabled, external requests
  blocked, an empty secret environment and a private temporary directory.
  The worktree and isolated test use a separate non-root PDF container with no
  network, a read-only root filesystem, dropped capabilities, no-new-privileges,
  memory/PID limits, and only a private Unix socket shared with the app. It has
  no app database, repositories or API tokens. Chromium's own sandbox remains
  disabled there because this Mac's container runtime denies its namespace
  operation; the container is an additional isolation boundary, not a proof of
  Chromium sandboxing. The app fails closed if the renderer is unavailable.
  Staging and production adapters include the sidecar; disposable local fixtures
  exercised PDF rendering and restart persistence. Actual staging and production
  deployments remain unvalidated and are not release-ready on this evidence.
  Other servers can use `ARUVI_PDF_SOCKET` for an isolated service, or configure
  `ARUVI_PDF_NODE`, `ARUVI_PDF_BROWSER`, and `ARUVI_PDF_PLAYWRIGHT_PATH` for a
  local worker; local `ARUVI_PDF_SANDBOX` defaults to `1`.
  Desktop PDF export now uses the same guarded PDF renderer and image policy,
  retaining the requested page dimensions, margins and header labels. Native
  runtime configuration may specify `ARUVI_PDF_NODE`, `ARUVI_PDF_BROWSER`, and
  `ARUVI_PDF_PLAYWRIGHT_PATH`; on macOS the development fallback locates
  Playwright in the source checkout and its browser cache in the user's home;
  if its default browser cannot launch and no browser is explicitly configured,
  it tries installed Google Chrome or Chromium in `/Applications`.
  A packaged native dependency layout and Windows validation remain open.
- [x] Move desktop exports to the shared backend renderer and retain the native
  file writers and reveal flow. Tauri IPC is exercised with a real database and
  the export UI is tested with mocked native file writes. Actual native window,
  file reveal, and real PDF/EPUB reader checks remain open; the TypeScript
  renderer remains available as a test oracle and is not removed.
- [ ] Validate multi-product isolation, nested stories/tasks, more than 2,000
  work items, empty products, malformed content, concurrent edits, unauthorized
  requests and export failures. Test all artifact formats, trim presets and the
  actual browser download, plus native desktop behavior where available. A real
  SQLite fixture with 2,102 scoped work items checked every numbered story, a
  child task and another product's exclusion in Docs HTML, Book HTML and the
  generated EPUB archive. A separate native Chromium PDF fixture extracted all
  titles and the child task from 310 pages with macOS PDFKit; reproduce with
  `scripts/test-large-product-book-pdf`. A separate isolated Docker fixture
  verified every numbered item, the child and product isolation through actual
  browser downloads and MCP exports in all four formats; on macOS PDFKit also
  inspected both PDF results. Run `ARUVI_TEST_LARGE_BOOK=1 bash
  scripts/test-host-browser-fixture.sh remote -g 'large Product Book downloads
  through browser and MCP'`. On 2026-12-04 this passed against worktree image
  revision `4474a91` using the installed Chrome via `ARUVI_CHROME_PATH`;
  macOS PDFKit inspected the contents of both PDFs. This synthetic fixture does
  not establish visual layout or native-window acceptance; non-macOS checks
  only the PDF signature.
  The same large fixture passed on 2026-12-08 against the exact `e8604d53`
  image deployed to the worktree. Browser and MCP exports each contained all
  2,101 numbered stories and the nested task in HTML, EPUB and PDF, while the
  other product's story was absent; macOS PDFKit inspected both PDF texts.
  The fixture used isolated data, not the running worktree database.
