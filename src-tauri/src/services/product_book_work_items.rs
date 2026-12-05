//! Native rendering for the two desktop Product Book work-item list variants.
use rquickjs::{Array, Object};
use std::time::Instant;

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
    legacy: bool,
}

fn failure(message: &'static str) -> rquickjs::Error {
    rquickjs::Error::new_from_js_message("Product Book work items", "HTML", message)
}

impl Writer {
    fn raw(&mut self, value: &str) -> rquickjs::Result<()> {
        super::product_book_inline::push(&mut self.output, value, self.limit).map_err(failure)
    }
    fn escape(&mut self, value: &str) -> rquickjs::Result<()> {
        if !self.legacy {
            return super::product_book_inline::append_escaped(
                &mut self.output,
                value,
                false,
                self.limit,
                self.deadline,
                &mut self.ticks,
            )
            .map_err(failure);
        }
        // The older desktop overview variant does not replace XML control characters.
        for c in value.chars() {
            self.ticks += 1;
            if self.ticks >= 4096 {
                self.ticks = 0;
                if Instant::now() >= self.deadline {
                    return Err(failure("Product Book rendering timed out"));
                }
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
                let mut buffer = [0; 4];
                self.raw(c.encode_utf8(&mut buffer))?;
            }
        }
        Ok(())
    }
    fn item(
        &mut self,
        id: &str,
        title: &str,
        status: &str,
        description: Option<&str>,
        problem: Option<&str>,
        acceptance: Option<&str>,
    ) -> rquickjs::Result<()> {
        let text = description
            .filter(|s| !s.is_empty())
            .or_else(|| problem.filter(|s| !s.is_empty()))
            .or_else(|| acceptance.filter(|s| !s.is_empty()))
            .unwrap_or("No delivery notes captured yet.");
        let excerpt = summarize(text, 280, self.deadline)?;
        let (tone, label) = match status {
            "done" => ("is-done", "Done"),
            "in_progress"
            | "in_planning"
            | "in_validation"
            | "waiting_human_review"
            | "ready_for_review" => ("is-wip", "WIP"),
            "blocked" | "failed" => ("is-blocked", "Blocked"),
            _ => ("is-tbd", "TBD"),
        };
        self.raw("\n    <div class=\"work-item\" data-work-item-id=\"")?;
        self.escape(id)?;
        self.raw("\">\n      <div class=\"work-head\">\n        <div class=\"work-title\">")?;
        self.escape(title)?;
        self.raw("</div>\n        <div class=\"work-status ")?;
        self.raw(tone)?;
        self.raw("\">")?;
        self.raw(label)?;
        self.raw("</div>\n      </div>\n      <div class=\"work-copy\">")?;
        self.escape(&excerpt)?;
        self.raw("</div>\n      ")
    }
}

pub(super) fn render<'js>(
    nodes: Array<'js>,
    legacy: bool,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
        legacy,
    };
    out.raw("<div class=\"work-list\">")?;
    let mut stack = vec![Frame {
        nodes,
        index: 0,
        closes_parent: false,
    }];
    let mut count = 0_usize;
    while let Some(frame) = stack.last_mut() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if frame.index == frame.nodes.len() {
            let closes_parent = frame.closes_parent;
            stack.pop();
            out.raw("</div>")?;
            if closes_parent {
                out.raw("</div>\n    </div>\n  ")?;
            }
            continue;
        }
        if count >= 100_000 {
            return Err(failure(
                "Product Book work items exceed the source row limit",
            ));
        }
        count += 1;
        let node: Object = frame.nodes.get(frame.index)?;
        frame.index += 1;
        let item: Object = node.get("workItem")?;
        let title: String = item.get("title")?;
        let status: String = item.get("status")?;
        let description: Option<String> = item.get("description")?;
        let problem: Option<String> = item.get("problem_statement")?;
        let acceptance: Option<String> = item.get("acceptance_criteria")?;
        let id: String = item.get("id")?;
        let children: Array = node.get("children")?;
        out.item(
            &id,
            &title,
            &status,
            description.as_deref(),
            problem.as_deref(),
            acceptance.as_deref(),
        )?;
        if children.is_empty() {
            out.raw("\n    </div>\n  ")?;
        } else {
            out.raw("<div class=\"child-work\"><div class=\"work-list\">")?;
            stack.push(Frame {
                nodes: children,
                index: 0,
                closes_parent: true,
            });
        }
    }
    Ok(out.output)
}

pub(super) struct NativeForest {
    pub selected: Vec<usize>,
    pub plan: Vec<(usize, Option<usize>)>,
    pub children: Vec<Vec<usize>>,
    pub roots: Vec<usize>,
}

pub(super) fn native_forest(
    native_work: &[crate::domain::work_item::WorkItem],
    original_order: &[usize],
    indices: &[usize],
    collator: &icu_collator::CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<NativeForest> {
    let mut selected = Vec::with_capacity(indices.len());
    for &index in indices {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        selected.push(
            *original_order.get(index).ok_or_else(|| {
                failure("Product Book work tree does not match the source snapshot")
            })?,
        );
    }
    let plan = super::product_book_work_tree::plan_native_selected(
        native_work,
        &selected,
        collator,
        limit,
        deadline,
    )
    .map_err(failure)?;
    let mut children = vec![Vec::new(); plan.len()];
    let mut roots = Vec::new();
    for (i, (_, parent)) in plan.iter().enumerate() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if let Some(parent) = parent {
            children[*parent].push(i);
        } else {
            roots.push(i);
        }
    }
    Ok(NativeForest {
        selected,
        plan,
        children,
        roots,
    })
}

/// Render a selected work forest directly from the typed snapshot.
#[cfg(test)]
pub(super) fn render_native(
    native_work: &[crate::domain::work_item::WorkItem],
    original_order: &[usize],
    indices: &[usize],
    collator: &icu_collator::CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let forest = native_forest(
        native_work,
        original_order,
        indices,
        collator,
        limit,
        deadline,
    )?;
    render_native_forest(native_work, forest, limit, deadline)
}

pub(super) fn render_native_forest(
    native_work: &[crate::domain::work_item::WorkItem],
    forest: NativeForest,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let NativeForest {
        selected,
        plan,
        mut children,
        roots,
    } = forest;
    struct NativeFrame {
        nodes: Vec<usize>,
        index: usize,
        closes_parent: bool,
    }
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
        legacy: false,
    };
    out.raw("<div class=\"work-list\">")?;
    let mut stack = vec![NativeFrame {
        nodes: roots,
        index: 0,
        closes_parent: false,
    }];
    while let Some(frame) = stack.last_mut() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        if frame.index == frame.nodes.len() {
            let closes_parent = frame.closes_parent;
            stack.pop();
            out.raw("</div>")?;
            if closes_parent {
                out.raw("</div>\n    </div>\n  ")?;
            }
            continue;
        }
        let index = frame.nodes[frame.index];
        frame.index += 1;
        let item = native_work
            .get(selected[plan[index].0])
            .ok_or_else(|| failure("Product Book work tree does not match the source snapshot"))?;
        out.item(
            &item.id,
            &item.title,
            &item.status.to_string(),
            Some(&item.description),
            Some(&item.problem_statement),
            Some(&item.acceptance_criteria),
        )?;
        if children[index].is_empty() {
            out.raw("\n    </div>\n  ")?;
        } else {
            out.raw("<div class=\"child-work\"><div class=\"work-list\">")?;
            stack.push(NativeFrame {
                nodes: std::mem::take(&mut children[index]),
                index: 0,
                closes_parent: true,
            });
        }
    }
    Ok(out.output)
}

pub(super) fn summarize(
    text: &str,
    max_length: usize,
    deadline: Instant,
) -> rquickjs::Result<String> {
    let mut normalized = String::new();
    let mut units = 0_usize;
    let mut pending_space = false;
    let mut ticks = 0_usize;
    for c in text.chars() {
        ticks += 1;
        if ticks >= 4096 {
            ticks = 0;
            if Instant::now() >= deadline {
                return Err(failure("Product Book rendering timed out"));
            }
        }
        if super::product_book_rich_text::js_space(c) {
            if units > 0 {
                pending_space = true;
            }
            continue;
        }
        if pending_space {
            normalized.push(' ');
            units += 1;
            pending_space = false;
        }
        normalized.push(c);
        units += c.len_utf16();
        if units > max_length {
            break;
        }
    }
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    if units <= max_length {
        return Ok(normalized);
    }
    let mut prefix_units = 0;
    let mut end = 0;
    let mut split_surrogate = false;
    for (index, c) in normalized.char_indices() {
        let next = prefix_units + c.len_utf16();
        if next > max_length.saturating_sub(1) {
            if prefix_units < max_length.saturating_sub(1) {
                split_surrogate = true;
            }
            break;
        }
        prefix_units = next;
        end = index + c.len_utf8();
        if prefix_units == max_length.saturating_sub(1) {
            break;
        }
    }
    let mut prefix = normalized[..end].to_owned();
    if split_surrogate {
        prefix.push('\u{fffd}');
    }
    Ok(format!("{}…", prefix.trim_end_matches(' ')))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn typed_work_render_matches_value_forest_and_enforces_bounds() {
        use icu_collator::{options::CollatorOptions, Collator};
        use icu_locale_core::Locale;
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        let mut row = fixture["work_items"][0].clone();
        row["work_item_type"] = "story".into();
        let base: crate::domain::work_item::WorkItem = serde_json::from_value(row).unwrap();
        let mut items = Vec::new();
        for (i, status) in ["done", "blocked", "in_progress", "cancelled"]
            .into_iter()
            .enumerate()
        {
            let mut item = base.clone();
            item.id = format!("work-{}<&", i);
            item.title = format!("Title 😀 & <{}>", i);
            item.status = serde_json::from_value(status.into()).unwrap();
            item.description = if i == 2 {
                " \u{feff} \u{0} note & text".into()
            } else {
                String::new()
            };
            item.problem_statement = format!("Fallback {}", i);
            item.parent_work_item_id = if i == 1 || i == 2 {
                Some("work-0<&".into())
            } else {
                None
            };
            item.sort_order = (3 - i) as i32;
            items.push(item);
        }
        let original_order = [2, 0, 3, 1];
        let selected = vec![0, 1, 3];
        let sorted = original_order
            .iter()
            .map(|&i| items[i].clone())
            .collect::<Vec<_>>();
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
            let expected = render(roots, false, 1024 * 1024, deadline).unwrap();
            let actual = render_native(
                &items,
                &original_order,
                &selected,
                &collator,
                1024 * 1024,
                deadline,
            )
            .unwrap();
            assert_eq!(actual, expected);
            assert_eq!(
                render_native(
                    &items,
                    &original_order,
                    &selected,
                    &collator,
                    actual.len(),
                    deadline
                )
                .unwrap(),
                expected
            );
            assert!(render_native(
                &items,
                &original_order,
                &selected,
                &collator,
                actual.len() - 1,
                deadline
            )
            .is_err());
            assert!(render_native(
                &items,
                &original_order,
                &selected,
                &collator,
                1024 * 1024,
                Instant::now()
            )
            .is_err());
            assert!(render_native(
                &items,
                &original_order,
                &[original_order.len()],
                &collator,
                1024 * 1024,
                deadline
            )
            .is_err());
        });
    }

    #[test]
    fn work_item_lists_match_both_desktop_variants() {
        let model = include_str!("../../../src/features/products/lib/productOverviewModel.ts");
        let presentation = &model[model
            .find("export function getWorkItemPresentation")
            .unwrap()
            ..model
                .find("export function getProductAreaSectionId")
                .unwrap()];
        let book = include_str!("../../../src/features/products/lib/bookExportChapters.ts");
        let book_list = &book[book.find("export function renderBookWorkItemList").unwrap()
            ..book.find("function renderNoteBlock").unwrap()];
        let legacy =
            include_str!("../../../src/features/products/lib/productOverviewBookRenderHelpers.ts");
        let legacy_list = &legacy[legacy
            .find("export function renderBookWorkItemList")
            .unwrap()..];
        let book_text =
            include_str!("../../../src/features/products/lib/bookExportTextRendering.ts");
        let book_text = &book_text[book_text.find("export function summarizeText").unwrap()..];
        let legacy_text =
            include_str!("../../../src/features/products/lib/productOverviewRenderHelpers.ts");
        let legacy_text =
            &legacy_text[legacy_text.find("export function summarizeText").unwrap()..];
        let lists = [
            (book_list, book_text, false),
            (legacy_list, legacy_text, true),
        ];
        for (list, text, is_legacy) in lists {
            let js = format!(
                "{presentation}\n{text}\n{list}\nglobalThis.reference=renderBookWorkItemList;"
            )
            .lines()
            .filter(|line| {
                !line.contains("__aruvi_product_book_work_items")
                    && !line.trim().starts_with("if (native)")
            })
            .collect::<Vec<_>>()
            .join("\n")
            .replace("export function", "function")
            .replace(": WorkItem[\"status\"]", "")
            .replace(": WorkItemPresentation", "")
            .replace(": WorkItemNode[]", "")
            .replace(": WorkItemNode", "")
            .replace(": string", "");
            let runtime = rquickjs::Runtime::new().unwrap();
            let context = rquickjs::Context::full(&runtime).unwrap();
            context.with(|ctx| {
                ctx.eval::<(), _>(js).unwrap();
                let reference: rquickjs::Function = ctx.globals().get("reference").unwrap();
                let titles = ["Work & <item>", "é 😀", "\u{0}\u{ffff}", "'\"", ""];
                let statuses = ["done", "in_progress", "in_planning", "in_validation", "waiting_human_review", "ready_for_review", "blocked", "failed", "draft", "approved", "cancelled", "unknown"];
                let descriptions = ["", " text  \t & value ", "\u{feff}unicode\u{2028}space", "a\u{85}b", "\u{0}<script>"];
                let mut seed = 0x78c344a2_u64;
                fn make_nodes(seed: &mut u64, titles: &[&str], statuses: &[&str], descriptions: &[&str], depth: usize) -> Vec<serde_json::Value> {
                    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let count = ((*seed >> 32) as usize) % 4;
                    (0..count).map(|_| {
                        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                        let title = titles[((*seed >> 32) as usize) % titles.len()];
                        let status = statuses[((*seed >> 40) as usize) % statuses.len()];
                        let description = descriptions[((*seed >> 24) as usize) % descriptions.len()];
                        let children = if depth < 4 { make_nodes(seed, titles, statuses, descriptions, depth + 1) } else { Vec::new() };
                        serde_json::json!({"workItem":{"id":"item-\"-and-&","title":title,"status":status,"description":description,"problem_statement":"fallback & problem","acceptance_criteria":"acceptance"},"children":children})
                    }).collect()
                }
                for _ in 0..1000 {
                    let source = serde_json::to_string(&make_nodes(&mut seed, &titles, &statuses, &descriptions, 0)).unwrap();
                    let nodes = ctx.json_parse(source).unwrap().into_array().unwrap();
                    let expected: String = reference.call((nodes.clone(),)).unwrap();
                    let actual = render(nodes, is_legacy, 4 * 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap();
                    assert_eq!(actual, expected, "legacy: {is_legacy}");
                }
                for length in [278_usize, 279, 280, 281, 560] {
                    let input = serde_json::json!([{"workItem":{"id":"item-\"-and-&","title":"long","status":"done","description":"a".repeat(length),"problem_statement":"","acceptance_criteria":""},"children":[]}]);
                    let nodes = ctx.json_parse(input.to_string()).unwrap().into_array().unwrap();
                    let expected: String = reference.call((nodes.clone(),)).unwrap();
                    assert_eq!(render(nodes, is_legacy, 4096, Instant::now() + Duration::from_secs(2)).unwrap(), expected);
                }
                for length in 275..=282 {
                    for suffix in ["😀x", "😀😀x", " 😀 x", "😀   "] {
                        let input = serde_json::json!([{"workItem":{"id":"item-\"-and-&","title":"unicode","status":"done","description":format!("{}{suffix}", "a".repeat(length)),"problem_statement":"","acceptance_criteria":""},"children":[]}]);
                        let nodes = ctx.json_parse(input.to_string()).unwrap().into_array().unwrap();
                        let expected: String = reference.call((nodes.clone(),)).unwrap();
                        assert_eq!(render(nodes, is_legacy, 4096, Instant::now() + Duration::from_secs(2)).unwrap(), expected);
                    }
                }
                let split = serde_json::json!([{"workItem":{"id":"item-\"-and-&","title":"surrogate","status":"done","description":format!("{}😀x", "a".repeat(278)),"problem_statement":"","acceptance_criteria":""},"children":[]}]);
                let nodes = ctx.json_parse(split.to_string()).unwrap().into_array().unwrap();
                let expected: String = reference.call((nodes.clone(),)).unwrap();
                let actual = render(nodes.clone(), is_legacy, 4096, Instant::now() + Duration::from_secs(1)).unwrap();
                assert_eq!(actual, expected);
                assert!(actual.contains("�…"));
                assert!(render(nodes.clone(), is_legacy, 10, Instant::now() + Duration::from_secs(1)).is_err());
                assert!(render(nodes, is_legacy, 4096, Instant::now()).is_err());
            });
        }
    }
}
