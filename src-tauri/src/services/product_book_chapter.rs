//! Native rendering of Product Book product-area and capability chapters.
use icu_collator::CollatorBorrowed;
use rquickjs::{Array, Ctx, Object};
use std::collections::HashMap;
use std::time::Instant;

fn failure(message: &'static str) -> rquickjs::Error {
    rquickjs::Error::new_from_js_message("Product Book chapter", "HTML", message)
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
        let html = super::product_book_rich_text::render(
            value,
            self.limit.saturating_sub(self.output.len()),
            self.deadline,
        )
        .map_err(failure)?;
        self.raw(&html)
    }
    fn note(&mut self, label: &str, value: &str) -> rquickjs::Result<()> {
        self.check()?;
        if value
            .trim_matches(super::product_book_rich_text::js_space)
            .is_empty()
        {
            return Ok(());
        }
        self.raw("\n    <div class=\"note-block\">\n      <div class=\"note-label\">")?;
        self.escape(label)?;
        self.raw("</div>\n      <div class=\"note-copy\">")?;
        self.rich(value)?;
        self.raw("</div>\n    </div>\n  ")
    }
    fn refs(&mut self, refs: ScopedReferences<'_, '_>, mode: &str) -> rquickjs::Result<()> {
        let remaining = self.limit.saturating_sub(self.output.len());
        let html = match refs {
            ScopedReferences::Native(items, indices) => {
                super::product_book_references::render_native(
                    items,
                    &indices,
                    mode,
                    remaining,
                    self.deadline,
                )?
            }
            ScopedReferences::Value(refs) => {
                super::product_book_references::render(refs, mode, remaining, self.deadline)?
            }
        };
        self.raw(&html)
    }
    fn work(&mut self, roots: ScopedWork<'_, '_>) -> rquickjs::Result<()> {
        let remaining = self.limit.saturating_sub(self.output.len());
        let html = match roots {
            ScopedWork::Native(items, forest) => {
                super::product_book_work_items::render_native_forest(
                    items,
                    forest,
                    remaining,
                    self.deadline,
                )?
            }
            ScopedWork::Value(roots) => {
                super::product_book_work_items::render(roots, false, remaining, self.deadline)?
            }
        };
        self.raw(&html)
    }
}
pub(super) fn kind_label(kind: &str) -> &'static str {
    match kind {
        "product_area" => "Product Area",
        "capability" => "Capability",
        "feature" => "Feature",
        _ => "Node",
    }
}
pub(super) fn first_nonempty(values: &[String], fallback: &str) -> String {
    values
        .iter()
        .find(|value| !value.is_empty())
        .map_or_else(|| fallback.to_string(), Clone::clone)
}
pub(super) type Groups = HashMap<String, Vec<usize>>;
pub(super) type RefGroups = HashMap<(String, String), Vec<usize>>;
pub(super) fn selected<'js>(
    context: &Ctx<'js>,
    values: &Array<'js>,
    indices: Option<&Vec<usize>>,
) -> rquickjs::Result<Array<'js>> {
    let result = Array::new(context.clone())?;
    if let Some(indices) = indices {
        for (i, &index) in indices.iter().enumerate() {
            result.set(i, values.get::<Object>(index)?)?;
        }
    }
    Ok(result)
}
pub(super) fn scope_refs<'js>(
    context: &Ctx<'js>,
    values: &Array<'js>,
    groups: &RefGroups,
    scope: &str,
    id: &str,
) -> rquickjs::Result<Array<'js>> {
    selected(
        context,
        values,
        groups.get(&(scope.to_owned(), id.to_owned())),
    )
}
pub(super) type NativeReferences<'a> =
    (&'a [crate::domain::product::ProductReference], &'a [usize]);
pub(super) enum ScopedReferences<'js, 'a> {
    Native(&'a [crate::domain::product::ProductReference], Vec<usize>),
    Value(Array<'js>),
}
pub(super) fn scoped_references<'js, 'a>(
    context: &Ctx<'js>,
    values: &Array<'js>,
    groups: &RefGroups,
    scope: &str,
    id: &str,
    native: Option<NativeReferences<'a>>,
) -> rquickjs::Result<ScopedReferences<'js, 'a>> {
    scoped_references_optional(Some(context), Some(values), groups, scope, id, native)
}

fn scoped_references_optional<'js, 'a>(
    context: Option<&Ctx<'js>>,
    values: Option<&Array<'js>>,
    groups: &RefGroups,
    scope: &str,
    id: &str,
    native: Option<NativeReferences<'a>>,
) -> rquickjs::Result<ScopedReferences<'js, 'a>> {
    if let Some((items, selected)) = native {
        let mut indices = Vec::new();
        if let Some(group) = groups.get(&(scope.to_owned(), id.to_owned())) {
            for &position in group {
                indices.push(*selected.get(position).ok_or_else(|| {
                    failure("Product Book references do not match the source snapshot")
                })?);
            }
        }
        Ok(ScopedReferences::Native(items, indices))
    } else {
        Ok(ScopedReferences::Value(scope_refs(
            context.ok_or_else(|| failure("Product Book context is unavailable"))?,
            values.ok_or_else(|| failure("Product Book references are unavailable"))?,
            groups,
            scope,
            id,
        )?))
    }
}

pub(super) fn work_roots<'js>(
    context: &Ctx<'js>,
    values: &Array<'js>,
    indices: Option<&Vec<usize>>,
    collator: &CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<Array<'js>> {
    let items = selected(context, values, indices)?;
    let plan = super::product_book_work_tree::plan(items.clone(), collator, limit, deadline)?;
    work_roots_from_plan(context, &items, &plan, deadline)
}

pub(super) type NativeWork<'a> = (&'a [crate::domain::work_item::WorkItem], &'a [usize]);

pub(super) enum ScopedWork<'js, 'a> {
    Native(
        &'a [crate::domain::work_item::WorkItem],
        super::product_book_work_items::NativeForest,
    ),
    Value(Array<'js>),
}
impl ScopedWork<'_, '_> {
    pub(super) fn len(&self) -> usize {
        match self {
            Self::Native(_, forest) => forest.roots.len(),
            Self::Value(roots) => roots.len(),
        }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub(super) fn prepare_scoped_work<'js, 'a>(
    context: &Ctx<'js>,
    values: &Array<'js>,
    indices: Option<&Vec<usize>>,
    native_work: Option<NativeWork<'a>>,
    collator: &CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<ScopedWork<'js, 'a>> {
    prepare_scoped_work_optional(
        Some(context),
        Some(values),
        indices,
        native_work,
        collator,
        limit,
        deadline,
    )
}

pub(super) fn prepare_scoped_work_optional<'js, 'a>(
    context: Option<&Ctx<'js>>,
    values: Option<&Array<'js>>,
    indices: Option<&Vec<usize>>,
    native_work: Option<NativeWork<'a>>,
    collator: &CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<ScopedWork<'js, 'a>> {
    if let Some((items, order)) = native_work {
        let indices = indices.map(Vec::as_slice).unwrap_or(&[]);
        let forest = super::product_book_work_items::native_forest(
            items, order, indices, collator, limit, deadline,
        )?;
        Ok(ScopedWork::Native(items, forest))
    } else {
        Ok(ScopedWork::Value(work_roots(
            context.ok_or_else(|| failure("Product Book context is unavailable"))?,
            values.ok_or_else(|| failure("Product Book work is unavailable"))?,
            indices,
            collator,
            limit,
            deadline,
        )?))
    }
}

pub(super) fn native_chapter_fields(
    (items, order): NativeWork<'_>,
    index: usize,
) -> rquickjs::Result<(Option<String>, Option<String>, String)> {
    let original = *order
        .get(index)
        .ok_or_else(|| failure("Product Book work tree does not match the source snapshot"))?;
    let item = items
        .get(original)
        .ok_or_else(|| failure("Product Book work tree does not match the source snapshot"))?;
    Ok((
        item.capability_id.clone(),
        item.product_area_id.clone(),
        item.status.to_string(),
    ))
}

fn work_roots_from_plan<'js>(
    context: &Ctx<'js>,
    items: &Array<'js>,
    plan: &[(usize, Option<usize>)],
    deadline: Instant,
) -> rquickjs::Result<Array<'js>> {
    let mut nodes = Vec::with_capacity(plan.len());
    let mut children = Vec::with_capacity(plan.len());
    for (item_index, _) in plan {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        let node = Object::new(context.clone())?;
        let child = Array::new(context.clone())?;
        node.set("workItem", items.get::<Object>(*item_index)?)?;
        node.set("children", child.clone())?;
        nodes.push(node);
        children.push(child);
    }
    let roots = Array::new(context.clone())?;
    for (i, (_, parent)) in plan.iter().enumerate() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        match parent {
            Some(parent) => children[*parent].set(children[*parent].len(), nodes[i].clone())?,
            None => roots.set(roots.len(), nodes[i].clone())?,
        }
    }
    Ok(roots)
}
pub(super) enum ProductFields<'js, 'a> {
    Value(Object<'js>),
    Native(&'a crate::domain::product::Product),
}
pub(super) enum ProductList<'js, 'a> {
    Value(Array<'js>),
    Native(&'a [String]),
}
impl ProductList<'_, '_> {
    pub(super) fn len(&self) -> usize {
        match self {
            Self::Value(values) => values.len(),
            Self::Native(values) => values.len(),
        }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub(super) fn get(&self, index: usize) -> rquickjs::Result<String> {
        match self {
            Self::Value(values) => values.get(index),
            Self::Native(values) => values
                .get(index)
                .cloned()
                .ok_or_else(|| failure("Product Book product list is invalid")),
        }
    }
}
impl<'js, 'a> ProductFields<'js, 'a> {
    pub(super) fn from_input(
        input: &Object<'js>,
        native: Option<&'a crate::domain::product::Product>,
    ) -> rquickjs::Result<Self> {
        match native {
            Some(product) => Ok(Self::Native(product)),
            None => Ok(Self::Value(input.get("product")?)),
        }
    }
    pub(super) fn optional(&self, key: &str) -> rquickjs::Result<Option<String>> {
        match self {
            Self::Value(product) => product.get(key),
            Self::Native(product) => Ok(Some(match key {
                "id" => product.id.clone(),
                "name" => product.name.clone(),
                "description" => product.description.clone(),
                "vision" => product.vision.clone(),
                "status" => product.status.to_string(),
                _ => return Err(failure("Unknown typed product field")),
            })),
        }
    }
    pub(super) fn string(&self, key: &str) -> rquickjs::Result<String> {
        self.optional(key)?
            .ok_or_else(|| failure("Product Book product field is missing"))
    }
    pub(super) fn list(&self, key: &str) -> rquickjs::Result<ProductList<'js, 'a>> {
        match self {
            Self::Value(product) => Ok(ProductList::Value(product.get(key)?)),
            Self::Native(product) => Ok(ProductList::Native(match key {
                "goals" => &product.goals,
                "tags" => &product.tags,
                _ => return Err(failure("Unknown typed product list")),
            })),
        }
    }
}

#[derive(Clone)]
pub(super) enum Fields<'js, 'a> {
    Value(Object<'js>),
    Area(&'a crate::domain::product::ProductArea),
    Capability(&'a crate::domain::product::Capability),
}
impl Fields<'_, '_> {
    pub(super) fn optional(&self, key: &str) -> rquickjs::Result<Option<String>> {
        match self {
            Self::Value(value) => value.get(key),
            Self::Area(value) => Ok(Some(match key {
                "id" => value.id.clone(),
                "node_kind" => value.node_kind.to_string(),
                "name" => value.name.clone(),
                "description" => value.description.clone(),
                "purpose" => value.purpose.clone(),
                "explanation" => value.explanation.clone(),
                "examples" => value.examples.clone(),
                "implementation_notes" => value.implementation_notes.clone(),
                "test_guidance" => value.test_guidance.clone(),
                _ => return Err(failure("Unknown typed product area field")),
            })),
            Self::Capability(value) => Ok(Some(match key {
                "id" => value.id.clone(),
                "node_kind" => value.node_kind.to_string(),
                "name" => value.name.clone(),
                "description" => value.description.clone(),
                "status" => value.status.to_string(),
                "priority" => value.priority.to_string(),
                "risk" => value.risk.to_string(),
                "acceptance_criteria" => value.acceptance_criteria.clone(),
                "explanation" => value.explanation.clone(),
                "examples" => value.examples.clone(),
                "technical_notes" => value.technical_notes.clone(),
                "implementation_notes" => value.implementation_notes.clone(),
                "test_guidance" => value.test_guidance.clone(),
                _ => return Err(failure("Unknown typed capability field")),
            })),
        }
    }
    pub(super) fn string(&self, key: &str) -> rquickjs::Result<String> {
        self.optional(key)?
            .ok_or_else(|| failure("Product Book chapter field is missing"))
    }
}
#[derive(Clone)]
pub(super) enum Children<'js, 'a> {
    Value(Array<'js>),
    Native(&'a [crate::domain::product::CapabilityTree]),
}
impl<'js, 'a> Children<'js, 'a> {
    pub(super) fn len(&self) -> usize {
        match self {
            Self::Value(items) => items.len(),
            Self::Native(items) => items.len(),
        }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub(super) fn item(&self, index: usize) -> rquickjs::Result<(Fields<'js, 'a>, Self)> {
        match self {
            Self::Value(items) => {
                let tree: Object = items.get(index)?;
                Ok((
                    Fields::Value(tree.get("capability")?),
                    Self::Value(tree.get("children")?),
                ))
            }
            Self::Native(items) => {
                let item = items
                    .get(index)
                    .ok_or_else(|| failure("Product Book chapter hierarchy is invalid"))?;
                Ok((
                    Fields::Capability(&item.capability),
                    Self::Native(&item.children),
                ))
            }
        }
    }
}
struct Frame<'js, 'a> {
    children: Children<'js, 'a>,
    next: usize,
    numbering: String,
}

pub(super) struct NativeChapter<'a> {
    pub area: &'a crate::domain::product::ProductAreaTree,
    pub number: u64,
    pub mode: &'a str,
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
    let context = input.as_ref().map(|input| input.ctx().clone());
    let (chapter_number, mode) = if let Some(native) = native_area {
        (native.number, native.mode.to_owned())
    } else {
        let input = input
            .as_ref()
            .ok_or_else(|| failure("Product Book chapter input is unavailable"))?;
        (input.get("number")?, input.get("mode")?)
    };
    let all_work: Option<Array<'js>> = if native_work.is_none() {
        Some(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Book chapter input is unavailable"))?
                .get("work")?,
        )
    } else {
        None
    };
    let references: Option<Array<'js>> = if native_refs.is_none() {
        Some(
            input
                .as_ref()
                .ok_or_else(|| failure("Product Book chapter input is unavailable"))?
                .get("refs")?,
        )
    } else {
        None
    };
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    out.check()?;
    let (area, features) = if let Some(native) = native_area {
        let value = native.area;
        (
            Fields::Area(&value.product_area),
            Children::Native(&value.features),
        )
    } else {
        let area_tree: Object<'js> = input
            .as_ref()
            .ok_or_else(|| failure("Product Book chapter input is unavailable"))?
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
        return Err(failure("Product Book chapter exceeds the source row limit"));
    }
    let mut by_cap: Groups = HashMap::new();
    let mut direct = Vec::new();
    let mut done = 0_u64;
    let mut wip = 0_u64;
    let mut tbd = 0_u64;
    for i in 0..work_count {
        out.check()?;
        let (cap, area, status) = if let Some(native) = native_work {
            native_chapter_fields(native, i)?
        } else {
            let item: Object = all_work
                .as_ref()
                .ok_or_else(|| failure("Product Book work is unavailable"))?
                .get(i)?;
            (
                item.get::<_, Option<String>>("capability_id")?,
                item.get::<_, Option<String>>("product_area_id")?,
                item.get::<_, String>("status")?,
            )
        };
        if area.as_deref() == Some(area_id.as_str()) {
            match status.as_str() {
                "done" => done += 1,
                "in_progress"
                | "in_planning"
                | "in_validation"
                | "waiting_human_review"
                | "ready_for_review" => wip += 1,
                "blocked" | "failed" => {}
                _ => tbd += 1,
            }
            if cap.as_deref().is_none_or(str::is_empty) {
                direct.push(i);
            }
        }
        if let Some(cap) = cap {
            by_cap.entry(cap).or_default().push(i);
        }
    }
    let mut refs_by_scope: RefGroups = HashMap::new();
    for i in 0..reference_count {
        out.check()?;
        let (scope, id) = if let Some((items, selected)) = native_refs {
            let index = *selected.get(i).ok_or_else(|| {
                failure("Product Book references do not match the source snapshot")
            })?;
            let reference = items.get(index).ok_or_else(|| {
                failure("Product Book references do not match the source snapshot")
            })?;
            (reference.scope_type.clone(), reference.scope_id.clone())
        } else {
            let reference: Object = references
                .as_ref()
                .ok_or_else(|| failure("Product Book references are unavailable"))?
                .get(i)?;
            (
                reference.get::<_, String>("scope_type")?,
                reference.get::<_, String>("scope_id")?,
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
    <section class="page" id=""####,
    )?;
    out.raw("product-area-")?;
    out.escape(&area_id)?;
    out.raw(
        r####"">
      <div class="chapter-kicker">"####,
    )?;
    out.escape(kind_label(&kind))?;
    out.raw(r####" "####)?;
    out.number(chapter_number)?;
    out.raw(
        r####"</div>
      <h2 class="chapter-title">"####,
    )?;
    out.escape(&area.string("name")?)?;
    out.raw(
        r####"</h2>
      <div class="chapter-intro">"####,
    )?;
    out.rich(&first_nonempty(
        &[area.string("description")?, area.string("purpose")?],
        "This chapter describes the product area's role inside the product.",
    ))?;
    out.raw(
        r####"</div>
      <div class="chapter-stats">
        <span class="stat-pill">"####,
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
        <span class="stat-pill">"####,
    )?;
    out.number(done)?;
    out.raw(
        r####" done</span>
        <span class="stat-pill">"####,
    )?;
    out.number(wip)?;
    out.raw(
        r####" active</span>
        <span class="stat-pill">"####,
    )?;
    out.number(tbd)?;
    out.raw(
        r####" planned</span>
      </div>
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
      "####,
    )?;
    out.refs(
        scoped_references_optional(
            context.as_ref(),
            references.as_ref(),
            &refs_by_scope,
            "product_area",
            &area_id,
            native_refs,
        )?,
        &mode,
    )?;
    out.raw(
        r####"
      "####,
    )?;

    if !direct_roots.is_empty() {
        out.raw(
            r####"
        <div class="section-block">
          <div class="section-kicker">Direct Delivery Notes</div>
          "####,
        )?;
        out.work(direct_roots)?;
        out.raw(
            r####"
        </div>
      "####,
        )?;
    }
    out.raw(
        r####"
      "####,
    )?;

    if features.is_empty() {
        out.raw("<div class=\"section-block\"><div class=\"body-copy\">No child nodes are defined for this product area yet.</div></div>")?;
    } else {
        let mut stack = vec![Frame {
            children: features.clone(),
            next: 0,
            numbering: chapter_number.to_string(),
        }];
        let mut count = 0_usize;
        while let Some(frame) = stack.last_mut() {
            out.check()?;
            if frame.next == frame.children.len() {
                let is_root = stack.len() == 1;
                stack.pop();
                if !is_root {
                    out.raw(
                        r####"
    </section>
  "####,
                    )?;
                }
                continue;
            }
            if count >= 100_000 {
                return Err(failure("Product Book chapter exceeds the source row limit"));
            }
            count += 1;
            let index = frame.next;
            frame.next += 1;
            if frame.numbering.len().saturating_add(24) > limit {
                return Err(failure("Product Book chapter exceeds the renderer limit"));
            }
            let numbering = format!("{}.{}", frame.numbering, index + 1);
            let (capability, children) = frame.children.item(index)?;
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
      <div class="section-kicker">"####,
            )?;
            out.escape(kind_label(&kind))?;
            out.raw(r####" "####)?;
            out.escape(&numbering)?;
            out.raw(
                r####"</div>
      <h3 class="capability-title">"####,
            )?;
            out.escape(&capability.string("name")?)?;
            out.raw(
                r####"</h3>
      <div class="body-copy" style="margin-top: 10px;">"####,
            )?;
            out.rich(&first_nonempty(
                &[capability.string("description")?],
                &format!(
                    "This {} needs a fuller narrative in Aruvi Studio.",
                    kind_label(&kind).to_ascii_lowercase()
                ),
            ))?;
            out.raw(
                r####"</div>
      <div class="capability-meta">
        <span class="meta-chip">"####,
            )?;
            out.escape(&capability.string("status")?.replace('_', " "))?;
            out.raw(
                r####"</span>
        <span class="meta-chip">"####,
            )?;
            out.escape(&capability.string("priority")?)?;
            out.raw(
                r####" priority</span>
        <span class="meta-chip">"####,
            )?;
            out.escape(&capability.string("risk")?)?;
            out.raw(
                r####" risk</span>
      </div>
      "####,
            )?;
            out.note("Acceptance", &capability.string("acceptance_criteria")?)?;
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
      "####,
            )?;
            out.refs(
                scoped_references_optional(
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
                )?,
                &mode,
            )?;
            out.raw(
                r####"
      "####,
            )?;

            if !cap_roots.is_empty() {
                out.raw(
                    r####"
        <div class="section-block">
          <div class="section-kicker">Delivery Notes</div>
          "####,
                )?;
                out.work(cap_roots)?;
                out.raw(
                    r####"
        </div>
      "####,
                )?;
            }
            out.raw(
                r####"
      "####,
            )?;

            stack.push(Frame {
                children,
                next: 0,
                numbering,
            });
        }
    }
    out.raw(
        r####"
      <div class="footer-note">End of chapter "####,
    )?;
    out.number(chapter_number)?;
    out.raw(
        r####".</div>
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
    fn deep_chapter_traversal_is_iterative() {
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
                return {area:{product_area,features:children},number:1,work:[],refs:[],mode:'web'};
            })()"#).unwrap();
            let html = render(input, &collator, 32*1024*1024, Instant::now()+Duration::from_secs(10)).unwrap();
            assert_eq!(html.matches("<section class=\"capability\"").count(), 1000);
            assert!(html.contains("Chapter 999"));
        });
    }

    #[test]
    fn chapters_match_desktop_source() {
        let chapters = include_str!("../../../src/features/products/lib/bookExportChapters.ts");
        let chapters = &chapters[chapters
            .find("export function renderBookProductAreaHtml")
            .unwrap()..];
        let chapters = chapters
            .lines()
            .filter(|line| {
                !line.contains("__aruvi_product_book_chapter")
                    && !line.contains("__aruvi_product_book_work_items")
                    && !line.trim().starts_with("if (native)")
            })
            .collect::<Vec<_>>()
            .join("\n")
            .replace(": ProductTree[\"product_areas\"][number]", "")
            .replace(": CapabilityTree", "")
            .replace(": ProductReference[]", "")
            .replace(": BookExportRenderMode", "")
            .replace(": WorkItemNode[]", "")
            .replace(": WorkItemNode", "")
            .replace(": WorkItem[]", "")
            .replace(": number", "")
            .replace(": string", "");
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
            .replace(": WorkItemNode[]", "")
            .replace(": WorkItemNode", "")
            .replace(": WorkItemMetrics", "")
            .replace(": WorkItem[]", "")
            .replace(": WorkItem", "")
            .replace(": ProductArea", "")
            .replace(": Capability", "");
        let refs = include_str!("../../../src/features/products/lib/bookExportReferences.ts");
        let refs = &refs[refs.find("export function renderReferenceUri").unwrap()
            ..refs.find("export function filterBookReferences").unwrap()];
        let labels = include_str!("../../../src/features/products/lib/productReferences.ts");
        let labels = &labels[labels
            .find("export function getReferenceKindLabel")
            .unwrap()..];
        let rich = include_str!("../../../src/features/products/lib/bookExportTextRendering.ts");
        let helpers = r#"
          function getHierarchyNodeKindLabel(k) { return ({product_area:'Product Area',capability:'Capability',feature:'Feature'})[k] || 'Node'; }
          function getProductAreaReferenceScope(id) { return {scopeType:'product_area',scopeId:id}; }
          function getCapabilityReferenceScope(c) { return {scopeType:c.node_kind==='feature'?'feature':'capability',scopeId:c.id}; }
          function filterReferencesForScope(refs,scope) { return refs.filter(r=>r.scope_type===scope.scopeType && r.scope_id===scope.scopeId); }
        "#;
        let js = format!("{rich}\n{refs}\n{labels}\n{model}\n{chapters}\n{helpers}")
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
            context.with(|ctx| {
                let compare = rquickjs::Function::new(ctx.clone(), move |left: String, right: String| -> i32 {
                    match oracle_collator.compare(&left, &right) { std::cmp::Ordering::Less => -1, std::cmp::Ordering::Equal => 0, std::cmp::Ordering::Greater => 1 }
                }).unwrap();
                ctx.globals().set("compare", compare).unwrap();
                ctx.eval::<(), _>("String.prototype.localeCompare=function(other){return compare(String(this),String(other));};").unwrap();
                if let Err(error) = ctx.eval::<(), _>(js.as_str()) {
                    use rquickjs::CatchResultExt;
                    panic!("oracle source: {:?}", Err::<(), _>(error).catch(&ctx));
                }
                let oracle: rquickjs::Function = ctx.globals().get("renderBookProductAreaHtml").unwrap();
                let names=["", "Zebra", "apple", "Ångström", "İstanbul", "<x>&", "  \u{feff}  ", "text `x&y`"];
                let statuses=["done","in_progress","in_planning","blocked","failed","draft","cancelled"];
                let uris=["", "https://example.org/a", "javascript:alert(1)", "docs/a"];
                let mut state=0x89765432_u64;
                for case in 0..300 {
                    let mut nodes=Vec::new();
                    for i in 0..case%4 {
                        let make_cap=|id:String,kind:&str| serde_json::json!({"id":id,"node_kind":kind,"name":names[(case+i)%names.len()],"description":names[(case+i+1)%names.len()],"status":statuses[(case+i)%statuses.len()],"priority":"high","risk":"medium","acceptance_criteria":names[(case+i+2)%names.len()],"explanation":"","examples":"Example <&>","technical_notes":"","implementation_notes":"  \u{feff}  ","test_guidance":"- one\n- two"});
                        let id=format!("cap-{i}");
                        let children=if i%2==0 {vec![serde_json::json!({"capability":make_cap(format!("feature-{i}"),"feature"),"children":[]})]} else {vec![]};
                        nodes.push(serde_json::json!({"capability":make_cap(id,"capability"),"children":children}));
                    }
                    let area=serde_json::json!({"product_area":{"id":"area","node_kind":if case%5==0 {"unknown"} else {"product_area"},"name":names[case%names.len()],"description":names[(case+1)%names.len()],"purpose":names[(case+2)%names.len()],"explanation":"","examples":"Example <&>","implementation_notes":"  \u{feff}  ","test_guidance":"- one\n- two"},"features":nodes});
                    let mut work=Vec::new();
                    for i in 0..case%20 {
                        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
                        let cap=match (state>>32)%4 {0=>None,1=>Some("cap-0"),2=>Some("feature-0"),_=>Some("unrelated")};
                        let parent=if i>0 && state.is_multiple_of(3) {Some(format!("work-{}",(state as usize)%i))} else {None};
                        work.push(serde_json::json!({"id":format!("work-{i}"),"product_area_id":if state.is_multiple_of(5) {"other"} else {"area"},"capability_id":cap,"parent_work_item_id":parent,"sort_order":((state>>24)%5) as i32-2,"created_at":"2024-01-01","title":names[(state as usize)%names.len()],"description":names[((state>>16) as usize)%names.len()],"problem_statement":"fallback","acceptance_criteria":"","status":statuses[((state>>8) as usize)%statuses.len()]}));
                    }
                    let refs=(0..case%7).map(|i| serde_json::json!({"scope_type":(["product_area","capability","feature","product"][i%4]),"scope_id":(["area","cap-0","feature-0","other"][i%4]),"reference_kind":"external_doc","title":names[(case+i)%names.len()],"content":names[(case+i+1)%names.len()],"uri":uris[(case+i)%uris.len()]})).collect::<Vec<_>>();
                    let mode=["web","print","epub"][case%3]; let number=(case%17+1) as u64;
                    let input=serde_json::json!({"area":area,"number":number,"work":work,"refs":refs,"mode":mode});
                    let object=ctx.json_parse(input.to_string()).unwrap().into_object().unwrap();
                    let wanted:String=oracle.call((object.get::<_,Object>("area").unwrap(),number,object.get::<_,Array>("work").unwrap(),object.get::<_,Array>("refs").unwrap(),mode)).unwrap();
                    let found=render(object.clone(),&collator,1024*1024,Instant::now()+Duration::from_secs(3)).unwrap();
                    assert_eq!(found,wanted,"{language} case {case}");
                    assert!(render(object.clone(),&collator,10,Instant::now()+Duration::from_secs(3)).is_err());
                    assert!(render(object,&collator,1024*1024,Instant::now()).is_err());
                }
            });
        }
    }
}
