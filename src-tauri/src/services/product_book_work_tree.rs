//! Bounded sorting and parent planning for Product Book work-item trees.
use icu_collator::CollatorBorrowed;
use rquickjs::{Array, Object};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::io::{self, Write};
use std::time::Instant;

struct Item {
    original_index: usize,
    id: String,
    parent: Option<String>,
    sort_order: f64,
    title: String,
    created_at: String,
}

fn failure(message: &'static str) -> rquickjs::Error {
    rquickjs::Error::new_from_js_message("Product Book work tree", "plan", message)
}

/// Read scope and status from the typed snapshot while legacy value-container
/// assembly is being retired. Empty scope IDs have the same meaning as absent
/// IDs in the existing renderer.
pub(super) fn native_scope_and_status(item: &crate::domain::work_item::WorkItem) -> (bool, String) {
    let has_source = item
        .source_node_id
        .as_deref()
        .is_some_and(|id| !id.is_empty())
        && item.source_node_type.is_some();
    let direct = !has_source
        && item.capability_id.as_deref().is_none_or(str::is_empty)
        && item.product_area_id.as_deref().is_none_or(str::is_empty);
    (direct, item.status.to_string())
}

/// Plan directly from the persisted Rust snapshot, without reading work-item
/// fields back from the temporary JavaScript value container.
pub(super) fn plan_native(
    items: &[crate::domain::work_item::WorkItem],
    collator: &CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
) -> Result<Vec<(usize, Option<usize>)>, &'static str> {
    if items.len() > 100_000 {
        return Err("Product Book work tree exceeds the source row limit");
    }
    plan_native_selected(
        items,
        &(0..items.len()).collect::<Vec<_>>(),
        collator,
        limit,
        deadline,
    )
}

/// Plan a scoped subset while retaining indices into the selected sequence.
pub(super) fn plan_native_selected(
    items: &[crate::domain::work_item::WorkItem],
    selected: &[usize],
    collator: &CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
) -> Result<Vec<(usize, Option<usize>)>, &'static str> {
    if selected.len() > 100_000 {
        return Err("Product Book work tree exceeds the source row limit");
    }
    let mut sorted = Vec::with_capacity(selected.len());
    let mut bytes = 0_usize;
    for (original_index, &source_index) in selected.iter().enumerate() {
        let item = items
            .get(source_index)
            .ok_or("Product Book work tree does not match the source snapshot")?;
        if Instant::now() >= deadline {
            return Err("Product Book rendering timed out");
        }
        bytes = bytes
            .checked_add(item.id.len())
            .and_then(|n| n.checked_add(item.parent_work_item_id.as_ref().map_or(0, String::len)))
            .and_then(|n| n.checked_add(item.title.len()))
            .and_then(|n| n.checked_add(item.created_at.len()))
            .ok_or("Product Book work tree exceeds the renderer limit")?;
        if bytes > limit {
            return Err("Product Book work tree exceeds the renderer limit");
        }
        sorted.push(Item {
            original_index,
            id: item.id.clone(),
            parent: item.parent_work_item_id.clone(),
            sort_order: f64::from(item.sort_order),
            title: item.title.clone(),
            created_at: item.created_at.clone(),
        });
    }
    plan_items(sorted, collator, limit, deadline)
}

pub(super) fn plan(
    items: Array<'_>,
    collator: &CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
) -> rquickjs::Result<Vec<(usize, Option<usize>)>> {
    if Instant::now() >= deadline {
        return Err(failure("Product Book rendering timed out"));
    }
    if items.len() > 100_000 {
        return Err(failure(
            "Product Book work tree exceeds the source row limit",
        ));
    }
    let mut sorted = Vec::with_capacity(items.len());
    let mut bytes = 0_usize;
    for i in 0..items.len() {
        if Instant::now() >= deadline {
            return Err(failure("Product Book rendering timed out"));
        }
        let item: Object = items.get(i)?;
        let id: String = item.get("id")?;
        let parent: Option<String> = item.get("parent_work_item_id")?;
        let title: String = item.get("title")?;
        let created_at: String = item.get("created_at")?;
        let sort_order: f64 = item.get("sort_order")?;
        if !sort_order.is_finite() {
            return Err(failure("Product Book work tree has an invalid sort order"));
        }
        bytes = bytes
            .checked_add(id.len())
            .and_then(|n| n.checked_add(parent.as_ref().map_or(0, String::len)))
            .and_then(|n| n.checked_add(title.len()))
            .and_then(|n| n.checked_add(created_at.len()))
            .ok_or_else(|| failure("Product Book work tree exceeds the renderer limit"))?;
        if bytes > limit {
            return Err(failure("Product Book work tree exceeds the renderer limit"));
        }
        sorted.push(Item {
            original_index: i,
            id,
            parent,
            sort_order,
            title,
            created_at,
        });
    }
    plan_items(sorted, collator, limit, deadline).map_err(failure)
}

// Keep sorting and parent planning independent of the value container so the
// remaining export input conversion can move to native Rust incrementally.
fn plan_items(
    mut sorted: Vec<Item>,
    collator: &CollatorBorrowed<'_>,
    limit: usize,
    deadline: Instant,
) -> Result<Vec<(usize, Option<usize>)>, &'static str> {
    if sorted.iter().any(|item| !item.sort_order.is_finite()) {
        return Err("Product Book work tree has an invalid sort order");
    }
    let mut comparisons = 0_usize;
    let mut timed_out = false;
    sorted.sort_by(|left, right| {
        comparisons += 1;
        if comparisons.is_multiple_of(256) && Instant::now() >= deadline {
            timed_out = true;
        }
        // Keep the ordering consistent even after the deadline expires; changing
        // the comparator mid-sort could make the sort panic. Reject afterward.
        left.sort_order
            .partial_cmp(&right.sort_order)
            .unwrap_or(Ordering::Equal)
            .then_with(|| collator.compare(&left.title, &right.title))
            .then_with(|| collator.compare(&left.created_at, &right.created_at))
    });
    if timed_out || Instant::now() >= deadline {
        return Err("Product Book rendering timed out");
    }
    let mut positions = HashMap::with_capacity(sorted.len());
    for (position, item) in sorted.iter().enumerate() {
        if Instant::now() >= deadline {
            return Err("Product Book rendering timed out");
        }
        if positions.insert(item.id.as_str(), position).is_some() {
            return Err("Product Book work tree has duplicate IDs");
        }
    }
    let mut plan = Vec::with_capacity(sorted.len());
    for item in &sorted {
        if Instant::now() >= deadline {
            return Err("Product Book rendering timed out");
        }
        let parent = item
            .parent
            .as_deref()
            .filter(|id| !id.is_empty())
            .and_then(|id| positions.get(id).copied());
        plan.push((item.original_index, parent));
    }
    // Keep the prior serialized-plan size bound without allocating and parsing
    // a JSON string on each production call.
    let mut counter = BoundedCounter { count: 0, limit };
    serde_json::to_writer(&mut counter, &plan)
        .map_err(|_| "Product Book work tree exceeds the renderer limit")?;
    if Instant::now() >= deadline {
        return Err("Product Book rendering timed out");
    }
    Ok(plan)
}

struct BoundedCounter {
    count: usize,
    limit: usize,
}
impl Write for BoundedCounter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.limit.saturating_sub(self.count) {
            return Err(io::Error::other("Product Book work plan exceeds its limit"));
        }
        self.count += bytes.len();
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use icu_collator::{options::CollatorOptions, Collator};
    use icu_locale_core::Locale;
    use std::time::Duration;

    #[test]
    fn typed_snapshot_plan_matches_value_plan_and_enforces_limits() {
        let source: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        let mut row = source["work_items"][0].clone();
        row["work_item_type"] = "story".into();
        let base: crate::domain::work_item::WorkItem = serde_json::from_value(row).unwrap();
        let mut rows = Vec::new();
        for i in 0..2102 {
            let mut item = base.clone();
            item.id = format!("work-{i}");
            item.parent_work_item_id = if i == 0 {
                None
            } else {
                Some(format!("work-{}", i - 1))
            };
            item.title = ["Ångström", "Zebra", "İstanbul"][i % 3].into();
            item.sort_order = (i % 7) as i32;
            rows.push(item);
        }
        let locale: Locale = "sv-SE".parse().unwrap();
        let collator = Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let array = ctx
                .json_parse(serde_json::to_string(&rows).unwrap())
                .unwrap()
                .into_array()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            assert_eq!(
                plan_native(&rows, &collator, 8 * 1024 * 1024, deadline).unwrap(),
                plan(array, &collator, 8 * 1024 * 1024, deadline).unwrap()
            );
            let selection = [7_usize, 0, 3, 2];
            let values = selection
                .iter()
                .map(|&i| rows[i].clone())
                .collect::<Vec<_>>();
            let array = ctx
                .json_parse(serde_json::to_string(&values).unwrap())
                .unwrap()
                .into_array()
                .unwrap();
            assert_eq!(
                plan_native_selected(&rows, &selection, &collator, 8 * 1024 * 1024, deadline)
                    .unwrap(),
                plan(array, &collator, 8 * 1024 * 1024, deadline).unwrap()
            );
            assert!(plan_native_selected(
                &rows,
                &[rows.len()],
                &collator,
                8 * 1024 * 1024,
                deadline
            )
            .is_err());
            assert!(
                plan_native_selected(&rows, &[0, 0], &collator, 8 * 1024 * 1024, deadline).is_err()
            );
            assert!(plan_native_selected(
                &rows,
                &selection,
                &collator,
                8 * 1024 * 1024,
                Instant::now()
            )
            .is_err());
            assert!(plan_native(&rows, &collator, 10, deadline).is_err());
            assert!(plan_native(&rows, &collator, 8 * 1024 * 1024, Instant::now()).is_err());
            rows[1].id = rows[0].id.clone();
            assert!(plan_native(&rows, &collator, 8 * 1024 * 1024, deadline).is_err());
        });
    }

    #[test]
    fn native_plan_orders_items_and_resolves_parents() {
        let locale: Locale = "en-US".parse().unwrap();
        let collator = Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
        let item = |original_index, id: &str, parent: Option<&str>, sort_order| Item {
            original_index,
            id: id.into(),
            parent: parent.map(str::to_owned),
            sort_order,
            title: id.into(),
            created_at: "2024-01-01".into(),
        };
        let rows = vec![
            item(0, "child", Some("parent"), 1.0),
            item(1, "parent", None, 0.0),
        ];
        assert_eq!(
            plan_items(
                rows,
                &collator,
                1024,
                Instant::now() + Duration::from_secs(2)
            )
            .unwrap(),
            vec![(1, None), (0, Some(0))]
        );
    }

    #[test]
    fn plan_preserves_exact_serialized_size_limit() {
        let locale: Locale = "en-US".parse().unwrap();
        let collator = Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let rows = ctx.json_parse(r#"[{"id":"x","parent_work_item_id":null,"sort_order":0,"title":"","created_at":""}]"#).unwrap().into_array().unwrap();
            let expected = vec![(0_usize, None::<usize>)];
            let size = serde_json::to_vec(&expected).unwrap().len();
            assert_eq!(plan(rows.clone(), &collator, size, Instant::now()+Duration::from_secs(2)).unwrap(), expected);
            assert!(plan(rows, &collator, size-1, Instant::now()+Duration::from_secs(2)).is_err());
        });
    }

    #[test]
    fn deep_tree_plan_is_iterative() {
        let locale: Locale = "en-US".parse().unwrap();
        let collator = Collator::try_new(locale.into(), CollatorOptions::default()).unwrap();
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let rows = (0..10_000).map(|i| serde_json::json!({
                "id": format!("id-{i}"), "parent_work_item_id": if i == 0 { None } else { Some(format!("id-{}", i-1)) },
                "sort_order": i, "title": "story", "created_at": "2024-01-01"
            })).collect::<Vec<_>>();
            let array = ctx.json_parse(serde_json::to_string(&rows).unwrap()).unwrap().into_array().unwrap();
            let plan = plan(array, &collator, 8*1024*1024, Instant::now()+Duration::from_secs(5)).unwrap();
            assert_eq!(plan.len(), 10_000);
            for (i, (index, parent)) in plan.into_iter().enumerate() {
                assert_eq!(index, i);
                assert_eq!(parent, i.checked_sub(1));
            }
        });
    }

    #[test]
    fn work_tree_matches_desktop_sort_and_parenting() {
        let source = include_str!("../../../src/features/products/lib/productOverviewModel.ts");
        let source = &source[source.find("export function sortWorkItems").unwrap()
            ..source.find("export function countCapabilities").unwrap()];
        let hook_start = source.find("  const native =").unwrap();
        let hook_end = source.find("  if (workItems.length === 0)").unwrap();
        let source = format!("{}{}", &source[..hook_start], &source[hook_end..])
            .replace("new Map<string, WorkItem[]>()", "new Map()")
            .replace("export function", "function")
            .replace(": WorkItemNode[]", "")
            .replace(": WorkItemNode", "")
            .replace(": WorkItem[]", "")
            .replace(": WorkItem", "");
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
                    match oracle_collator.compare(&left, &right) { Ordering::Less => -1, Ordering::Equal => 0, Ordering::Greater => 1 }
                }).unwrap();
                ctx.globals().set("compare", compare).unwrap();
                ctx.eval::<(), _>("String.prototype.localeCompare = function(other) { return compare(String(this),String(other)); };").unwrap();
                ctx.eval::<(), _>(format!("{source}\nfunction expected(items) {{ return JSON.stringify(buildScopedWorkItemTree(items)); }}\nfunction actual(items, planJson) {{ const p=JSON.parse(planJson), nodes=p.map(([i])=>({{workItem:items[i],children:[]}})), roots=[]; p.forEach(([,parent],i)=>parent===null?roots.push(nodes[i]):nodes[parent].children.push(nodes[i])); return JSON.stringify(roots); }}")).unwrap();
                let expected: rquickjs::Function = ctx.globals().get("expected").unwrap();
                let actual: rquickjs::Function = ctx.globals().get("actual").unwrap();
                let names=["Zebra", "apple", "Ångström", "İstanbul", "é", "same"];
                let dates=["2024-01-01", "2024-02-01", "é", "same"];
                let mut state = 0x12345678_u64;
                for case in 0..1000 {
                    let mut rows=Vec::new();
                    for i in 0..(case % 24) {
                        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
                        let parent=match (state >> 32) % 6 {
                            0 => None,
                            1 => Some("outside".to_string()),
                            2 => Some(format!("id-{i}")),
                            _ if i > 0 => Some(format!("id-{}", (state as usize) % i)),
                            _ => None,
                        };
                        rows.push(serde_json::json!({"id":format!("id-{i}"),"parent_work_item_id":parent,"sort_order":((state >> 24) % 5) as i32-2,"title":names[(state as usize)%names.len()],"created_at":dates[((state >> 16) as usize)%dates.len()]}));
                    }
                    let array=ctx.json_parse(serde_json::to_string(&rows).unwrap()).unwrap().into_array().unwrap();
                    let wanted: String=expected.call((array.clone(),)).unwrap();
                    let result=plan(array.clone(), &collator, 1024*1024, Instant::now()+Duration::from_secs(2)).unwrap();
                    let found: String=actual.call((array.clone(),serde_json::to_string(&result).unwrap())).unwrap();
                    assert_eq!(found,wanted,"{language}, case {case}");
                    assert!(plan(array, &collator, 1024*1024, Instant::now()).is_err());
                }
                let duplicate=ctx.json_parse(r#"[{"id":"x","parent_work_item_id":null,"sort_order":0,"title":"a","created_at":"a"},{"id":"x","parent_work_item_id":null,"sort_order":0,"title":"a","created_at":"a"}]"#).unwrap().into_array().unwrap();
                assert!(plan(duplicate.clone(), &collator, 1024*1024, Instant::now()+Duration::from_secs(2)).is_err());
                assert!(plan(duplicate, &collator, 0, Instant::now()+Duration::from_secs(2)).is_err());
            });
        }
    }
}
