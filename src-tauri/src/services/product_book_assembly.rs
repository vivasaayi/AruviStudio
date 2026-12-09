//! Native orchestration of Product Book output and its section renderers.
use icu_collator::CollatorBorrowed;
use rquickjs::{Array, Object};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Instant;

fn failure(message: &'static str) -> rquickjs::Error {
    rquickjs::Error::new_from_js_message("Product Book assembly", "HTML", message)
}
pub(super) struct BookMetrics {
    pub done: u64,
    pub wip: u64,
    pub tbd: u64,
    pub blocked: u64,
}
pub(super) enum MetricValues<'js, 'a> {
    Value(Object<'js>),
    Native(&'a BookMetrics),
}
pub(super) enum TrimValues<'js, 'a> {
    Value(Object<'js>),
    Native(&'a super::product_book_renderer::TrimPreset),
}
impl<'js, 'a> TrimValues<'js, 'a> {
    pub(super) fn from_input(
        input: &Object<'js>,
        native: Option<&'a super::product_book_renderer::TrimPreset>,
    ) -> rquickjs::Result<Self> {
        match native {
            Some(trim) => Ok(Self::Native(trim)),
            None => Ok(Self::Value(input.get("trimPreset")?)),
        }
    }
    pub(super) fn string(&self, key: &str) -> rquickjs::Result<String> {
        match self {
            Self::Value(trim) => trim.get(key),
            Self::Native(trim) => trim
                .field(key)
                .map(str::to_owned)
                .ok_or_else(|| failure("Unknown Product Book trim field")),
        }
    }
}
impl<'js, 'a> MetricValues<'js, 'a> {
    pub(super) fn from_input(
        input: &Object<'js>,
        native: Option<&'a BookMetrics>,
    ) -> rquickjs::Result<Self> {
        match native {
            Some(metrics) => Ok(Self::Native(metrics)),
            None => Ok(Self::Value(input.get("metrics")?)),
        }
    }
    pub(super) fn get(&self, key: &str) -> rquickjs::Result<u64> {
        match self {
            Self::Value(metrics) => metrics.get(key),
            Self::Native(metrics) => match key {
                "done" => Ok(metrics.done),
                "wip" => Ok(metrics.wip),
                "tbd" => Ok(metrics.tbd),
                "blocked" => Ok(metrics.blocked),
                _ => Err(failure("Unknown Product Book metric")),
            },
        }
    }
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
            Err(failure("Product Book rendering timed out"))
        } else {
            Ok(())
        }
    }
    fn remaining(&self) -> usize {
        self.limit.saturating_sub(self.output.len())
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
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ResultData {
    pub(super) html: String,
    pub(super) toc_items: serde_json::Value,
}

#[derive(serde::Deserialize)]
struct StyleTemplate {
    pieces: Vec<String>,
    slots: Vec<usize>,
}

fn render_styles(out: &mut Writer, trim: &TrimValues<'_, '_>, mode: &str) -> rquickjs::Result<()> {
    static TEMPLATES: OnceLock<HashMap<String, StyleTemplate>> = OnceLock::new();
    let templates = TEMPLATES.get_or_init(|| {
        serde_json::from_str(include_str!("../../resources/product_book_styles.json"))
            .expect("valid Product Book style templates")
    });
    let template = templates
        .get(mode)
        .ok_or_else(|| failure("Invalid Product Book style mode"))?;
    let keys = [
        "pageWidth",
        "pageHeight",
        "contentWidth",
        "marginTop",
        "marginRight",
        "marginBottom",
        "marginLeft",
    ];
    if template.pieces.len() != template.slots.len() + 1 {
        return Err(failure("Invalid Product Book style template"));
    }
    for (index, piece) in template.pieces.iter().enumerate() {
        out.check()?;
        out.raw(piece)?;
        if let Some(&slot) = template.slots.get(index) {
            let key = keys
                .get(slot)
                .ok_or_else(|| failure("Invalid Product Book style slot"))?;
            let value = trim.string(key)?;
            out.raw(&value)?;
        }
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
) -> rquickjs::Result<ResultData> {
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
) -> rquickjs::Result<ResultData> {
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
        None,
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
    native_trim: Option<&super::product_book_renderer::TrimPreset>,
) -> rquickjs::Result<ResultData> {
    render_inner(
        Some(input),
        collator,
        budget,
        native_work,
        native_refs,
        hierarchy,
        NativeBookOptions {
            trim: native_trim,
            request: None,
        },
    )
}

struct NativeBookRequest<'a> {
    mode: &'a str,
    generated_at: &'a str,
}

struct NativeBookOptions<'a> {
    trim: Option<&'a super::product_book_renderer::TrimPreset>,
    request: Option<NativeBookRequest<'a>>,
}

pub(super) fn render_native(
    source: &crate::persistence::product_book_repo::ProductBookSource,
    collator: &CollatorBorrowed<'static>,
    budget: super::product_book_renderer::RenderBudget,
    trim: &super::product_book_renderer::TrimPreset,
    mode: &str,
    generated_at: &str,
) -> rquickjs::Result<ResultData> {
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
        NativeBookOptions {
            trim: Some(trim),
            request: Some(NativeBookRequest { mode, generated_at }),
        },
    )
}

fn render_inner<'js>(
    input: Option<Object<'js>>,
    collator: &CollatorBorrowed<'static>,
    budget: super::product_book_renderer::RenderBudget,
    native_work: Option<&[crate::domain::work_item::WorkItem]>,
    native_refs: Option<&[crate::domain::product::ProductReference]>,
    hierarchy: super::product_book_renderer::NativeHierarchy<'_>,
    options: NativeBookOptions<'_>,
) -> rquickjs::Result<ResultData> {
    let native_trim = options.trim;
    let super::product_book_renderer::RenderBudget { limit, deadline } = budget;
    let super::product_book_renderer::NativeHierarchy {
        roots: native_roots,
        areas: native_areas,
        product: native_product,
    } = hierarchy;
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
                .ok_or_else(|| failure("Product Book input is unavailable"))?,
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
            .ok_or_else(|| failure("Product Book references are unavailable"))?
            .len(),
        _ => {
            return Err(failure(
                "Product Book references do not match the source snapshot",
            ))
        }
    };
    let trim = if let Some(trim) = native_trim {
        TrimValues::Native(trim)
    } else {
        TrimValues::from_input(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Book input is unavailable"))?,
            None,
        )?
    };
    let (mode, generated_at, include_front, include_back): (String, String, bool, bool) =
        if let Some(request) = options.request {
            (
                request.mode.to_owned(),
                request.generated_at.to_owned(),
                true,
                true,
            )
        } else {
            let input = input
                .as_ref()
                .ok_or_else(|| failure("Product Book input is unavailable"))?;
            (
                input.get("renderMode")?,
                input.get("generatedAt")?,
                input.get("includeFrontMatter")?,
                input.get("includeBackMatter")?,
            )
        };
    let name = product.string("name")?;
    let product_id = product.string("id")?;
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
            .ok_or_else(|| failure("Product Book hierarchy is unavailable"))?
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
            .ok_or_else(|| failure("Product Book chapters are unavailable"))?
            .len(),
        _ => {
            return Err(failure(
                "Product Book chapters do not match the source snapshot",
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
            .ok_or_else(|| failure("Product Book work is unavailable"))?
            .len(),
        _ => {
            return Err(failure(
                "Product Book work tree does not match the source snapshot",
            ))
        }
    };
    macro_rules! value_context {
        () => {
            context
                .as_ref()
                .ok_or_else(|| failure("Product Book context is unavailable"))?
        };
    }
    macro_rules! value_roots {
        () => {
            roots
                .as_ref()
                .ok_or_else(|| failure("Product Book hierarchy is unavailable"))?
                .clone()
        };
    }
    macro_rules! value_work {
        () => {
            work.as_ref()
                .ok_or_else(|| failure("Product Book work is unavailable"))?
        };
    }
    macro_rules! value_references {
        () => {
            references
                .as_ref()
                .ok_or_else(|| failure("Product Book references are unavailable"))?
        };
    }
    if work_count.saturating_add(reference_count) > 100_000 {
        return Err(failure(
            "Product Book assembly exceeds the source row limit",
        ));
    }
    let sorted_plan = match native_work {
        Some(items) => super::product_book_work_tree::plan_native(items, collator, limit, deadline)
            .map_err(failure)?,
        None => {
            super::product_book_work_tree::plan(value_work!().clone(), collator, limit, deadline)?
        }
    };
    let sorted = if native_work.is_none() {
        Some(Array::new(value_context!().clone())?)
    } else {
        None
    };
    let mut direct = Vec::new();
    let mut done = 0_u64;
    let mut wip = 0_u64;
    let mut tbd = 0_u64;
    let mut blocked = 0_u64;
    let original_order: Vec<usize> = sorted_plan.iter().map(|(original, _)| *original).collect();
    for (i, (original, _)) in sorted_plan.into_iter().enumerate() {
        out.check()?;
        let (is_direct, status) = if let Some(items) = native_work {
            super::product_book_work_tree::native_scope_and_status(&items[original])
        } else {
            let item: Object = value_work!().get(original)?;
            sorted
                .as_ref()
                .ok_or_else(|| failure("Product Book work is unavailable"))?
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
        match status.as_str() {
            "done" => done += 1,
            "in_progress"
            | "in_planning"
            | "in_validation"
            | "waiting_human_review"
            | "ready_for_review" => wip += 1,
            "blocked" | "failed" => blocked += 1,
            _ => tbd += 1,
        }
    }
    let metrics = BookMetrics {
        done,
        wip,
        tbd,
        blocked,
    };
    let direct_roots = super::product_book_chapter::prepare_scoped_work_optional(
        context.as_ref(),
        sorted.as_ref(),
        Some(&direct),
        native_work.map(|items| (items, original_order.as_slice())),
        collator,
        limit,
        deadline,
    )?;
    let total_nodes = if let Some(nodes) = native_roots {
        super::product_book_toc::count_native(nodes, deadline)?.0
    } else {
        let mut total_nodes = 0_u64;
        let mut stack = vec![(value_roots!(), 0_usize)];
        while let Some((nodes, index)) = stack.last_mut() {
            out.check()?;
            if *index == nodes.len() {
                stack.pop();
                continue;
            }
            if total_nodes >= 100_000 {
                return Err(failure(
                    "Product Book assembly exceeds the source row limit",
                ));
            }
            let node: Object = nodes.get(*index)?;
            *index += 1;
            total_nodes += 1;
            let children: Array = node.get("children")?;
            if !children.is_empty() {
                stack.push((children, 0));
            }
        }
        total_nodes
    };
    let selected: Vec<usize> = if let Some(items) = native_refs {
        super::product_book_references::filter_native_with_optional_nodes(
            &product_id,
            if native_roots.is_some() {
                None
            } else {
                Some(value_roots!())
            },
            native_roots,
            items,
            limit,
            deadline,
        )?
    } else {
        let selected_json = super::product_book_references::filter(
            &product_id,
            value_roots!(),
            value_references!().clone(),
            limit,
            deadline,
        )?;
        serde_json::from_str(&selected_json)
            .map_err(|_| failure("Product Book reference selection is invalid"))?
    };
    let book_refs = if native_refs.is_none() {
        let book_refs = Array::new(value_context!().clone())?;
        for (i, &index) in selected.iter().enumerate() {
            out.check()?;
            book_refs.set(i, value_references!().get::<Object>(index)?)?;
        }
        Some(book_refs)
    } else {
        None
    };
    let native_back = native_refs.is_some() && native_roots.is_some();
    let (atlas, typed_atlas) = if native_back {
        let rows = super::product_book_references::atlas_native_vec_with_optional_nodes(
            super::product_book_references::AtlasProduct {
                id: &product_id,
                name: &name,
            },
            None,
            native_roots,
            native_refs.ok_or_else(|| failure("Product Book references are unavailable"))?,
            &selected,
            limit,
            deadline,
        )?;
        (None, Some(rows))
    } else {
        let atlas_json = if let Some(items) = native_refs {
            super::product_book_references::atlas_native(
                super::product_book_references::AtlasProduct {
                    id: &product_id,
                    name: &name,
                },
                value_roots!(),
                native_roots,
                items,
                &selected,
                limit,
                deadline,
            )?
        } else {
            super::product_book_references::atlas(
                &product_id,
                &name,
                value_roots!(),
                book_refs
                    .as_ref()
                    .ok_or_else(|| failure("Product Book references are unavailable"))?
                    .clone(),
                limit,
                deadline,
            )?
        };
        let values = value_context!()
            .json_parse(atlas_json)?
            .into_array()
            .ok_or_else(|| failure("Product Book reference atlas is invalid"))?;
        (Some(values), None)
    };
    let (node_index, typed_index) = if native_back {
        let nodes = native_roots.ok_or_else(|| failure("Product Book hierarchy is unavailable"))?;
        let rows = super::product_book_toc::index_native_vec(nodes, collator, limit, deadline)?;
        (None, Some(rows))
    } else {
        let index_json = if let Some(nodes) = native_roots {
            super::product_book_toc::index_native(nodes, collator, limit, deadline)?
        } else {
            super::product_book_toc::index(value_roots!(), collator, limit, deadline)?
        };
        let values = value_context!()
            .json_parse(index_json)?
            .into_array()
            .ok_or_else(|| failure("Product Book node index is invalid"))?;
        (Some(values), None)
    };
    let (legacy_toc_json, toc_tree, native_toc) = if let Some(nodes) = native_roots {
        let items = super::product_book_toc::items_native_vec(
            nodes,
            !direct_roots.is_empty(),
            include_back,
            false,
            limit,
            deadline,
        )?;
        super::product_book_renderer::check_serialized_size(&items, limit)
            .map_err(|_| failure("Product Book contents exceed the renderer limit"))?;
        let forest = super::product_book_toc::forest_native(&items, limit, deadline)?;
        (None, None, Some((items, forest)))
    } else {
        let toc_json = super::product_book_toc::items(
            value_roots!(),
            !direct_roots.is_empty(),
            include_back,
            limit,
            deadline,
        )?;
        let toc_items = value_context!()
            .json_parse(toc_json.as_str())?
            .into_array()
            .ok_or_else(|| failure("Product Book contents are invalid"))?;
        let tree = super::product_book_toc::tree(toc_items, limit, deadline)?;
        let tree = value_context!()
            .json_parse(tree)?
            .into_array()
            .ok_or_else(|| failure("Product Book contents tree is invalid"))?;
        (Some(toc_json), Some(tree), None)
    };
    out.raw(
        r####"<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>"####,
    )?;
    out.escape(&name)?;
    out.raw(
        r####" - Book</title>
    <style>
"####,
    )?;
    render_styles(&mut out, &trim, &mode)?;
    out.raw(
        r####"
    </style>
  </head>
  <body>
    <div class="book-shell">
      "####,
    )?;
    if mode == "web" {
        let html = if let Some((items, forest)) = native_toc.as_ref() {
            super::product_book_toc::sidebar_native(
                &name,
                items,
                forest,
                out.remaining(),
                deadline,
            )?
        } else {
            super::product_book_toc::sidebar(
                &name,
                toc_tree
                    .as_ref()
                    .ok_or_else(|| failure("Product Book contents tree is unavailable"))?
                    .clone(),
                out.remaining(),
                deadline,
            )?
        };
        out.raw(&html)?;
    }
    out.raw(
        r####"
      <main class="book-main">
        <article class="book">
          "####,
    )?;

    if include_front {
        let work_count = direct_roots.len();
        let front = if native_product.is_some() && native_refs.is_some() && native_toc.is_some() {
            None
        } else {
            let front = Object::new(value_context!().clone())?;
            if let super::product_book_chapter::ProductFields::Value(value) = &product {
                front.set("product", value.clone())?;
            }
            if let Some(book_refs) = &book_refs {
                front.set("references", book_refs.clone())?;
            }
            if let Some(tree) = toc_tree.as_ref() {
                front.set("tocTree", tree.clone())?;
            }
            Some(front)
        };
        let metadata = super::product_book_front_matter::NativeFrontMetadata {
            root_count: root_count as u64,
            total_nodes,
            generated_at: &generated_at,
            mode: &mode,
            metrics: &metrics,
        };
        let html = super::product_book_front_matter::render_with_product(
            front,
            super::product_book_renderer::RenderBudget {
                limit: out.remaining(),
                deadline,
            },
            Some(work_count),
            native_refs.map(|items| (items, selected.as_slice())),
            native_toc
                .as_ref()
                .map(|(items, forest)| (items.as_slice(), forest)),
            native_product,
            Some(&metadata),
        )?;
        out.raw(&html)?;
    }
    out.raw(
        r####"
          "####,
    )?;

    if !direct_roots.is_empty() {
        out.raw(
            r####"
            <section class="page" id=""####,
        )?;
        out.raw("product-delivery")?;
        out.raw(r####"">
              <div class="chapter-kicker">Prelude</div>
              <h2 class="chapter-title">Product Delivery Themes</h2>
              <div class="chapter-intro">Cross-cutting work attached directly to the book, presented as implementation themes rather than ticket-level execution details.</div>
              "####)?;
        let html = match direct_roots {
            super::product_book_chapter::ScopedWork::Native(items, forest) => {
                super::product_book_work_items::render_native_forest(
                    items,
                    forest,
                    out.remaining(),
                    deadline,
                )?
            }
            super::product_book_chapter::ScopedWork::Value(roots) => {
                super::product_book_work_items::render(roots, false, out.remaining(), deadline)?
            }
        };
        out.raw(&html)?;
        out.raw(
            r####"
            </section>
          "####,
        )?;
    }
    out.raw(
        r####"
          "####,
    )?;

    if area_count == 0 {
        out.raw(r####"
              <section class="page">
                <div class="chapter-kicker">Catalog</div>
                <h2 class="chapter-title">No Product Areas Yet</h2>
                <div class="chapter-intro">Create the first product area in Aruvi Studio to turn this product into a readable book.</div>
              </section>
            "####)?;
    } else {
        for i in 0..area_count {
            out.check()?;
            let native_chapter =
                native_areas.map(|items| super::product_book_chapter::NativeChapter {
                    area: &items[i],
                    number: (i + 1) as u64,
                    mode: &mode,
                });
            let chapter =
                if native_chapter.is_some() && native_work.is_some() && native_refs.is_some() {
                    None
                } else {
                    let chapter = Object::new(value_context!().clone())?;
                    if native_chapter.is_none() {
                        chapter.set(
                            "area",
                            areas
                                .as_ref()
                                .ok_or_else(|| failure("Product Book chapters are unavailable"))?
                                .get::<Object>(i)?,
                        )?;
                        chapter.set("number", (i + 1) as u64)?;
                        chapter.set("mode", mode.clone())?;
                    }
                    if native_work.is_none() {
                        chapter.set(
                            "work",
                            sorted
                                .as_ref()
                                .ok_or_else(|| failure("Product Book work is unavailable"))?
                                .clone(),
                        )?;
                    }
                    if native_refs.is_none() {
                        chapter.set(
                            "refs",
                            book_refs
                                .as_ref()
                                .ok_or_else(|| failure("Product Book references are unavailable"))?
                                .clone(),
                        )?;
                    }
                    Some(chapter)
                };
            let html = super::product_book_chapter::render_with_area(
                chapter,
                collator,
                out.remaining(),
                deadline,
                native_work.map(|items| (items, original_order.as_slice())),
                native_refs.map(|items| (items, selected.as_slice())),
                native_chapter.as_ref(),
            )?;
            out.raw(&html)?;
        }
    }
    out.raw(
        r####"
          "####,
    )?;

    if include_back {
        let typed = typed_atlas.as_deref().zip(typed_index.as_deref());
        let back = if typed.is_some() && native_product.is_some() && native_trim.is_some() {
            None
        } else {
            let back = Object::new(value_context!().clone())?;
            if let super::product_book_chapter::ProductFields::Value(value) = &product {
                back.set("product", value.clone())?;
            }
            if let TrimValues::Value(value) = &trim {
                back.set("trimPreset", value.clone())?;
            }
            if let Some(values) = atlas {
                back.set("referenceAtlas", values)?;
            }
            if let Some(values) = node_index {
                back.set("nodeIndex", values)?;
            }
            Some(back)
        };
        let metadata = super::product_book_back_matter::NativeBackMetadata {
            total_nodes,
            generated_at: &generated_at,
            mode: &mode,
            metrics: &metrics,
        };
        let html = super::product_book_back_matter::render_with_product(
            back,
            out.remaining(),
            deadline,
            typed,
            native_product,
            Some(&metadata),
            native_trim,
        )?;
        out.raw(&html)?;
    }
    out.raw(
        r####"
        </article>
      </main>
    </div>
  </body>
</html>"####,
    )?;

    out.check()?;
    let toc_items = if let Some((items, _)) = native_toc {
        serde_json::to_value(items).map_err(|_| failure("Product Book contents are invalid"))?
    } else {
        serde_json::from_str(
            legacy_toc_json
                .as_deref()
                .ok_or_else(|| failure("Product Book contents are unavailable"))?,
        )
        .map_err(|_| failure("Product Book contents are invalid"))?
    };
    let result = ResultData {
        html: out.output,
        toc_items,
    };
    super::product_book_renderer::check_serialized_size(&result, limit)
        .map_err(|_| failure("Product Book assembly exceeds the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use icu_collator::{options::CollatorOptions, Collator};
    use icu_locale_core::Locale;
    use std::time::Duration;

    #[test]
    fn optional_sections_and_limits_are_respected() {
        let source: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        let input = serde_json::json!({
            "product":source["tree"]["product"],"tree":source["tree"],"workItems":source["work_items"],"references":source["references"],
            "trimPreset":{"label":"Test","description":"Test","pageWidth":"6in","pageHeight":"9in","contentWidth":"5.8in","marginTop":"0.75in","marginRight":"0.72in","marginBottom":"0.85in","marginLeft":"0.82in"},"renderMode":"web","styles":"UNTRUSTED_STYLE_SENTINEL","generatedAt":"Fixed",
            "includeFrontMatter":false,"includeBackMatter":false
        });
        let locale: Locale = "en-US".parse().unwrap();
        let collator = Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let input = ctx
                .json_parse(input.to_string())
                .unwrap()
                .into_object()
                .unwrap();
            let result = render(
                input.clone(),
                &collator,
                4 * 1024 * 1024,
                Instant::now() + Duration::from_secs(3),
                None,
                None,
                None,
            )
            .unwrap();
            let result: serde_json::Value = serde_json::to_value(result).unwrap();
            let html = result["html"].as_str().unwrap();
            assert!(html.contains("--page-width: 6in;"));
            assert!(!html.contains("UNTRUSTED_STYLE_SENTINEL"));
            assert!(!html.contains("class=\"page title-page\""));
            assert!(!html.contains("id=\"book-reference-atlas\""));
            assert!(!result["tocItems"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["id"] == "book-reference-atlas"));
            assert!(render(
                input.clone(),
                &collator,
                10,
                Instant::now() + Duration::from_secs(3),
                None,
                None,
                None
            )
            .is_err());
            assert!(render(
                input,
                &collator,
                4 * 1024 * 1024,
                Instant::now(),
                None,
                None,
                None
            )
            .is_err());
        });
    }
}
