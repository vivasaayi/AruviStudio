//! Native equivalent of the desktop Product Book inline rich-text renderer.
use std::time::Instant;

const OPEN: &str = "<code class=\"book-inline-code\">";
const CLOSE: &str = "</code>";

/// Preserve the desktop renderer's double escaping inside backtick spans.
/// Bound output and periodically check the shared rendering deadline because
/// this native callback is outside QuickJS's own heap and interrupt handler.
pub(super) fn render(text: &str, limit: usize, deadline: Instant) -> Result<String, &'static str> {
    let mut output = String::new();
    let mut remaining = text;
    let mut since_check = 0usize;
    while let Some(open) = remaining.find('`') {
        since_check += 1;
        if since_check >= 4096 {
            if Instant::now() >= deadline {
                return Err("Product Book rendering timed out");
            }
            since_check = 0;
        }
        append_escaped(
            &mut output,
            &remaining[..open],
            false,
            limit,
            deadline,
            &mut since_check,
        )?;
        remaining = &remaining[open + 1..];
        match remaining.find('`') {
            Some(0) => push(&mut output, "`", limit)?,
            Some(close) => {
                push(&mut output, OPEN, limit)?;
                append_escaped(
                    &mut output,
                    &remaining[..close],
                    true,
                    limit,
                    deadline,
                    &mut since_check,
                )?;
                push(&mut output, CLOSE, limit)?;
                remaining = &remaining[close + 1..];
            }
            None => {
                push(&mut output, "`", limit)?;
                break;
            }
        }
    }
    append_escaped(
        &mut output,
        remaining,
        false,
        limit,
        deadline,
        &mut since_check,
    )?;
    if Instant::now() >= deadline {
        return Err("Product Book rendering timed out");
    }
    Ok(output)
}

pub(super) fn push(output: &mut String, value: &str, limit: usize) -> Result<(), &'static str> {
    if value.len() > limit.saturating_sub(output.len()) {
        return Err("Product Book inline output exceeds the renderer limit");
    }
    output.push_str(value);
    Ok(())
}

pub(super) fn append_escaped(
    output: &mut String,
    input: &str,
    twice: bool,
    limit: usize,
    deadline: Instant,
    since_check: &mut usize,
) -> Result<(), &'static str> {
    for c in input.chars() {
        *since_check += 1;
        if *since_check >= 4096 {
            if Instant::now() >= deadline {
                return Err("Product Book rendering timed out");
            }
            *since_check = 0;
        }
        let replacement = match c {
            '\u{0}'..='\u{8}'
            | '\u{b}'
            | '\u{c}'
            | '\u{e}'..='\u{1f}'
            | '\u{fffe}'
            | '\u{ffff}' => Some("�"),
            '&' => Some(if twice { "&amp;amp;" } else { "&amp;" }),
            '<' => Some(if twice { "&amp;lt;" } else { "&lt;" }),
            '>' => Some(if twice { "&amp;gt;" } else { "&gt;" }),
            '"' => Some(if twice { "&amp;quot;" } else { "&quot;" }),
            '\'' => Some(if twice { "&amp;#39;" } else { "&#39;" }),
            _ => None,
        };
        if let Some(value) = replacement {
            push(output, value, limit)?;
        } else {
            let mut buffer = [0; 4];
            push(output, c.encode_utf8(&mut buffer), limit)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn matches_desktop_inline_renderer_on_edge_cases_and_generated_inputs() {
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let reference: rquickjs::Function = ctx.eval(r#"(text) => {
                const escape = value => value.replace(/[\u0000-\u0008\u000B\u000C\u000E-\u001F\uFFFE\uFFFF]/g, "\uFFFD").replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;").replaceAll("'", "&#39;");
                return escape(text).replace(/`([^`]+)`/g, (_match, code) => `<code class="book-inline-code">${escape(code)}</code>`);
            }"#).unwrap();
            let alphabet = ["`", "&", "<", ">", "\"", "'", "a", "é", "😀", "\n", "\u{0}", "\u{ffff}"];
            let mut state = 0x12345678_u64;
            let mut cases = vec!["".to_string(), "``a`".into(), "`<b>&` and `x`".into(), "````".into()];
            for _ in 0..2000 {
                let mut text = String::new();
                for _ in 0..32 {
                    state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                    text.push_str(alphabet[((state >> 32) as usize) % alphabet.len()]);
                }
                cases.push(text);
            }
            for text in cases {
                let expected: String = reference.call((text.as_str(),)).unwrap();
                assert_eq!(render(&text, 1024 * 1024, Instant::now() + Duration::from_secs(2)).unwrap(), expected, "input {text:?}");
            }
        });
    }

    #[test]
    fn output_and_deadline_are_bounded() {
        assert!(render("&&", 9, Instant::now() + Duration::from_secs(1)).is_err());
        assert!(render("text", 100, Instant::now()).is_err());
    }
}
