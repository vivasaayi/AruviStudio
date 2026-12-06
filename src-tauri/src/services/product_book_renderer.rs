use crate::error::AppError;
use crate::persistence::product_book_repo::ProductBookSource;
use icu_collator::{options::CollatorOptions, Collator, CollatorBorrowed};
use icu_locale_core::Locale;
#[cfg(test)]
use rquickjs::Function;
use rquickjs::{Context, Object, Runtime};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::SqlitePool;
use std::io::{self, Write};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

// The bundled desktop renderer is retained only as a test comparison oracle.
#[cfg(test)]
const RENDERER: &str = include_str!("../../resources/product_book_renderer.js");
const MAX_INPUT_BYTES: usize = 64 * 1024 * 1024;
const MAX_RUNTIME_BYTES: usize = 256 * 1024 * 1024;
const MAX_RENDER_TIME: Duration = Duration::from_secs(30);
static RENDER_SLOTS: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();

#[derive(Clone, Copy)]
pub(super) struct RenderBudget {
    pub limit: usize,
    pub deadline: Instant,
}

pub(super) struct NativeHierarchy<'a> {
    pub roots: Option<&'a [crate::domain::product::HierarchyTreeNode]>,
    pub areas: Option<&'a [crate::domain::product::ProductAreaTree]>,
    pub product: Option<&'a crate::domain::product::Product>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ProductBookFormat {
    Docs,
    Book,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ProductBookRenderMode {
    Web,
    Print,
    Epub,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub enum ProductBookTrim {
    #[serde(rename = "trade-6x9")]
    Trade,
    #[serde(rename = "a5")]
    A5,
    #[serde(rename = "us-letter")]
    UsLetter,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TrimPreset {
    pub id: String,
    pub label: String,
    pub description: String,
    pub page_width: String,
    pub page_height: String,
    pub content_width: String,
    pub margin_top: String,
    pub margin_right: String,
    pub margin_bottom: String,
    pub margin_left: String,
    #[serde(flatten)]
    extra: std::collections::BTreeMap<String, Value>,
}
impl TrimPreset {
    pub(super) fn field(&self, key: &str) -> Option<&str> {
        Some(match key {
            "label" => &self.label,
            "description" => &self.description,
            "pageWidth" => &self.page_width,
            "pageHeight" => &self.page_height,
            "contentWidth" => &self.content_width,
            "marginTop" => &self.margin_top,
            "marginRight" => &self.margin_right,
            "marginBottom" => &self.margin_bottom,
            "marginLeft" => &self.margin_left,
            _ => return None,
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RenderRequest<'a> {
    source: &'a ProductBookSource,
    format: ProductBookFormat,
    render_mode: ProductBookRenderMode,
    trim_preset: ProductBookTrim,
}

/// Limit concurrent snapshots and runtimes, and keep CPU work off async workers.
#[cfg(test)]
pub async fn render_product_book_for_product(
    pool: &SqlitePool,
    product_id: &str,
    format: ProductBookFormat,
    render_mode: ProductBookRenderMode,
    trim_preset: ProductBookTrim,
) -> Result<Value, AppError> {
    render_product_book_for_product_with_locale(
        pool,
        product_id,
        format,
        render_mode,
        trim_preset,
        None,
    )
    .await
}

pub async fn render_product_book_for_product_with_locale(
    pool: &SqlitePool,
    product_id: &str,
    format: ProductBookFormat,
    render_mode: ProductBookRenderMode,
    trim_preset: ProductBookTrim,
    locale: Option<String>,
) -> Result<Value, AppError> {
    if matches!(format, ProductBookFormat::Docs)
        && !matches!(render_mode, ProductBookRenderMode::Web)
    {
        return Err(AppError::Validation(
            "Docs output supports web mode only".into(),
        ));
    }
    let permit = RENDER_SLOTS
        .get_or_init(|| Arc::new(tokio::sync::Semaphore::new(2)))
        .clone()
        .acquire_owned()
        .await
        .map_err(|_| AppError::Internal("Product Book renderer unavailable".into()))?;
    let source =
        crate::persistence::product_book_repo::get_product_book_source(pool, product_id).await?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let mut result = render_product_book_with_locale(
            &source,
            format,
            render_mode,
            trim_preset,
            locale.as_deref(),
        )?;
        result
            .as_object_mut()
            .ok_or_else(|| {
                AppError::Internal("Product Book renderer returned invalid output".into())
            })?
            .insert(
                "productName".into(),
                Value::String(source.tree.product.name.clone()),
            );
        Ok(result)
    })
    .await
    .map_err(|e| AppError::Internal(format!("Product Book renderer task failed: {e}")))?
}

#[cfg(test)]
pub fn render_product_book(
    source: &ProductBookSource,
    format: ProductBookFormat,
    render_mode: ProductBookRenderMode,
    trim_preset: ProductBookTrim,
) -> Result<Value, AppError> {
    render_product_book_with_locale(source, format, render_mode, trim_preset, None)
}

fn render_product_book_with_locale(
    source: &ProductBookSource,
    format: ProductBookFormat,
    render_mode: ProductBookRenderMode,
    trim_preset: ProductBookTrim,
    locale: Option<&str>,
) -> Result<Value, AppError> {
    if matches!(format, ProductBookFormat::Docs)
        && !matches!(render_mode, ProductBookRenderMode::Web)
    {
        return Err(AppError::Validation(
            "Docs output supports web mode only".into(),
        ));
    }
    // Preserve the original full-source JSON budget without copying source data
    // into the temporary value container.
    validate_input_size(
        &RenderRequest {
            source,
            format,
            render_mode,
            trim_preset,
        },
        MAX_INPUT_BYTES,
    )?;
    render_source_native(source, format, render_mode, trim_preset, locale)
}

struct InputCounter {
    count: usize,
    limit: usize,
    exceeded: bool,
}
impl Write for InputCounter {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        if input.len() > self.limit.saturating_sub(self.count) {
            self.exceeded = true;
            return Err(io::Error::other(
                "Product Book source exceeds the renderer input limit",
            ));
        }
        self.count += input.len();
        Ok(input.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn validate_input_size<T: Serialize>(value: &T, limit: usize) -> Result<(), AppError> {
    let mut writer = InputCounter {
        count: 0,
        limit,
        exceeded: false,
    };
    if let Err(error) = serde_json::to_writer(&mut writer, value) {
        return if writer.exceeded {
            Err(AppError::Validation(
                "Product Book source exceeds the renderer input limit".into(),
            ))
        } else {
            Err(error.into())
        };
    }
    Ok(())
}

struct BoundedWriter {
    bytes: Vec<u8>,
    limit: usize,
    exceeded: bool,
}

impl Write for BoundedWriter {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        if input.len() > self.limit.saturating_sub(self.bytes.len()) {
            self.exceeded = true;
            return Err(io::Error::other(
                "Product Book source exceeds the renderer input limit",
            ));
        }
        self.bytes.extend_from_slice(input);
        Ok(input.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct SizeCounter {
    count: usize,
    limit: usize,
}
impl Write for SizeCounter {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        if input.len() > self.limit.saturating_sub(self.count) {
            return Err(io::Error::other(
                "Product Book result exceeds the renderer limit",
            ));
        }
        self.count += input.len();
        Ok(input.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(super) fn check_serialized_size<T: Serialize>(
    value: &T,
    limit: usize,
) -> Result<(), serde_json::Error> {
    serde_json::to_writer(&mut SizeCounter { count: 0, limit }, value)
}

pub(super) fn serialize_bounded<T: Serialize>(value: &T, limit: usize) -> Result<String, AppError> {
    let mut writer = BoundedWriter {
        bytes: Vec::new(),
        limit,
        exceeded: false,
    };
    if let Err(error) = serde_json::to_writer(&mut writer, value) {
        return if writer.exceeded {
            Err(AppError::Validation(
                "Product Book source exceeds the renderer input limit".into(),
            ))
        } else {
            Err(error.into())
        };
    }
    String::from_utf8(writer.bytes)
        .map_err(|_| AppError::Internal("Product Book serialization returned invalid UTF-8".into()))
}

#[cfg(test)]
fn render_request(request: &str) -> Result<Value, AppError> {
    render_request_with_locale(request, None)
}

fn book_collator(locale: Option<&str>) -> Result<CollatorBorrowed<'static>, AppError> {
    let locale = locale.unwrap_or("en-US");
    if locale.len() > 64 {
        return Err(AppError::Validation(
            "Product Book locale must be at most 64 bytes".into(),
        ));
    }
    let locale: Locale = locale.parse().map_err(|_| {
        AppError::Validation("Product Book locale must be a valid BCP 47 tag".into())
    })?;
    Collator::try_new(locale.into(), CollatorOptions::default())
        .map_err(|_| AppError::Validation("Product Book locale is not supported".into()))
}

#[cfg(test)]
fn render_request_with_locale(request: &str, locale: Option<&str>) -> Result<Value, AppError> {
    render_request_with_locale_and_assembly(request, locale, true)
}

#[cfg(test)]
fn render_request_with_locale_and_assembly(
    request: &str,
    locale: Option<&str>,
    native_assembly: bool,
) -> Result<Value, AppError> {
    if request.len() > MAX_INPUT_BYTES {
        return Err(AppError::Validation(
            "Product Book source exceeds the renderer input limit".into(),
        ));
    }
    if native_assembly {
        return render_request_direct(request, locale, None, false, None, None, false);
    }
    #[cfg(test)]
    {
        render_request_oracle(request, locale)
    }
    #[cfg(not(test))]
    {
        Err(AppError::Internal(
            "Product Book comparison renderer is unavailable".into(),
        ))
    }
}

#[cfg(test)]
fn render_request_oracle(request: &str, locale: Option<&str>) -> Result<Value, AppError> {
    let native_assembly = false;
    let collator = book_collator(locale)?;
    let index_collator = book_collator(locale)?;
    let work_collator = book_collator(locale)?;
    let chapter_collator = book_collator(locale)?;
    let docs_collator = book_collator(locale)?;
    let assembly_collator = book_collator(locale)?;
    let docs_assembly_collator = book_collator(locale)?;
    let runtime = Runtime::new()
        .map_err(|e| AppError::Internal(format!("Product Book runtime unavailable: {e}")))?;
    runtime.set_memory_limit(MAX_RUNTIME_BYTES);
    runtime.set_max_stack_size(1024 * 1024);
    let deadline = Instant::now() + MAX_RENDER_TIME;
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    let context = Context::full(&runtime)
        .map_err(|e| AppError::Internal(format!("Product Book context unavailable: {e}")))?;
    let output: String = context.with(|ctx| {
        let compare = Function::new(ctx.clone(), move |left: String, right: String| -> i32 {
            match collator.compare(&left, &right) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            }
        })?;
        ctx.globals().set("__aruvi_product_book_compare", compare)?;
        let inline = Function::new(ctx.clone(), move |text: String| -> rquickjs::Result<String> {
            super::product_book_inline::render(&text, MAX_RUNTIME_BYTES, deadline)
                .map_err(|message| rquickjs::Error::new_from_js_message("string", "Product Book inline HTML", message))
        })?;
        ctx.globals().set("__aruvi_product_book_inline", inline)?;
        let rich_text = Function::new(ctx.clone(), move |text: String| -> rquickjs::Result<String> {
            super::product_book_rich_text::render(&text, MAX_RUNTIME_BYTES, deadline)
                .map_err(|message| rquickjs::Error::new_from_js_message("string", "Product Book rich-text HTML", message))
        })?;
        ctx.globals().set("__aruvi_product_book_rich_text", rich_text)?;
        let contents = Function::new(ctx.clone(), move |nodes: rquickjs::Array| -> rquickjs::Result<String> {
            super::product_book_toc::contents(nodes, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_contents", contents)?;
        let sidebar = Function::new(ctx.clone(), move |name: String, nodes: rquickjs::Array| -> rquickjs::Result<String> {
            super::product_book_toc::sidebar(&name, nodes, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_sidebar", sidebar)?;
        let index = Function::new(ctx.clone(), move |nodes: rquickjs::Array| -> rquickjs::Result<String> {
            super::product_book_toc::index(nodes, &index_collator, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_index", index)?;
        let toc_items = Function::new(ctx.clone(), move |nodes: rquickjs::Array, has_work: bool, back_matter: bool| -> rquickjs::Result<String> {
            super::product_book_toc::items(nodes, has_work, back_matter, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_toc_items", toc_items)?;
        if native_assembly {
            let docs_toc_items = Function::new(ctx.clone(), move |nodes: rquickjs::Array, has_work: bool| -> rquickjs::Result<String> {
                super::product_book_toc::docs_items(nodes, has_work, MAX_RUNTIME_BYTES, deadline)
            })?;
            ctx.globals().set("__aruvi_product_docs_toc_items", docs_toc_items)?;
        }
        let toc_tree = Function::new(ctx.clone(), move |items: rquickjs::Array| -> rquickjs::Result<String> {
            super::product_book_toc::tree(items, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_toc_tree", toc_tree)?;
        let work_items = Function::new(ctx.clone(), move |nodes: rquickjs::Array, legacy: bool| -> rquickjs::Result<String> {
            super::product_book_work_items::render(nodes, legacy, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_work_items", work_items)?;
        let work_tree = Function::new(ctx.clone(), move |items: rquickjs::Array| -> rquickjs::Result<String> {
            let plan = super::product_book_work_tree::plan(items, &work_collator, MAX_RUNTIME_BYTES, deadline)?;
            serialize_bounded(&plan, MAX_RUNTIME_BYTES)
                .map_err(|_| rquickjs::Error::new_from_js_message("plan", "Product Book", "Work tree exceeds the renderer limit"))
        })?;
        ctx.globals().set("__aruvi_product_book_work_tree", work_tree)?;
        let chapter = Function::new(ctx.clone(), move |input: rquickjs::Object| -> rquickjs::Result<String> {
            super::product_book_chapter::render(input, &chapter_collator, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_chapter", chapter)?;
        let docs_chapter = Function::new(ctx.clone(), move |input: rquickjs::Object| -> rquickjs::Result<String> {
            super::product_docs_chapter::render(input, &docs_collator, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_docs_chapter", docs_chapter)?;
        if native_assembly {
            let docs_assembly = Function::new(ctx.clone(), move |input: rquickjs::Object| -> rquickjs::Result<String> {
                super::product_docs_assembly::render(input, &docs_assembly_collator, MAX_RUNTIME_BYTES, deadline, None, None, None)
            })?;
            ctx.globals().set("__aruvi_product_docs_assembly", docs_assembly)?;
            let assembly = Function::new(ctx.clone(), move |input: rquickjs::Object| -> rquickjs::Result<String> {
                let result = super::product_book_assembly::render(input, &assembly_collator, MAX_RUNTIME_BYTES, deadline, None, None, None)?;
                super::product_book_renderer::serialize_bounded(&result, MAX_RUNTIME_BYTES)
                    .map_err(|_| rquickjs::Error::new_from_js_message("assembly", "Product Book", "Result exceeds renderer limit"))
            })?;
            ctx.globals().set("__aruvi_product_book_assembly", assembly)?;
        }
        let reference_uri = Function::new(ctx.clone(), move |uri: String, mode: String| -> rquickjs::Result<String> {
            super::product_book_references::uri(&uri, &mode, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_reference_uri", reference_uri)?;
        let references = Function::new(ctx.clone(), move |refs: rquickjs::Array, mode: String| -> rquickjs::Result<String> {
            super::product_book_references::render(refs, &mode, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_references", references)?;
        let filter = Function::new(ctx.clone(), move |id: String, nodes: rquickjs::Array, refs: rquickjs::Array| -> rquickjs::Result<String> {
            super::product_book_references::filter(&id, nodes, refs, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_filter_references", filter)?;
        let atlas = Function::new(ctx.clone(), move |id: String, name: String, nodes: rquickjs::Array, refs: rquickjs::Array| -> rquickjs::Result<String> {
            super::product_book_references::atlas(&id, &name, nodes, refs, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_reference_atlas", atlas)?;
        let back_matter = Function::new(ctx.clone(), move |input: rquickjs::Object| -> rquickjs::Result<String> {
            super::product_book_back_matter::render(input, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_back_matter", back_matter)?;
        let front_matter = Function::new(ctx.clone(), move |input: rquickjs::Object| -> rquickjs::Result<String> {
            super::product_book_front_matter::render(input, MAX_RUNTIME_BYTES, deadline)
        })?;
        ctx.globals().set("__aruvi_product_book_front_matter", front_matter)?;
        ctx.eval::<(), _>("String.prototype.localeCompare = function(other) { return __aruvi_product_book_compare(String(this), String(other)); };")?;
        ctx.eval::<(), _>(RENDERER)?;
        let api: Object = ctx.globals().get("AruviProductBook")?;
        let function: Function = api.get("renderJson")?;
        function.call((request,))
    }).map_err(|e| AppError::Internal(format!("Product Book rendering failed: {e}")))?;
    serde_json::from_str(&output).map_err(Into::into)
}

fn trim_presets() -> &'static [TrimPreset] {
    static TRIMS: OnceLock<Vec<TrimPreset>> = OnceLock::new();
    TRIMS.get_or_init(|| {
        serde_json::from_str(include_str!("../../resources/product_book_trims.json"))
            .expect("valid Product Book trim presets")
    })
}

fn render_source_native(
    source: &ProductBookSource,
    format: ProductBookFormat,
    mode: ProductBookRenderMode,
    trim: ProductBookTrim,
    locale: Option<&str>,
) -> Result<Value, AppError> {
    let collator = book_collator(locale)?;
    let deadline = Instant::now() + MAX_RENDER_TIME;
    if matches!(format, ProductBookFormat::Book) {
        let mode = match mode {
            ProductBookRenderMode::Web => "web",
            ProductBookRenderMode::Print => "print",
            ProductBookRenderMode::Epub => "epub",
        };
        let trim_id = match trim {
            ProductBookTrim::Trade => "trade-6x9",
            ProductBookTrim::A5 => "a5",
            ProductBookTrim::UsLetter => "us-letter",
        };
        let trim = trim_presets()
            .iter()
            .find(|item| item.id == trim_id)
            .or_else(|| trim_presets().first())
            .ok_or_else(|| AppError::Internal("No Product Book trim presets".into()))?;
        let generated_at = format_generation_time(chrono::Local::now());
        let rendered = super::product_book_assembly::render_native(
            source,
            &collator,
            RenderBudget {
                limit: MAX_RUNTIME_BYTES,
                deadline,
            },
            trim,
            mode,
            &generated_at,
        )
        .map_err(|e| AppError::Internal(format!("Product Book rendering failed: {e}")))?;
        return Ok(serde_json::json!({
            "html": rendered.html,
            "tocItems": rendered.toc_items,
            "trimPreset": trim,
        }));
    }
    let runtime = Runtime::new()
        .map_err(|e| AppError::Internal(format!("Product Book runtime unavailable: {e}")))?;
    runtime.set_memory_limit(MAX_RUNTIME_BYTES);
    runtime.set_max_stack_size(1024 * 1024);
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    // Production only uses objects and arrays as temporary assembly containers;
    // the richer context is reserved for the desktop comparison oracle.
    let context = Context::base(&runtime)
        .map_err(|e| AppError::Internal(format!("Product Book context unavailable: {e}")))?;
    context
        .with(|ctx| -> rquickjs::Result<Value> {
            let tree = Object::new(ctx.clone())?;
            tree.set("roots", rquickjs::Array::new(ctx.clone())?)?;
            tree.set("product_areas", rquickjs::Array::new(ctx.clone())?)?;
            let input = Object::new(ctx.clone())?;
            input.set("tree", tree)?;
            input.set("workItems", rquickjs::Array::new(ctx.clone())?)?;
            input.set("references", rquickjs::Array::new(ctx.clone())?)?;
            input.set("workValuesOmitted", true)?;
            input.set("referenceValuesOmitted", true)?;
            input.set("areaValuesOmitted", true)?;
            input.set("rootValuesOmitted", true)?;
            input.set("generatedAt", format_generation_time(chrono::Local::now()))?;
            let work = Some(source.work_items.as_slice());
            let refs = Some(source.references.as_slice());
            let roots = Some(source.tree.roots.as_slice());
            let areas = Some(source.tree.product_areas.as_slice());
            let product = Some(&source.tree.product);
            match format {
                ProductBookFormat::Docs => {
                    let html = super::product_docs_assembly::render_with_product(
                        input,
                        &collator,
                        RenderBudget {
                            limit: MAX_RUNTIME_BYTES,
                            deadline,
                        },
                        work,
                        refs,
                        NativeHierarchy {
                            roots,
                            areas,
                            product,
                        },
                    )?;
                    Ok(serde_json::json!({"html": html}))
                }
                ProductBookFormat::Book => unreachable!("Book output is rendered above"),
            }
        })
        .map_err(|e| AppError::Internal(format!("Product Book rendering failed: {e}")))
}

// Assemble directly in Rust. QuickJS remains as the bounded value container
// used by the existing assembly code; the desktop renderer is test-only.
#[cfg(test)]
fn render_request_direct(
    request: &str,
    locale: Option<&str>,
    native_work: Option<&[crate::domain::work_item::WorkItem]>,
    work_values_omitted: bool,
    native_refs: Option<&[crate::domain::product::ProductReference]>,
    native_roots: Option<&[crate::domain::product::HierarchyTreeNode]>,
    refs_values_omitted: bool,
) -> Result<Value, AppError> {
    render_request_direct_with_areas(
        request,
        locale,
        native_work,
        work_values_omitted,
        native_refs,
        native_roots,
        refs_values_omitted,
        None,
        false,
        false,
    )
}

#[cfg(test)]
#[expect(
    clippy::too_many_arguments,
    reason = "The test helper varies independent native-data and omission combinations"
)]
fn render_request_direct_with_areas(
    request: &str,
    locale: Option<&str>,
    native_work: Option<&[crate::domain::work_item::WorkItem]>,
    work_values_omitted: bool,
    native_refs: Option<&[crate::domain::product::ProductReference]>,
    native_roots: Option<&[crate::domain::product::HierarchyTreeNode]>,
    refs_values_omitted: bool,
    native_areas: Option<&[crate::domain::product::ProductAreaTree]>,
    area_values_omitted: bool,
    root_values_omitted: bool,
) -> Result<Value, AppError> {
    render_request_direct_with_product(
        request,
        locale,
        native_work,
        work_values_omitted,
        native_refs,
        native_roots,
        refs_values_omitted,
        native_areas,
        area_values_omitted,
        root_values_omitted,
        None,
        false,
    )
}

#[cfg(test)]
#[expect(
    clippy::too_many_arguments,
    reason = "The test helper varies independent native-data and omission combinations"
)]
fn render_request_direct_with_product(
    request: &str,
    locale: Option<&str>,
    native_work: Option<&[crate::domain::work_item::WorkItem]>,
    work_values_omitted: bool,
    native_refs: Option<&[crate::domain::product::ProductReference]>,
    native_roots: Option<&[crate::domain::product::HierarchyTreeNode]>,
    refs_values_omitted: bool,
    native_areas: Option<&[crate::domain::product::ProductAreaTree]>,
    area_values_omitted: bool,
    root_values_omitted: bool,
    native_product: Option<&crate::domain::product::Product>,
    product_values_omitted: bool,
) -> Result<Value, AppError> {
    let collator = book_collator(locale)?;
    let runtime = Runtime::new()
        .map_err(|e| AppError::Internal(format!("Product Book runtime unavailable: {e}")))?;
    runtime.set_memory_limit(MAX_RUNTIME_BYTES);
    runtime.set_max_stack_size(1024 * 1024);
    let deadline = Instant::now() + MAX_RENDER_TIME;
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    let context = Context::full(&runtime)
        .map_err(|e| AppError::Internal(format!("Product Book context unavailable: {e}")))?;
    let trims = trim_presets();
    context
        .with(|ctx| -> rquickjs::Result<Value> {
            let request = ctx
                .json_parse(request.to_owned())?
                .into_object()
                .ok_or_else(|| {
                    rquickjs::Error::new_from_js_message(
                        "request",
                        "Product Book",
                        "Expected an object",
                    )
                })?;
            let source: Object = request.get("source")?;
            let tree: Object = source.get("tree")?;
            let product: Option<Object> = tree.get("product")?;
            if (product_values_omitted && (product.is_some() || native_product.is_none()))
                || (!product_values_omitted && product.is_none())
            {
                return Err(rquickjs::Error::new_from_js_message(
                    "product",
                    "Product Book",
                    "Product does not match the source snapshot",
                ));
            }
            let work: rquickjs::Array = source.get("work_items")?;
            let references: rquickjs::Array = source.get("references")?;
            let format: String = request.get("format")?;
            let input = Object::new(ctx.clone())?;
            if let Some(product) = product {
                input.set("product", product)?;
            }
            input.set("tree", tree)?;
            input.set("workItems", work)?;
            input.set("workValuesOmitted", work_values_omitted)?;
            input.set("references", references)?;
            input.set("referenceValuesOmitted", refs_values_omitted)?;
            input.set("areaValuesOmitted", area_values_omitted)?;
            input.set("rootValuesOmitted", root_values_omitted)?;
            input.set("generatedAt", format_generation_time(chrono::Local::now()))?;
            match format.as_str() {
                "docs" => {
                    let html = super::product_docs_assembly::render_with_product(
                        input,
                        &collator,
                        RenderBudget {
                            limit: MAX_RUNTIME_BYTES,
                            deadline,
                        },
                        native_work,
                        native_refs,
                        NativeHierarchy {
                            roots: native_roots,
                            areas: native_areas,
                            product: native_product,
                        },
                    )?;
                    Ok(serde_json::json!({"html": html}))
                }
                "book" => {
                    let mode: Option<String> = request.get("renderMode")?;
                    let trim_id: Option<String> = request.get("trimPreset")?;
                    let trim = trims
                        .iter()
                        .find(|item| Some(item.id.as_str()) == trim_id.as_deref())
                        .or_else(|| trims.first())
                        .ok_or_else(|| {
                            rquickjs::Error::new_from_js_message(
                                "trims",
                                "Product Book",
                                "No trim presets",
                            )
                        })?;
                    input.set("renderMode", mode.as_deref().unwrap_or("web"))?;
                    input.set("includeFrontMatter", true)?;
                    input.set("includeBackMatter", true)?;
                    let rendered = super::product_book_assembly::render_with_product(
                        input,
                        &collator,
                        RenderBudget {
                            limit: MAX_RUNTIME_BYTES,
                            deadline,
                        },
                        native_work,
                        native_refs,
                        NativeHierarchy {
                            roots: native_roots,
                            areas: native_areas,
                            product: native_product,
                        },
                        Some(trim),
                    )?;
                    let mut result = serde_json::Map::new();
                    result.insert("html".into(), Value::String(rendered.html));
                    result.insert("tocItems".into(), rendered.toc_items);
                    result.insert(
                        "trimPreset".into(),
                        serde_json::to_value(trim).map_err(|_| {
                            rquickjs::Error::new_from_js_message(
                                "trim",
                                "Product Book",
                                "Invalid trim preset",
                            )
                        })?,
                    );
                    Ok(Value::Object(result))
                }
                _ => Err(rquickjs::Error::new_from_js_message(
                    "format",
                    "Product Book",
                    "Unsupported format",
                )),
            }
        })
        .map_err(|e| AppError::Internal(format!("Product Book rendering failed: {e}")))
}

fn format_generation_time<T: chrono::TimeZone>(time: chrono::DateTime<T>) -> String
where
    T::Offset: std::fmt::Display,
{
    time.format("%m/%d/%Y, %I:%M:%S %p").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_time_matches_quickjs_local_format() {
        let runtime = Runtime::new().unwrap();
        let context = Context::full(&runtime).unwrap();
        for millis in [
            0_i64,
            1_704_067_200_000,
            1_710_054_000_000,
            1_730_613_600_000,
        ] {
            let time = chrono::DateTime::from_timestamp_millis(millis)
                .unwrap()
                .with_timezone(&chrono::Local);
            let expected: String = context
                .with(|ctx| ctx.eval(format!("new Date({millis}).toLocaleString()")))
                .unwrap();
            assert_eq!(format_generation_time(time), expected, "timestamp {millis}");
        }
    }
    #[test]
    fn collation_respects_locale_and_rejects_invalid_tags() {
        use std::cmp::Ordering;
        let en = book_collator(Some("en-US")).unwrap();
        let sv = book_collator(Some("sv-SE")).unwrap();
        assert_eq!(en.compare("apple", "Zebra"), Ordering::Less);
        assert_eq!(en.compare("Ångström", "Zebra"), Ordering::Less);
        assert_eq!(sv.compare("Ångström", "Zebra"), Ordering::Greater);
        assert!(matches!(
            book_collator(Some("en-@bad")),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            book_collator(Some(&"a".repeat(65))),
            Err(AppError::Validation(_))
        ));
    }
    #[test]
    fn typed_work_planning_matches_value_container_for_docs_and_book() {
        let mut source: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        // The desktop comparison fixture includes legacy feature work items;
        // a current Rust snapshot only contains supported WorkItemType values.
        for item in source["work_items"].as_array_mut().unwrap() {
            if item["work_item_type"] == "feature" {
                item["work_item_type"] = "story".into();
            }
        }
        let items: Vec<crate::domain::work_item::WorkItem> =
            serde_json::from_value(source["work_items"].clone()).unwrap();
        assert!(!items.is_empty());
        for locale in ["en-US", "sv-SE", "tr-TR"] {
            for format in ["docs", "book"] {
                let request =
                    serde_json::json!({"source":source,"format":format,"renderMode":"web"})
                        .to_string();
                let typed = render_request_direct(
                    &request,
                    Some(locale),
                    Some(&items),
                    false,
                    None,
                    None,
                    false,
                )
                .unwrap();
                let legacy =
                    render_request_direct(&request, Some(locale), None, false, None, None, false)
                        .unwrap();
                assert_eq!(
                    remove_generation_time(typed["html"].as_str().unwrap(), format),
                    remove_generation_time(legacy["html"].as_str().unwrap(), format)
                );
                if format == "book" {
                    assert_eq!(typed["tocItems"], legacy["tocItems"]);
                }
                assert!(render_request_direct(
                    &request,
                    Some(locale),
                    Some(&items[..items.len() - 1]),
                    false,
                    None,
                    None,
                    false
                )
                .is_err());
            }
        }
        // Cover each current status and combinations of empty, absent and
        // populated scope IDs, including an incomplete source pair.
        let mut scoped = Vec::new();
        for (i, status) in [
            "draft",
            "ready_for_review",
            "approved",
            "in_planning",
            "in_progress",
            "in_validation",
            "waiting_human_review",
            "done",
            "blocked",
            "failed",
            "cancelled",
        ]
        .into_iter()
        .enumerate()
        {
            for scope in 0..6 {
                let mut row = serde_json::to_value(&items[0]).unwrap();
                row["id"] = format!("scope-{i}-{scope}").into();
                row["parent_work_item_id"] = if scope == 1 {
                    format!("scope-{i}-0").into()
                } else if scope == 4 || scope == 5 {
                    format!("scope-{i}-2").into()
                } else {
                    Value::Null
                };
                row["status"] = status.into();
                row["work_item_type"] = [
                    "story",
                    "task",
                    "setup",
                    "bug",
                    "refactor",
                    "test",
                    "review",
                    "security_fix",
                    "performance_improvement",
                ][i % 9]
                    .into();
                row["priority"] = ["critical", "high", "medium", "low"][i % 4].into();
                row["complexity"] = ["trivial", "low", "medium", "high", "very_high"][i % 5].into();
                row["title"] = format!("Scoped 😀 <{}> & \"quoted\"", i).into();
                row["description"] = if scope == 3 {
                    "".into()
                } else {
                    "Unicode 😀 & <markup> \u{0}".into()
                };
                row["problem_statement"] = "Fallback & <problem>".into();
                row["product_area_id"] = Value::Null;
                row["capability_id"] = Value::Null;
                row["source_node_id"] = Value::Null;
                row["source_node_type"] = Value::Null;
                match scope {
                    1 => row["product_area_id"] = "".into(),
                    2 | 5 => {
                        row["capability_id"] = "calc-expression-evaluation".into();
                        row["product_area_id"] = "calc-core-math-engine".into();
                    }
                    3 => {
                        row["product_area_id"] = "calc-core-math-engine".into();
                        row["source_node_id"] = "node-fixture".into();
                        row["source_node_type"] = "capability".into();
                    }
                    4 => row["source_node_id"] = "unpaired-source".into(),
                    _ => (),
                }
                scoped.push(
                    serde_json::from_value::<crate::domain::work_item::WorkItem>(row).unwrap(),
                );
            }
        }
        source["work_items"] = serde_json::to_value(&scoped).unwrap();
        for (format, mode) in [
            ("docs", "web"),
            ("book", "web"),
            ("book", "print"),
            ("book", "epub"),
        ] {
            let request =
                serde_json::json!({"source":source,"format":format,"renderMode":mode}).to_string();
            let typed = render_request_direct(
                &request,
                Some("en-US"),
                Some(&scoped),
                false,
                None,
                None,
                false,
            )
            .unwrap();
            let legacy =
                render_request_direct(&request, Some("en-US"), None, false, None, None, false)
                    .unwrap();
            assert_eq!(
                remove_generation_time(typed["html"].as_str().unwrap(), format),
                remove_generation_time(legacy["html"].as_str().unwrap(), format)
            );
            if format == "book" {
                assert_eq!(typed["tocItems"], legacy["tocItems"]);
            }
        }
        // Existing data can contain parent cycles. Both paths must leave
        // rootless chapter and capability forests out of the rendered page.
        let mut cyclic = Vec::new();
        for i in 0..4 {
            let mut item = items[0].clone();
            item.id = format!("cycle-{i}");
            item.parent_work_item_id =
                Some(format!("cycle-{}", if i % 2 == 0 { i + 1 } else { i - 1 }));
            item.product_area_id = Some("calc-core-math-engine".into());
            item.capability_id = if i < 2 {
                None
            } else {
                Some("calc-expression-evaluation".into())
            };
            item.source_node_id = None;
            item.source_node_type = None;
            cyclic.push(item);
        }
        for i in 4..6 {
            let mut item = items[0].clone();
            item.id = format!("product-cycle-{i}");
            item.parent_work_item_id =
                Some(format!("product-cycle-{}", if i == 4 { 5 } else { 4 }));
            item.product_area_id = None;
            item.capability_id = None;
            item.source_node_id = None;
            item.source_node_type = None;
            cyclic.push(item);
        }
        source["work_items"] = serde_json::to_value(&cyclic).unwrap();
        for format in ["docs", "book"] {
            let request =
                serde_json::json!({"source":source,"format":format,"renderMode":"web"}).to_string();
            let typed = render_request_direct(
                &request,
                Some("en-US"),
                Some(&cyclic),
                false,
                None,
                None,
                false,
            )
            .unwrap();
            let legacy =
                render_request_direct(&request, Some("en-US"), None, false, None, None, false)
                    .unwrap();
            assert_eq!(
                remove_generation_time(typed["html"].as_str().unwrap(), format),
                remove_generation_time(legacy["html"].as_str().unwrap(), format)
            );
        }
        let mut large = Vec::new();
        for i in 0..2102 {
            let mut item = items[i % items.len()].clone();
            item.id = format!("typed-work-{i}");
            item.parent_work_item_id = if i == 0 {
                None
            } else {
                Some(format!("typed-work-{}", i - 1))
            };
            item.sort_order = (i % 7) as i32;
            large.push(item);
        }
        source["work_items"] = serde_json::to_value(&large).unwrap();
        for format in ["docs", "book"] {
            let request =
                serde_json::json!({"source":source,"format":format,"renderMode":"web"}).to_string();
            let typed = render_request_direct(
                &request,
                Some("sv-SE"),
                Some(&large),
                false,
                None,
                None,
                false,
            )
            .unwrap();
            let legacy =
                render_request_direct(&request, Some("sv-SE"), None, false, None, None, false)
                    .unwrap();
            let mut lean_source = source.clone();
            lean_source["work_items"] = serde_json::json!([]);
            let lean_request =
                serde_json::json!({"source":lean_source,"format":format,"renderMode":"web"})
                    .to_string();
            let lean = render_request_direct(
                &lean_request,
                Some("sv-SE"),
                Some(&large),
                true,
                None,
                None,
                false,
            )
            .unwrap();
            assert_eq!(
                remove_generation_time(typed["html"].as_str().unwrap(), format),
                remove_generation_time(legacy["html"].as_str().unwrap(), format)
            );
            assert_eq!(
                remove_generation_time(lean["html"].as_str().unwrap(), format),
                remove_generation_time(legacy["html"].as_str().unwrap(), format)
            );
        }
    }

    #[test]
    fn lean_work_values_preserve_output_and_full_input_budget() {
        let mut source: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        for item in source["work_items"].as_array_mut().unwrap() {
            if item["work_item_type"] == "feature" {
                item["work_item_type"] = "story".into();
            }
        }
        let items: Vec<crate::domain::work_item::WorkItem> =
            serde_json::from_value(source["work_items"].clone()).unwrap();
        let refs: Vec<crate::domain::product::ProductReference> =
            serde_json::from_value(source["references"].clone()).unwrap();
        let native_roots: Vec<crate::domain::product::HierarchyTreeNode> =
            serde_json::from_value(source["tree"]["roots"].clone()).unwrap();
        let native_areas: Vec<crate::domain::product::ProductAreaTree> =
            serde_json::from_value(source["tree"]["product_areas"].clone()).unwrap();
        let native_product: crate::domain::product::Product =
            serde_json::from_value(source["tree"]["product"].clone()).unwrap();
        let snapshot = ProductBookSource {
            tree: serde_json::from_value(source["tree"].clone()).unwrap(),
            work_items: items.clone(),
            references: refs.clone(),
        };
        assert!(!refs.is_empty());
        assert!(!native_roots.is_empty());
        assert!(!native_areas.is_empty());
        let size = serde_json::to_vec(&source).unwrap().len();
        assert!(validate_input_size(&source, size).is_ok());
        assert!(matches!(
            validate_input_size(&source, size - 1),
            Err(AppError::Validation(_))
        ));
        let mut lean = source.clone();
        lean["work_items"] = serde_json::json!([]);
        let mut lean_refs = lean.clone();
        lean_refs["references"] = serde_json::json!([]);
        let mut lean_areas = lean_refs.clone();
        lean_areas["tree"]["product_areas"] = serde_json::json!([]);
        let mut lean_roots = lean_areas.clone();
        lean_roots["tree"]["roots"] = serde_json::json!([]);
        let mut lean_product = lean_roots.clone();
        lean_product["tree"]["product"] = serde_json::Value::Null;
        for (format, mode) in [
            ("docs", "web"),
            ("book", "web"),
            ("book", "print"),
            ("book", "epub"),
        ] {
            let full_request =
                serde_json::json!({"source":source,"format":format,"renderMode":mode}).to_string();
            let lean_request =
                serde_json::json!({"source":lean,"format":format,"renderMode":mode}).to_string();
            let lean_refs_request =
                serde_json::json!({"source":lean_refs,"format":format,"renderMode":mode})
                    .to_string();
            let lean_areas_request =
                serde_json::json!({"source":lean_areas,"format":format,"renderMode":mode})
                    .to_string();
            let lean_roots_request =
                serde_json::json!({"source":lean_roots,"format":format,"renderMode":mode})
                    .to_string();
            let lean_product_request =
                serde_json::json!({"source":lean_product,"format":format,"renderMode":mode})
                    .to_string();
            let expected = render_request_direct(
                &full_request,
                Some("en-US"),
                Some(&items),
                false,
                None,
                None,
                false,
            )
            .unwrap();
            let native_format = if format == "docs" {
                ProductBookFormat::Docs
            } else {
                ProductBookFormat::Book
            };
            let native_mode = match mode {
                "print" => ProductBookRenderMode::Print,
                "epub" => ProductBookRenderMode::Epub,
                _ => ProductBookRenderMode::Web,
            };
            let direct = render_product_book_with_locale(
                &snapshot,
                native_format,
                native_mode,
                ProductBookTrim::Trade,
                Some("en-US"),
            )
            .unwrap();
            assert_eq!(
                remove_generation_time(direct["html"].as_str().unwrap(), format),
                remove_generation_time(expected["html"].as_str().unwrap(), format)
            );
            if format == "book" {
                assert_eq!(direct["tocItems"], expected["tocItems"]);
                assert_eq!(direct["trimPreset"], expected["trimPreset"]);
            }
            if format == "book" {
                for (preset, id) in [
                    (ProductBookTrim::A5, "a5"),
                    (ProductBookTrim::UsLetter, "us-letter"),
                ] {
                    let request = serde_json::json!({"source":source,"format":format,"renderMode":mode,"trimPreset":id}).to_string();
                    let expected_trim = render_request_direct(
                        &request,
                        Some("en-US"),
                        Some(&items),
                        false,
                        None,
                        None,
                        false,
                    )
                    .unwrap();
                    let actual_trim = render_product_book_with_locale(
                        &snapshot,
                        native_format,
                        native_mode,
                        preset,
                        Some("en-US"),
                    )
                    .unwrap();
                    assert_eq!(
                        remove_generation_time(actual_trim["html"].as_str().unwrap(), format),
                        remove_generation_time(expected_trim["html"].as_str().unwrap(), format)
                    );
                    assert_eq!(actual_trim["tocItems"], expected_trim["tocItems"]);
                    assert_eq!(actual_trim["trimPreset"], expected_trim["trimPreset"]);
                }
            }
            let actual = render_request_direct(
                &lean_request,
                Some("en-US"),
                Some(&items),
                true,
                Some(&refs),
                Some(&native_roots),
                false,
            )
            .unwrap();
            assert_eq!(
                remove_generation_time(actual["html"].as_str().unwrap(), format),
                remove_generation_time(expected["html"].as_str().unwrap(), format)
            );
            let without_refs = render_request_direct(
                &lean_refs_request,
                Some("en-US"),
                Some(&items),
                true,
                Some(&refs),
                Some(&native_roots),
                true,
            )
            .unwrap();
            assert_eq!(
                remove_generation_time(without_refs["html"].as_str().unwrap(), format),
                remove_generation_time(expected["html"].as_str().unwrap(), format)
            );
            {
                let typed = render_request_direct_with_areas(
                    &lean_refs_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    Some(&refs),
                    Some(&native_roots),
                    true,
                    Some(&native_areas),
                    false,
                    false,
                )
                .unwrap();
                assert_eq!(
                    remove_generation_time(typed["html"].as_str().unwrap(), format),
                    remove_generation_time(expected["html"].as_str().unwrap(), format)
                );
                let omitted = render_request_direct_with_areas(
                    &lean_areas_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    Some(&refs),
                    Some(&native_roots),
                    true,
                    Some(&native_areas),
                    true,
                    false,
                )
                .unwrap();
                assert_eq!(
                    remove_generation_time(omitted["html"].as_str().unwrap(), format),
                    remove_generation_time(expected["html"].as_str().unwrap(), format)
                );
                if format == "book" {
                    assert_eq!(omitted["tocItems"], expected["tocItems"]);
                }
                let roots_omitted = render_request_direct_with_areas(
                    &lean_roots_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    Some(&refs),
                    Some(&native_roots),
                    true,
                    Some(&native_areas),
                    true,
                    true,
                )
                .unwrap();
                assert_eq!(
                    remove_generation_time(roots_omitted["html"].as_str().unwrap(), format),
                    remove_generation_time(expected["html"].as_str().unwrap(), format)
                );
                if format == "book" {
                    assert_eq!(roots_omitted["tocItems"], expected["tocItems"]);
                }
                let product_omitted = render_request_direct_with_product(
                    &lean_product_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    Some(&refs),
                    Some(&native_roots),
                    true,
                    Some(&native_areas),
                    true,
                    true,
                    Some(&native_product),
                    true,
                )
                .unwrap();
                assert_eq!(
                    remove_generation_time(product_omitted["html"].as_str().unwrap(), format),
                    remove_generation_time(expected["html"].as_str().unwrap(), format)
                );
                if format == "book" {
                    assert_eq!(product_omitted["tocItems"], expected["tocItems"]);
                }
                assert!(render_request_direct_with_product(
                    &lean_roots_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    Some(&refs),
                    Some(&native_roots),
                    true,
                    Some(&native_areas),
                    true,
                    true,
                    Some(&native_product),
                    true
                )
                .is_err());
                assert!(render_request_direct_with_product(
                    &lean_product_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    Some(&refs),
                    Some(&native_roots),
                    true,
                    Some(&native_areas),
                    true,
                    true,
                    None,
                    true
                )
                .is_err());
                assert!(render_request_direct_with_areas(
                    &lean_refs_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    Some(&refs),
                    Some(&native_roots),
                    true,
                    Some(&native_areas[..native_areas.len() - 1]),
                    false,
                    false
                )
                .is_err());
                assert!(render_request_direct_with_areas(
                    &lean_refs_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    Some(&refs),
                    Some(&native_roots),
                    true,
                    Some(&native_areas),
                    true,
                    false
                )
                .is_err());
                assert!(render_request_direct_with_areas(
                    &lean_areas_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    Some(&refs),
                    Some(&native_roots),
                    true,
                    None,
                    true,
                    false
                )
                .is_err());
                assert!(render_request_direct_with_areas(
                    &lean_areas_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    Some(&refs),
                    Some(&native_roots),
                    true,
                    Some(&native_areas),
                    true,
                    true
                )
                .is_err());
                assert!(render_request_direct_with_areas(
                    &lean_roots_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    Some(&refs),
                    None,
                    true,
                    Some(&native_areas),
                    true,
                    true
                )
                .is_err());
                assert!(render_request_direct_with_areas(
                    &lean_roots_request,
                    Some("en-US"),
                    Some(&items),
                    true,
                    None,
                    Some(&native_roots),
                    false,
                    Some(&native_areas),
                    true,
                    true
                )
                .is_err());
            }
            assert!(render_request_direct(
                &lean_request,
                Some("en-US"),
                Some(&items),
                true,
                Some(&refs),
                Some(&native_roots),
                true
            )
            .is_err());
            assert!(render_request_direct(
                &lean_refs_request,
                Some("en-US"),
                Some(&items),
                true,
                None,
                Some(&native_roots),
                true
            )
            .is_err());
            assert!(render_request_direct(
                &lean_request,
                Some("en-US"),
                Some(&items),
                true,
                Some(&refs[..refs.len() - 1]),
                None,
                false
            )
            .is_err());
            assert!(render_request_direct(
                &lean_request,
                Some("en-US"),
                Some(&items),
                true,
                Some(&refs),
                Some(&native_roots[..native_roots.len() - 1]),
                false
            )
            .is_err());
            if format == "book" {
                assert_eq!(actual["tocItems"], expected["tocItems"]);
                assert_eq!(without_refs["tocItems"], expected["tocItems"]);
            }
            assert!(render_request_direct(
                &full_request,
                Some("en-US"),
                Some(&items),
                true,
                None,
                None,
                false
            )
            .is_err());
            assert!(render_request_direct(
                &lean_request,
                Some("en-US"),
                None,
                true,
                None,
                None,
                false
            )
            .is_err());
        }
    }

    #[test]
    fn native_book_styles_match_desktop_for_all_modes_and_trims() {
        let source: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        for mode in ["web", "print", "epub"] {
            for trim in ["trade-6x9", "a5", "us-letter"] {
                let request = serde_json::json!({"source":source,"format":"book","renderMode":mode,"trimPreset":trim}).to_string();
                let actual =
                    render_request_with_locale_and_assembly(&request, Some("en-US"), true).unwrap();
                let expected =
                    render_request_with_locale_and_assembly(&request, Some("en-US"), false)
                        .unwrap();
                assert_eq!(
                    remove_generation_time(actual["html"].as_str().unwrap(), "book"),
                    remove_generation_time(expected["html"].as_str().unwrap(), "book"),
                    "{mode} {trim}"
                );
            }
        }
    }

    #[test]
    fn product_book_escapes_record_ids_in_html_attributes() {
        let fixture = include_str!("../../tests/fixtures/product_book_source.json")
            .replace("calc-core-math-engine", "area\\\" onmouseover=\\\"alert(1)")
            .replace(
                "calc-expression-evaluation",
                "cap\\\" onmouseover=\\\"alert(3)",
            )
            .replace(
                "reference-calculator-architecture",
                "ref\\\" onmouseover=\\\"alert(2)",
            );
        let source: Value = serde_json::from_str(&fixture).unwrap();
        for format in ["docs", "book"] {
            let request =
                serde_json::json!({"source":source,"format":format,"renderMode":"web"}).to_string();
            for native in [true, false] {
                let rendered =
                    render_request_with_locale_and_assembly(&request, Some("en-US"), native)
                        .unwrap();
                let html = rendered["html"].as_str().unwrap();
                assert!(
                    html.contains("area&quot; onmouseover=&quot;"),
                    "escaped area id missing"
                );
                assert!(
                    html.contains("cap&quot; onmouseover=&quot;"),
                    "escaped capability id missing"
                );
                assert!(
                    !html.contains("area\" onmouseover=\""),
                    "unescaped area attribute"
                );
                assert!(
                    !html.contains("ref\" onmouseover=\""),
                    "unescaped reference attribute"
                );
                assert!(
                    !html.contains("cap\" onmouseover=\""),
                    "unescaped capability attribute"
                );
                if format == "book" {
                    assert!(html.contains("ref&quot; onmouseover=&quot;"));
                }
            }
        }
    }

    #[test]
    fn native_book_assembly_matches_embedded_oracle() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/product_book_source.json"
        ))
        .unwrap();
        let names = [
            "",
            "Zebra",
            "Ångström",
            "İstanbul",
            "<x>&",
            "😀",
            "text `x&y`",
        ];
        let statuses = [
            "done",
            "in_progress",
            "blocked",
            "failed",
            "draft",
            "cancelled",
        ];
        for case in 0..90 {
            let mut source = fixture.clone();
            if case % 5 == 0 {
                source["tree"]["roots"] = serde_json::json!([]);
                source["tree"]["product_areas"] = serde_json::json!([]);
            }
            source["tree"]["product"]["name"] = serde_json::json!(names[case % names.len()]);
            source["tree"]["product"]["description"] =
                serde_json::json!(names[(case + 1) % names.len()]);
            if case % 3 == 0 {
                source["tree"]["product"]["goals"] = serde_json::json!([]);
            }
            if case % 4 == 0 {
                source["references"] = serde_json::json!([]);
            }
            let items = source["work_items"].as_array_mut().unwrap();
            items.truncate(case % 10);
            for (i, item) in items.iter_mut().enumerate() {
                item["title"] = serde_json::json!(names[(case + i) % names.len()]);
                item["sort_order"] = serde_json::json!(((case + i) % 3) as i64 - 1);
                item["status"] = serde_json::json!(statuses[(case + i) % statuses.len()]);
                if i % 3 == 0 {
                    item["product_area_id"] = Value::Null;
                    item["capability_id"] = Value::Null;
                    item["source_node_id"] = if case % 2 == 0 {
                        Value::Null
                    } else {
                        serde_json::json!("source")
                    };
                    item["source_node_type"] = if case % 3 == 0 {
                        Value::Null
                    } else {
                        serde_json::json!("product_area")
                    };
                }
            }
            for (locale, mode, trim) in [
                ("en-US", "web", "trade-6x9"),
                ("sv-SE", "print", "a5"),
                ("tr-TR", "epub", "us-letter"),
            ] {
                let request = serde_json::json!({"source":source,"format":"book","renderMode":mode,"trimPreset":trim}).to_string();
                let actual =
                    render_request_with_locale_and_assembly(&request, Some(locale), true).unwrap();
                let expected =
                    render_request_with_locale_and_assembly(&request, Some(locale), false).unwrap();
                assert_eq!(
                    actual["tocItems"], expected["tocItems"],
                    "toc: case {case} {locale}"
                );
                assert_eq!(
                    actual["trimPreset"], expected["trimPreset"],
                    "trim: case {case} {locale}"
                );
                assert_eq!(
                    remove_generation_time(actual["html"].as_str().unwrap(), "book"),
                    remove_generation_time(expected["html"].as_str().unwrap(), "book"),
                    "html: case {case} {locale}"
                );
                let docs_request = serde_json::json!({"source":source,"format":"docs"}).to_string();
                let actual_docs =
                    render_request_with_locale_and_assembly(&docs_request, Some(locale), true)
                        .unwrap();
                let expected_docs =
                    render_request_with_locale_and_assembly(&docs_request, Some(locale), false)
                        .unwrap();
                assert_eq!(
                    remove_generation_time(actual_docs["html"].as_str().unwrap(), "docs"),
                    remove_generation_time(expected_docs["html"].as_str().unwrap(), "docs"),
                    "docs: case {case} {locale}"
                );
            }
        }
    }

    #[test]
    fn rejects_oversized_input_before_starting_runtime() {
        assert!(matches!(
            render_request(&" ".repeat(MAX_INPUT_BYTES + 1)),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn limits_serialized_json_bytes_including_escaping() {
        let value = serde_json::json!({"text": "\"é"});
        let expected = serde_json::to_string(&value).unwrap();
        assert_eq!(serialize_bounded(&value, expected.len()).unwrap(), expected);
        assert!(matches!(
            serialize_bounded(&value, expected.len() - 1),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            serialize_bounded(&value, 0),
            Err(AppError::Validation(_))
        ));
        assert!(check_serialized_size(&value, expected.len()).is_ok());
        assert!(check_serialized_size(&value, expected.len() - 1).is_err());
        assert!(check_serialized_size(&value, 0).is_err());
    }

    #[test]
    #[ignore = "requires a fixture captured from the desktop Product Book UI"]
    fn embedded_renderer_matches_desktop_output() {
        let fixture_path =
            std::env::var("ARUVI_BOOK_PARITY_FIXTURE_PATH").expect("fixture path required");
        let fixture: Value = serde_json::from_slice(&std::fs::read(fixture_path).unwrap()).unwrap();
        for (label, format, mode) in [
            ("Docs HTML", "docs", "web"),
            ("Book HTML", "book", "web"),
            ("EPUB", "book", "epub"),
            ("PDF", "book", "print"),
        ] {
            let request = serde_json::json!({ "source": fixture["source"], "format": format, "renderMode": mode, "trimPreset": "trade-6x9" });
            let actual = render_request(&request.to_string()).unwrap();
            let expected_html = fixture["renderedVariants"][label].as_str().unwrap();
            let actual_html = actual["html"].as_str().unwrap();
            assert_eq!(
                remove_generation_time(actual_html, format),
                remove_generation_time(expected_html, format),
                "{label} differs from desktop"
            );
        }
        // Current database snapshots do not contain the legacy "feature"
        // work-item kind in this desktop fixture. Normalize it before comparing
        // the real typed production path against the legacy renderer at scale.
        let mut normalized = fixture["source"].clone();
        for item in normalized["work_items"].as_array_mut().unwrap() {
            if item["work_item_type"] == "feature" {
                item["work_item_type"] = "story".into();
            }
        }
        let snapshot = ProductBookSource {
            tree: serde_json::from_value(normalized["tree"].clone()).unwrap(),
            work_items: serde_json::from_value(normalized["work_items"].clone()).unwrap(),
            references: serde_json::from_value(normalized["references"].clone()).unwrap(),
        };
        for (mode_name, mode) in [
            ("web", ProductBookRenderMode::Web),
            ("print", ProductBookRenderMode::Print),
            ("epub", ProductBookRenderMode::Epub),
        ] {
            let request = serde_json::json!({ "source": normalized, "format": "book", "renderMode": mode_name, "trimPreset": "trade-6x9" });
            let expected = render_request(&request.to_string()).unwrap();
            let actual = render_product_book_with_locale(
                &snapshot,
                ProductBookFormat::Book,
                mode,
                ProductBookTrim::Trade,
                Some("en-US"),
            )
            .unwrap();
            assert_eq!(
                remove_generation_time(actual["html"].as_str().unwrap(), "book"),
                remove_generation_time(expected["html"].as_str().unwrap(), "book"),
                "typed production {mode_name}"
            );
            assert_eq!(actual["tocItems"], expected["tocItems"]);
            assert_eq!(actual["trimPreset"], expected["trimPreset"]);
        }
        let mut source = fixture["source"].clone();
        let product_id = source["tree"]["product"]["id"].as_str().unwrap().to_owned();
        source["references"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "id": "unsafe-reference", "scope_type": "product", "scope_id": product_id,
                "title": "Unsafe reference", "reference_kind": "external_doc",
                "uri": "javascript:alert(1)", "content": "", "created_at": "", "updated_at": ""
            }));
        let request = serde_json::json!({ "source": source, "format": "docs", "renderMode": "web", "trimPreset": "trade-6x9" });
        let rendered = render_request(&request.to_string()).unwrap();
        let html = rendered["html"].as_str().unwrap();
        assert!(html.contains("javascript:alert(1)"));
        assert!(!html.contains("href=\"javascript:alert(1)\""));
    }

    fn remove_generation_time(html: &str, format: &str) -> String {
        let pattern = if format == "docs" {
            r"Generated by Aruvi Studio on ([^<]+)\.</div>"
        } else {
            r"<strong>Generated</strong>([^<]+)</div>"
        };
        let regex = regex::Regex::new(pattern).unwrap();
        let timestamp = regex
            .captures(html)
            .expect("generated timestamp present")
            .get(1)
            .unwrap()
            .as_str();
        html.replace(timestamp, "[generation time]")
    }
}
