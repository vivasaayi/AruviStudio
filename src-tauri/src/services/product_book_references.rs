//! Native Product Book reference filtering, atlas and HTML rendering.
use rquickjs::{Array, Object};
use serde::Serialize;
use std::collections::HashMap;
use std::time::Instant;

struct Frame<'js> {
    nodes: Array<'js>,
    index: usize,
}
struct Writer {
    output: String,
    limit: usize,
    deadline: Instant,
    ticks: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AtlasEntry {
    pub id: String,
    pub kind_label: String,
    pub path_label: String,
    pub title: String,
    pub summary: String,
    pub uri: String,
}

fn failure(message: &'static str) -> rquickjs::Error {
    rquickjs::Error::new_from_js_message("Product Book references", "output", message)
}
impl Writer {
    fn new(limit: usize, deadline: Instant) -> Self {
        Self {
            output: String::new(),
            limit,
            deadline,
            ticks: 0,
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
    fn reference(
        &mut self,
        kind: &str,
        title: &str,
        content: &str,
        uri: &str,
        mode: &str,
    ) -> rquickjs::Result<()> {
        self.raw("\n        <div class=\"reference-item\">\n          <div class=\"meta-label\">")?;
        let label = kind_label(
            kind,
            self.limit.saturating_sub(self.output.len()),
            self.deadline,
        )?;
        self.escape(&label)?;
        self.raw("</div>\n          <h3 style=\"margin-top: 6px;\">")?;
        self.escape(title)?;
        self.raw("</h3>\n          ")?;
        if !content.is_empty() {
            self.raw("<div class=\"note-copy\">")?;
            let html = super::product_book_rich_text::render(
                content,
                self.limit.saturating_sub(self.output.len()),
                self.deadline,
            )
            .map_err(failure)?;
            self.raw(&html)?;
            self.raw("</div>")?;
        }
        self.raw("\n          ")?;
        write_uri(self, uri, mode)?;
        self.raw("\n        </div>\n      ")?;
        Ok(())
    }
    fn check(&self) -> rquickjs::Result<()> {
        if Instant::now() >= self.deadline {
            Err(failure("Product Book rendering timed out"))
        } else {
            Ok(())
        }
    }
}

pub(super) fn kind_label(kind: &str, limit: usize, deadline: Instant) -> rquickjs::Result<String> {
    let mut output = String::new();
    for (index, part) in kind.split('_').enumerate() {
        if index % 4096 == 0 && Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if index > 0 {
            super::product_book_inline::push(&mut output, " ", limit).map_err(failure)?;
        }
        if let Some(c) = part.chars().next() {
            if c.len_utf16() == 2 {
                super::product_book_inline::push(&mut output, part, limit).map_err(failure)?;
            } else {
                for upper in c.to_uppercase() {
                    let mut buffer = [0; 4];
                    super::product_book_inline::push(
                        &mut output,
                        upper.encode_utf8(&mut buffer),
                        limit,
                    )
                    .map_err(failure)?;
                }
                super::product_book_inline::push(&mut output, &part[c.len_utf8()..], limit)
                    .map_err(failure)?;
            }
        }
    }
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(output)
}

fn safe_link(uri: &str, mode: &str) -> bool {
    if uri.bytes().any(|b| b <= 0x20 || b == 0x7f) {
        return false;
    }
    let external = ["http://", "https://", "mailto:", "tel:"]
        .iter()
        .any(|prefix| {
            uri.get(..prefix.len())
                .is_some_and(|part| part.eq_ignore_ascii_case(prefix))
        });
    let bytes = uri.as_bytes();
    let mut scheme = false;
    if bytes.first().is_some_and(u8::is_ascii_alphabetic) {
        let mut i = 1;
        while i < bytes.len()
            && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'+' | b'.' | b'-'))
        {
            i += 1;
        }
        scheme = bytes.get(i) == Some(&b':');
    }
    let relative = !scheme && !uri.starts_with("//") && !uri.starts_with('\\');
    external || (mode != "epub" && relative)
}

fn write_uri(out: &mut Writer, uri: &str, mode: &str) -> rquickjs::Result<()> {
    if uri.is_empty() {
        return Ok(());
    }
    if safe_link(uri, mode) {
        out.raw("<a class=\"reference-uri\" href=\"")?;
        out.escape(uri)?;
        out.raw("\">")?;
        out.escape(uri)?;
        out.raw("</a>")?;
    } else {
        out.raw("<span class=\"reference-uri\">")?;
        out.escape(uri)?;
        out.raw("</span>")?;
    }
    Ok(())
}

pub(super) fn uri(
    uri: &str,
    mode: &str,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut out = Writer::new(limit, deadline);
    out.check()?;
    write_uri(&mut out, uri, mode)?;
    out.check()?;
    Ok(out.output)
}

pub(super) fn render(
    references: Array<'_>,
    mode: &str,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut out = Writer::new(limit, deadline);
    out.check()?;
    if references.is_empty() {
        return Ok(out.output);
    }
    if references.len() > 100_000 {
        return Err(failure(
            "Product Book references exceed the source row limit",
        ));
    }
    out.raw("\n    <div class=\"reference-list\">\n      ")?;
    for i in 0..references.len() {
        out.check()?;
        let reference: Object = references.get(i)?;
        let kind: String = reference.get("reference_kind")?;
        let title: String = reference.get("title")?;
        let content: String = reference.get("content")?;
        let uri: String = reference.get("uri")?;
        out.reference(&kind, &title, &content, &uri, mode)?;
    }
    out.raw("\n    </div>\n  ")?;
    out.check()?;
    Ok(out.output)
}

pub(super) fn render_native(
    references: &[crate::domain::product::ProductReference],
    indices: &[usize],
    mode: &str,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut out = Writer::new(limit, deadline);
    out.check()?;
    if indices.is_empty() {
        return Ok(out.output);
    }
    if indices.len() > 100_000 {
        return Err(failure(
            "Product Book references exceed the source row limit",
        ));
    }
    out.raw("\n    <div class=\"reference-list\">\n      ")?;
    for &index in indices {
        out.check()?;
        let reference = references
            .get(index)
            .ok_or_else(|| failure("Product Book references do not match the source snapshot"))?;
        out.reference(
            &reference.reference_kind,
            &reference.title,
            &reference.content,
            &reference.uri,
            mode,
        )?;
    }
    out.raw("\n    </div>\n  ")?;
    out.check()?;
    Ok(out.output)
}

fn scopes<'js>(
    product_id: &str,
    product_name: &str,
    nodes: Array<'js>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<HashMap<String, String>> {
    let mut labels = HashMap::new();
    let mut total = product_id
        .len()
        .saturating_add(product_name.len())
        .saturating_add(8);
    if total > limit {
        return Err(failure(
            "Product Book reference scopes exceed the renderer limit",
        ));
    }
    labels.insert(format!("product:{product_id}"), product_name.to_owned());
    let mut stack = vec![Frame { nodes, index: 0 }];
    let mut count = 0;
    while let Some(frame) = stack.last_mut() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if frame.index == frame.nodes.len() {
            stack.pop();
            continue;
        }
        if count >= 100_000 {
            return Err(failure(
                "Product Book reference scopes exceed the source row limit",
            ));
        }
        count += 1;
        let node: Object = frame.nodes.get(frame.index)?;
        frame.index += 1;
        let node_type: String = node.get("node_type")?;
        let id: String = node.get("id")?;
        let capability_id: Option<String> = node.get("capability_id")?;
        let kind: String = node.get("node_kind")?;
        let key = if node_type == "product_area" {
            Some(format!("product_area:{id}"))
        } else {
            capability_id
                .as_deref()
                .filter(|value| !value.is_empty())
                .map(|value| {
                    format!(
                        "{}:{value}",
                        if kind == "feature" {
                            "feature"
                        } else {
                            "capability"
                        }
                    )
                })
        };
        if let Some(key) = key {
            let path: Array = node.get("path")?;
            let mut label = String::new();
            for i in 0..path.len() {
                if Instant::now() >= deadline {
                    return Err(failure("Product Book rendering timed out"));
                }
                if i > 0 {
                    super::product_book_inline::push(&mut label, " / ", limit).map_err(failure)?;
                }
                let value: String = path.get(i)?;
                super::product_book_inline::push(&mut label, &value, limit).map_err(failure)?;
            }
            total = total
                .checked_add(key.len())
                .and_then(|n| n.checked_add(label.len()))
                .ok_or_else(|| {
                    failure("Product Book reference scopes exceed the renderer limit")
                })?;
            if total > limit {
                return Err(failure(
                    "Product Book reference scopes exceed the renderer limit",
                ));
            }
            labels.insert(key, label);
        }
        let children: Array = node.get("children")?;
        if !children.is_empty() {
            stack.push(Frame {
                nodes: children,
                index: 0,
            });
        }
    }
    Ok(labels)
}

fn scopes_native(
    product_id: &str,
    product_name: &str,
    nodes: &[crate::domain::product::HierarchyTreeNode],
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<HashMap<String, String>> {
    use crate::domain::product::{HierarchyNodeKind, HierarchyNodeType};
    let mut labels = HashMap::new();
    let mut total = product_id
        .len()
        .saturating_add(product_name.len())
        .saturating_add(8);
    if total > limit {
        return Err(failure(
            "Product Book reference scopes exceed the renderer limit",
        ));
    }
    labels.insert(format!("product:{product_id}"), product_name.to_owned());
    let mut stack = vec![(nodes, 0_usize)];
    let mut count = 0_usize;
    while let Some((nodes, index)) = stack.last_mut() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if *index == nodes.len() {
            stack.pop();
            continue;
        }
        if count >= 100_000 {
            return Err(failure(
                "Product Book reference scopes exceed the source row limit",
            ));
        }
        let node = &nodes[*index];
        *index += 1;
        count += 1;
        let key = if node.node_type == HierarchyNodeType::ProductArea {
            Some(format!("product_area:{}", node.id))
        } else {
            node.capability_id
                .as_deref()
                .filter(|value| !value.is_empty())
                .map(|value| {
                    format!(
                        "{}:{value}",
                        if node.node_kind == HierarchyNodeKind::Feature {
                            "feature"
                        } else {
                            "capability"
                        }
                    )
                })
        };
        if let Some(key) = key {
            let mut label = String::new();
            for (i, value) in node.path.iter().enumerate() {
                if Instant::now() >= deadline {
                    return Err(failure("Product Book rendering timed out"));
                }
                if i > 0 {
                    super::product_book_inline::push(&mut label, " / ", limit).map_err(failure)?;
                }
                super::product_book_inline::push(&mut label, value, limit).map_err(failure)?;
            }
            total = total
                .checked_add(key.len())
                .and_then(|n| n.checked_add(label.len()))
                .ok_or_else(|| {
                    failure("Product Book reference scopes exceed the renderer limit")
                })?;
            if total > limit {
                return Err(failure(
                    "Product Book reference scopes exceed the renderer limit",
                ));
            }
            labels.insert(key, label);
        }
        if !node.children.is_empty() {
            stack.push((&node.children, 0));
        }
    }
    Ok(labels)
}

fn reference_key(reference: &Object<'_>) -> rquickjs::Result<(String, String, String)> {
    let scope: String = reference.get("scope_type")?;
    let id: String = reference.get("scope_id")?;
    Ok((format!("{scope}:{id}"), scope, id))
}

pub(super) fn filter(
    product_id: &str,
    nodes: Array<'_>,
    references: Array<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let labels = scopes(product_id, "", nodes, limit, deadline)?;
    if references.len() > 100_000 {
        return Err(failure(
            "Product Book references exceed the source row limit",
        ));
    }
    let mut selected = Vec::<usize>::new();
    for i in 0..references.len() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        let reference: Object = references.get(i)?;
        let (key, _, _) = reference_key(&reference)?;
        if labels.contains_key(&key) {
            selected.push(i);
        }
    }
    let result = super::product_book_renderer::serialize_bounded(&selected, limit)
        .map_err(|_| failure("Product Book references exceed the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(result)
}

/// Filter typed references against the existing hierarchy scope map.
#[cfg(test)]
pub(super) fn filter_native(
    product_id: &str,
    nodes: Array<'_>,
    native_roots: Option<&[crate::domain::product::HierarchyTreeNode]>,
    references: &[crate::domain::product::ProductReference],
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<Vec<usize>> {
    filter_native_with_optional_nodes(
        product_id,
        Some(nodes),
        native_roots,
        references,
        limit,
        deadline,
    )
}

pub(super) fn filter_native_with_optional_nodes(
    product_id: &str,
    nodes: Option<Array<'_>>,
    native_roots: Option<&[crate::domain::product::HierarchyTreeNode]>,
    references: &[crate::domain::product::ProductReference],
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<Vec<usize>> {
    let labels = if let Some(roots) = native_roots {
        scopes_native(product_id, "", roots, limit, deadline)?
    } else {
        scopes(
            product_id,
            "",
            nodes.ok_or_else(|| failure("Product Book hierarchy is unavailable"))?,
            limit,
            deadline,
        )?
    };
    if references.len() > 100_000 {
        return Err(failure(
            "Product Book references exceed the source row limit",
        ));
    }
    let mut selected = Vec::new();
    for (index, reference) in references.iter().enumerate() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if labels.contains_key(&format!("{}:{}", reference.scope_type, reference.scope_id)) {
            selected.push(index);
        }
    }
    super::product_book_renderer::check_serialized_size(&selected, limit)
        .map_err(|_| failure("Product Book references exceed the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(selected)
}

#[derive(Clone, Copy)]
pub(super) struct AtlasProduct<'a> {
    pub id: &'a str,
    pub name: &'a str,
}

/// Build the reference atlas from typed records selected for this product.
pub(super) fn atlas_native(
    product: AtlasProduct<'_>,
    nodes: Array<'_>,
    native_roots: Option<&[crate::domain::product::HierarchyTreeNode]>,
    references: &[crate::domain::product::ProductReference],
    selected: &[usize],
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let entries = atlas_native_vec(
        product,
        nodes,
        native_roots,
        references,
        selected,
        limit,
        deadline,
    )?;
    let output = super::product_book_renderer::serialize_bounded(&entries, limit)
        .map_err(|_| failure("Product Book reference atlas exceeds the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(output)
}

pub(super) fn atlas_native_vec(
    product: AtlasProduct<'_>,
    nodes: Array<'_>,
    native_roots: Option<&[crate::domain::product::HierarchyTreeNode]>,
    references: &[crate::domain::product::ProductReference],
    selected: &[usize],
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<Vec<AtlasEntry>> {
    atlas_native_vec_with_optional_nodes(
        product,
        Some(nodes),
        native_roots,
        references,
        selected,
        limit,
        deadline,
    )
}

pub(super) fn atlas_native_vec_with_optional_nodes(
    product: AtlasProduct<'_>,
    nodes: Option<Array<'_>>,
    native_roots: Option<&[crate::domain::product::HierarchyTreeNode]>,
    references: &[crate::domain::product::ProductReference],
    selected: &[usize],
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<Vec<AtlasEntry>> {
    let labels = if let Some(roots) = native_roots {
        scopes_native(product.id, product.name, roots, limit, deadline)?
    } else {
        scopes(
            product.id,
            product.name,
            nodes.ok_or_else(|| failure("Product Book hierarchy is unavailable"))?,
            limit,
            deadline,
        )?
    };
    if selected.len() > 100_000 {
        return Err(failure(
            "Product Book references exceed the source row limit",
        ));
    }
    let mut entries = Vec::<AtlasEntry>::new();
    let mut total = 0_usize;
    for &index in selected {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        let reference = references
            .get(index)
            .ok_or_else(|| failure("Product Book references do not match the source snapshot"))?;
        let key = format!("{}:{}", reference.scope_type, reference.scope_id);
        let path_label = labels
            .get(&key)
            .cloned()
            .unwrap_or_else(|| format!("{} / {}", reference.scope_type, reference.scope_id));
        let kind_label = kind_label(
            &reference.reference_kind,
            limit.saturating_sub(total),
            deadline,
        )?;
        total = [
            reference.id.len(),
            kind_label.len(),
            path_label.len(),
            reference.title.len(),
            reference.content.len(),
            reference.uri.len(),
        ]
        .into_iter()
        .try_fold(total, |n, size| n.checked_add(size))
        .ok_or_else(|| failure("Product Book reference atlas exceeds the renderer limit"))?;
        if total > limit {
            return Err(failure(
                "Product Book reference atlas exceeds the renderer limit",
            ));
        }
        entries.push(AtlasEntry {
            id: reference.id.clone(),
            kind_label,
            path_label,
            title: reference.title.clone(),
            summary: reference.content.clone(),
            uri: reference.uri.clone(),
        });
    }
    super::product_book_renderer::check_serialized_size(&entries, limit)
        .map_err(|_| failure("Product Book reference atlas exceeds the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(entries)
}

pub(super) fn atlas(
    product_id: &str,
    name: &str,
    nodes: Array<'_>,
    references: Array<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let labels = scopes(product_id, name, nodes, limit, deadline)?;
    if references.len() > 100_000 {
        return Err(failure(
            "Product Book references exceed the source row limit",
        ));
    }
    let mut entries = Vec::<AtlasEntry>::new();
    let mut total = 0_usize;
    for i in 0..references.len() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        let reference: Object = references.get(i)?;
        let (key, scope, scope_id) = reference_key(&reference)?;
        let id: String = reference.get("id")?;
        let kind: String = reference.get("reference_kind")?;
        let title: String = reference.get("title")?;
        let summary: String = reference.get("content")?;
        let uri: String = reference.get("uri")?;
        let path_label = labels
            .get(&key)
            .cloned()
            .unwrap_or_else(|| format!("{scope} / {scope_id}"));
        let kind_label = kind_label(&kind, limit.saturating_sub(total), deadline)?;
        total = [
            id.len(),
            kind_label.len(),
            path_label.len(),
            title.len(),
            summary.len(),
            uri.len(),
        ]
        .into_iter()
        .try_fold(total, |n, size| n.checked_add(size))
        .ok_or_else(|| failure("Product Book reference atlas exceeds the renderer limit"))?;
        if total > limit {
            return Err(failure(
                "Product Book reference atlas exceeds the renderer limit",
            ));
        }
        entries.push(AtlasEntry {
            id,
            kind_label,
            path_label,
            title,
            summary,
            uri,
        });
    }
    let result = super::product_book_renderer::serialize_bounded(&entries, limit)
        .map_err(|_| failure("Product Book reference atlas exceeds the renderer limit"))?;
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn typed_references_match_value_filter_and_atlas() {
        let source: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        let refs: Vec<crate::domain::product::ProductReference> =
            serde_json::from_value(source["references"].clone()).unwrap();
        let native_roots: Vec<crate::domain::product::HierarchyTreeNode> =
            serde_json::from_value(source["tree"]["roots"].clone()).unwrap();
        let product = source["tree"]["product"]["id"].as_str().unwrap();
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let roots = ctx
                .json_parse(source["tree"]["roots"].to_string())
                .unwrap()
                .into_array()
                .unwrap();
            let values = ctx
                .json_parse(source["references"].to_string())
                .unwrap()
                .into_array()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            let selected =
                filter_native(product, roots.clone(), None, &refs, 1024 * 1024, deadline).unwrap();
            let expected = filter(
                product,
                roots.clone(),
                values.clone(),
                1024 * 1024,
                deadline,
            )
            .unwrap();
            assert_eq!(serde_json::to_string(&selected).unwrap(), expected);
            assert_eq!(
                filter_native_with_optional_nodes(
                    product,
                    None,
                    Some(&native_roots),
                    &refs,
                    1024 * 1024,
                    deadline
                )
                .unwrap(),
                selected
            );
            assert!(filter_native_with_optional_nodes(
                product,
                None,
                None,
                &refs,
                1024 * 1024,
                deadline
            )
            .is_err());
            assert_eq!(
                scopes_native(product, "Product", &native_roots, 1024 * 1024, deadline).unwrap(),
                scopes(product, "Product", roots.clone(), 1024 * 1024, deadline).unwrap()
            );
            assert_eq!(
                filter_native(
                    product,
                    roots.clone(),
                    Some(&native_roots),
                    &refs,
                    1024 * 1024,
                    deadline
                )
                .unwrap(),
                selected
            );
            assert!(scopes_native(product, "Product", &native_roots, 0, deadline).is_err());
            assert!(scopes_native(
                product,
                "Product",
                &native_roots,
                1024 * 1024,
                Instant::now()
            )
            .is_err());
            use crate::domain::product::{HierarchyNodeKind, HierarchyNodeType};
            let mut generated = Vec::new();
            for i in 0..24 {
                let mut node = native_roots[0].clone();
                node.id = format!("node-{i}");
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
                node.capability_id = if i % 5 == 0 {
                    None
                } else {
                    Some(format!("cap-{}", i % 4))
                };
                node.path = if i % 4 == 0 {
                    vec![]
                } else {
                    vec!["Root 😀 &".into(), format!("Section {i}")]
                };
                node.children.clear();
                generated.push(node);
            }
            let children = generated.split_off(12);
            generated[0].children = children;
            let generated_values = ctx
                .json_parse(serde_json::to_string(&generated).unwrap())
                .unwrap()
                .into_array()
                .unwrap();
            assert_eq!(
                scopes_native(product, "Product", &generated, 1024 * 1024, deadline).unwrap(),
                scopes(product, "Product", generated_values, 1024 * 1024, deadline).unwrap()
            );
            let chosen = Array::new(ctx.clone()).unwrap();
            for (i, &index) in selected.iter().enumerate() {
                chosen.set(i, values.get::<Object>(index).unwrap()).unwrap();
            }
            for mode in ["web", "print", "epub"] {
                let expected_html = render(chosen.clone(), mode, 1024 * 1024, deadline).unwrap();
                let actual_html =
                    render_native(&refs, &selected, mode, 1024 * 1024, deadline).unwrap();
                assert_eq!(actual_html, expected_html);
                assert_eq!(
                    render_native(&refs, &selected, mode, actual_html.len(), deadline).unwrap(),
                    expected_html
                );
                assert!(
                    render_native(&refs, &selected, mode, actual_html.len() - 1, deadline).is_err()
                );
                assert!(render_native(&refs, &[refs.len()], mode, 1024 * 1024, deadline).is_err());
                assert!(
                    render_native(&refs, &selected, mode, 1024 * 1024, Instant::now()).is_err()
                );
            }
            let actual = atlas_native(
                AtlasProduct {
                    id: product,
                    name: "Product",
                },
                roots.clone(),
                None,
                &refs,
                &selected,
                1024 * 1024,
                deadline,
            )
            .unwrap();
            let expected = atlas(
                product,
                "Product",
                roots.clone(),
                chosen,
                1024 * 1024,
                deadline,
            )
            .unwrap();
            assert_eq!(actual, expected);
            assert_eq!(
                atlas_native(
                    AtlasProduct {
                        id: product,
                        name: "Product"
                    },
                    roots.clone(),
                    Some(&native_roots),
                    &refs,
                    &selected,
                    1024 * 1024,
                    deadline
                )
                .unwrap(),
                expected
            );
            let typed = atlas_native_vec(
                AtlasProduct {
                    id: product,
                    name: "Product",
                },
                roots.clone(),
                Some(&native_roots),
                &refs,
                &selected,
                expected.len(),
                deadline,
            )
            .unwrap();
            assert_eq!(serde_json::to_string(&typed).unwrap(), expected);
            let no_values = atlas_native_vec_with_optional_nodes(
                AtlasProduct {
                    id: product,
                    name: "Product",
                },
                None,
                Some(&native_roots),
                &refs,
                &selected,
                expected.len(),
                deadline,
            )
            .unwrap();
            assert_eq!(serde_json::to_string(&no_values).unwrap(), expected);
            assert!(atlas_native_vec_with_optional_nodes(
                AtlasProduct {
                    id: product,
                    name: "Product"
                },
                None,
                None,
                &refs,
                &selected,
                expected.len(),
                deadline,
            )
            .is_err());
            assert!(atlas_native_vec(
                AtlasProduct {
                    id: product,
                    name: "Product"
                },
                roots.clone(),
                Some(&native_roots),
                &refs,
                &selected,
                expected.len() - 1,
                deadline
            )
            .is_err());
            assert!(atlas_native_vec(
                AtlasProduct {
                    id: product,
                    name: "Product"
                },
                roots.clone(),
                Some(&native_roots),
                &refs,
                &selected,
                1024 * 1024,
                Instant::now()
            )
            .is_err());
            assert!(filter_native(product, roots.clone(), None, &refs, 0, deadline).is_err());
            assert!(filter_native(
                product,
                roots.clone(),
                None,
                &refs,
                1024 * 1024,
                Instant::now()
            )
            .is_err());
            assert!(atlas_native(
                AtlasProduct {
                    id: product,
                    name: "Product"
                },
                roots,
                None,
                &refs,
                &[refs.len()],
                1024 * 1024,
                deadline
            )
            .is_err());
        });
    }

    #[test]
    fn references_match_desktop_link_rendering_filtering_and_atlas() {
        let source = include_str!("../../../src/features/products/lib/bookExportReferences.ts");
        let source = &source[source.find("export function renderReferenceUri").unwrap()..];
        let rich = include_str!("../../../src/features/products/lib/bookExportTextRendering.ts");
        let labels = include_str!("../../../src/features/products/lib/productReferences.ts");
        let labels = &labels[labels
            .find("export function getReferenceKindLabel")
            .unwrap()..];
        let js = format!("{rich}\n{labels}\n{source}\nglobalThis.refUri=renderReferenceUri;globalThis.refRender=renderBookReferencesHtml;globalThis.refFilter=(p,t,r)=>JSON.stringify(filterBookReferences(p,t,r));globalThis.refAtlas=(p,t,r)=>JSON.stringify(buildReferenceAtlas(p,t,r));")
            .lines().filter(|line| !line.contains("__aruvi_product_book_") && !line.trim().starts_with("if (native)"))
            .collect::<Vec<_>>().join("\n")
            .replace("export function", "function").replace("new Map<string, string>()", "new Map()").replace(": Map<string, string>", "")
            .replace(": ProductReference[\"reference_kind\"]", "").replace(": ProductReference[]", "")
            .replace(": ProductReference", "").replace(": ProductTree | undefined", "")
            .replace(": HierarchyTreeNode", "").replace(": ReferenceAtlasEntry[]", "")
            .replace(": BookExportRenderMode", "").replace(": Product", "")
            .replace(": string[]", "").replace(": string", "");
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            ctx.eval::<(), _>(js).unwrap();
            let ref_uri: rquickjs::Function = ctx.globals().get("refUri").unwrap();
            let ref_render: rquickjs::Function = ctx.globals().get("refRender").unwrap();
            let ref_filter: rquickjs::Function = ctx.globals().get("refFilter").unwrap();
            let ref_atlas: rquickjs::Function = ctx.globals().get("refAtlas").unwrap();
            let uris = ["", "https://example.org/a", "HTTP://example.org", "mailto:a@example.org", "tel:+123", "docs/readme.md", "/root", "//example.org", "\\network", "javascript:alert(1)", "data:text/html,x", "bad\u{0}path", "https://example.org/a\n<script>", "é:local", "A+b.c-d:value", "#chapter", "?q=1", ":relative"];
            for mode in ["web", "print", "epub"] {
                for value in uris {
                    let expected: String = ref_uri.call((value, mode)).unwrap();
                    assert_eq!(uri(value, mode, 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap(), expected, "URI {value:?}, mode {mode}");
                }
                for value in ["ſcript:foo", "K:foo", "httpſ://example.org", "HTTP://é.example/a"] {
                    let expected: String = ref_uri.call((value, mode)).unwrap();
                    assert_eq!(uri(value, mode, 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap(), expected, "URI {value:?}, mode {mode}");
                }
                let refs = serde_json::json!([
                    {"id":"r1","scope_type":"product","scope_id":"p","reference_kind":"external_doc","title":"A & <B>","uri":"javascript:alert(1)","content":"Paragraph `x&y`\n\n- item"},
                    {"id":"r2","scope_type":"product_area","scope_id":"area","reference_kind":"customer_evidence","title":"é 😀","uri":"https://example.org/a","content":""},
                    {"id":"r3","scope_type":"feature","scope_id":"feature","reference_kind":"other","title":"\u{0}<title>","uri":"docs/a","content":"| A | B |\n| -- | -- |\n| x | y |"}
                ]);
                let array = ctx.json_parse(refs.to_string()).unwrap().into_array().unwrap();
                let expected: String = ref_render.call((array.clone(), mode)).unwrap();
                assert_eq!(render(array.clone(), mode, 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap(), expected);
                let product = ctx.json_parse(r#"{"id":"p","name":"Product & name"}"#).unwrap();
                let tree = ctx.json_parse(r#"{"roots":[{"id":"area","node_type":"product_area","node_kind":"product_area","capability_id":null,"path":["Product","Area"],"children":[{"id":"feature","node_type":"capability","node_kind":"feature","capability_id":"feature","path":["Product","Area","Feature"],"children":[]}]}]}"#).unwrap();
                let roots: Array = tree.as_object().unwrap().get("roots").unwrap();
                let expected: String = ref_filter.call((product.clone(), tree.clone(), array.clone())).unwrap();
                let indices: Vec<usize> = serde_json::from_str(&filter("p", roots.clone(), array.clone(), 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap()).unwrap();
                let selected: Vec<_> = indices.into_iter().map(|i| refs[i].clone()).collect();
                assert_eq!(serde_json::to_value(selected).unwrap(), serde_json::from_str::<serde_json::Value>(&expected).unwrap());
                let expected: String = ref_atlas.call((product, tree, array.clone())).unwrap();
                let actual = atlas("p", "Product & name", roots, array, 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap();
                assert_eq!(serde_json::from_str::<serde_json::Value>(&actual).unwrap(), serde_json::from_str::<serde_json::Value>(&expected).unwrap());
            }
            let symbols = ["a", "H", "t", "p", "s", "l", ":", "/", "\\", "?", "#", "<", "&", " ", "\n", "\u{0}", "é", "ſ", "K", "😀"];
            let mut state = 0xd47519b1_u64;
            for _ in 0..2000 {
                let mut value = String::new();
                for _ in 0..24 {
                    state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                    value.push_str(symbols[((state >> 32) as usize) % symbols.len()]);
                }
                for mode in ["web", "print", "epub"] {
                    let expected: String = ref_uri.call((value.as_str(), mode)).unwrap();
                    assert_eq!(uri(&value, mode, 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap(), expected, "URI {value:?}, mode {mode}");
                }
            }
            let names = ["A", "B & <C>", "é 😀", "", "\u{0}"];
            let kinds = ["note", "external_doc", "regulatory", "ß_special", "ſingle", "😀emoji", "ﬃx"];
            let scope_types = ["product", "product_area", "capability", "feature", "strategy_node"];
            let ids = ["p", "a", "b", "c", "missing", ""];
            fn next(seed: &mut u64, count: usize) -> usize {
                *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                ((*seed >> 32) as usize) % count
            }
            fn make_nodes(seed: &mut u64, names: &[&str], ids: &[&str], depth: usize) -> Vec<serde_json::Value> {
                let count = next(seed, 4);
                (0..count).map(|_| {
                    let id = ids[next(seed, ids.len())];
                    let name = names[next(seed, names.len())];
                    let kind = if next(seed, 2) == 0 { "feature" } else { "capability" };
                    let node_type = if next(seed, 2) == 0 { "product_area" } else { "capability" };
                    let capability_id = if next(seed, 3) == 0 { None } else { Some(id) };
                    let children = if depth < 3 { make_nodes(seed, names, ids, depth + 1) } else { Vec::new() };
                    serde_json::json!({"id":id,"node_type":node_type,"node_kind":kind,"capability_id":capability_id,"path":["Root",name],"children":children})
                }).collect()
            }
            for _ in 0..1000 {
                let nodes = make_nodes(&mut state, &names, &ids, 0);
                let mut references = Vec::new();
                for index in 0..10 {
                    let scope = scope_types[next(&mut state, scope_types.len())];
                    let id = ids[next(&mut state, ids.len())];
                    let kind = kinds[next(&mut state, kinds.len())];
                    let title = names[next(&mut state, names.len())];
                    references.push(serde_json::json!({"id":format!("r{index}"),"scope_type":scope,"scope_id":id,"reference_kind":kind,"title":title,"uri":"docs/a","content":"summary"}));
                }
                let product = ctx.json_parse(r#"{"id":"p","name":"Product"}"#).unwrap();
                let tree = ctx.json_parse(serde_json::json!({"roots":nodes}).to_string()).unwrap();
                let roots: Array = tree.as_object().unwrap().get("roots").unwrap();
                let array = ctx.json_parse(serde_json::to_string(&references).unwrap()).unwrap().into_array().unwrap();
                let expected: String = ref_filter.call((product.clone(), tree.clone(), array.clone())).unwrap();
                let indices: Vec<usize> = serde_json::from_str(&filter("p", roots.clone(), array.clone(), 4 * 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap()).unwrap();
                let selected: Vec<_> = indices.into_iter().map(|i| references[i].clone()).collect();
                assert_eq!(serde_json::to_value(selected).unwrap(), serde_json::from_str::<serde_json::Value>(&expected).unwrap());
                let expected: String = ref_atlas.call((product, tree, array.clone())).unwrap();
                let actual = atlas("p", "Product", roots, array, 4 * 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap();
                assert_eq!(serde_json::from_str::<serde_json::Value>(&actual).unwrap(), serde_json::from_str::<serde_json::Value>(&expected).unwrap());
            }
            assert!(uri("long", "web", 5, Instant::now() + Duration::from_secs(1)).is_err());
            assert!(uri("long", "web", 1024, Instant::now()).is_err());
        });
    }
}
