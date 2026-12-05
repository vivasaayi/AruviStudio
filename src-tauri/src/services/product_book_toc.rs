//! Native Product Book contents and web navigation rendering.
use icu_collator::CollatorBorrowed;
use rquickjs::{Array, Object};
use serde::Serialize;
use std::time::Instant;

#[derive(Clone, Copy)]
enum Style {
    Contents,
    Sidebar,
}

struct Frame<'js> {
    nodes: Array<'js>,
    index: usize,
    closes_parent: bool,
}
struct Writer {
    output: String,
    limit: usize,
    deadline: Instant,
    ticks: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct IndexEntry {
    pub id: String,
    pub title: String,
    pub path_label: String,
    pub kind_label: &'static str,
}

#[derive(Serialize, serde::Deserialize)]
pub(super) struct TocItem {
    pub id: String,
    pub title: String,
    pub level: usize,
}

struct TocFrame<'js> {
    nodes: Array<'js>,
    index: usize,
    prefix: String,
}

fn failure(message: &'static str) -> rquickjs::Error {
    rquickjs::Error::new_from_js_message("Product Book nodes", "HTML", message)
}

impl Writer {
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
    fn json(&mut self, value: &str) -> rquickjs::Result<()> {
        let encoded = super::product_book_renderer::serialize_bounded(
            &value,
            self.limit.saturating_sub(self.output.len()),
        )
        .map_err(|_| failure("Product Book contents exceeds the renderer limit"))?;
        self.raw(&encoded)
    }
}

pub(super) fn items<'js>(
    nodes: Array<'js>,
    has_work: bool,
    back_matter: bool,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    items_inner(nodes, has_work, back_matter, false, limit, deadline)
}

pub(super) fn docs_items<'js>(
    nodes: Array<'js>,
    has_work: bool,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    items_inner(nodes, has_work, false, true, limit, deadline)
}

fn items_inner<'js>(
    nodes: Array<'js>,
    has_work: bool,
    back_matter: bool,
    docs: bool,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut result = Vec::<TocItem>::new();
    let mut total_bytes = 0_usize;
    fn add(
        result: &mut Vec<TocItem>,
        total_bytes: &mut usize,
        item: TocItem,
        limit: usize,
    ) -> rquickjs::Result<()> {
        if result.len() >= 100_007 {
            return Err(failure(
                "Product Book contents exceeds the source row limit",
            ));
        }
        *total_bytes = total_bytes
            .checked_add(item.id.len())
            .and_then(|n| n.checked_add(item.title.len()))
            .ok_or_else(|| failure("Product Book contents exceeds the renderer limit"))?;
        if *total_bytes > limit {
            return Err(failure("Product Book contents exceeds the renderer limit"));
        }
        result.push(item);
        Ok(())
    }
    let initial: &[(&str, &str)] = if docs {
        &[("product-overview-top", "Overview")]
    } else {
        &[
            ("product-overview-top", "Title Page"),
            ("book-publishing-details", "Publishing Details"),
            ("book-contents", "Contents"),
        ]
    };
    for &(id, title) in initial {
        add(
            &mut result,
            &mut total_bytes,
            TocItem {
                id: id.into(),
                title: title.into(),
                level: 0,
            },
            limit,
        )?;
    }
    if has_work {
        add(
            &mut result,
            &mut total_bytes,
            TocItem {
                id: "product-delivery".into(),
                title: if docs {
                    "Product Delivery"
                } else {
                    "Product Delivery Themes"
                }
                .into(),
                level: 0,
            },
            limit,
        )?;
    }
    let mut stack = vec![TocFrame {
        nodes,
        index: 0,
        prefix: String::new(),
    }];
    while let Some(frame) = stack.last_mut() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if frame.index == frame.nodes.len() {
            stack.pop();
            continue;
        }
        let node: Object = frame.nodes.get(frame.index)?;
        frame.index += 1;
        let suffix = frame.index.to_string();
        if frame
            .prefix
            .len()
            .saturating_add(suffix.len())
            .saturating_add(1)
            > limit
        {
            return Err(failure("Product Book contents exceeds the renderer limit"));
        }
        let numbering = if frame.prefix.is_empty() {
            suffix
        } else {
            format!("{}.{}", frame.prefix, suffix)
        };
        let node_type: String = node.get("node_type")?;
        let node_id: String = node.get("id")?;
        let id = if docs {
            if node_type == "product_area" {
                format!("product-area-{node_id}")
            } else {
                format!("{node_type}-{node_id}")
            }
        } else if node_type == "product_area" {
            format!("product-area-{node_id}")
        } else {
            let capability_id: Option<String> = node.get("capability_id")?;
            format!(
                "capability-{}",
                capability_id.as_deref().unwrap_or(&node_id)
            )
        };
        let name: String = node.get("name")?;
        if numbering.len().saturating_add(name.len()).saturating_add(2) > limit {
            return Err(failure("Product Book contents exceeds the renderer limit"));
        }
        let title = format!("{numbering}. {name}");
        let children: Array = node.get("children")?;
        add(
            &mut result,
            &mut total_bytes,
            TocItem {
                id,
                title,
                level: stack.len() - 1,
            },
            limit,
        )?;
        if !children.is_empty() {
            stack.push(TocFrame {
                nodes: children,
                index: 0,
                prefix: numbering,
            });
        }
    }
    if back_matter {
        for (id, title) in [
            ("book-reference-atlas", "Reference Atlas"),
            ("book-node-index", "Node Index"),
            ("book-export-notes", "Export Notes"),
        ] {
            add(
                &mut result,
                &mut total_bytes,
                TocItem {
                    id: id.into(),
                    title: title.into(),
                    level: 0,
                },
                limit,
            )?;
        }
    }
    let output = super::product_book_renderer::serialize_bounded(&result, limit)
        .map_err(|_| failure("Product Book contents exceeds the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(output)
}

pub(super) fn items_native(
    nodes: &[crate::domain::product::HierarchyTreeNode],
    has_work: bool,
    back_matter: bool,
    docs: bool,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let items = items_native_vec(nodes, has_work, back_matter, docs, limit, deadline)?;
    let output = super::product_book_renderer::serialize_bounded(&items, limit)
        .map_err(|_| failure("Product Book contents exceeds the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(output)
}

pub(super) fn items_native_vec(
    nodes: &[crate::domain::product::HierarchyTreeNode],
    has_work: bool,
    back_matter: bool,
    docs: bool,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<Vec<TocItem>> {
    let mut result = Vec::<TocItem>::new();
    let mut total_bytes = 0_usize;
    fn add(
        result: &mut Vec<TocItem>,
        total_bytes: &mut usize,
        item: TocItem,
        limit: usize,
    ) -> rquickjs::Result<()> {
        if result.len() >= 100_007 {
            return Err(failure(
                "Product Book contents exceeds the source row limit",
            ));
        }
        *total_bytes = total_bytes
            .checked_add(item.id.len())
            .and_then(|n| n.checked_add(item.title.len()))
            .ok_or_else(|| failure("Product Book contents exceeds the renderer limit"))?;
        if *total_bytes > limit {
            return Err(failure("Product Book contents exceeds the renderer limit"));
        }
        result.push(item);
        Ok(())
    }
    let initial: &[(&str, &str)] = if docs {
        &[("product-overview-top", "Overview")]
    } else {
        &[
            ("product-overview-top", "Title Page"),
            ("book-publishing-details", "Publishing Details"),
            ("book-contents", "Contents"),
        ]
    };
    for &(id, title) in initial {
        add(
            &mut result,
            &mut total_bytes,
            TocItem {
                id: id.into(),
                title: title.into(),
                level: 0,
            },
            limit,
        )?;
    }
    if has_work {
        add(
            &mut result,
            &mut total_bytes,
            TocItem {
                id: "product-delivery".into(),
                title: if docs {
                    "Product Delivery"
                } else {
                    "Product Delivery Themes"
                }
                .into(),
                level: 0,
            },
            limit,
        )?;
    }
    struct NativeFrame<'a> {
        nodes: &'a [crate::domain::product::HierarchyTreeNode],
        index: usize,
        prefix: String,
    }
    let mut stack = vec![NativeFrame {
        nodes,
        index: 0,
        prefix: String::new(),
    }];
    while let Some(frame) = stack.last_mut() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if frame.index == frame.nodes.len() {
            stack.pop();
            continue;
        }
        let node = &frame.nodes[frame.index];
        frame.index += 1;
        let suffix = frame.index.to_string();
        if frame
            .prefix
            .len()
            .saturating_add(suffix.len())
            .saturating_add(1)
            > limit
        {
            return Err(failure("Product Book contents exceeds the renderer limit"));
        }
        let numbering = if frame.prefix.is_empty() {
            suffix
        } else {
            format!("{}.{}", frame.prefix, suffix)
        };
        let node_type = node.node_type.to_string();
        let node_id = &node.id;
        let id = if docs {
            if node_type == "product_area" {
                format!("product-area-{node_id}")
            } else {
                format!("{node_type}-{node_id}")
            }
        } else if node_type == "product_area" {
            format!("product-area-{node_id}")
        } else {
            format!(
                "capability-{}",
                node.capability_id.as_deref().unwrap_or(node_id)
            )
        };
        let name = &node.name;
        if numbering.len().saturating_add(name.len()).saturating_add(2) > limit {
            return Err(failure("Product Book contents exceeds the renderer limit"));
        }
        let title = format!("{numbering}. {name}");
        let children = &node.children;
        add(
            &mut result,
            &mut total_bytes,
            TocItem {
                id,
                title,
                level: stack.len() - 1,
            },
            limit,
        )?;
        if !children.is_empty() {
            stack.push(NativeFrame {
                nodes: children,
                index: 0,
                prefix: numbering,
            });
        }
    }
    if back_matter {
        for (id, title) in [
            ("book-reference-atlas", "Reference Atlas"),
            ("book-node-index", "Node Index"),
            ("book-export-notes", "Export Notes"),
        ] {
            add(
                &mut result,
                &mut total_bytes,
                TocItem {
                    id: id.into(),
                    title: title.into(),
                    level: 0,
                },
                limit,
            )?;
        }
    }
    super::product_book_renderer::check_serialized_size(&result, limit)
        .map_err(|_| failure("Product Book contents exceeds the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(result)
}

pub(super) fn count_native(
    roots: &[crate::domain::product::HierarchyTreeNode],
    deadline: Instant,
) -> rquickjs::Result<(u64, u64)> {
    let mut stack = vec![(roots, 0_usize)];
    let (mut count, mut leaves) = (0_u64, 0_u64);
    while let Some((nodes, index)) = stack.last_mut() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if *index == nodes.len() {
            stack.pop();
            continue;
        }
        if count >= 100_000 {
            return Err(failure("Product Book nodes exceed the source row limit"));
        }
        let node = &nodes[*index];
        *index += 1;
        count += 1;
        if node.children.is_empty() {
            leaves += 1;
        } else {
            stack.push((&node.children, 0));
        }
    }
    Ok((count, leaves))
}

pub(super) fn tree(items: Array<'_>, limit: usize, deadline: Instant) -> rquickjs::Result<String> {
    if items.len() > 100_007 {
        return Err(failure(
            "Product Book contents exceeds the source row limit",
        ));
    }
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    let mut open = Vec::<i64>::new();
    out.raw("[")?;
    for i in 0..items.len() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        let item: Object = items.get(i)?;
        let level: i64 = item.get("level")?;
        let id: String = item.get("id")?;
        let title: String = item.get("title")?;
        let mut closed = false;
        while open.last().is_some_and(|previous| *previous >= level) {
            out.raw("]}")?;
            open.pop();
            closed = true;
        }
        if closed {
            out.raw(",")?;
        }
        out.raw("{\"id\":")?;
        out.json(&id)?;
        out.raw(",\"title\":")?;
        out.json(&title)?;
        out.raw(",\"level\":")?;
        out.raw(&level.to_string())?;
        out.raw(",\"children\":[")?;
        open.push(level);
    }
    while open.pop().is_some() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        out.raw("]}")?;
    }
    out.raw("]")?;
    Ok(out.output)
}

pub(super) fn tree_native(
    items: &[TocItem],
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    if items.len() > 100_007 {
        return Err(failure(
            "Product Book contents exceeds the source row limit",
        ));
    }
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    let mut open = Vec::<usize>::new();
    out.raw("[")?;
    for i in 0..items.len() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        let item = &items[i];
        let level = item.level;
        let id = &item.id;
        let title = &item.title;
        let mut closed = false;
        while open.last().is_some_and(|previous| *previous >= level) {
            out.raw("]}")?;
            open.pop();
            closed = true;
        }
        if closed {
            out.raw(",")?;
        }
        out.raw("{\"id\":")?;
        out.json(id)?;
        out.raw(",\"title\":")?;
        out.json(title)?;
        out.raw(",\"level\":")?;
        out.raw(&level.to_string())?;
        out.raw(",\"children\":[")?;
        open.push(level);
    }
    while open.pop().is_some() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        out.raw("]}")?;
    }
    out.raw("]")?;
    Ok(out.output)
}

pub(super) struct TocForest {
    children: Vec<Vec<usize>>,
    roots: Vec<usize>,
}

pub(super) fn forest_native(
    items: &[TocItem],
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<TocForest> {
    // Preserve the existing serialized-tree budget before using a native forest.
    let _ = tree_native(items, limit, deadline)?;
    let mut children = vec![Vec::new(); items.len()];
    let mut roots = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        while open
            .last()
            .is_some_and(|&parent| items[parent].level >= item.level)
        {
            open.pop();
        }
        if let Some(&parent) = open.last() {
            children[parent].push(i);
        } else {
            roots.push(i);
        }
        open.push(i);
    }
    Ok(TocForest { children, roots })
}

fn render_nodes_native(
    out: &mut Writer,
    items: &[TocItem],
    forest: &TocForest,
    style: Style,
) -> rquickjs::Result<()> {
    struct NativeFrame<'a> {
        nodes: &'a [usize],
        index: usize,
        closes_parent: bool,
    }
    let mut stack = vec![NativeFrame {
        nodes: &forest.roots,
        index: 0,
        closes_parent: false,
    }];
    while let Some(frame) = stack.last_mut() {
        if Instant::now() >= out.deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if frame.index == frame.nodes.len() {
            let close = frame.closes_parent;
            stack.pop();
            if close {
                out.raw("</div>")?;
                end_node(out, style)?;
            }
            continue;
        }
        let index = frame.nodes[frame.index];
        frame.index += 1;
        let item = &items[index];
        let children = &forest.children[index];
        match style {
            Style::Contents => {
                out.raw("\n    <div class=\"toc-group\">\n      <div class=\"toc-")?;
                out.raw(if item.level == 0 {
                    "product_area"
                } else {
                    "capability"
                })?;
                out.raw("\">\n        <a class=\"inline-link\" href=\"#")?;
                out.escape(&item.id)?;
                out.raw("\">")?;
                out.escape(&item.title)?;
                out.raw("</a>\n        <span>")?;
                if !children.is_empty() {
                    out.raw(&format!("{} sections", children.len()))?;
                }
                out.raw("</span>\n      </div>\n      ")?;
                if !children.is_empty() {
                    out.raw("<div class=\"toc-children\">")?;
                }
            }
            Style::Sidebar => {
                out.raw("\n    <div class=\"book-sidebar-node\">\n      <a class=\"book-sidebar-link\" href=\"#")?;
                out.escape(&item.id)?;
                out.raw("\">")?;
                out.escape(&item.title)?;
                out.raw("</a>\n      ")?;
                if !children.is_empty() {
                    out.raw("<div class=\"book-sidebar-children\">")?;
                }
            }
        }
        if children.is_empty() {
            end_node(out, style)?;
        } else {
            stack.push(NativeFrame {
                nodes: children,
                index: 0,
                closes_parent: true,
            });
        }
    }
    Ok(())
}

pub(super) fn contents_native(
    items: &[TocItem],
    forest: &TocForest,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    render_nodes_native(&mut out, items, forest, Style::Contents)?;
    Ok(out.output)
}

pub(super) fn sidebar_native(
    name: &str,
    items: &[TocItem],
    forest: &TocForest,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    out.raw("\n    <aside class=\"book-sidebar\">\n      <div class=\"book-sidebar-inner\">\n        <div class=\"book-sidebar-kicker\">Book Navigation</div>\n        <div class=\"book-sidebar-title\">")?;
    out.escape(name)?;
    out.raw("</div>\n        <div class=\"book-sidebar-note\">Jump through front matter, chapters, and back matter from a persistent outline rather than a centered single-column preview.</div>\n        <nav class=\"book-sidebar-nav\">\n          ")?;
    render_nodes_native(&mut out, items, forest, Style::Sidebar)?;
    out.raw("\n        </nav>\n      </div>\n    </aside>\n  ")?;
    Ok(out.output)
}

pub(super) fn contents(
    nodes: Array<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    render_nodes(&mut out, nodes, Style::Contents)?;
    Ok(out.output)
}

pub(super) fn sidebar(
    name: &str,
    nodes: Array<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    out.raw("\n    <aside class=\"book-sidebar\">\n      <div class=\"book-sidebar-inner\">\n        <div class=\"book-sidebar-kicker\">Book Navigation</div>\n        <div class=\"book-sidebar-title\">")?;
    out.escape(name)?;
    out.raw("</div>\n        <div class=\"book-sidebar-note\">Jump through front matter, chapters, and back matter from a persistent outline rather than a centered single-column preview.</div>\n        <nav class=\"book-sidebar-nav\">\n          ")?;
    render_nodes(&mut out, nodes, Style::Sidebar)?;
    out.raw("\n        </nav>\n      </div>\n    </aside>\n  ")?;
    Ok(out.output)
}

pub(super) fn index<'js>(
    nodes: Array<'js>,
    collator: &CollatorBorrowed<'static>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut stack = vec![Frame {
        nodes,
        index: 0,
        closes_parent: false,
    }];
    let mut entries = Vec::<IndexEntry>::new();
    let mut total_bytes = 0_usize;
    while let Some(frame) = stack.last_mut() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if frame.index == frame.nodes.len() {
            stack.pop();
            continue;
        }
        if entries.len() >= 100_000 {
            return Err(failure("Product Book index exceeds the source row limit"));
        }
        let node: Object = frame.nodes.get(frame.index)?;
        frame.index += 1;
        let node_type: String = node.get("node_type")?;
        let node_id: String = node.get("id")?;
        let id = if node_type == "product_area" {
            format!("product-area-{node_id}")
        } else {
            let capability_id: Option<String> = node.get("capability_id")?;
            format!(
                "capability-{}",
                capability_id.as_deref().unwrap_or(&node_id)
            )
        };
        let title: String = node.get("name")?;
        let kind: Option<String> = node.get("node_kind")?;
        let kind_label = match kind.as_deref() {
            Some("product_area") => "Product Area",
            Some("capability") => "Capability",
            Some("feature") => "Feature",
            _ => "Node",
        };
        let path: Array = node.get("path")?;
        let mut path_label = String::new();
        for i in 0..path.len() {
            if Instant::now() >= deadline {
                return Err(failure("Product Book rendering timed out"));
            }
            if i > 0 {
                super::product_book_inline::push(&mut path_label, " / ", limit).map_err(failure)?;
            }
            let part: String = path.get(i)?;
            super::product_book_inline::push(&mut path_label, &part, limit).map_err(failure)?;
        }
        total_bytes = total_bytes
            .checked_add(id.len())
            .and_then(|n| n.checked_add(title.len()))
            .and_then(|n| n.checked_add(path_label.len()))
            .and_then(|n| n.checked_add(kind_label.len()))
            .ok_or_else(|| failure("Product Book index exceeds the renderer limit"))?;
        if total_bytes > limit {
            return Err(failure("Product Book index exceeds the renderer limit"));
        }
        entries.push(IndexEntry {
            id,
            title,
            path_label,
            kind_label,
        });
        let children: Array = node.get("children")?;
        if !children.is_empty() {
            stack.push(Frame {
                nodes: children,
                index: 0,
                closes_parent: false,
            });
        }
    }
    // Stable merge sorting checks the deadline between ICU comparisons. A
    // single native comparison and JSON serialization cannot be preempted.
    let order = stable_order(&entries, collator, deadline)?;
    let ordered: Vec<&IndexEntry> = order.into_iter().map(|i| &entries[i]).collect();
    let output = super::product_book_renderer::serialize_bounded(&ordered, limit)
        .map_err(|_| failure("Product Book index exceeds the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(output)
}

/// Build the Book index directly from the typed hierarchy snapshot.
pub(super) fn index_native(
    nodes: &[crate::domain::product::HierarchyTreeNode],
    collator: &CollatorBorrowed<'static>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let entries = index_native_vec(nodes, collator, limit, deadline)?;
    let output = super::product_book_renderer::serialize_bounded(&entries, limit)
        .map_err(|_| failure("Product Book index exceeds the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(output)
}

pub(super) fn index_native_vec(
    nodes: &[crate::domain::product::HierarchyTreeNode],
    collator: &CollatorBorrowed<'static>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<Vec<IndexEntry>> {
    use crate::domain::product::{HierarchyNodeKind, HierarchyNodeType};
    let mut stack = vec![(nodes, 0_usize)];
    let mut entries = Vec::<IndexEntry>::new();
    let mut total_bytes = 0_usize;
    while let Some((nodes, index)) = stack.last_mut() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if *index == nodes.len() {
            stack.pop();
            continue;
        }
        if entries.len() >= 100_000 {
            return Err(failure("Product Book index exceeds the source row limit"));
        }
        let node = &nodes[*index];
        *index += 1;
        let id = if node.node_type == HierarchyNodeType::ProductArea {
            format!("product-area-{}", node.id)
        } else {
            format!(
                "capability-{}",
                node.capability_id.as_deref().unwrap_or(&node.id)
            )
        };
        let title = node.name.clone();
        let kind_label = match node.node_kind {
            HierarchyNodeKind::ProductArea => "Product Area",
            HierarchyNodeKind::Capability => "Capability",
            HierarchyNodeKind::Feature => "Feature",
        };
        let mut path_label = String::new();
        for (i, part) in node.path.iter().enumerate() {
            if Instant::now() >= deadline {
                return Err(failure("Product Book rendering timed out"));
            }
            if i > 0 {
                super::product_book_inline::push(&mut path_label, " / ", limit).map_err(failure)?;
            }
            super::product_book_inline::push(&mut path_label, part, limit).map_err(failure)?;
        }
        total_bytes = total_bytes
            .checked_add(id.len())
            .and_then(|n| n.checked_add(title.len()))
            .and_then(|n| n.checked_add(path_label.len()))
            .and_then(|n| n.checked_add(kind_label.len()))
            .ok_or_else(|| failure("Product Book index exceeds the renderer limit"))?;
        if total_bytes > limit {
            return Err(failure("Product Book index exceeds the renderer limit"));
        }
        entries.push(IndexEntry {
            id,
            title,
            path_label,
            kind_label,
        });
        if !node.children.is_empty() {
            stack.push((&node.children, 0));
        }
    }
    let order = stable_order(&entries, collator, deadline)?;
    let ordered: Vec<&IndexEntry> = order.iter().map(|&i| &entries[i]).collect();
    super::product_book_renderer::check_serialized_size(&ordered, limit)
        .map_err(|_| failure("Product Book index exceeds the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    let mut entries: Vec<Option<IndexEntry>> = entries.into_iter().map(Some).collect();
    let mut result = Vec::with_capacity(order.len());
    for index in order {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        result.push(
            entries[index]
                .take()
                .ok_or_else(|| failure("Product Book index ordering is invalid"))?,
        );
    }
    Ok(result)
}

fn stable_order(
    entries: &[IndexEntry],
    collator: &CollatorBorrowed<'static>,
    deadline: Instant,
) -> rquickjs::Result<Vec<usize>> {
    let n = entries.len();
    let mut order: Vec<usize> = (0..n).collect();
    let mut scratch = vec![0; n];
    let mut width = 1_usize;
    while width < n {
        let mut start = 0;
        while start < n {
            let middle = start.saturating_add(width).min(n);
            let end = middle.saturating_add(width).min(n);
            let (mut left, mut right, mut output) = (start, middle, start);
            while left < middle && right < end {
                if Instant::now() >= deadline {
                    return Err(failure("Product Book rendering timed out"));
                }
                if collator.compare(&entries[order[left]].title, &entries[order[right]].title)
                    != std::cmp::Ordering::Greater
                {
                    scratch[output] = order[left];
                    left += 1;
                } else {
                    scratch[output] = order[right];
                    right += 1;
                }
                output += 1;
            }
            while left < middle {
                scratch[output] = order[left];
                left += 1;
                output += 1;
            }
            while right < end {
                scratch[output] = order[right];
                right += 1;
                output += 1;
            }
            start = end;
        }
        std::mem::swap(&mut order, &mut scratch);
        width = width.saturating_mul(2);
    }
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(order)
}

fn render_nodes<'js>(out: &mut Writer, nodes: Array<'js>, style: Style) -> rquickjs::Result<()> {
    // Iterative traversal avoids using the native stack for nested product trees.
    let mut stack = vec![Frame {
        nodes,
        index: 0,
        closes_parent: false,
    }];
    while let Some(frame) = stack.last_mut() {
        if Instant::now() >= out.deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if frame.index == frame.nodes.len() {
            let closes_parent = frame.closes_parent;
            stack.pop();
            if closes_parent {
                out.raw("</div>")?;
                end_node(out, style)?;
            }
            continue;
        }
        let node: Object = frame.nodes.get(frame.index)?;
        frame.index += 1;
        let id: String = node.get("id")?;
        let title: String = node.get("title")?;
        let children: Array = node.get("children")?;
        let child_count = children.len();
        match style {
            Style::Contents => {
                let level: f64 = node.get("level")?;
                out.raw("\n    <div class=\"toc-group\">\n      <div class=\"toc-")?;
                out.raw(if level == 0.0 {
                    "product_area"
                } else {
                    "capability"
                })?;
                out.raw("\">\n        <a class=\"inline-link\" href=\"#")?;
                out.escape(&id)?;
                out.raw("\">")?;
                out.escape(&title)?;
                out.raw("</a>\n        <span>")?;
                if child_count > 0 {
                    out.raw(&format!("{child_count} sections"))?;
                }
                out.raw("</span>\n      </div>\n      ")?;
                if child_count > 0 {
                    out.raw("<div class=\"toc-children\">")?;
                }
            }
            Style::Sidebar => {
                out.raw("\n    <div class=\"book-sidebar-node\">\n      <a class=\"book-sidebar-link\" href=\"#")?;
                out.escape(&id)?;
                out.raw("\">")?;
                out.escape(&title)?;
                out.raw("</a>\n      ")?;
                if child_count > 0 {
                    out.raw("<div class=\"book-sidebar-children\">")?;
                }
            }
        }
        if child_count > 0 {
            stack.push(Frame {
                nodes: children,
                index: 0,
                closes_parent: true,
            });
        } else {
            end_node(out, style)?;
        }
    }
    Ok(())
}

fn end_node(out: &mut Writer, _style: Style) -> rquickjs::Result<()> {
    out.raw("\n    </div>\n  ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn typed_toc_matches_value_hierarchy_and_bounds() {
        use crate::domain::product::{HierarchyNodeKind, HierarchyNodeType, HierarchyTreeNode};
        let source: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        let roots: Vec<HierarchyTreeNode> =
            serde_json::from_value(source["tree"]["roots"].clone()).unwrap();
        let mut generated = Vec::new();
        for i in 0..24 {
            let mut node = roots[0].clone();
            node.id = format!("node-{i}");
            node.name = ["Ångström", "Zebra", "İstanbul", "😀 & <"][i % 4].into();
            node.path = vec!["Root &".into(), format!("Path {i} 😀")];
            node.node_type = if i % 3 == 0 {
                HierarchyNodeType::ProductArea
            } else {
                HierarchyNodeType::Capability
            };
            node.node_kind = if i % 2 == 0 {
                HierarchyNodeKind::Feature
            } else {
                HierarchyNodeKind::Capability
            };
            node.capability_id = if i % 4 == 0 {
                None
            } else {
                Some(format!("cap-{i}"))
            };
            node.children.clear();
            generated.push(node);
        }
        let children = generated.split_off(12);
        generated[0].children = children;
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let values = ctx
                .json_parse(serde_json::to_string(&generated).unwrap())
                .unwrap()
                .into_array()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            for has_work in [false, true] {
                for back in [false, true] {
                    let expected =
                        items(values.clone(), has_work, back, 1024 * 1024, deadline).unwrap();
                    assert_eq!(
                        items_native(&generated, has_work, back, false, 1024 * 1024, deadline)
                            .unwrap(),
                        expected
                    );
                }
                let expected = docs_items(values.clone(), has_work, 1024 * 1024, deadline).unwrap();
                assert_eq!(
                    items_native(&generated, has_work, false, true, 1024 * 1024, deadline).unwrap(),
                    expected
                );
            }
            let items =
                items_native_vec(&generated, true, true, false, 1024 * 1024, deadline).unwrap();
            let item_values = ctx
                .json_parse(serde_json::to_string(&items).unwrap())
                .unwrap()
                .into_array()
                .unwrap();
            let expected_tree = tree(item_values, 1024 * 1024, deadline).unwrap();
            let typed_tree = tree_native(&items, 1024 * 1024, deadline).unwrap();
            assert_eq!(typed_tree, expected_tree);
            let tree_values = ctx
                .json_parse(expected_tree.as_str())
                .unwrap()
                .into_array()
                .unwrap();
            let forest = forest_native(&items, 1024 * 1024, deadline).unwrap();
            let expected_contents = contents(tree_values.clone(), 1024 * 1024, deadline).unwrap();
            let expected_sidebar =
                sidebar("Product & 😀", tree_values, 1024 * 1024, deadline).unwrap();
            assert_eq!(
                contents_native(&items, &forest, 1024 * 1024, deadline).unwrap(),
                expected_contents
            );
            assert_eq!(
                sidebar_native("Product & 😀", &items, &forest, 1024 * 1024, deadline).unwrap(),
                expected_sidebar
            );
            assert_eq!(
                contents_native(&items, &forest, expected_contents.len(), deadline).unwrap(),
                expected_contents
            );
            assert!(
                contents_native(&items, &forest, expected_contents.len() - 1, deadline).is_err()
            );
            assert!(
                sidebar_native("Product", &items, &forest, 1024 * 1024, Instant::now()).is_err()
            );
            assert_eq!(
                tree_native(&items, typed_tree.len(), deadline).unwrap(),
                expected_tree
            );
            assert!(tree_native(&items, typed_tree.len() - 1, deadline).is_err());
            assert!(tree_native(&items, 1024 * 1024, Instant::now()).is_err());
            use icu_collator::{options::CollatorOptions, Collator};
            use icu_locale_core::Locale;
            for locale in ["en-US", "sv-SE", "tr-TR"] {
                let locale: Locale = locale.parse().unwrap();
                let collator =
                    Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
                let expected = index(values.clone(), &collator, 1024 * 1024, deadline).unwrap();
                let actual = index_native(&generated, &collator, 1024 * 1024, deadline).unwrap();
                assert_eq!(actual, expected);
                let typed =
                    index_native_vec(&generated, &collator, actual.len(), deadline).unwrap();
                assert_eq!(serde_json::to_string(&typed).unwrap(), expected);
                assert!(
                    index_native_vec(&generated, &collator, actual.len() - 1, deadline).is_err()
                );
                assert_eq!(
                    index_native(&generated, &collator, actual.len(), deadline).unwrap(),
                    expected
                );
                assert!(index_native(&generated, &collator, actual.len() - 1, deadline).is_err());
                assert!(index_native(&generated, &collator, 1024 * 1024, Instant::now()).is_err());
            }
            assert_eq!(count_native(&generated, deadline).unwrap(), (24, 23));
            assert!(count_native(&generated, Instant::now()).is_err());
            assert!(items_native(&generated, true, true, false, 10, deadline).is_err());
            assert!(
                items_native(&generated, true, true, false, 1024 * 1024, Instant::now()).is_err()
            );
        });
    }

    #[test]
    fn docs_toc_uses_desktop_node_ids_and_enforces_limits() {
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let nodes = ctx.json_parse(r#"[{"id":"area","node_type":"product_area","name":"A & B","children":[{"id":"node","node_type":"feature","capability_id":"different","name":"😀","children":[]}]}]"#).unwrap().into_array().unwrap();
            let result = docs_items(nodes.clone(), true, 4096, Instant::now() + Duration::from_secs(1)).unwrap();
            assert_eq!(serde_json::from_str::<serde_json::Value>(&result).unwrap(), serde_json::json!([
                {"id":"product-overview-top","title":"Overview","level":0},
                {"id":"product-delivery","title":"Product Delivery","level":0},
                {"id":"product-area-area","title":"1. A & B","level":0},
                {"id":"feature-node","title":"1.1. 😀","level":1}
            ]));
            assert!(docs_items(nodes.clone(), true, 10, Instant::now() + Duration::from_secs(1)).is_err());
            assert!(docs_items(nodes, false, 4096, Instant::now()).is_err());
        });
    }

    #[test]
    fn docs_toc_matches_desktop_for_generated_hierarchies() {
        let source = include_str!("../../../src/features/products/lib/productOverviewModel.ts");
        let reference = &source[source
            .find("export function buildProductOverviewToc")
            .unwrap()..];
        let js = format!("const PRODUCT_OVERVIEW_TOP_ID='product-overview-top', PRODUCT_DELIVERY_ID='product-delivery'; function getHierarchyNodeSectionId(node) {{ return node.node_type === 'product_area' ? `product-area-${{node.id}}` : `${{node.node_type}}-${{node.id}}`; }}\n{reference}\nglobalThis.refDocs=(nodes,work)=>JSON.stringify(buildProductOverviewToc({{roots:nodes}},work));")
            .lines().filter(|line| !line.contains("__aruvi_product_docs_toc_items") && !line.trim().starts_with("if (native)"))
            .collect::<Vec<_>>().join("\n")
            .replace("export function", "function")
            .replace(": ProductTree | undefined", "").replace(": ProductOverviewTocItem[]", "")
            .replace(": HierarchyTreeNode[]", "").replace(": boolean", "")
            .replace(": string", "").replace(": number", "");
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            ctx.eval::<(), _>(js).unwrap();
            let reference: rquickjs::Function = ctx.globals().get("refDocs").unwrap();
            let names = ["plain", "A & <B>", "é 😀", "", "`quoted`"];
            let mut seed = 0x942123_u64;
            fn nodes(seed: &mut u64, names: &[&str], depth: usize) -> Vec<serde_json::Value> {
                *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let count = ((*seed >> 32) as usize) % 4;
                (0..count).map(|i| {
                    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let name = names[((*seed >> 32) as usize) % names.len()];
                    let children = if depth < 4 { nodes(seed, names, depth + 1) } else { Vec::new() };
                    serde_json::json!({"id":format!("{depth}-{i}"),"node_type":if depth == 0 { "product_area" } else if i % 2 == 0 { "feature" } else { "capability" },"capability_id":"different","name":name,"children":children})
                }).collect()
            }
            for _ in 0..1000 {
                let source = serde_json::to_string(&nodes(&mut seed, &names, 0)).unwrap();
                for has_work in [false, true] {
                    let tree = ctx.json_parse(source.as_str()).unwrap().into_array().unwrap();
                    let expected: String = reference.call((tree.clone(), has_work)).unwrap();
                    let actual = docs_items(tree, has_work, 4 * 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap();
                    assert_eq!(serde_json::from_str::<serde_json::Value>(&actual).unwrap(), serde_json::from_str::<serde_json::Value>(&expected).unwrap());
                }
            }
        });
    }

    #[test]
    fn toc_items_and_tree_match_desktop_for_generated_hierarchies() {
        let source = include_str!("../../../src/features/products/lib/bookExportToc.ts");
        let reference = &source[source.find("export function buildBookTocItems").unwrap()
            ..source.find("export function renderWebSidebar").unwrap()];
        let constants = "const PRODUCT_OVERVIEW_TOP_ID='product-overview-top', PRODUCT_DELIVERY_ID='product-delivery', BOOK_PUBLISHING_DETAILS_ID='book-publishing-details', BOOK_CONTENTS_ID='book-contents', BOOK_REFERENCE_ATLAS_ID='book-reference-atlas', BOOK_NODE_INDEX_ID='book-node-index', BOOK_EXPORT_NOTES_ID='book-export-notes';";
        let js = format!("{constants}\n{reference}\nglobalThis.refItems=(nodes,work,back)=>JSON.stringify(buildBookTocItems({{roots:nodes}},work,back));globalThis.refTree=(items)=>JSON.stringify(buildBookTocTree(items));")
            .lines().filter(|line| !line.contains("__aruvi_product_book_") && !line.trim().starts_with("if (native)"))
            .collect::<Vec<_>>().join("\n")
            .replace("export function", "function")
            .replace(": ProductTree | undefined", "").replace(": ProductOverviewTocItem[]", "")
            .replace(": HierarchyTreeNode[]", "").replace(": HierarchyTreeNode", "")
            .replace(": BookTocNode[]", "").replace(": BookTocNode", "")
            .replace(": boolean", "").replace(": string", "").replace(": number", "");
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            ctx.eval::<(), _>(js).unwrap();
            let reference_items: rquickjs::Function = ctx.globals().get("refItems").unwrap();
            let reference_tree: rquickjs::Function = ctx.globals().get("refTree").unwrap();
            let names = ["plain", "A & <B>", "\"quoted\"", "é 😀", "\u{0}\u{ffff}", "", "`code`"];
            let mut seed = 0x8642a123_u64;
            fn make_nodes(seed: &mut u64, names: &[&str], depth: usize) -> Vec<serde_json::Value> {
                *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let count = ((*seed >> 32) as usize) % 4;
                (0..count).map(|i| {
                    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let name = names[((*seed >> 32) as usize) % names.len()];
                    let children = if depth < 4 { make_nodes(seed, names, depth + 1) } else { Vec::new() };
                    serde_json::json!({"id":format!("{depth}-{i}"),"node_type":if depth == 0 { "product_area" } else { "capability" },"capability_id":if depth == 0 { None } else { Some(format!("cap-{depth}-{i}")) },"name":name,"children":children})
                }).collect()
            }
            for _ in 0..1000 {
                let source = serde_json::to_string(&make_nodes(&mut seed, &names, 0)).unwrap();
                for (work, back) in [(false, false), (true, false), (false, true), (true, true)] {
                    let nodes = ctx.json_parse(source.as_str()).unwrap().into_array().unwrap();
                    let expected: String = reference_items.call((nodes.clone(), work, back)).unwrap();
                    let actual = items(nodes, work, back, 4 * 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap();
                    assert_eq!(serde_json::from_str::<serde_json::Value>(&actual).unwrap(), serde_json::from_str::<serde_json::Value>(&expected).unwrap());
                    let toc = ctx.json_parse(actual.as_str()).unwrap().into_array().unwrap();
                    let expected: String = reference_tree.call((toc.clone(),)).unwrap();
                    let actual = tree(toc, 4 * 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap();
                    assert_eq!(serde_json::from_str::<serde_json::Value>(&actual).unwrap(), serde_json::from_str::<serde_json::Value>(&expected).unwrap());
                }
            }
            let irregular = r#"[{"id":"a","title":"A","level":2},{"id":"b","title":"B","level":0},{"id":"c","title":"C","level":4},{"id":"d","title":"D","level":3},{"id":"e","title":"E","level":-1}]"#;
            let toc = ctx.json_parse(irregular).unwrap().into_array().unwrap();
            let expected: String = reference_tree.call((toc.clone(),)).unwrap();
            let actual = tree(toc.clone(), 4096, Instant::now() + Duration::from_secs(2)).unwrap();
            assert_eq!(serde_json::from_str::<serde_json::Value>(&actual).unwrap(), serde_json::from_str::<serde_json::Value>(&expected).unwrap());
            assert!(tree(toc.clone(), 10, Instant::now() + Duration::from_secs(1)).is_err());
            assert!(tree(toc, 4096, Instant::now()).is_err());
            let nodes = ctx.json_parse("[]").unwrap().into_array().unwrap();
            assert!(items(nodes.clone(), false, false, 10, Instant::now() + Duration::from_secs(1)).is_err());
            assert!(items(nodes, false, false, 4096, Instant::now()).is_err());
        });
    }

    #[test]
    fn contents_and_sidebar_match_desktop_for_generated_trees() {
        let source = include_str!("../../../src/features/products/lib/bookExportToc.ts");
        let contents_source = &source[source
            .find("export function renderBookContentsHtml")
            .unwrap()
            ..source.find("export function collectNodeIndex").unwrap()];
        let sidebar_source = &source[source.find("export function renderWebSidebar").unwrap()..];
        let text_source =
            include_str!("../../../src/features/products/lib/bookExportTextRendering.ts");
        let escape = &text_source[text_source.find("export function escapeHtml").unwrap()..];
        let js = format!("{escape}\n{contents_source}\n{sidebar_source}\nglobalThis.refContents=renderBookContentsHtml; globalThis.refSidebar=renderWebSidebar;")
            .lines().filter(|line| !line.contains("__aruvi_product_book_") && !line.trim().starts_with("if (native)"))
            .collect::<Vec<_>>().join("\n")
            .replace("export function", "function").replace(": BookTocNode[]", "").replace(": BookTocNode", "").replace(": string", "");
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            ctx.eval::<(), _>(js).unwrap();
            let reference_contents: rquickjs::Function = ctx.globals().get("refContents").unwrap();
            let reference_sidebar: rquickjs::Function = ctx.globals().get("refSidebar").unwrap();
            let mut state = 0x87123354_u64;
            let titles = ["plain", "A & <B>", "\"quoted\"", "é 😀", "\u{0}\u{ffff}", "", "`code`"];
            fn make_nodes(state: &mut u64, titles: &[&str], depth: usize) -> Vec<serde_json::Value> {
                *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                let count = ((*state >> 32) as usize) % 4;
                (0..count).map(|index| {
                    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let title = titles[((*state >> 32) as usize) % titles.len()];
                    let children = if depth < 4 { make_nodes(state, titles, depth + 1) } else { Vec::new() };
                    serde_json::json!({"id":format!("node-{depth}-{index}"),"title":title,"level":depth,"children":children})
                }).collect()
            }
            for _ in 0..1000 {
                let input = serde_json::to_string(&make_nodes(&mut state, &titles, 0)).unwrap();
                let nodes = ctx.json_parse(input).unwrap().into_array().unwrap();
                let expected: String = reference_contents.call((nodes.clone(),)).unwrap();
                assert_eq!(contents(nodes.clone(), 4 * 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap(), expected);
                let expected: String = reference_sidebar.call(("Name & <book>", nodes.clone())).unwrap();
                assert_eq!(sidebar("Name & <book>", nodes, 4 * 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap(), expected);
            }
            let nodes = ctx.json_parse(r#"[{"id":"x","title":"&","level":0,"children":[]}]"#).unwrap().into_array().unwrap();
            assert!(contents(nodes.clone(), 20, Instant::now() + Duration::from_secs(1)).is_err());
            assert!(contents(nodes, 1024, Instant::now()).is_err());
        });
    }

    #[test]
    fn index_matches_desktop_with_locale_sensitive_stable_order() {
        let source = include_str!("../../../src/features/products/lib/bookExportToc.ts");
        let index_source = &source[source.find("export function collectNodeIndex").unwrap()
            ..source.find("export function buildBookTocItems").unwrap()];
        let id_source = &source[source.find("function getTreeNodeSectionId").unwrap()
            ..source.find("export function buildBookTocTree").unwrap()];
        let labels = "function getHierarchyNodeKindLabel(kind) { return ({product_area:'Product Area',capability:'Capability',feature:'Feature'})[kind] || 'Node'; }";
        let js =
            format!("{labels}\n{index_source}\n{id_source}\nglobalThis.refIndex=collectNodeIndex;")
                .lines()
                .filter(|line| {
                    !line.contains("__aruvi_product_book_")
                        && !line.trim().starts_with("if (native)")
                })
                .collect::<Vec<_>>()
                .join("\n")
                .replace("export function", "function")
                .replace(": HierarchyTreeNode[]", "")
                .replace(": HierarchyTreeNode", "")
                .replace(": IndexEntry[]", "");
        for locale in ["en-US", "sv-SE", "tr-TR", "ta-IN"] {
            let parsed: icu_locale_core::Locale = locale.parse().unwrap();
            let collator = icu_collator::Collator::try_new(
                parsed.into(),
                icu_collator::options::CollatorOptions::default(),
            )
            .unwrap();
            let parsed: icu_locale_core::Locale = locale.parse().unwrap();
            let reference_collator = icu_collator::Collator::try_new(
                parsed.into(),
                icu_collator::options::CollatorOptions::default(),
            )
            .unwrap();
            let runtime = rquickjs::Runtime::new().unwrap();
            let context = rquickjs::Context::full(&runtime).unwrap();
            context.with(|ctx| {
                let cmp = rquickjs::Function::new(ctx.clone(), move |a: String, b: String| -> i32 {
                    match reference_collator.compare(&a, &b) { std::cmp::Ordering::Less => -1, std::cmp::Ordering::Equal => 0, std::cmp::Ordering::Greater => 1 }
                }).unwrap();
                ctx.globals().set("__test_compare", cmp).unwrap();
                ctx.eval::<(), _>("String.prototype.localeCompare=function(b){return __test_compare(String(this),String(b));};").unwrap();
                ctx.eval::<(), _>(js.as_str()).unwrap();
                let reference: rquickjs::Function = ctx.globals().get("refIndex").unwrap();
                let stringify: rquickjs::Function = ctx.eval("v => JSON.stringify(v)").unwrap();
                let names = ["Zebra", "apple", "Ångström", "İstanbul", "apple", "<A&B>", "தமிழ்"];
                let kinds = ["product_area", "capability", "feature", "unknown"];
                let mut seed = 0x72f1a337_u64;
                fn make_nodes(seed: &mut u64, names: &[&str], kinds: &[&str], depth: usize) -> Vec<serde_json::Value> {
                    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let count = ((*seed >> 32) as usize) % 4;
                    (0..count).map(|i| {
                        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                        let name = names[((*seed >> 32) as usize) % names.len()];
                        let kind = kinds[((*seed >> 40) as usize) % kinds.len()];
                        let children = if depth < 3 { make_nodes(seed, names, kinds, depth + 1) } else { Vec::new() };
                        serde_json::json!({"id":format!("{depth}-{i}"),"node_type":if depth == 0 { "product_area" } else { "capability" },"capability_id":if depth == 0 { None } else { Some(format!("cap-{depth}-{i}")) },"node_kind":kind,"name":name,"path":["Root",name],"children":children})
                    }).collect()
                }
                for _ in 0..500 {
                    let json = serde_json::to_string(&make_nodes(&mut seed, &names, &kinds, 0)).unwrap();
                    let nodes = ctx.json_parse(json).unwrap().into_array().unwrap();
                    let result: rquickjs::Value = reference.call((nodes.clone(),)).unwrap();
                    let expected: String = stringify.call((result,)).unwrap();
                    let actual = index(nodes, &collator, 4 * 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap();
                    assert_eq!(serde_json::from_str::<serde_json::Value>(&actual).unwrap(), serde_json::from_str::<serde_json::Value>(&expected).unwrap(), "locale {locale}");
                }
                let input = r#"[{"id":"first","node_type":"product_area","node_kind":"product_area","name":"same","path":["same"],"children":[]},{"id":"second","node_type":"product_area","node_kind":"product_area","name":"same","path":["same"],"children":[]}]"#;
                let nodes = ctx.json_parse(input).unwrap().into_array().unwrap();
                let output = index(nodes.clone(), &collator, 4096, Instant::now() + Duration::from_secs(2)).unwrap();
                let output: serde_json::Value = serde_json::from_str(&output).unwrap();
                assert_eq!(output[0]["id"], "product-area-first");
                assert_eq!(output[1]["id"], "product-area-second");
                assert!(index(nodes.clone(), &collator, 10, Instant::now() + Duration::from_secs(1)).is_err());
                assert!(index(nodes, &collator, 4096, Instant::now()).is_err());
            });
        }
    }
}
