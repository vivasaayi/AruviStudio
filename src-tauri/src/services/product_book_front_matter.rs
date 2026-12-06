//! Native rendering of Book front matter; layout matches the desktop renderer.
use rquickjs::{Array, Object};
use std::time::Instant;

pub(super) struct NativeFrontMetadata<'a> {
    pub root_count: u64,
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
    rquickjs::Error::new_from_js_message("Product Book front matter", "HTML", message)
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
    fn number(&mut self, value: u64) -> rquickjs::Result<()> {
        self.raw(&value.to_string())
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
    fn rich(&mut self, value: &str, fallback: &str) -> rquickjs::Result<()> {
        let html = super::product_book_rich_text::render(
            if value.is_empty() { fallback } else { value },
            self.limit.saturating_sub(self.output.len()),
            self.deadline,
        )
        .map_err(failure)?;
        self.raw(&html)
    }
    fn inline(&mut self, value: &str) -> rquickjs::Result<()> {
        let html = super::product_book_inline::render(
            value,
            self.limit.saturating_sub(self.output.len()),
            self.deadline,
        )
        .map_err(failure)?;
        self.raw(&html)
    }
    fn references(
        &mut self,
        refs: Option<Array<'_>>,
        mode: &str,
        native: Option<(&[crate::domain::product::ProductReference], &[usize])>,
    ) -> rquickjs::Result<()> {
        let remaining = self.limit.saturating_sub(self.output.len());
        let html = if let Some((items, indices)) = native {
            super::product_book_references::render_native(
                items,
                indices,
                mode,
                remaining,
                self.deadline,
            )?
        } else {
            super::product_book_references::render(
                refs.ok_or_else(|| failure("Product Book references are unavailable"))?,
                mode,
                remaining,
                self.deadline,
            )?
        };
        self.raw(&html)
    }
    fn contents(&mut self, nodes: Array<'_>) -> rquickjs::Result<()> {
        let html = super::product_book_toc::contents(
            nodes,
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
    render_with_work_count(input, limit, deadline, None, None, None)
}

#[cfg(test)]
pub(super) fn render_with_work_count(
    input: Object<'_>,
    limit: usize,
    deadline: Instant,
    native_work_count: Option<usize>,
    native_refs: Option<super::product_book_chapter::NativeReferences<'_>>,
    native_toc: Option<(
        &[super::product_book_toc::TocItem],
        &super::product_book_toc::TocForest,
    )>,
) -> rquickjs::Result<String> {
    render_with_product(
        Some(input),
        super::product_book_renderer::RenderBudget { limit, deadline },
        native_work_count,
        native_refs,
        native_toc,
        None,
        None,
    )
}

pub(super) fn render_with_product(
    input: Option<Object<'_>>,
    budget: super::product_book_renderer::RenderBudget,
    native_work_count: Option<usize>,
    native_refs: Option<super::product_book_chapter::NativeReferences<'_>>,
    native_toc: Option<(
        &[super::product_book_toc::TocItem],
        &super::product_book_toc::TocForest,
    )>,
    native_product: Option<&crate::domain::product::Product>,
    native_meta: Option<&NativeFrontMetadata<'_>>,
) -> rquickjs::Result<String> {
    let super::product_book_renderer::RenderBudget { limit, deadline } = budget;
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
    let product_id = product.string("id")?;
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
    let (root_count, total_nodes, generated_at, mode) = if let Some(meta) = native_meta {
        (
            meta.root_count,
            meta.total_nodes,
            meta.generated_at.to_owned(),
            meta.mode.to_owned(),
        )
    } else {
        let input = input
            .as_ref()
            .ok_or_else(|| failure("Product Book input is unavailable"))?;
        (
            input.get("rootSectionCount")?,
            input.get("totalNodeCount")?,
            input.get("generatedAt")?,
            input.get("renderMode")?,
        )
    };
    let references: Option<Array> = if native_refs.is_none() {
        Some(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Book input is unavailable"))?
                .get("references")?,
        )
    } else {
        None
    };
    let work_count = if let Some(count) = native_work_count {
        count
    } else {
        input
            .as_ref()
            .ok_or_else(|| failure("Product Book input is unavailable"))?
            .get::<_, Array>("productLevelWorkItems")?
            .len()
    };
    let toc: Option<Array> = if native_toc.is_some() {
        None
    } else {
        Some(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Book input is unavailable"))?
                .get("tocTree")?,
        )
    };
    let goals = product.list("goals")?;
    let reference_count = native_refs.map_or_else(
        || references.as_ref().map_or(0, Array::len),
        |(_, selected)| selected.len(),
    );
    if reference_count.saturating_add(goals.len()) > 100_000 {
        return Err(failure(
            "Product Book front matter exceeds the source row limit",
        ));
    }
    let scoped = if native_refs.is_none() {
        Some(Array::new(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Book input is unavailable"))?
                .ctx()
                .clone(),
        )?)
    } else {
        None
    };
    let mut scoped_indices = Vec::new();
    for i in 0..reference_count {
        out.check()?;
        if let Some((items, selected)) = native_refs {
            let index = *selected.get(i).ok_or_else(|| {
                failure("Product Book references do not match the source snapshot")
            })?;
            let reference = items.get(index).ok_or_else(|| {
                failure("Product Book references do not match the source snapshot")
            })?;
            if reference.scope_type == "product" && reference.scope_id == product_id {
                scoped_indices.push(index);
            }
        } else {
            let reference: Object = references
                .as_ref()
                .ok_or_else(|| failure("Product Book references are unavailable"))?
                .get(i)?;
            let scope_type: String = reference.get("scope_type")?;
            let scope_id: String = reference.get("scope_id")?;
            if scope_type == "product" && scope_id == product_id {
                let scoped = scoped
                    .as_ref()
                    .ok_or_else(|| failure("Product Book references are unavailable"))?;
                scoped.set(scoped.len(), reference)?;
            }
        }
    }
    out.raw(
        r####"
    <section class="page title-page" id=""####,
    )?;
    out.raw("product-overview-top")?;
    out.raw(
        r####"">
      <div class="kicker">Aruvi Studio Book</div>
      <h1>"####,
    )?;
    out.escape(&product.string("name")?)?;
    out.raw(
        r####"</h1>
      <div class="deck">"####,
    )?;
    out.rich(
        &product.string("description")?,
        "A durable product narrative generated from Aruvi Studio.",
    )?;
    out.raw(
        r####"</div>
      <div class="book-meta">
        <div class="meta-item"><strong>Product Areas</strong>"####,
    )?;
    out.number(root_count)?;
    out.raw(
        r####"</div>
        <div class="meta-item"><strong>Total Nodes</strong>"####,
    )?;
    out.number(total_nodes)?;
    out.raw(
        r####"</div>
        <div class="meta-item"><strong>References</strong>"####,
    )?;
    out.number(reference_count as u64)?;
    out.raw(
        r####"</div>
        <div class="meta-item"><strong>Delivery</strong>"####,
    )?;
    out.number(metrics.get("done")?)?;
    out.raw(r####" done, "####)?;
    out.number(metrics.get("wip")?)?;
    out.raw(r####" active, "####)?;
    out.number(metrics.get("tbd")?)?;
    out.raw(
        r####" planned</div>
        <div class="meta-item"><strong>Generated</strong>"####,
    )?;
    out.escape(&generated_at)?;
    out.raw(
        r####"</div>
      </div>
    </section>

    <section class="page" id=""####,
    )?;
    out.raw("book-publishing-details")?;
    out.raw(r####"">
      <div class="chapter-kicker">Front Matter</div>
      <h2 class="chapter-title">Publishing Details</h2>
      <div class="front-grid">
        <div class="panel">
          <h3>Rights</h3>
          <div class="index-copy">Generated from the Aruvi Studio semantic product tree for review, EPUB export, and print-ready PDF creation.</div>
        </div>
        <div class="panel">
          <h3>Edition</h3>
          <div class="index-copy">Prepared on "####)?;
    out.escape(&generated_at)?;
    out.raw(
        r####" from the current live product structure and attached delivery stories.</div>
        </div>
        <div class="panel">
          <h3>Catalog Shape</h3>
          <div class="index-copy">"####,
    )?;
    out.number(root_count)?;
    out.raw(r####" product areas, "####)?;
    out.number(total_nodes)?;
    out.raw(r####" total management nodes, "####)?;
    out.number(work_count as u64)?;
    out.raw(
        r####" product-level delivery themes.</div>
        </div>
        <div class="panel">
          <h3>Evidence</h3>
          <div class="index-copy">"####,
    )?;
    out.number(reference_count as u64)?;
    out.raw(r####" scoped "####)?;
    out.raw(if reference_count == 1 {
        "reference"
    } else {
        "references"
    })?;
    out.raw(
        r####" included in this edition.</div>
        </div>
      </div>
    </section>

    <section class="page" id=""####,
    )?;
    out.raw("book-contents")?;
    out.raw(r####"">
      <div class="toc-title">Contents</div>
      <div class="lead">This edition keeps the product tree readable as a technical book: orientation first, then product areas, capabilities, and features, with delivery stories shown as concise implementation notes.</div>
      <div class="section-grid">
        <div class="panel">
          <h3>Vision</h3>
          <div class="body-copy">"####)?;
    out.rich(
        &product.string("vision")?,
        "No product vision recorded yet.",
    )?;
    out.raw(
        r####"</div>
        </div>
        <div class="panel">
          <h3>Goals</h3>
          "####,
    )?;
    if !goals.is_empty() {
        out.raw("<ol class=\"goal-list\">")?;
        for i in 0..goals.len() {
            out.check()?;
            out.raw("<li>")?;
            out.inline(&goals.get(i)?)?;
            out.raw("</li>")?;
        }
        out.raw("</ol>")?;
    } else {
        out.raw("<div class=\"body-copy\">No goals recorded yet.</div>")?;
    }
    out.raw(
        r####"
        </div>
      </div>
      "####,
    )?;
    out.references(
        scoped,
        &mode,
        native_refs.map(|(items, _)| (items, scoped_indices.as_slice())),
    )?;
    out.raw(
        r####"
      <div class="toc-list">
        "####,
    )?;
    if let Some((items, forest)) = native_toc {
        let html = super::product_book_toc::contents_native(
            items,
            forest,
            out.limit.saturating_sub(out.output.len()),
            deadline,
        )?;
        out.raw(&html)?;
    } else {
        out.contents(toc.ok_or_else(|| failure("Product Book contents tree is unavailable"))?)?;
    }
    out.raw(
        r####"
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
    fn front_matter_matches_desktop_source() {
        let source = include_str!("../../../src/features/products/lib/bookExport.ts");
        let source = &source[source.find("function renderFrontMatter(").unwrap()..];
        let body = &source[source.find("  const productReferences =").unwrap()..];
        let body = &body[..body.find("\n}").unwrap()];
        let refs = include_str!("../../../src/features/products/lib/bookExportReferences.ts");
        let refs = &refs[refs.find("export function renderReferenceUri").unwrap()
            ..refs.find("export function filterBookReferences").unwrap()];
        let toc = include_str!("../../../src/features/products/lib/bookExportToc.ts");
        let toc = &toc[toc.find("export function renderBookContentsHtml").unwrap()
            ..toc.find("export function collectNodeIndex").unwrap()];
        let rich = include_str!("../../../src/features/products/lib/bookExportTextRendering.ts");
        let labels = include_str!("../../../src/features/products/lib/productReferences.ts");
        let labels = &labels[labels
            .find("export function getReferenceKindLabel")
            .unwrap()..];
        let js = format!("{rich}\n{refs}\n{toc}\n{labels}\nconst PRODUCT_OVERVIEW_TOP_ID='product-overview-top', BOOK_PUBLISHING_DETAILS_ID='book-publishing-details', BOOK_CONTENTS_ID='book-contents';\nfunction filterReferencesForScope(refs,scope) {{ return refs.filter(r=>r.scope_type===scope.scopeType && r.scope_id===scope.scopeId); }}\nfunction oracle({{product,metrics,rootSectionCount,totalNodeCount,productLevelWorkItems,references,generatedAt,tocTree,renderMode}}) {{\n{body}\n}}");
        let js = js
            .lines()
            .filter(|line| {
                !line.contains("__aruvi_product_book_") && !line.trim().starts_with("if (native)")
            })
            .collect::<Vec<_>>()
            .join("\n")
            .replace("export function", "function")
            .replace(": ProductReference[\"reference_kind\"]", "")
            .replace(": ProductReference[]", "")
            .replace(": BookExportRenderMode", "")
            .replace(": BookTocNode[]", "")
            .replace(": BookTocNode", "")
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
                    "product":{"id":"p","name":texts[count % 6],"description":texts[(count+1)%6],"vision":texts[(count+2)%6],"goals":(0..count%5).map(|i| texts[(count+i)%6]).collect::<Vec<_>>()},
                    "generatedAt":texts[(count+3)%6],"rootSectionCount":count%5,"totalNodeCount":count,
                    "metrics":{"done":count,"wip":count%7,"tbd":0},"productLevelWorkItems":vec![0;count%3],
                    "references":(0..count%5).map(|i| serde_json::json!({"scope_type":if i%2==0 {"product"} else {"feature"},"scope_id":if i%3==0 {"p"} else {"other"},"reference_kind":"external_doc","title":texts[(count+i)%6],"content":texts[(count+i+1)%6],"uri":uris[(count+i)%5]})).collect::<Vec<_>>(),
                    "tocTree":if count%2==0 {serde_json::json!([])} else {serde_json::json!([{"id":"area","level":0,"title":texts[count%6],"children":[{"id":"child","level":1,"title":texts[(count+1)%6],"children":[]}]}])},
                    "renderMode":(["web","print","epub"][count%3]),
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
