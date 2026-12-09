//! Native data preparation and outer HTML assembly for Docs exports.
use icu_collator::CollatorBorrowed;
use rquickjs::{Array, Object};
use std::sync::OnceLock;
use std::time::Instant;

fn failure(message: &'static str) -> rquickjs::Error {
    rquickjs::Error::new_from_js_message("Product Docs assembly", "HTML", message)
}
struct Writer {
    output: String,
    limit: usize,
    deadline: Instant,
    ticks: usize,
}
impl Writer {
    fn check(&self) -> rquickjs::Result<()> {
        if Instant::now() >= self.deadline {
            Err(failure("Product Docs rendering timed out"))
        } else {
            Ok(())
        }
    }
    fn remaining(&self) -> usize {
        self.limit.saturating_sub(self.output.len())
    }
    fn raw(&mut self, text: &str) -> rquickjs::Result<()> {
        super::product_book_inline::push(&mut self.output, text, self.limit).map_err(failure)
    }
    fn escape(&mut self, text: &str) -> rquickjs::Result<()> {
        super::product_book_inline::append_escaped(
            &mut self.output,
            text,
            false,
            self.limit,
            self.deadline,
            &mut self.ticks,
        )
        .map_err(failure)
    }
    fn paragraph(&mut self, text: &str) -> rquickjs::Result<()> {
        for (i, line) in text.split('\n').enumerate() {
            self.check()?;
            if i > 0 {
                self.raw("<br />")?;
            }
            self.escape(line)?;
        }
        Ok(())
    }
    fn metric(&mut self, label: &str, value: u64) -> rquickjs::Result<()> {
        self.raw("\n    <div class=\"metric\">\n      <div class=\"metric-label\">")?;
        self.escape(label)?;
        self.raw("</div>\n      <div class=\"metric-value\">")?;
        self.raw(&value.to_string())?;
        self.raw("</div>\n    </div>\n  ")
    }
}
use super::product_book_toc::TocItem;
fn toc(out: &mut Writer, items: &[TocItem]) -> rquickjs::Result<()> {
    let mut start = 0;
    while start < items.len() {
        out.check()?;
        let parent = &items[start];
        let mut end = start + 1;
        while end < items.len() && items[end].level > 0 {
            end += 1;
        }
        if end == start + 1 {
            out.raw("<a href=\"#")?;
            out.escape(&parent.id)?;
            out.raw("\" data-level=\"")?;
            out.raw(&parent.level.to_string())?;
            out.raw("\">")?;
            out.escape(&parent.title)?;
            out.raw("</a>")?;
        } else {
            out.raw("\n    <details class=\"toc-group\" open>\n      <summary>\n        <span>")?;
            out.escape(&parent.title)?;
            out.raw("</span>\n        <span>")?;
            out.raw(&(end - start - 1).to_string())?;
            out.raw("</span>\n      </summary>\n      <div class=\"toc-group-children\">\n        <a href=\"#")?;
            out.escape(&parent.id)?;
            out.raw("\" data-level=\"0\">Section overview</a>\n        ")?;
            for child in &items[start + 1..end] {
                out.raw("<a href=\"#")?;
                out.escape(&child.id)?;
                out.raw("\" data-level=\"")?;
                out.raw(&child.level.to_string())?;
                out.raw("\">")?;
                out.escape(&child.title)?;
                out.raw("</a>")?;
            }
            out.raw("\n      </div>\n    </details>\n  ")?;
        }
        start = end;
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn render<'js>(
    input: Object<'js>,
    collator: &CollatorBorrowed<'static>,
    limit: usize,
    deadline: Instant,
    native_work: Option<&[crate::domain::work_item::WorkItem]>,
    native_refs: Option<&[crate::domain::product::ProductReference]>,
    native_roots: Option<&[crate::domain::product::HierarchyTreeNode]>,
) -> rquickjs::Result<String> {
    render_with_areas(
        input,
        collator,
        super::product_book_renderer::RenderBudget { limit, deadline },
        native_work,
        native_refs,
        native_roots,
        None,
    )
}

#[cfg(test)]
pub(super) fn render_with_areas<'js>(
    input: Object<'js>,
    collator: &CollatorBorrowed<'static>,
    budget: super::product_book_renderer::RenderBudget,
    native_work: Option<&[crate::domain::work_item::WorkItem]>,
    native_refs: Option<&[crate::domain::product::ProductReference]>,
    native_roots: Option<&[crate::domain::product::HierarchyTreeNode]>,
    native_areas: Option<&[crate::domain::product::ProductAreaTree]>,
) -> rquickjs::Result<String> {
    render_with_product(
        input,
        collator,
        budget,
        native_work,
        native_refs,
        super::product_book_renderer::NativeHierarchy {
            roots: native_roots,
            areas: native_areas,
            product: None,
        },
    )
}

#[cfg(test)]
pub(super) fn render_with_product<'js>(
    input: Object<'js>,
    collator: &CollatorBorrowed<'static>,
    budget: super::product_book_renderer::RenderBudget,
    native_work: Option<&[crate::domain::work_item::WorkItem]>,
    native_refs: Option<&[crate::domain::product::ProductReference]>,
    hierarchy: super::product_book_renderer::NativeHierarchy<'_>,
) -> rquickjs::Result<String> {
    render_inner(
        Some(input),
        collator,
        budget,
        native_work,
        native_refs,
        hierarchy,
        None,
    )
}

pub(super) fn render_native(
    source: &crate::persistence::product_book_repo::ProductBookSource,
    collator: &CollatorBorrowed<'static>,
    budget: super::product_book_renderer::RenderBudget,
    generated_at: &str,
) -> rquickjs::Result<String> {
    render_inner(
        None,
        collator,
        budget,
        Some(&source.work_items),
        Some(&source.references),
        super::product_book_renderer::NativeHierarchy {
            roots: Some(&source.tree.roots),
            areas: Some(&source.tree.product_areas),
            product: Some(&source.tree.product),
        },
        Some(generated_at),
    )
}

fn render_inner<'js>(
    input: Option<Object<'js>>,
    collator: &CollatorBorrowed<'static>,
    budget: super::product_book_renderer::RenderBudget,
    native_work: Option<&[crate::domain::work_item::WorkItem]>,
    native_refs: Option<&[crate::domain::product::ProductReference]>,
    hierarchy: super::product_book_renderer::NativeHierarchy<'_>,
    generated_at: Option<&str>,
) -> rquickjs::Result<String> {
    let super::product_book_renderer::RenderBudget { limit, deadline } = budget;
    let super::product_book_renderer::NativeHierarchy {
        roots: native_roots,
        areas: native_areas,
        product: native_product,
    } = hierarchy;
    static PARTS: OnceLock<Vec<String>> = OnceLock::new();
    let parts = PARTS.get_or_init(|| {
        serde_json::from_str(include_str!("../../resources/product_docs_template.json"))
            .expect("valid Docs template")
    });
    if parts.len() != 32 {
        return Err(failure("Product Docs template is invalid"));
    }
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    out.check()?;
    let context = input.as_ref().map(|input| input.ctx().clone());
    let product = if let Some(product) = native_product {
        super::product_book_chapter::ProductFields::Native(product)
    } else {
        super::product_book_chapter::ProductFields::from_input(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Docs input is unavailable"))?,
            None,
        )?
    };
    let tree: Option<Object> = input.as_ref().map(|input| input.get("tree")).transpose()?;
    let work: Option<Array> = input
        .as_ref()
        .map(|input| input.get("workItems"))
        .transpose()?;
    let references: Option<Array> = input
        .as_ref()
        .map(|input| input.get("references"))
        .transpose()?;
    let refs_omitted = input
        .as_ref()
        .map(|input| input.get::<_, Option<bool>>("referenceValuesOmitted"))
        .transpose()?
        .flatten()
        .unwrap_or(false);
    let reference_count = match native_refs {
        Some(items) if input.is_none() => items.len(),
        Some(items) if refs_omitted && references.as_ref().is_some_and(Array::is_empty) => {
            items.len()
        }
        Some(items)
            if !refs_omitted && references.as_ref().is_some_and(|v| items.len() == v.len()) =>
        {
            items.len()
        }
        None if !refs_omitted => references
            .as_ref()
            .ok_or_else(|| failure("Product Docs references are unavailable"))?
            .len(),
        _ => {
            return Err(failure(
                "Product Docs references do not match the source snapshot",
            ))
        }
    };
    static STYLES: OnceLock<String> = OnceLock::new();
    let styles = STYLES.get_or_init(|| {
        serde_json::from_str(include_str!("../../resources/product_docs_styles.json"))
            .expect("valid shared Product Docs styles")
    });
    let generated: String = match generated_at {
        Some(value) => value.to_owned(),
        None => input
            .as_ref()
            .ok_or_else(|| failure("Product Docs input is unavailable"))?
            .get("generatedAt")?,
    };
    let name = product.string("name")?;
    let id = product.string("id")?;
    let roots: Option<Array> = tree.as_ref().map(|tree| tree.get("roots")).transpose()?;
    let roots_omitted = input
        .as_ref()
        .map(|input| input.get::<_, Option<bool>>("rootValuesOmitted"))
        .transpose()?
        .flatten()
        .unwrap_or(false);
    let root_count = match native_roots {
        Some(items) if input.is_none() && native_refs.is_some() => items.len(),
        Some(items)
            if roots_omitted
                && roots.as_ref().is_some_and(Array::is_empty)
                && native_refs.is_some() =>
        {
            items.len()
        }
        Some(items) if !roots_omitted && roots.as_ref().is_some_and(|v| items.len() == v.len()) => {
            items.len()
        }
        None if !roots_omitted => roots
            .as_ref()
            .ok_or_else(|| failure("Product Docs hierarchy is unavailable"))?
            .len(),
        _ => {
            return Err(failure(
                "Product hierarchy does not match the source snapshot",
            ))
        }
    };
    let areas: Option<Array> = tree
        .as_ref()
        .map(|tree| tree.get("product_areas"))
        .transpose()?;
    let areas_omitted = input
        .as_ref()
        .map(|input| input.get::<_, Option<bool>>("areaValuesOmitted"))
        .transpose()?
        .flatten()
        .unwrap_or(false);
    let area_count = match native_areas {
        Some(items) if input.is_none() => items.len(),
        Some(items) if areas_omitted && areas.as_ref().is_some_and(Array::is_empty) => items.len(),
        Some(items) if !areas_omitted && areas.as_ref().is_some_and(|v| items.len() == v.len()) => {
            items.len()
        }
        None if !areas_omitted => areas
            .as_ref()
            .ok_or_else(|| failure("Product Docs chapters are unavailable"))?
            .len(),
        _ => {
            return Err(failure(
                "Product Docs chapters do not match the source snapshot",
            ))
        }
    };
    let omitted = input
        .as_ref()
        .map(|input| input.get::<_, Option<bool>>("workValuesOmitted"))
        .transpose()?
        .flatten()
        .unwrap_or(false);
    let work_count = match native_work {
        Some(items) if input.is_none() => items.len(),
        Some(items) if omitted && work.as_ref().is_some_and(Array::is_empty) => items.len(),
        Some(items) if !omitted && work.as_ref().is_some_and(|v| items.len() == v.len()) => {
            items.len()
        }
        None if !omitted => work
            .as_ref()
            .ok_or_else(|| failure("Product Docs work is unavailable"))?
            .len(),
        _ => {
            return Err(failure(
                "Product Docs work tree does not match the source snapshot",
            ))
        }
    };
    if work_count.saturating_add(reference_count) > 100_000 {
        return Err(failure(
            "Product Docs assembly exceeds the source row limit",
        ));
    }
    let plan = match native_work {
        Some(items) => super::product_book_work_tree::plan_native(items, collator, limit, deadline)
            .map_err(failure)?,
        None => super::product_book_work_tree::plan(
            work.clone()
                .ok_or_else(|| failure("Product Docs work is unavailable"))?,
            collator,
            limit,
            deadline,
        )?,
    };
    let sorted = if native_work.is_none() {
        Some(Array::new(context.clone().ok_or_else(|| {
            failure("Product Docs context is unavailable")
        })?)?)
    } else {
        None
    };
    let mut direct = Vec::new();
    let (mut done, mut blocked, mut active) = (0_u64, 0_u64, 0_u64);
    let original_order: Vec<usize> = plan.iter().map(|(original, _)| *original).collect();
    for (i, (original, _)) in plan.into_iter().enumerate() {
        out.check()?;
        let (is_direct, status) = if let Some(items) = native_work {
            super::product_book_work_tree::native_scope_and_status(&items[original])
        } else {
            let item: Object = work
                .as_ref()
                .ok_or_else(|| failure("Product Docs work is unavailable"))?
                .get(original)?;
            sorted
                .as_ref()
                .ok_or_else(|| failure("Product Docs work is unavailable"))?
                .set(i, item.clone())?;
            let cap: Option<String> = item.get("capability_id")?;
            let area: Option<String> = item.get("product_area_id")?;
            let source_id: Option<String> = item.get("source_node_id")?;
            let source_type: Option<String> = item.get("source_node_type")?;
            let has_source = source_id.as_deref().is_some_and(|s| !s.is_empty())
                && source_type.as_deref().is_some_and(|s| !s.is_empty());
            (
                !has_source
                    && cap.as_deref().is_none_or(str::is_empty)
                    && area.as_deref().is_none_or(str::is_empty),
                item.get::<_, String>("status")?,
            )
        };
        if is_direct {
            direct.push(i);
        }
        if status == "done" {
            done += 1;
        }
        if status == "blocked" || status == "failed" {
            blocked += 1;
        }
        if status != "done" && status != "cancelled" {
            active += 1;
        }
    }
    let total = work_count as u64;
    let completion = if total == 0 {
        0
    } else {
        (done * 200 + total) / (2 * total)
    };
    let mut direct_roots = Some(super::product_book_chapter::prepare_scoped_work_optional(
        context.as_ref(),
        sorted.as_ref(),
        Some(&direct),
        native_work.map(|items| (items, original_order.as_slice())),
        collator,
        limit,
        deadline,
    )?);
    let has_direct_roots = !direct_roots
        .as_ref()
        .ok_or_else(|| failure("Product Docs work forest is unavailable"))?
        .is_empty();
    let (node_count, leaf_count) = if let Some(nodes) = native_roots {
        super::product_book_toc::count_native(nodes, deadline)?
    } else {
        let (mut node_count, mut leaf_count) = (0_u64, 0_u64);
        let mut stack = vec![(
            roots
                .clone()
                .ok_or_else(|| failure("Product Docs hierarchy is unavailable"))?,
            0_usize,
        )];
        while let Some((nodes, index)) = stack.last_mut() {
            out.check()?;
            if *index == nodes.len() {
                stack.pop();
                continue;
            }
            if node_count >= 100_000 {
                return Err(failure(
                    "Product Docs assembly exceeds the source row limit",
                ));
            }
            let node: Object = nodes.get(*index)?;
            *index += 1;
            node_count += 1;
            let children: Array = node.get("children")?;
            if children.is_empty() {
                leaf_count += 1;
            } else {
                stack.push((children, 0));
            }
        }
        (node_count, leaf_count)
    };
    let chosen: Vec<usize> = if let Some(items) = native_refs {
        super::product_book_references::filter_native_with_optional_nodes(
            &id,
            roots.clone(),
            native_roots,
            items,
            limit,
            deadline,
        )?
    } else {
        let chosen = super::product_book_references::filter(
            &id,
            roots
                .clone()
                .ok_or_else(|| failure("Product Docs hierarchy is unavailable"))?,
            references
                .clone()
                .ok_or_else(|| failure("Product Docs references are unavailable"))?,
            limit,
            deadline,
        )?;
        serde_json::from_str(&chosen)
            .map_err(|_| failure("Product Docs reference selection is invalid"))?
    };
    let book_refs = if native_refs.is_none() {
        Some(Array::new(context.clone().ok_or_else(|| {
            failure("Product Docs context is unavailable")
        })?)?)
    } else {
        None
    };
    let product_refs = if native_refs.is_none() {
        Some(Array::new(context.clone().ok_or_else(|| {
            failure("Product Docs context is unavailable")
        })?)?)
    } else {
        None
    };
    let mut product_ref_count = 0;
    let mut product_ref_indices = Vec::new();
    for (i, &index) in chosen.iter().enumerate() {
        out.check()?;
        if let Some(items) = native_refs {
            let item = items.get(index).ok_or_else(|| {
                failure("Product Docs references do not match the source snapshot")
            })?;
            if item.scope_type == "product" && item.scope_id == id {
                product_ref_indices.push(index);
            }
        } else {
            let reference: Object = references
                .as_ref()
                .ok_or_else(|| failure("Product Docs references are unavailable"))?
                .get(index)?;
            if reference.get::<_, String>("scope_type")? == "product"
                && reference.get::<_, String>("scope_id")? == id
            {
                product_refs
                    .as_ref()
                    .ok_or_else(|| failure("Product Docs references are unavailable"))?
                    .set(product_ref_count, reference.clone())?;
                product_ref_count += 1;
            }
            book_refs
                .as_ref()
                .ok_or_else(|| failure("Product Docs references are unavailable"))?
                .set(i, reference)?;
        }
    }
    let items: Vec<TocItem> = if let Some(nodes) = native_roots {
        super::product_book_toc::items_native_vec(
            nodes,
            has_direct_roots,
            false,
            true,
            limit,
            deadline,
        )?
    } else {
        let toc_json = super::product_book_toc::docs_items(
            roots
                .clone()
                .ok_or_else(|| failure("Product Docs hierarchy is unavailable"))?,
            has_direct_roots,
            limit,
            deadline,
        )?;
        serde_json::from_str(&toc_json).map_err(|_| failure("Product Docs contents are invalid"))?
    };
    let description = product.optional("description")?;
    let vision = product.optional("vision")?;
    let goals = product.list("goals")?;
    let tags = product.list("tags")?;
    for index in 0..31 {
        out.check()?;
        out.raw(&parts[index])?;
        match index {
            0 | 2 | 9 => out.escape(&name)?,
            1 => out.raw(styles)?,
            3 => toc(&mut out, &items)?,
            4..=7 => {
                let (label, color) = [("Done", "var(--done)"), ("WIP", "var(--wip)"), ("TBD", "var(--tbd)"), ("Blocked", "var(--blocked)")][index - 4];
                out.raw("<div class=\"legend-row\"><span class=\"legend-dot\" style=\"background: ")?; out.raw(color)?; out.raw(";\"></span>")?; out.escape(label)?; out.raw("</div>")?;
            }
            8 => out.raw("product-overview-top")?,
            10 => out.paragraph(description.as_deref().filter(|s| !s.is_empty()).unwrap_or("Add a product description in Aruvi Studio to anchor the book before coding starts."))?,
            11 => out.escape(&product.string("status")?)?,
            12 => { let html = if let Some(items) = native_refs { super::product_docs_chapter::render_refs_native(items, product_ref_indices.clone(), out.remaining(), deadline)? } else { super::product_docs_chapter::render_refs(product_refs.clone().ok_or_else(|| failure("Product Docs references are unavailable"))?, out.remaining(), deadline)? }; out.raw(&html)?; }
            13 => out.raw(&done.to_string())?,
            14 => out.raw(&total.to_string())?,
            15 | 16 => out.raw(&completion.to_string())?,
            17 => out.metric("Product Areas", root_count as u64)?,
            18 => out.metric("Total Nodes", node_count)?,
            19 => out.metric("Leaf Nodes", leaf_count)?,
            20 => out.metric("Active Stories", active)?,
            21 => out.metric("Done", done)?,
            22 => out.metric("Blocked", blocked)?,
            23 => out.paragraph(vision.as_deref().filter(|s| !s.is_empty()).unwrap_or("No product vision recorded yet."))?,
            24 | 25 => {
                let values = if index == 24 { &goals } else { &tags };
                if values.is_empty() { out.raw(if index == 24 { "<p>No goals recorded yet.</p>" } else { "<p>No product tags recorded yet.</p>" })?; }
                else {
                    out.raw(if index == 24 { "<ul>" } else { "<div class=\"tag-row\">" })?;
                    for i in 0..values.len() { out.check()?; out.raw(if index == 24 { "<li>" } else { "<span class=\"tag\">" })?; out.escape(&values.get(i)?)?; out.raw(if index == 24 { "</li>" } else { "</span>" })?; }
                    out.raw(if index == 24 { "</ul>" } else { "</div>" })?;
                }
            }
            26 => out.raw(&chosen.len().to_string())?,
            27 => out.raw(if chosen.len() == 1 { "reference" } else { "references" })?,
            28 => if has_direct_roots {
                out.raw("\n          <section class=\"section\" id=\"product-delivery\">\n            <div class=\"section-header\">\n              <div class=\"eyebrow\">Product</div>\n              <h3>Product Delivery</h3>\n              <p>Cross-cutting work attached directly to the book rather than a single chapter or feature.</p>\n            </div>\n            <div class=\"section-body\">\n              ")?;
                let html = match direct_roots.take().ok_or_else(|| failure("Product Docs work forest is unavailable"))? {
                    super::product_book_chapter::ScopedWork::Native(items, forest) =>
                        super::product_docs_chapter::render_work_native_forest(items, forest, out.remaining(), deadline)?,
                    super::product_book_chapter::ScopedWork::Value(roots) =>
                        super::product_docs_chapter::render_work(roots, out.remaining(), deadline)?,
                }; out.raw(&html)?;
                out.raw("\n            </div>\n          </section>\n        ")?;
            },
            29 => if area_count != 0 {
                for i in 0..area_count {
                    out.check()?;
                    let native_chapter = native_areas.map(|items| super::product_docs_chapter::NativeChapter { area: &items[i], number: (i + 1) as u64 });
                    let args = if native_chapter.is_some() && native_work.is_some() && native_refs.is_some() {
                        None
                    } else {
                        let args = Object::new(context.clone().ok_or_else(|| failure("Product Docs context is unavailable"))?)?;
                        if native_areas.is_none() { args.set("area", areas.as_ref().ok_or_else(|| failure("Product Docs chapters are unavailable"))?.get::<Object>(i)?)?; }
                        args.set("number", (i + 1) as u64)?;
                        if let Some(sorted) = &sorted { args.set("work", sorted.clone())?; }
                        if let Some(book_refs) = &book_refs { args.set("refs", book_refs.clone())?; }
                        Some(args)
                    };
                    let html = super::product_docs_chapter::render_with_area(args, collator, out.remaining(), deadline, native_work.map(|items| (items, original_order.as_slice())), native_refs.map(|items| (items, chosen.as_slice())), native_chapter.as_ref())?; out.raw(&html)?;
                }
            } else { out.raw("\n            <section class=\"section\">\n              <div class=\"section-header\">\n                <div class=\"eyebrow\">Product</div>\n                <h3>No Product Areas Yet</h3>\n                <p>Create the first product area in Aruvi Studio to turn the product into a navigable system map.</p>\n              </div>\n            </section>\n          ")?; },
            30 => out.escape(&generated)?,
            _ => unreachable!(),
        }
    }
    out.raw(&parts[31])?;
    out.check()?;
    Ok(out.output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use icu_collator::{options::CollatorOptions, Collator};
    use icu_locale_core::Locale;
    use std::time::Duration;

    #[test]
    fn mixed_typed_assembly_inputs_match_value_render() {
        let mut source: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        for item in source["work_items"].as_array_mut().unwrap() {
            if item["work_item_type"] == "feature" {
                item["work_item_type"] = "story".into();
            }
        }
        let areas: Vec<crate::domain::product::ProductAreaTree> =
            serde_json::from_value(source["tree"]["product_areas"].clone()).unwrap();
        let work: Vec<crate::domain::work_item::WorkItem> =
            serde_json::from_value(source["work_items"].clone()).unwrap();
        let refs: Vec<crate::domain::product::ProductReference> =
            serde_json::from_value(source["references"].clone()).unwrap();
        let snapshot = crate::persistence::product_book_repo::ProductBookSource {
            tree: serde_json::from_value(source["tree"].clone()).unwrap(),
            work_items: work.clone(),
            references: refs.clone(),
        };
        let input = serde_json::json!({"product":source["tree"]["product"], "tree":source["tree"], "workItems":work, "references":refs, "generatedAt":"time"}).to_string();
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        let locale: Locale = "en-US".parse().unwrap();
        let collator = Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
        context.with(|ctx| {
            let object = ctx.json_parse(input).unwrap().into_object().unwrap();
            let budget = super::super::product_book_renderer::RenderBudget {
                limit: 8 * 1024 * 1024,
                deadline: Instant::now() + Duration::from_secs(10),
            };
            let expected =
                render_with_areas(object.clone(), &collator, budget, None, None, None, None)
                    .unwrap();
            assert_eq!(
                render_native(&snapshot, &collator, budget, "time").unwrap(),
                expected
            );
            for (native_work, native_refs) in [
                (None, None),
                (Some(&work[..]), None),
                (None, Some(&refs[..])),
                (Some(&work[..]), Some(&refs[..])),
            ] {
                let actual = render_with_areas(
                    object.clone(),
                    &collator,
                    budget,
                    native_work,
                    native_refs,
                    None,
                    Some(&areas),
                )
                .unwrap();
                assert_eq!(actual, expected);
            }
        });
    }

    #[test]
    fn uses_shared_styles_and_enforces_assembly_limits() {
        let source: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        let input = serde_json::json!({"product":source["tree"]["product"], "tree":source["tree"], "workItems":source["work_items"], "references":source["references"], "styles":"UNTRUSTED_STYLE_SENTINEL", "generatedAt":"time"}).to_string();
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        let locale: Locale = "en-US".parse().unwrap();
        let collator = Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
        context.with(|ctx| {
            let input = ctx.json_parse(input).unwrap().into_object().unwrap();
            let html = render(
                input.clone(),
                &collator,
                1024 * 1024,
                Instant::now() + Duration::from_secs(2),
                None,
                None,
                None,
            )
            .unwrap();
            let shared: String =
                serde_json::from_str(include_str!("../../resources/product_docs_styles.json"))
                    .unwrap();
            assert!(html.contains(&shared));
            assert!(!html.contains("UNTRUSTED_STYLE_SENTINEL"));
            assert!(render(
                input.clone(),
                &collator,
                100,
                Instant::now() + Duration::from_secs(2),
                None,
                None,
                None
            )
            .is_err());
            assert!(render(
                input,
                &collator,
                1024 * 1024,
                Instant::now(),
                None,
                None,
                None
            )
            .is_err());
        });
    }
}
