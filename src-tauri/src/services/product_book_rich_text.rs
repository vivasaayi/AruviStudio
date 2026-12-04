//! Native Product Book rich-text blocks, preserving the desktop output format.
use super::product_book_inline::{append_escaped, push};
use regex::Regex;
use std::sync::OnceLock;
use std::time::Instant;

type Result<T> = std::result::Result<T, &'static str>;

pub(super) fn js_space(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}
fn trim(value: &str) -> &str {
    value.trim_matches(js_space)
}
fn unordered(line: &str) -> Option<&str> {
    let rest = line.strip_prefix('-').or_else(|| line.strip_prefix('*'))?;
    rest.starts_with(js_space)
        .then(|| rest.trim_start_matches(js_space))
}
fn ordered(line: &str) -> Option<&str> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = line[digits..].strip_prefix('.')?;
    rest.starts_with(js_space)
        .then(|| rest.trim_start_matches(js_space))
}
fn figure(line: &str) -> Option<regex::Captures<'_>> {
    static FIGURE: OnceLock<Regex> = OnceLock::new();
    FIGURE.get_or_init(|| Regex::new(r#"^!\[([^\r\n\x{2028}\x{2029}]*?)\]\(([^\x{9}-\x{d} \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]+?)(?:[\x{9}-\x{d} \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]+"([^\r\n\x{2028}\x{2029}]*)")?\)$"#).unwrap()).captures(line)
}
fn table(line: &str) -> bool {
    line.starts_with('|') && line.ends_with('|')
}
fn special(line: &str) -> bool {
    line.starts_with("```")
        || figure(line).is_some()
        || table(line)
        || unordered(line).is_some()
        || ordered(line).is_some()
        || line.starts_with('>')
}

struct Writer {
    output: String,
    limit: usize,
    deadline: Instant,
    ticks: usize,
}
impl Writer {
    fn raw(&mut self, text: &str) -> Result<()> {
        push(&mut self.output, text, self.limit)
    }
    fn escape(&mut self, text: &str) -> Result<()> {
        append_escaped(
            &mut self.output,
            text,
            false,
            self.limit,
            self.deadline,
            &mut self.ticks,
        )
    }
    fn inline(&mut self, text: &str) -> Result<()> {
        let value = super::product_book_inline::render(
            text,
            self.limit.saturating_sub(self.output.len()),
            self.deadline,
        )?;
        self.raw(&value)
    }
    fn tick(&mut self) -> Result<()> {
        self.ticks += 1;
        if self.ticks >= 4096 {
            self.ticks = 0;
            if Instant::now() >= self.deadline {
                return Err("Product Book rendering timed out");
            }
        }
        Ok(())
    }
}

pub(super) fn render(text: &str, limit: usize, deadline: Instant) -> Result<String> {
    let normalized = text.replace("\r\n", "\n");
    let normalized = trim(&normalized);
    if normalized.is_empty() {
        return Ok(String::new());
    }
    let mut lines = normalized.split('\n').peekable();
    let mut out = Writer {
        output: String::new(),
        limit,
        deadline,
        ticks: 0,
    };
    while let Some(line) = lines.next() {
        out.tick()?;
        let line = trim(line);
        if line.is_empty() {
            continue;
        }
        if let Some(language) = line.strip_prefix("```") {
            out.raw("\n        <figure class=\"book-code\">\n          <pre><code>")?;
            let mut first = true;
            while let Some(next) = lines.peek() {
                out.tick()?;
                if trim(next).starts_with("```") {
                    lines.next();
                    break;
                }
                if !first {
                    out.raw("\n")?;
                }
                out.escape(lines.next().unwrap())?;
                first = false;
            }
            out.raw("</code></pre>\n          ")?;
            let language = trim(language);
            if !language.is_empty() {
                out.raw("<figcaption>")?;
                out.escape(language)?;
                out.raw(" snippet</figcaption>")?;
            }
            out.raw("\n        </figure>\n      ")?;
        } else if let Some(captures) = figure(line) {
            let alt = captures.get(1).unwrap().as_str();
            let src = captures.get(2).unwrap().as_str();
            let caption = captures
                .get(3)
                .map(|m| m.as_str())
                .filter(|s| !s.is_empty())
                .or_else(|| (!alt.is_empty()).then_some(alt))
                .unwrap_or("Figure");
            out.raw("\n    <figure class=\"book-figure\">\n      <img src=\"")?;
            out.escape(src)?;
            out.raw("\" alt=\"")?;
            out.escape(if alt.is_empty() { caption } else { alt })?;
            out.raw("\" />\n      <figcaption>")?;
            out.escape(caption)?;
            out.raw("</figcaption>\n    </figure>\n  ")?;
        } else if table(line) {
            if !lines.peek().is_some_and(|value| table(trim(value))) {
                out.raw("<p class=\"book-paragraph\">")?;
                out.inline(line)?;
                out.raw("</p>")?;
            } else {
                render_table(&mut out, line, &mut lines)?;
            }
        } else if unordered(line).is_some() || ordered(line).is_some() {
            let is_ordered = ordered(line).is_some();
            out.raw(if is_ordered {
                "<ol class=\"book-list\">"
            } else {
                "<ul class=\"book-list\">"
            })?;
            let first = if is_ordered {
                ordered(line)
            } else {
                unordered(line)
            }
            .unwrap();
            out.raw("<li>")?;
            out.inline(first)?;
            out.raw("</li>")?;
            while let Some(next) = lines.peek() {
                let value = trim(next);
                let item = if is_ordered {
                    ordered(value)
                } else {
                    unordered(value)
                };
                let Some(item) = item else {
                    break;
                };
                out.tick()?;
                out.raw("<li>")?;
                out.inline(item)?;
                out.raw("</li>")?;
                lines.next();
            }
            out.raw(if is_ordered { "</ol>" } else { "</ul>" })?;
        } else if line.starts_with('>') {
            out.raw("<blockquote class=\"book-quote\">")?;
            quote(&mut out, line)?;
            while lines
                .peek()
                .is_some_and(|value| trim(value).starts_with('>'))
            {
                out.tick()?;
                quote(&mut out, trim(lines.next().unwrap()))?;
            }
            out.raw("</blockquote>")?;
        } else {
            let mut paragraph = line.to_owned();
            while let Some(next) = lines.peek() {
                let next = trim(next);
                if next.is_empty() || special(next) {
                    break;
                }
                out.tick()?;
                paragraph.push(' ');
                paragraph.push_str(next);
                lines.next();
            }
            out.raw("<p class=\"book-paragraph\">")?;
            out.inline(&paragraph)?;
            out.raw("</p>")?;
        }
    }
    if Instant::now() >= deadline {
        return Err("Product Book rendering timed out");
    }
    Ok(out.output)
}

fn quote(out: &mut Writer, line: &str) -> Result<()> {
    let rest = &line[1..];
    let rest = match rest.chars().next() {
        Some(c) if js_space(c) => &rest[c.len_utf8()..],
        _ => rest,
    };
    out.raw("<p class=\"book-paragraph\">")?;
    out.inline(rest)?;
    out.raw("</p>")
}

fn cells(line: &str) -> impl Iterator<Item = &str> {
    let value = trim(line);
    let value = value.strip_prefix('|').unwrap_or(value);
    let value = value.strip_suffix('|').unwrap_or(value);
    value.split('|').map(trim)
}
fn separator(cell: &str) -> bool {
    let value = cell.strip_prefix(':').unwrap_or(cell);
    let value = value.strip_suffix(':').unwrap_or(value);
    value.len() >= 2 && value.bytes().all(|b| b == b'-')
}
fn render_table<'a>(
    out: &mut Writer,
    header: &str,
    lines: &mut std::iter::Peekable<std::str::Split<'a, char>>,
) -> Result<()> {
    out.raw("\n    <figure class=\"book-table-wrap\">\n      <table class=\"book-table\">\n        <thead>\n          <tr>")?;
    for cell in cells(header) {
        out.raw("<th>")?;
        out.inline(cell)?;
        out.raw("</th>")?;
    }
    out.raw("</tr>\n        </thead>\n        <tbody>\n          ")?;
    let mut index = 0;
    while lines.peek().is_some_and(|value| table(trim(value))) {
        out.tick()?;
        let row = trim(lines.next().unwrap());
        let skip = index == 0 && cells(row).all(separator);
        index += 1;
        if skip {
            continue;
        }
        out.raw("<tr>")?;
        for cell in cells(row) {
            out.raw("<td>")?;
            out.inline(cell)?;
            out.raw("</td>")?;
        }
        out.raw("</tr>")?;
    }
    out.raw("\n        </tbody>\n      </table>\n      <figcaption>Technical table</figcaption>\n    </figure>\n  ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn matches_desktop_blocks_on_examples_and_generated_inputs() {
        // Read the actual desktop implementation, removing TypeScript-only
        // annotations and the native hooks to use it as the JS oracle.
        let source = include_str!("../../../src/features/products/lib/bookExportTextRendering.ts")
            .lines()
            .filter(|line| {
                !line.contains("__aruvi_product_book_") && !line.trim().starts_with("if (native)")
            })
            .collect::<Vec<_>>()
            .join("\n")
            .replace("export function", "function")
            .replace(": string[]", "")
            .replace(": string", "");
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            ctx.eval::<(), _>(format!(
                "{source}\nglobalThis.__reference = renderRichTextHtml;"
            ))
            .unwrap();
            let reference: rquickjs::Function = ctx.globals().get("__reference").unwrap();
            let mut cases: Vec<String> = [
                "",
                "  alpha\r\nbeta  ",
                "```rust\n<&>\n```",
                "```\na\n\n",
                "![A & B](data:image/png;base64,abc \"Title <x>\")",
                "![](url)",
                "| H | <x> |\n|:--|--:|\n| `a&b` | c |",
                "|\n|",
                "- one\n* two\n\n1. three\n2. four",
                "> one\n>\ttwo",
                "\u{feff}hello\u{feff}",
                "![x](bad\u{2028}url)",
                "a\u{85}b",
            ]
            .iter()
            .map(|x| x.to_string())
            .collect();
            let parts = [
                "alpha",
                " <&> `x&y`",
                "",
                "- item",
                "*\titem",
                "1. next",
                "> quote",
                "|a|b|",
                "|--|:--:|",
                "![a](url)",
                "![a](url \"title\")",
                "```js",
                "```",
                " \u{feff} ",
                "\u{2028}",
                "\u{85}",
                "\r",
            ];
            let mut state = 0x87213abc_u64;
            for _ in 0..3000 {
                let mut text = String::new();
                for index in 0..12 {
                    state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                    if index != 0 {
                        text.push('\n');
                    }
                    text.push_str(parts[((state >> 32) as usize) % parts.len()]);
                }
                cases.push(text);
            }
            let characters = [
                "!", "[", "]", "(", ")", "\"", "`", "-", "*", "|", ":", ".", ">", "0", "x", "&",
                "<", " ", "\t", "\r", "\n", "\u{feff}", "\u{2028}", "\u{85}", "😀",
            ];
            for _ in 0..1000 {
                let mut text = String::new();
                for _ in 0..80 {
                    state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                    text.push_str(characters[((state >> 32) as usize) % characters.len()]);
                }
                cases.push(text);
            }
            for text in cases {
                let expected: String = reference.call((text.as_str(),)).unwrap();
                let actual =
                    render(&text, 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap();
                assert_eq!(actual, expected, "input {text:?}");
            }
        });
    }

    #[test]
    fn rejects_oversized_output_and_expired_deadline() {
        assert!(render(
            "<many & characters>",
            8,
            Instant::now() + Duration::from_secs(1)
        )
        .is_err());
        assert!(render("text", 100, Instant::now()).is_err());
    }
}
