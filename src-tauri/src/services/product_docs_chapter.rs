//! Native Docs product-area and capability chapters.
use super::product_book_chapter::{
    first_nonempty, kind_label, native_chapter_fields, prepare_scoped_work_optional,
    scoped_references_optional, Children, Fields, Groups, NativeReferences, NativeWork, RefGroups,
    ScopedReferences, ScopedWork,
};
use icu_collator::CollatorBorrowed;
use rquickjs::{Array, Object};
use std::collections::HashMap;
use std::time::Instant;

fn failure(message: &'static str) -> rquickjs::Error {
    rquickjs::Error::new_from_js_message("Product Docs chapter", "HTML", message)
}
#[derive(Clone, Copy, Default)]
struct Metrics {
    done: u64,
    wip: u64,
    tbd: u64,
    blocked: u64,
}
impl Metrics {
    fn add_status(&mut self, status: &str) {
        match status {
            "done" => self.done += 1,
            "in_progress"
            | "in_planning"
            | "in_validation"
            | "waiting_human_review"
            | "ready_for_review" => self.wip += 1,
            "blocked" | "failed" => self.blocked += 1,
            _ => self.tbd += 1,
        }
    }
    fn add(&mut self, other: Self) {
        self.done += other.done;
        self.wip += other.wip;
        self.tbd += other.tbd;
        self.blocked += other.blocked;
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
    fn raw(&mut self, value: &str) -> rquickjs::Result<()> {
        super::product_book_inline::push(&mut self.output, value, self.limit).map_err(failure)
    }
    fn number(&mut self, value: u64) -> rquickjs::Result<()> {
        self.raw(&value.to_string())
    }
    fn escape(&mut self, value: &str) -> rquickjs::Result<()> {
        for c in value.chars() {
            self.ticks += 1;
            if self.ticks >= 4096 {
                self.ticks = 0;
                self.check()?;
            }
            let replacement = match c {
                '&' => Some("&amp;"),
                '<' => Some("&lt;"),
                '>' => Some("&gt;"),
                '"' => Some("&quot;"),
                '\'' => Some("&#39;"),
                _ => None,
            };
            if let Some(value) = replacement {
                self.raw(value)?;
            } else {
                let mut b = [0; 4];
                self.raw(c.encode_utf8(&mut b))?;
            }
        }
        Ok(())
    }
    fn paragraph(&mut self, value: &str) -> rquickjs::Result<()> {
        for (i, part) in value.split('\n').enumerate() {
            if i % 4096 == 0 {
                self.check()?;
            }
            if i > 0 {
                self.raw("<br />")?;
            }
            self.escape(part)?;
        }
        Ok(())
    }
    fn note(&mut self, label: &str, value: &str) -> rquickjs::Result<()> {
        self.check()?;
        if value
            .trim_matches(super::product_book_rich_text::js_space)
            .is_empty()
        {
            return Ok(());
        }
        self.raw("\n    <div class=\"note-card\">\n      <h4>")?;
        self.escape(label)?;
        self.raw("</h4>\n      <p>")?;
        self.paragraph(value)?;
        self.raw("</p>\n    </div>\n  ")
    }
    fn metrics(&mut self, m: Metrics) -> rquickjs::Result<()> {
        if m.done + m.wip + m.tbd + m.blocked == 0 {
            return self.raw("<span class=\"count-pill\">No stories</span>");
        }
        for (count, class, label) in [
            (m.done, "is-done", "done"),
            (m.wip, "is-wip", "WIP"),
            (m.tbd, "is-tbd", "TBD"),
            (m.blocked, "is-blocked", "blocked"),
        ] {
            if count > 0 {
                self.raw("<span class=\"status-pill ")?;
                self.raw(class)?;
                self.raw("\">")?;
                self.number(count)?;
                self.raw(" ")?;
                self.raw(label)?;
                self.raw("</span>")?;
            }
        }
        Ok(())
    }
    fn reference(
        &mut self,
        kind: &str,
        title: &str,
        content: &str,
        uri: &str,
    ) -> rquickjs::Result<()> {
        self.raw("\n        <div class=\"note-card reference-card\">\n          <h4>")?;
        let kind = super::product_book_references::kind_label(
            kind,
            self.limit.saturating_sub(self.output.len()),
            self.deadline,
        )?;
        self.escape(&kind)?;
        self.raw("</h4>\n          <p><strong>")?;
        self.escape(title)?;
        self.raw("</strong></p>\n          ")?;
        if !content.is_empty() {
            self.raw("<p>")?;
            self.paragraph(content)?;
            self.raw("</p>")?;
        }
        self.raw("\n          ")?;
        let link = super::product_book_references::uri(
            uri,
            "web",
            self.limit.saturating_sub(self.output.len()),
            self.deadline,
        )?;
        self.raw(&link)?;
        self.raw("\n        </div>\n      ")
    }
    fn refs(&mut self, refs: ScopedReferences<'_, '_>) -> rquickjs::Result<()> {
        self.check()?;
        let len = match &refs {
            ScopedReferences::Native(_, indices) => indices.len(),
            ScopedReferences::Value(values) => values.len(),
        };
        if len == 0 {
            return Ok(());
        }
        if len > 100_000 {
            return Err(failure(
                "Product Docs references exceed the source row limit",
            ));
        }
        self.raw("\n    <div class=\"reference-grid\">\n      ")?;
        for i in 0..len {
            self.check()?;
            match &refs {
                ScopedReferences::Native(items, indices) => {
                    let item = items.get(indices[i]).ok_or_else(|| {
                        failure("Product Docs references do not match the source snapshot")
                    })?;
                    self.reference(&item.reference_kind, &item.title, &item.content, &item.uri)?;
                }
                ScopedReferences::Value(values) => {
                    let item: Object = values.get(i)?;
                    self.reference(
                        &item.get::<_, String>("reference_kind")?,
                        &item.get::<_, String>("title")?,
                        &item.get::<_, String>("content")?,
                        &item.get::<_, String>("uri")?,
                    )?;
                }
            }
        }
        self.raw("\n    </div>\n  ")
    }
    fn work_item(&mut self, item: WorkFields<'_>, children: usize) -> rquickjs::Result<()> {
        let excerpt = super::product_book_work_items::summarize(
            [item.description, item.problem, item.acceptance]
                .into_iter()
                .find(|s| !s.is_empty())
                .unwrap_or("No delivery notes captured yet."),
            220,
            self.deadline,
        )?;
        let (class, label) = match item.status {
            "done" => ("is-done", "Done"),
            "in_progress"
            | "in_planning"
            | "in_validation"
            | "waiting_human_review"
            | "ready_for_review" => ("is-wip", "WIP"),
            "blocked" | "failed" => ("is-blocked", "Blocked"),
            _ => ("is-tbd", "TBD"),
        };
        self.raw("\n    <article class=\"work-item ")?;
        self.raw(class)?;
        self.raw("\" data-work-item-id=\"")?;
        self.escape(item.id)?;
        self.raw("\">\n      <div class=\"work-item-header\">\n        <div>\n          <h5>")?;
        self.escape(item.title)?;
        self.raw("</h5>\n          <div class=\"meta-row\" style=\"margin-top: 8px;\">\n            <span class=\"status-pill ")?;
        self.raw(class)?;
        self.raw("\">")?;
        self.raw(label)?;
        self.raw("</span>\n            <span class=\"meta-pill\">")?;
        self.escape(&item.work_type.replace('_', " "))?;
        self.raw("</span>\n            <span class=\"meta-pill\">")?;
        self.escape(item.priority)?;
        self.raw(" priority</span>\n            <span class=\"meta-pill\">")?;
        self.escape(&item.complexity.replace('_', " "))?;
        self.raw("</span>\n            ")?;
        if children != 0 {
            self.raw("<span class=\"count-pill\">")?;
            self.number(children as u64)?;
            self.raw(" sub-item")?;
            if children != 1 {
                self.raw("s")?;
            }
            self.raw("</span>")?;
        }
        self.raw("\n          </div>\n        </div>\n      </div>\n      <p>")?;
        self.escape(&excerpt)?;
        self.raw("</p>\n      ")
    }

    #[cfg(test)]
    fn work_native(
        &mut self,
        (items, order): NativeWork<'_>,
        indices: &[usize],
        collator: &CollatorBorrowed<'_>,
    ) -> rquickjs::Result<()> {
        let forest = super::product_book_work_items::native_forest(
            items,
            order,
            indices,
            collator,
            self.limit.saturating_sub(self.output.len()),
            self.deadline,
        )?;
        self.work_native_forest(items, forest)
    }

    fn work_native_forest(
        &mut self,
        items: &[crate::domain::work_item::WorkItem],
        forest: super::product_book_work_items::NativeForest,
    ) -> rquickjs::Result<()> {
        let super::product_book_work_items::NativeForest {
            selected,
            plan,
            mut children,
            roots,
        } = forest;
        struct Frame {
            nodes: Vec<usize>,
            index: usize,
            closes_parent: bool,
        }
        self.raw("<div class=\"work-item-list\">")?;
        let mut stack = vec![Frame {
            nodes: roots,
            index: 0,
            closes_parent: false,
        }];
        while let Some(frame) = stack.last_mut() {
            self.check()?;
            if frame.index == frame.nodes.len() {
                let close = frame.closes_parent;
                stack.pop();
                self.raw("</div>")?;
                if close {
                    self.raw("</div>\n    </article>\n  ")?;
                }
                continue;
            }
            let index = frame.nodes[frame.index];
            frame.index += 1;
            let item = items.get(selected[plan[index].0]).ok_or_else(|| {
                failure("Product Docs work tree does not match the source snapshot")
            })?;
            let status = item.status.to_string();
            let work_type = item.work_item_type.to_string();
            let priority = item.priority.to_string();
            let complexity = item.complexity.to_string();
            self.work_item(
                WorkFields {
                    id: &item.id,
                    title: &item.title,
                    status: &status,
                    description: &item.description,
                    problem: &item.problem_statement,
                    acceptance: &item.acceptance_criteria,
                    work_type: &work_type,
                    priority: &priority,
                    complexity: &complexity,
                },
                children[index].len(),
            )?;
            if children[index].is_empty() {
                self.raw("\n    </article>\n  ")?;
            } else {
                self.raw("<div class=\"work-item-children\"><div class=\"work-item-list\">")?;
                stack.push(Frame {
                    nodes: std::mem::take(&mut children[index]),
                    index: 0,
                    closes_parent: true,
                });
            }
        }
        Ok(())
    }

    fn work<'js>(&mut self, roots: Array<'js>) -> rquickjs::Result<()> {
        struct Frame<'js> {
            nodes: Array<'js>,
            index: usize,
            closes_parent: bool,
        }
        self.raw("<div class=\"work-item-list\">")?;
        let mut stack = vec![Frame {
            nodes: roots,
            index: 0,
            closes_parent: false,
        }];
        let mut count = 0_usize;
        while let Some(frame) = stack.last_mut() {
            self.check()?;
            if frame.index == frame.nodes.len() {
                let close = frame.closes_parent;
                stack.pop();
                self.raw("</div>")?;
                if close {
                    self.raw("</div>\n    </article>\n  ")?;
                }
                continue;
            }
            if count >= 100_000 {
                return Err(failure(
                    "Product Docs work items exceed the source row limit",
                ));
            }
            count += 1;
            let node: Object = frame.nodes.get(frame.index)?;
            frame.index += 1;
            let item: Object = node.get("workItem")?;
            let children: Array = node.get("children")?;
            let title: String = item.get("title")?;
            let status: String = item.get("status")?;
            let description: String = item.get("description")?;
            let problem: String = item.get("problem_statement")?;
            let acceptance: String = item.get("acceptance_criteria")?;
            let id: String = item.get("id")?;
            let work_type: String = item.get("work_item_type")?;
            let priority: String = item.get("priority")?;
            let complexity: String = item.get("complexity")?;
            self.work_item(
                WorkFields {
                    id: &id,
                    title: &title,
                    status: &status,
                    description: &description,
                    problem: &problem,
                    acceptance: &acceptance,
                    work_type: &work_type,
                    priority: &priority,
                    complexity: &complexity,
                },
                children.len(),
            )?;
            if children.is_empty() {
                self.raw("\n    </article>\n  ")?;
            } else {
                self.raw("<div class=\"work-item-children\"><div class=\"work-item-list\">")?;
                stack.push(Frame {
                    nodes: children,
                    index: 0,
                    closes_parent: true,
                });
            }
        }
        Ok(())
    }
}
struct WorkFields<'a> {
    id: &'a str,
    title: &'a str,
    status: &'a str,
    description: &'a str,
    problem: &'a str,
    acceptance: &'a str,
    work_type: &'a str,
    priority: &'a str,
    complexity: &'a str,
}

struct Node<'js, 'a> {
    capability: Fields<'js, 'a>,
    parent: Option<usize>,
    children: Vec<usize>,
    numbering: String,
    metrics: Metrics,
}

pub(super) fn render_refs(
    refs: Array<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut writer = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    writer.refs(ScopedReferences::Value(refs))?;
    Ok(writer.output)
}

pub(super) fn render_refs_native(
    items: &[crate::domain::product::ProductReference],
    indices: Vec<usize>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut writer = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    writer.refs(ScopedReferences::Native(items, indices))?;
    Ok(writer.output)
}

pub(super) fn render_work(
    roots: Array<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut writer = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    writer.work(roots)?;
    Ok(writer.output)
}
pub(super) fn render_work_native_forest(
    items: &[crate::domain::work_item::WorkItem],
    forest: super::product_book_work_items::NativeForest,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut writer = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    writer.work_native_forest(items, forest)?;
    Ok(writer.output)
}
#[cfg(test)]
pub(super) fn render_work_native(
    native: NativeWork<'_>,
    indices: &[usize],
    collator: &CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut writer = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    writer.work_native(native, indices, collator)?;
    Ok(writer.output)
}
struct Frame {
    children: Vec<usize>,
    next: usize,
}

pub(super) struct NativeChapter<'a> {
    pub area: &'a crate::domain::product::ProductAreaTree,
    pub number: u64,
}

#[cfg(test)]
pub(super) fn render<'js>(
    input: Object<'js>,
    collator: &CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    render_with_native(input, collator, limit, deadline, None, None)
}

#[cfg(test)]
pub(super) fn render_with_native<'js>(
    input: Object<'js>,
    collator: &CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
    native_work: Option<NativeWork<'_>>,
    native_refs: Option<NativeReferences<'_>>,
) -> rquickjs::Result<String> {
    render_with_area(
        Some(input),
        collator,
        limit,
        deadline,
        native_work,
        native_refs,
        None,
    )
}

pub(super) fn render_with_area<'js>(
    input: Option<Object<'js>>,
    collator: &CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
    native_work: Option<NativeWork<'_>>,
    native_refs: Option<NativeReferences<'_>>,
    native_area: Option<&NativeChapter<'_>>,
) -> rquickjs::Result<String> {
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    out.check()?;
    let context = input.as_ref().map(|input| input.ctx().clone());
    let chapter_number: u64 = if let Some(native) = native_area {
        native.number
    } else {
        input
            .as_ref()
            .ok_or_else(|| failure("Product Docs chapter input is unavailable"))?
            .get("number")?
    };
    let all_work: Option<Array<'js>> = if native_work.is_none() {
        Some(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Docs chapter input is unavailable"))?
                .get("work")?,
        )
    } else {
        None
    };
    let references: Option<Array<'js>> = if native_refs.is_none() {
        Some(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Docs chapter input is unavailable"))?
                .get("refs")?,
        )
    } else {
        None
    };
    let (area, features) = if let Some(native) = native_area {
        let value = native.area;
        (
            Fields::Area(&value.product_area),
            Children::Native(&value.features),
        )
    } else {
        let area_tree: Object = input
            .as_ref()
            .ok_or_else(|| failure("Product Docs chapter input is unavailable"))?
            .get("area")?;
        (
            Fields::Value(area_tree.get("product_area")?),
            Children::Value(area_tree.get("features")?),
        )
    };
    let area_id = area.string("id")?;
    let kind = area.optional("node_kind")?;
    let kind = kind.unwrap_or_default();
    let work_count = native_work.map_or_else(
        || all_work.as_ref().map_or(0, Array::len),
        |(_, order)| order.len(),
    );
    let reference_count = native_refs.map_or_else(
        || references.as_ref().map_or(0, Array::len),
        |(_, selected)| selected.len(),
    );
    if work_count.saturating_add(reference_count) > 100_000 {
        return Err(failure("Product Docs chapter exceeds the source row limit"));
    }
    let mut nodes: Vec<Node<'_, '_>> = Vec::new();
    let mut root_nodes = Vec::new();
    let mut pending = Vec::new();
    let mut node_ids = HashMap::new();
    let mut numbering_bytes = 0_usize;
    if features.len() > 100_000 {
        return Err(failure("Product Docs chapter exceeds the source row limit"));
    }
    let root_number = chapter_number.to_string();
    for i in (0..features.len()).rev() {
        out.check()?;
        let suffix = (i + 1).to_string();
        numbering_bytes = numbering_bytes
            .checked_add(root_number.len() + 1 + suffix.len())
            .ok_or_else(|| failure("Product Docs chapter exceeds the renderer limit"))?;
        if numbering_bytes > limit {
            return Err(failure("Product Docs chapter exceeds the renderer limit"));
        }
        pending.push((features.item(i)?, None, format!("{root_number}.{suffix}")));
    }
    while let Some(((capability, children), parent, numbering)) = pending.pop() {
        out.check()?;
        if nodes.len() >= 100_000 {
            return Err(failure("Product Docs chapter exceeds the source row limit"));
        }
        let id = capability.string("id")?;
        let index = nodes.len();
        if node_ids.insert(id, index).is_some() {
            return Err(failure("Product Docs chapter has duplicate IDs"));
        }
        nodes.push(Node {
            capability,
            parent,
            children: Vec::new(),
            numbering: numbering.clone(),
            metrics: Metrics::default(),
        });
        match parent {
            Some(parent) => nodes[parent].children.push(index),
            None => root_nodes.push(index),
        }
        if nodes
            .len()
            .saturating_add(pending.len())
            .saturating_add(children.len())
            > 100_000
        {
            return Err(failure("Product Docs chapter exceeds the source row limit"));
        }
        for i in (0..children.len()).rev() {
            out.check()?;
            let suffix = (i + 1).to_string();
            let size = numbering
                .len()
                .checked_add(1 + suffix.len())
                .ok_or_else(|| failure("Product Docs chapter exceeds the renderer limit"))?;
            numbering_bytes = numbering_bytes
                .checked_add(size)
                .ok_or_else(|| failure("Product Docs chapter exceeds the renderer limit"))?;
            if numbering_bytes > limit {
                return Err(failure("Product Docs chapter exceeds the renderer limit"));
            }
            pending.push((
                children.item(i)?,
                Some(index),
                format!("{numbering}.{suffix}"),
            ));
        }
    }
    let mut by_cap: Groups = HashMap::new();
    let mut direct = Vec::new();
    let mut area_metrics = Metrics::default();
    for i in 0..work_count {
        out.check()?;
        let (cap, item_area, status) = if let Some(native) = native_work {
            native_chapter_fields(native, i)?
        } else {
            let item: Object = all_work
                .as_ref()
                .ok_or_else(|| failure("Product Docs work is unavailable"))?
                .get(i)?;
            (
                item.get::<_, Option<String>>("capability_id")?,
                item.get::<_, Option<String>>("product_area_id")?,
                item.get::<_, String>("status")?,
            )
        };
        let node = cap
            .as_ref()
            .filter(|id| !id.is_empty())
            .and_then(|id| node_ids.get(id))
            .copied();
        if item_area.as_deref() == Some(area_id.as_str()) || node.is_some() {
            area_metrics.add_status(&status);
        }
        if item_area.as_deref() == Some(area_id.as_str())
            && cap.as_deref().is_none_or(str::is_empty)
        {
            direct.push(i);
        }
        if let Some(index) = node {
            nodes[index].metrics.add_status(&status);
        }
        if let Some(cap) = cap {
            by_cap.entry(cap).or_default().push(i);
        }
    }
    for i in (0..nodes.len()).rev() {
        out.check()?;
        if let Some(parent) = nodes[i].parent {
            let m = nodes[i].metrics;
            nodes[parent].metrics.add(m);
        }
    }
    let mut refs_by_scope: RefGroups = HashMap::new();
    for i in 0..reference_count {
        out.check()?;
        let (scope, id) = if let Some((items, selected)) = native_refs {
            let index = *selected.get(i).ok_or_else(|| {
                failure("Product Docs references do not match the source snapshot")
            })?;
            let item = items.get(index).ok_or_else(|| {
                failure("Product Docs references do not match the source snapshot")
            })?;
            (item.scope_type.clone(), item.scope_id.clone())
        } else {
            let item: Object = references
                .as_ref()
                .ok_or_else(|| failure("Product Docs references are unavailable"))?
                .get(i)?;
            (
                item.get::<_, String>("scope_type")?,
                item.get::<_, String>("scope_id")?,
            )
        };
        refs_by_scope.entry((scope, id)).or_default().push(i);
    }
    let direct_roots = prepare_scoped_work_optional(
        context.as_ref(),
        all_work.as_ref(),
        Some(&direct),
        native_work,
        collator,
        limit,
        deadline,
    )?;
    out.raw(
        r####"
    <section class="chapter" id=""####,
    )?;
    out.raw("product-area-")?;
    out.escape(&area_id)?;
    out.raw(
        r####"">
      <details open>
        <summary>
          <div class="chapter-header">
            <div>
              <div class="chapter-kicker">"####,
    )?;
    out.escape(kind_label(&kind))?;
    out.raw(r####" "####)?;
    out.number(chapter_number)?;
    out.raw(
        r####"</div>
              <h3>"####,
    )?;
    out.escape(&area.string("name")?)?;
    out.raw(
        r####"</h3>
              <p>"####,
    )?;
    out.paragraph(&first_nonempty(
        &[area.string("description")?, area.string("purpose")?],
        "Document this product area so the product architecture remains readable.",
    ))?;
    out.raw(
        r####"</p>
            </div>
            <div class="count-row">
              <span class="count-pill">"####,
    )?;
    out.number(features.len() as u64)?;
    out.raw(r####" "####)?;
    out.raw(if features.len() == 1 {
        "child node"
    } else {
        "child nodes"
    })?;
    out.raw(
        r####"</span>
              "####,
    )?;
    out.metrics(area_metrics)?;
    out.raw(
        r####"
            </div>
          </div>
        </summary>
        <div class="chapter-body">
          <div class="info-grid">
            "####,
    )?;
    out.note("Purpose", &area.string("purpose")?)?;
    out.raw(
        r####"
            "####,
    )?;
    out.note("Explanation", &area.string("explanation")?)?;
    out.raw(
        r####"
            "####,
    )?;
    out.note("Examples", &area.string("examples")?)?;
    out.raw(
        r####"
            "####,
    )?;
    out.note(
        "Implementation Notes",
        &area.string("implementation_notes")?,
    )?;
    out.raw(
        r####"
            "####,
    )?;
    out.note("Test Guidance", &area.string("test_guidance")?)?;
    out.raw(
        r####"
          </div>
          "####,
    )?;
    out.refs(scoped_references_optional(
        context.as_ref(),
        references.as_ref(),
        &refs_by_scope,
        "product_area",
        &area_id,
        native_refs,
    )?)?;
    out.raw(
        r####"
          "####,
    )?;

    if !direct_roots.is_empty() {
        out.raw(
            r####"
            <div class="section-header" style="margin-bottom: 12px;">
              <div class="eyebrow">Direct Work</div>
              <h3 style="font-size: 20px;">Chapter Delivery</h3>
            </div>
            "####,
        )?;
        match direct_roots {
            ScopedWork::Native(items, forest) => out.work_native_forest(items, forest)?,
            ScopedWork::Value(roots) => out.work(roots)?,
        }
        out.raw(
            r####"
          "####,
        )?;
    }
    out.raw(
        r####"
          "####,
    )?;

    if features.is_empty() {
        out.raw("<p class=\"muted-line\">No capabilities defined for this product area yet.</p>")?;
    } else {
        let mut stack = vec![Frame {
            children: root_nodes,
            next: 0,
        }];
        while let Some(frame) = stack.last_mut() {
            out.check()?;
            if frame.next == frame.children.len() {
                let root = stack.len() == 1;
                stack.pop();
                if !root {
                    out.raw(
                        r####"
        </div>
      </details>
    </section>
  "####,
                    )?;
                }
                continue;
            }
            let node_index = frame.children[frame.next];
            frame.next += 1;
            let node = &nodes[node_index];
            let capability = node.capability.clone();
            let numbering = node.numbering.clone();
            let metrics = node.metrics;
            let id = capability.string("id")?;
            let kind = capability.optional("node_kind")?;
            let kind = kind.unwrap_or_default();
            let cap_roots = prepare_scoped_work_optional(
                context.as_ref(),
                all_work.as_ref(),
                by_cap.get(&id),
                native_work,
                collator,
                limit,
                deadline,
            )?;
            out.raw(
                r####"
    <section class="capability" id=""####,
            )?;
            out.raw("capability-")?;
            out.escape(&id)?;
            out.raw(
                r####"">
      <details>
        <summary>
          <div class="capability-header">
            <div>
              <div class="chapter-kicker">"####,
            )?;
            out.raw(kind_label(&kind))?;
            out.raw(r####" "####)?;
            out.escape(&numbering)?;
            out.raw(
                r####"</div>
              <h4 class="capability-title">"####,
            )?;
            out.escape(&capability.string("name")?)?;
            out.raw(
                r####"</h4>
              <p>"####,
            )?;
            out.paragraph(&first_nonempty(
                &[capability.string("description")?],
                &format!(
                    "Document what this {} is responsible for.",
                    kind_label(&kind).to_ascii_lowercase()
                ),
            ))?;
            out.raw(
                r####"</p>
            </div>
            <div class="count-row">
              <span class="meta-pill">"####,
            )?;
            out.escape(&capability.string("status")?.replace('_', " "))?;
            out.raw(
                r####"</span>
              <span class="meta-pill">"####,
            )?;
            out.escape(&capability.string("priority")?)?;
            out.raw(
                r####" priority</span>
              <span class="meta-pill">"####,
            )?;
            out.escape(&capability.string("risk")?)?;
            out.raw(
                r####" risk</span>
              "####,
            )?;
            out.metrics(metrics)?;
            out.raw(
                r####"
            </div>
          </div>
        </summary>
        <div class="capability-body">
          <div class="info-grid">
            "####,
            )?;
            out.note(
                "Acceptance Criteria",
                &capability.string("acceptance_criteria")?,
            )?;
            out.raw(
                r####"
            "####,
            )?;
            out.note("Explanation", &capability.string("explanation")?)?;
            out.raw(
                r####"
            "####,
            )?;
            out.note("Examples", &capability.string("examples")?)?;
            out.raw(
                r####"
            "####,
            )?;
            out.note("Technical Notes", &capability.string("technical_notes")?)?;
            out.raw(
                r####"
            "####,
            )?;
            out.note(
                "Implementation Notes",
                &capability.string("implementation_notes")?,
            )?;
            out.raw(
                r####"
            "####,
            )?;
            out.note("Test Guidance", &capability.string("test_guidance")?)?;
            out.raw(
                r####"
          </div>
          "####,
            )?;
            out.refs(scoped_references_optional(
                context.as_ref(),
                references.as_ref(),
                &refs_by_scope,
                if kind == "feature" {
                    "feature"
                } else {
                    "capability"
                },
                &id,
                native_refs,
            )?)?;
            out.raw(
                r####"

          "####,
            )?;

            if !cap_roots.is_empty() {
                out.raw(
                    r####"
            <div class="section-header" style="margin: 18px 0 12px;">
              <div class="eyebrow">Delivery</div>
              <h3 style="font-size: 20px;">Stories</h3>
            </div>
            "####,
                )?;
                match cap_roots {
                    ScopedWork::Native(items, forest) => out.work_native_forest(items, forest)?,
                    ScopedWork::Value(roots) => out.work(roots)?,
                }
                out.raw(
                    r####"
          "####,
                )?;
            } else {
                out.raw("<p class=\"muted-line\" style=\"margin-top: 16px;\">No stories attached to this ")?;
                out.raw(&kind_label(&kind).to_ascii_lowercase())?;
                out.raw(" yet.</p>")?;
            }
            out.raw(
                r####"

          "####,
            )?;

            stack.push(Frame {
                children: node.children.clone(),
                next: 0,
            });
        }
    }
    out.raw(
        r####"
        </div>
      </details>
    </section>
  "####,
    )?;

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
    fn typed_docs_chapter_matches_value_path_without_runtime_input() {
        let mut fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        for item in fixture["work_items"].as_array_mut().unwrap() {
            if item["work_item_type"] == "feature" {
                item["work_item_type"] = "story".into();
            }
        }
        let area: crate::domain::product::ProductAreaTree =
            serde_json::from_value(fixture["tree"]["product_areas"][0].clone()).unwrap();
        let work: Vec<crate::domain::work_item::WorkItem> =
            serde_json::from_value(fixture["work_items"].clone()).unwrap();
        let refs: Vec<crate::domain::product::ProductReference> =
            serde_json::from_value(fixture["references"].clone()).unwrap();
        let work_order: Vec<_> = (0..work.len()).collect();
        let ref_order: Vec<_> = (0..refs.len()).collect();
        let input = serde_json::json!({"area": area, "number": 3, "work": work, "refs": refs});
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        let locale: Locale = "en-US".parse().unwrap();
        let collator = Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
        context.with(|ctx| {
            let object = ctx
                .json_parse(input.to_string())
                .unwrap()
                .into_object()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            let expected = render(object.clone(), &collator, 8 * 1024 * 1024, deadline).unwrap();
            let native = NativeChapter {
                area: &area,
                number: 3,
            };
            let actual = render_with_area(
                None,
                &collator,
                8 * 1024 * 1024,
                deadline,
                Some((&work, &work_order)),
                Some((&refs, &ref_order)),
                Some(&native),
            )
            .unwrap();
            assert_eq!(actual, expected);
            for (native_work, native_refs) in [
                (Some((&work[..], &work_order[..])), None),
                (None, Some((&refs[..], &ref_order[..]))),
                (None, None),
            ] {
                let mixed = render_with_area(
                    Some(object.clone()),
                    &collator,
                    8 * 1024 * 1024,
                    deadline,
                    native_work,
                    native_refs,
                    Some(&native),
                )
                .unwrap();
                assert_eq!(mixed, expected);
            }
            assert!(render_with_area(
                None,
                &collator,
                8 * 1024 * 1024,
                deadline,
                None,
                Some((&refs, &ref_order)),
                Some(&native)
            )
            .is_err());
            assert!(render_with_area(
                None,
                &collator,
                8 * 1024 * 1024,
                Instant::now(),
                Some((&work, &work_order)),
                Some((&refs, &ref_order)),
                Some(&native)
            )
            .is_err());
        });
    }

    #[test]
    fn typed_docs_references_match_value_render_and_enforce_bounds() {
        let source: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        let mut refs: Vec<crate::domain::product::ProductReference> =
            serde_json::from_value(source["references"].clone()).unwrap();
        assert!(refs.len() >= 2);
        refs[0].uri = "javascript:alert(1)".into();
        refs[0].title = "Unsafe & <😀>".into();
        refs[1].uri = "https://example.test/path".into();
        refs[1].content = "Unicode & <detail>".into();
        let selected = vec![1_usize, 0];
        let ordered = selected
            .iter()
            .map(|&index| refs[index].clone())
            .collect::<Vec<_>>();
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let values = ctx
                .json_parse(serde_json::to_string(&ordered).unwrap())
                .unwrap()
                .into_array()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            let expected = render_refs(values, 1024 * 1024, deadline).unwrap();
            let actual =
                render_refs_native(&refs, selected.clone(), 1024 * 1024, deadline).unwrap();
            assert_eq!(actual, expected);
            assert!(!actual.contains("href=\"javascript:"));
            assert_eq!(
                render_refs_native(&refs, selected.clone(), actual.len(), deadline).unwrap(),
                expected
            );
            assert!(
                render_refs_native(&refs, selected.clone(), actual.len() - 1, deadline).is_err()
            );
            assert!(render_refs_native(&refs, vec![refs.len()], 1024 * 1024, deadline).is_err());
            assert!(render_refs_native(&refs, selected, 1024 * 1024, Instant::now()).is_err());
        });
    }

    #[test]
    fn typed_docs_work_matches_value_forest_and_enforces_bounds() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        let mut row = fixture["work_items"][0].clone();
        row["work_item_type"] = "story".into();
        let base: crate::domain::work_item::WorkItem = serde_json::from_value(row).unwrap();
        let mut items = Vec::new();
        for i in 0..4 {
            let mut item = base.clone();
            item.id = format!("docs-{}<&", i);
            item.title = format!("😀 & <{}>", i);
            item.description = if i == 2 {
                "".into()
            } else {
                "Text & \u{0}".into()
            };
            item.problem_statement = "Fallback & detail".into();
            item.parent_work_item_id = if i == 1 || i == 2 {
                Some("docs-0<&".into())
            } else {
                None
            };
            item.sort_order = 3 - i;
            items.push(item);
        }
        let order = [2, 0, 3, 1];
        let selected = vec![0, 1, 3];
        let sorted = order.iter().map(|&i| items[i].clone()).collect::<Vec<_>>();
        let locale: Locale = "en-US".parse().unwrap();
        let collator = Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let values = ctx
                .json_parse(serde_json::to_string(&sorted).unwrap())
                .unwrap()
                .into_array()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            let roots = super::super::product_book_chapter::work_roots(
                &ctx,
                &values,
                Some(&selected),
                &collator,
                1024 * 1024,
                deadline,
            )
            .unwrap();
            let expected = render_work(roots, 1024 * 1024, deadline).unwrap();
            let actual = render_work_native(
                (&items, &order),
                &selected,
                &collator,
                1024 * 1024,
                deadline,
            )
            .unwrap();
            assert_eq!(actual, expected);
            assert_eq!(
                render_work_native(
                    (&items, &order),
                    &selected,
                    &collator,
                    actual.len(),
                    deadline
                )
                .unwrap(),
                expected
            );
            assert!(render_work_native(
                (&items, &order),
                &selected,
                &collator,
                actual.len() - 1,
                deadline
            )
            .is_err());
            assert!(render_work_native(
                (&items, &order),
                &selected,
                &collator,
                1024 * 1024,
                Instant::now()
            )
            .is_err());
            assert!(render_work_native(
                (&items, &order),
                &[order.len()],
                &collator,
                1024 * 1024,
                deadline
            )
            .is_err());
        });
    }

    #[test]
    fn deep_docs_chapter_traversal_is_iterative() {
        let locale: Locale = "en-US".parse().unwrap();
        let collator = Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let input: Object = ctx.eval(r#"(() => {
                let children=[];
                for(let i=999;i>=0;i--) {
                    const capability={id:`c${i}`,node_kind:'capability',name:`Chapter ${i}`,description:'',status:'draft',priority:'low',risk:'low',acceptance_criteria:'',explanation:'',examples:'',technical_notes:'',implementation_notes:'',test_guidance:''};
                    children=[{capability,children}];
                }
                const product_area={id:'area',node_kind:'product_area',name:'Area',description:'',purpose:'',explanation:'',examples:'',implementation_notes:'',test_guidance:''};
                return {area:{product_area,features:children},number:1,work:[],refs:[]};
            })()"#).unwrap();
            assert!(render(input.clone(), &collator, 1000, Instant::now()+Duration::from_secs(10)).is_err());
            let html=render(input, &collator, 32*1024*1024, Instant::now()+Duration::from_secs(10)).unwrap();
            assert_eq!(html.matches("<section class=\"capability\"").count(),1000);
            assert!(html.contains("Chapter 999"));
        });
    }

    #[test]
    fn docs_chapters_match_desktop_source() {
        let docs =
            include_str!("../../../src/features/products/lib/productOverviewRenderHelpers.ts");
        let core = &docs[docs.find("export function collectCapabilityIds").unwrap()
            ..docs.find("export function renderMetricHtml").unwrap()];
        let pills = &docs[docs
            .find("export function renderMetricSummaryPills")
            .unwrap()
            ..docs.find("export function renderLegendRow").unwrap()];
        let text = &docs[docs.find("export function summarizeText").unwrap()..];
        let model = include_str!("../../../src/features/products/lib/productOverviewModel.ts");
        let sort = &model[model.find("export function sortWorkItems").unwrap()
            ..model.find("export function countCapabilities").unwrap()];
        let hook_start = sort.find("  const native =").unwrap();
        let hook_end = sort.find("  if (workItems.length === 0)").unwrap();
        let sort = format!("{}{}", &sort[..hook_start], &sort[hook_end..]);
        let metrics = &model[model.find("export function buildWorkItemMetrics").unwrap()
            ..model
                .find("export function buildProductOverviewToc")
                .unwrap()];
        let model = format!("{sort}\n{metrics}")
            .replace("new Map<string, WorkItem[]>()", "new Map()")
            .replace(": WorkItem[\"status\"]", "")
            .replace(": WorkItemPresentation", "")
            .replace(": WorkItemMetrics", "")
            .replace(": WorkItemNode[]", "")
            .replace(": WorkItemNode", "")
            .replace(": WorkItem[]", "")
            .replace(": WorkItem", "")
            .replace(": ProductArea", "")
            .replace(": Capability", "");
        let refs = include_str!("../../../src/features/products/lib/bookExportReferences.ts");
        let refs = &refs[refs.find("export function renderReferenceUri").unwrap()
            ..refs
                .find("export function renderBookReferencesHtml")
                .unwrap()];
        let refs = refs.replace("escapeHtml(uri)", "bookEscapeHtml(uri)");
        let rich = include_str!("../../../src/features/products/lib/bookExportTextRendering.ts");
        let rich = &rich[rich.find("export function escapeHtml").unwrap()..];
        let rich = rich.replace("escapeHtml(", "bookEscapeHtml(");
        let labels = include_str!("../../../src/features/products/lib/productReferences.ts");
        let labels = &labels[labels
            .find("export function getReferenceKindLabel")
            .unwrap()..];
        let helpers = r#"
          function getHierarchyNodeKindLabel(k){return ({product_area:'Product Area',capability:'Capability',feature:'Feature'})[k] || 'Node';}
          function getProductAreaReferenceScope(id){return {scopeType:'product_area',scopeId:id};}
          function getCapabilityReferenceScope(c){return {scopeType:c.node_kind==='feature'?'feature':'capability',scopeId:c.id};}
          function filterReferencesForScope(refs,scope){return refs.filter(r=>r.scope_type===scope.scopeType && r.scope_id===scope.scopeId);}
        "#;
        let js = format!("{core}\n{pills}\n{text}\n{model}\n{refs}\n{rich}\n{labels}\n{helpers}")
            .lines()
            .filter(|line| {
                !line.contains("__aruvi_product_docs_chapter")
                    && !line.contains("__aruvi_product_book_reference_uri")
                    && !line.trim().starts_with("if (native)")
            })
            .collect::<Vec<_>>()
            .join("\n")
            .replace("export function", "function")
            .replace("new Set<string>()", "new Set()")
            .replace(": ProductReference[\"reference_kind\"]", "")
            .replace(": ProductReference[]", "")
            .replace(": ProductAreaTree", "")
            .replace(": CapabilityTree[]", "")
            .replace(": CapabilityTree", "")
            .replace(": WorkItemMetrics", "")
            .replace(": WorkItemNode[]", "")
            .replace(": WorkItemNode", "")
            .replace(": WorkItem[]", "")
            .replace(": BookExportRenderMode", "")
            .replace(": Set<string>", "")
            .replace(": number", "")
            .replace(": string[]", "")
            .replace(": string", "");
        for language in ["en-US", "sv-SE", "tr-TR"] {
            let locale: Locale = language.parse().unwrap();
            let collator =
                Collator::try_new(locale.clone().into(), CollatorOptions::default()).unwrap();
            let oracle_collator =
                Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
            let runtime = rquickjs::Runtime::new().unwrap();
            let context = rquickjs::Context::full(&runtime).unwrap();
            context.with(|ctx|{
                let compare=rquickjs::Function::new(ctx.clone(),move |left:String,right:String|->i32{match oracle_collator.compare(&left,&right){std::cmp::Ordering::Less=>-1,std::cmp::Ordering::Equal=>0,std::cmp::Ordering::Greater=>1}}).unwrap();
                ctx.globals().set("compare",compare).unwrap();ctx.eval::<(),_>("String.prototype.localeCompare=function(other){return compare(String(this),String(other));};").unwrap();
                if let Err(error)=ctx.eval::<(),_>(js.as_str()){use rquickjs::CatchResultExt;panic!("oracle source: {:?}",Err::<(),_>(error).catch(&ctx));}
                let oracle:rquickjs::Function=ctx.globals().get("renderProductAreaHtml").unwrap();
                let names=["","Zebra","apple","Ångström","İstanbul","<x>&","  \u{feff}  ","text `x&y`","\u{0} control"];
                let statuses=["done","in_progress","in_planning","blocked","failed","draft","cancelled"];
                let uris=["","https://example.org/a","javascript:alert(1)","docs/a","x\u{0}y"];
                let mut state=0x96543210_u64;
                for case in 0..300 {
                    let mut nodes=Vec::new();
                    for i in 0..case%4 {
                        let make_cap=|id:String,kind:&str|serde_json::json!({"id":id,"node_kind":kind,"name":names[(case+i)%names.len()],"description":names[(case+i+1)%names.len()],"status":statuses[(case+i)%7],"priority":"high","risk":"medium","acceptance_criteria":names[(case+i+2)%names.len()],"explanation":"","examples":"Example <&>","technical_notes":"","implementation_notes":"  \u{feff}  ","test_guidance":"Line 1\nLine 2"});
                        let children=if i%2==0 {vec![serde_json::json!({"capability":make_cap(format!("feature-{i}"),"feature"),"children":[]})]} else {vec![]};
                        nodes.push(serde_json::json!({"capability":make_cap(if i==0 && case%37==0 {String::new()} else {format!("cap-{i}")},"capability"),"children":children}));
                    }
                    let area=serde_json::json!({"product_area":{"id":"area","node_kind":if case%5==0 {"unknown"} else {"product_area"},"name":names[case%names.len()],"description":names[(case+1)%names.len()],"purpose":names[(case+2)%names.len()],"explanation":"","examples":"Example <&>","implementation_notes":"  \u{feff}  ","test_guidance":"Line 1\nLine 2"},"features":nodes});
                    let mut work=Vec::new();
                    for i in 0..case%20 {
                        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
                        let cap=match (state>>32)%5 {0=>None,1=>Some("cap-0"),2=>Some("feature-0"),3=>Some(""),_=>Some("unrelated")};
                        let parent=if i>0 && state.is_multiple_of(3) {Some(format!("work-{}",(state as usize)%i))} else {None};
                        work.push(serde_json::json!({"id":format!("work-{i}"),"product_area_id":if state.is_multiple_of(5) {"other"} else {"area"},"capability_id":cap,"parent_work_item_id":parent,"sort_order":((state>>24)%5) as i32-2,"created_at":"2024-01-01","title":names[(state as usize)%names.len()],"description":names[((state>>16) as usize)%names.len()],"problem_statement":"fallback","acceptance_criteria":"","status":statuses[((state>>8) as usize)%7],"work_item_type":"story","priority":"medium","complexity":"medium"}));
                    }
                    if case%11==0 && !work.is_empty() { work[0]["description"]=serde_json::json!(format!("{}😀x","a".repeat(218))); }
                    let refs=(0..case%7).map(|i|serde_json::json!({"scope_type":(["product_area","capability","feature","product"][i%4]),"scope_id":(["area","cap-0","feature-0","other"][i%4]),"reference_kind":"external_doc","title":names[(case+i)%names.len()],"content":names[(case+i+1)%names.len()],"uri":uris[(case+i)%uris.len()]})).collect::<Vec<_>>();
                    let number=(case%17+1) as u64;let input=serde_json::json!({"area":area,"number":number,"work":work,"refs":refs});
                    let object=ctx.json_parse(input.to_string()).unwrap().into_object().unwrap();
                    let wanted:String=oracle.call((object.get::<_,Object>("area").unwrap(),number,object.get::<_,Array>("work").unwrap(),object.get::<_,Array>("refs").unwrap())).unwrap();
                    let found=render(object.clone(),&collator,1024*1024,Instant::now()+Duration::from_secs(3)).unwrap();
                    assert_eq!(found,wanted,"{language} case {case}");
                    assert!(render(object.clone(),&collator,10,Instant::now()+Duration::from_secs(3)).is_err());
                    assert!(render(object,&collator,1024*1024,Instant::now()).is_err());
                }
            });
        }
    }
}
