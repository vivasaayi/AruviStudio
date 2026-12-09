//! Native rendering of Product Book back matter; layout matches the desktop renderer.
use rquickjs::{Array, Object};
use std::time::Instant;

pub(super) struct NativeBackMetadata<'a> {
    pub total_nodes: u64,
    pub generated_at: &'a str,
    pub mode: &'a str,
    pub metrics: &'a super::product_book_assembly::BookMetrics,
}

struct Writer {
    output: String,
    limit: usize,
    deadline: Instant,
    ticks: usize,
}
fn failure(message: &'static str) -> rquickjs::Error {
    rquickjs::Error::new_from_js_message("Product Book back matter", "HTML", message)
}
impl Writer {
    fn check(&self) -> rquickjs::Result<()> {
        if Instant::now() >= self.deadline {
            Err(failure("Product Book rendering timed out"))
        } else {
            Ok(())
        }
    }
    fn raw(&mut self, value: &str) -> rquickjs::Result<()> {
        super::product_book_inline::push(&mut self.output, value, self.limit).map_err(failure)
    }
    fn escape(&mut self, value: &str) -> rquickjs::Result<()> {
        super::product_book_inline::append_escaped(
            &mut self.output,
            value,
            false,
            self.limit,
            self.deadline,
            &mut self.ticks,
        )
        .map_err(failure)
    }
    fn rich(&mut self, value: &str) -> rquickjs::Result<()> {
        let value = if value.is_empty() {
            "No summary recorded yet."
        } else {
            value
        };
        let html = super::product_book_rich_text::render(
            value,
            self.limit.saturating_sub(self.output.len()),
            self.deadline,
        )
        .map_err(failure)?;
        self.raw(&html)
    }
    fn uri(&mut self, value: &str, mode: &str) -> rquickjs::Result<()> {
        let html = super::product_book_references::uri(
            value,
            mode,
            self.limit.saturating_sub(self.output.len()),
            self.deadline,
        )?;
        self.raw(&html)
    }
}

#[cfg(test)]
pub(super) fn render(
    input: Object<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    render_with_native(input, limit, deadline, None)
}

#[cfg(test)]
pub(super) fn render_with_native(
    input: Object<'_>,
    limit: usize,
    deadline: Instant,
    native: Option<(
        &[super::product_book_references::AtlasEntry],
        &[super::product_book_toc::IndexEntry],
    )>,
) -> rquickjs::Result<String> {
    render_with_product(Some(input), limit, deadline, native, None, None, None)
}

pub(super) fn render_with_product(
    input: Option<Object<'_>>,
    limit: usize,
    deadline: Instant,
    native: Option<(
        &[super::product_book_references::AtlasEntry],
        &[super::product_book_toc::IndexEntry],
    )>,
    native_product: Option<&crate::domain::product::Product>,
    native_meta: Option<&NativeBackMetadata<'_>>,
    native_trim: Option<&super::product_book_renderer::TrimPreset>,
) -> rquickjs::Result<String> {
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    out.check()?;
    let product = if let Some(product) = native_product {
        super::product_book_chapter::ProductFields::Native(product)
    } else {
        super::product_book_chapter::ProductFields::from_input(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Book input is unavailable"))?,
            None,
        )?
    };
    let trim = if let Some(trim) = native_trim {
        super::product_book_assembly::TrimValues::Native(trim)
    } else {
        super::product_book_assembly::TrimValues::from_input(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Book input is unavailable"))?,
            None,
        )?
    };
    let metrics = if let Some(meta) = native_meta {
        super::product_book_assembly::MetricValues::Native(meta.metrics)
    } else {
        super::product_book_assembly::MetricValues::from_input(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Book input is unavailable"))?,
            None,
        )?
    };
    let (total_nodes, generated_at, mode) = if let Some(meta) = native_meta {
        (
            meta.total_nodes,
            meta.generated_at.to_owned(),
            meta.mode.to_owned(),
        )
    } else {
        let input = input
            .as_ref()
            .ok_or_else(|| failure("Product Book input is unavailable"))?;
        (
            input.get("totalNodeCount")?,
            input.get("generatedAt")?,
            input.get("renderMode")?,
        )
    };
    let atlas: Option<Array> = if native.is_some() {
        None
    } else {
        Some(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Book input is unavailable"))?
                .get("referenceAtlas")?,
        )
    };
    let index: Option<Array> = if native.is_some() {
        None
    } else {
        Some(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Book input is unavailable"))?
                .get("nodeIndex")?,
        )
    };
    let (atlas_len, index_len) = if let Some((atlas, index)) = native {
        (atlas.len(), index.len())
    } else {
        (
            atlas.as_ref().map_or(0, Array::len),
            index.as_ref().map_or(0, Array::len),
        )
    };
    if atlas_len.saturating_add(index_len) > 100_000 {
        return Err(failure(
            "Product Book back matter exceeds the source row limit",
        ));
    }
    out.raw(
        r####"
    <section class="page" id=""####,
    )?;
    out.raw("book-reference-atlas")?;
    out.raw(r####"">
      <div class="chapter-kicker">Back Matter</div>
      <h2 class="chapter-title">Reference Atlas</h2>
      <div class="chapter-intro">Quick lookup for scoped notes, external docs, evidence, architecture references, and standards attached to this product book.</div>
      "####)?;
    if atlas_len != 0 {
        out.raw(
            r####"
        <div class="reference-list">
          "####,
        )?;
        for i in 0..atlas_len {
            out.check()?;
            let (id, kind, title, path, summary, uri) = if let Some((items, _)) = native {
                let entry = &items[i];
                (
                    entry.id.clone(),
                    entry.kind_label.clone(),
                    entry.title.clone(),
                    entry.path_label.clone(),
                    entry.summary.clone(),
                    entry.uri.clone(),
                )
            } else {
                let entry: Object = atlas
                    .as_ref()
                    .ok_or_else(|| failure("Product Book reference atlas is unavailable"))?
                    .get(i)?;
                (
                    entry.get::<_, String>("id")?,
                    entry.get::<_, String>("kindLabel")?,
                    entry.get::<_, String>("title")?,
                    entry.get::<_, String>("pathLabel")?,
                    entry.get::<_, String>("summary")?,
                    entry.get::<_, String>("uri")?,
                )
            };
            out.raw(
                r####"
            <div class="reference-item" id="reference-"####,
            )?;
            out.escape(&id)?;
            out.raw(
                r####"">
              <div class="meta-label">"####,
            )?;
            out.escape(&kind)?;
            out.raw(
                r####"</div>
              <h3 style="margin-top: 6px;">"####,
            )?;
            out.escape(&title)?;
            out.raw(
                r####"</h3>
              <div class="reference-path">"####,
            )?;
            out.escape(&path)?;
            out.raw(
                r####"</div>
              <div class="note-copy">"####,
            )?;
            out.rich(&summary)?;
            out.raw(
                r####"</div>
              "####,
            )?;
            out.uri(&uri, &mode)?;
            out.raw(
                r####"
            </div>
          "####,
            )?;
        }
        out.raw(
            r####"
        </div>
      "####,
        )?;
    } else {
        out.raw(
            "<div class=\"body-copy\">No scoped references are attached to this edition yet.</div>",
        )?;
    }
    out.raw(
        r####"
    </section>

    <section class="page" id=""####,
    )?;
    out.raw("book-node-index")?;
    out.raw(r####"">
      <div class="chapter-kicker">Back Matter</div>
      <h2 class="chapter-title">Node Index</h2>
      <div class="chapter-intro">Alphabetical index of structural nodes, useful when the PDF sidebar or EPUB nav is too coarse.</div>
      <div class="index-list">
        "####)?;
    for i in 0..index_len {
        out.check()?;
        let (id, title, kind, path) = if let Some((_, items)) = native {
            let entry = &items[i];
            (
                entry.id.clone(),
                entry.title.clone(),
                entry.kind_label.to_owned(),
                entry.path_label.clone(),
            )
        } else {
            let entry: Object = index
                .as_ref()
                .ok_or_else(|| failure("Product Book node index is unavailable"))?
                .get(i)?;
            (
                entry.get::<_, String>("id")?,
                entry.get::<_, String>("title")?,
                entry.get::<_, String>("kindLabel")?,
                entry.get::<_, String>("pathLabel")?,
            )
        };
        out.raw(
            r####"
          <div class="index-item">
            <a href="#"####,
        )?;
        out.escape(&id)?;
        out.raw(r####"" class="inline-link"><strong>"####)?;
        out.escape(&title)?;
        out.raw(
            r####"</strong></a>
            <div class="index-path">"####,
        )?;
        out.escape(&kind)?;
        out.raw(r####" · "####)?;
        out.escape(&path)?;
        out.raw(
            r####"</div>
          </div>
        "####,
        )?;
    }
    out.raw(
        r####"
      </div>
    </section>

    <section class="page" id=""####,
    )?;
    out.raw("book-export-notes")?;
    out.raw(
        r####"">
      <div class="chapter-kicker">Colophon</div>
      <h2 class="chapter-title">Export Notes</h2>
      <div class="back-grid">
        <div class="panel">
          <h3>Trim Preset</h3>
          <div class="index-copy">"####,
    )?;
    out.escape(&trim.string("label")?)?;
    out.raw(r####". "####)?;
    out.escape(&trim.string("description")?)?;
    out.raw(
        r####"</div>
        </div>
        <div class="panel">
          <h3>Delivery Snapshot</h3>
          <div class="index-copy">"####,
    )?;
    out.raw(&metrics.get("done")?.to_string())?;
    out.raw(r####" done, "####)?;
    out.raw(&metrics.get("wip")?.to_string())?;
    out.raw(r####" active, "####)?;
    out.raw(&metrics.get("tbd")?.to_string())?;
    out.raw(r####" planned, "####)?;
    out.raw(&metrics.get("blocked")?.to_string())?;
    out.raw(
        r####" blocked.</div>
        </div>
        <div class="panel">
          <h3>Catalog Snapshot</h3>
          <div class="index-copy">"####,
    )?;
    out.escape(&product.string("name")?)?;
    out.raw(r####" exported with "####)?;
    out.raw(&total_nodes.to_string())?;
    out.raw(r####" semantic nodes on "####)?;
    out.escape(&generated_at)?;
    out.raw(
        r####".</div>
        </div>
      </div>
    </section>
  "####,
    )?;
    out.check()?;
    Ok(out.output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn back_matter_matches_desktop_source() {
        let source = include_str!("../../../src/features/products/lib/bookExport.ts");
        let source = &source[source.find("function renderBackMatter(").unwrap()..];
        let body = &source[source.find("  return `").unwrap()..];
        let body = &body[..body.find("\n}").unwrap()];
        let refs = include_str!("../../../src/features/products/lib/bookExportReferences.ts");
        let refs = &refs[refs.find("export function renderReferenceUri").unwrap()
            ..refs
                .find("export function renderBookReferencesHtml")
                .unwrap()];
        let rich = include_str!("../../../src/features/products/lib/bookExportTextRendering.ts");
        let js = format!("{rich}\n{refs}\nconst BOOK_REFERENCE_ATLAS_ID='book-reference-atlas', BOOK_NODE_INDEX_ID='book-node-index', BOOK_EXPORT_NOTES_ID='book-export-notes';\nfunction oracle({{product,generatedAt,trimPreset,totalNodeCount,metrics,referenceAtlas,nodeIndex,renderMode}}) {{\n{body}\n}}");
        let js = js
            .lines()
            .filter(|line| {
                !line.contains("__aruvi_product_book_") && !line.trim().starts_with("if (native)")
            })
            .collect::<Vec<_>>()
            .join("\n")
            .replace("export function", "function")
            .replace(": BookExportRenderMode", "")
            .replace(": string[]", "")
            .replace(": string", "");
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            ctx.eval::<(), _>(js).unwrap();
            let oracle: rquickjs::Function = ctx.globals().get("oracle").unwrap();
            let texts = ["", "<&\"'", "a `code & x`", "é 😀", "Line 1\n\n- point", "\u{0} bad"];
            let uris = ["", "https://example.org/a", "javascript:alert(1)", "docs/page", "//host/a"];
            for count in 0..300 {
                let input = serde_json::json!({
                    "product":{"name":texts[count % texts.len()]},
                    "generatedAt":texts[(count + 1) % texts.len()],
                    "trimPreset":{"label":texts[(count + 2) % texts.len()],"description":texts[(count + 3) % texts.len()]},
                    "totalNodeCount":count,"metrics":{"done":count,"wip":count % 7,"tbd":0,"blocked":2},
                    "referenceAtlas":(0..count % 5).map(|i| serde_json::json!({"id":format!("id-{i}"),"kindLabel":texts[(count+i)%texts.len()],"title":texts[(count+i+1)%texts.len()],"pathLabel":texts[(count+i+2)%texts.len()],"summary":texts[(count+i+3)%texts.len()],"uri":uris[(count+i)%uris.len()]})).collect::<Vec<_>>(),
                    "nodeIndex":(0..count % 7).map(|i| serde_json::json!({"id":format!("node-{i}"),"kindLabel":texts[(count+i)%texts.len()],"title":texts[(count+i+1)%texts.len()],"pathLabel":texts[(count+i+2)%texts.len()]})).collect::<Vec<_>>(),
                    "renderMode":(["web","print","epub"][count % 3]),
                });
                let object = ctx.json_parse(input.to_string()).unwrap().into_object().unwrap();
                let expected: String = oracle.call((object.clone(),)).unwrap();
                let actual = render(object.clone(), 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap();
                assert_eq!(actual, expected, "case {count}");
                assert!(render(object.clone(), 10, Instant::now() + Duration::from_secs(2)).is_err());
                assert!(render(object, 1024 * 1024, Instant::now()).is_err());
            }
        });
    }
}
