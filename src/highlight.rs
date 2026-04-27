//! VHDL syntax highlighter for terminal output.
//!
//! Uses tree-sitter-highlight with the official tree-sitter-vhdl grammar and
//! its Neovim highlights.scm query. Token classes are mapped to termcolor ANSI
//! colours so the before/after diff is readable in any terminal.

use std::io::Write;
use termcolor::{Color, ColorChoice, ColorSpec, StandardStream, WriteColor};
use tree_sitter_highlight::{HighlightConfiguration, HighlightEvent, Highlighter};

const HIGHLIGHT_NAMES: &[&str] = &[
    "attribute",
    "attribute.builtin",
    "boolean",
    "character",
    "comment",
    "comment.documentation",
    "comment.error",
    "comment.warning",
    "constant",
    "constant.builtin",
    "constant.macro",
    "constructor",
    "function",
    "function.builtin",
    "function.method",
    "keyword",
    "keyword.conditional",
    "keyword.conditional.ternary",
    "keyword.coroutine",
    "keyword.debug",
    "keyword.directive",
    "keyword.function",
    "keyword.import",
    "keyword.modifier",
    "keyword.operator",
    "keyword.repeat",
    "keyword.return",
    "keyword.type",
    "label",
    "module",
    "module.builtin",
    "number",
    "number.float",
    "operator",
    "property",
    "property.builtin",
    "punctuation.bracket",
    "punctuation.delimiter",
    "punctuation.special",
    "string",
    "type",
    "type.builtin",
    "type.definition",
    "variable",
    "variable.member",
    "variable.parameter",
];

const VHDL_HIGHLIGHTS_QUERY: &str = include_str!("vhdl_highlights.scm");

fn spec_for(index: usize) -> ColorSpec {
    let mut s = ColorSpec::new();
    match HIGHLIGHT_NAMES.get(index).copied().unwrap_or("") {
        "comment" | "comment.documentation" => {
            s.set_fg(Some(Color::Ansi256(245))).set_italic(true);
        }
        "comment.error" => {
            s.set_fg(Some(Color::Red)).set_italic(true);
        }
        "comment.warning" => {
            s.set_fg(Some(Color::Yellow)).set_italic(true);
        }
        "keyword" | "keyword.return" => {
            s.set_fg(Some(Color::Cyan)).set_bold(true);
        }
        "keyword.conditional" | "keyword.conditional.ternary" => {
            s.set_fg(Some(Color::Cyan)).set_bold(true);
        }
        "keyword.coroutine" | "keyword.repeat" => {
            s.set_fg(Some(Color::Cyan)).set_bold(true);
        }
        "keyword.function" => {
            s.set_fg(Some(Color::Cyan)).set_bold(true);
        }
        "keyword.import" => {
            s.set_fg(Some(Color::Cyan));
        }
        "keyword.modifier" | "keyword.operator" => {
            s.set_fg(Some(Color::Ansi256(117)));
        }
        "keyword.type" => {
            s.set_fg(Some(Color::Green)).set_bold(true);
        }
        "keyword.debug" => {
            s.set_fg(Some(Color::Ansi256(208)));
        }
        "keyword.directive" => {
            s.set_fg(Some(Color::Magenta)).set_bold(true);
        }
        "type" | "type.definition" => {
            s.set_fg(Some(Color::Green));
        }
        "type.builtin" => {
            s.set_fg(Some(Color::Green)).set_bold(true);
        }
        "string" => {
            s.set_fg(Some(Color::Yellow));
        }
        "character" => {
            s.set_fg(Some(Color::Yellow));
        }
        "number" | "number.float" => {
            s.set_fg(Some(Color::Ansi256(215)));
        }
        "boolean" => {
            s.set_fg(Some(Color::Ansi256(215))).set_bold(true);
        }
        "constant" | "constant.builtin" | "constant.macro" => {
            s.set_fg(Some(Color::Ansi256(215)));
        }
        "function" | "function.builtin" | "function.method" => {
            s.set_fg(Some(Color::Ansi256(117)));
        }
        "constructor" => {
            s.set_fg(Some(Color::Ansi256(117)));
        }
        "operator" => {
            s.set_fg(Some(Color::Ansi256(251)));
        }
        "punctuation.bracket" | "punctuation.delimiter" | "punctuation.special" => {
            s.set_fg(Some(Color::Ansi256(245)));
        }
        "attribute" | "attribute.builtin" => {
            s.set_fg(Some(Color::Ansi256(179)));
        }
        "module" | "module.builtin" => {
            s.set_fg(Some(Color::Ansi256(117)));
        }
        "label" => {
            s.set_fg(Some(Color::Ansi256(179)));
        }
        "variable" => {
            s.set_fg(None);
        }
        "variable.member" => {
            s.set_fg(Some(Color::Ansi256(251)));
        }
        "variable.parameter" => {
            s.set_fg(Some(Color::Ansi256(223)));
        }
        "property" | "property.builtin" => {
            s.set_fg(Some(Color::Ansi256(179)));
        }
        _ => {}
    }
    s
}

fn make_config() -> HighlightConfiguration {
    let language = tree_sitter_vhdl::LANGUAGE.into();
    let mut config = HighlightConfiguration::new(language, "vhdl", VHDL_HIGHLIGHTS_QUERY, "", "")
        .expect("failed to build VHDL HighlightConfiguration");
    config.configure(HIGHLIGHT_NAMES);
    config
}

/// Print a `[BEFORE]` / `[AFTER]` view with VHDL syntax highlighting.
pub fn print_transform(label: &str, before: &str, after: &str) {
    let config = make_config();

    let mut out = StandardStream::stdout(ColorChoice::Auto);

    let mut title = ColorSpec::new();
    title
        .set_fg(Some(Color::White))
        .set_bold(true)
        .set_intense(true);
    let _ = out.set_color(&title);
    let _ = writeln!(out, "\n══ {label} ══");
    let _ = out.reset();
    let _ = writeln!(out);

    print_block(&mut out, &config, "[BEFORE]", before, Color::Red);
    let _ = writeln!(out);
    print_block(&mut out, &config, "[AFTER]", after, Color::Green);
    let _ = writeln!(out);
}

fn print_block(
    out: &mut StandardStream,
    config: &HighlightConfiguration,
    label: &str,
    code: &str,
    header_color: Color,
) {
    let mut h = ColorSpec::new();
    h.set_fg(Some(header_color)).set_bold(true);
    let _ = out.set_color(&h);
    let _ = writeln!(out, "{label}");
    let _ = out.reset();

    let mut sep = ColorSpec::new();
    sep.set_fg(Some(Color::Ansi256(240)));
    let _ = out.set_color(&sep);
    let _ = writeln!(out, "{}", "─".repeat(72));
    let _ = out.reset();

    let mut highlighter = Highlighter::new();
    let source = code.as_bytes();

    let events = highlighter
        .highlight(config, source, None, |_| None)
        .expect("highlight failed");

    let mut color_stack: Vec<ColorSpec> = Vec::new();

    for event in events {
        match event.expect("highlight event error") {
            HighlightEvent::Source { start, end } => {
                let text = std::str::from_utf8(&source[start..end]).unwrap_or("?");
                let spec = color_stack.last().cloned().unwrap_or_default();
                let _ = out.set_color(&spec);
                let _ = write!(out, "{text}");
            }
            HighlightEvent::HighlightStart(h) => {
                color_stack.push(spec_for(h.0));
            }
            HighlightEvent::HighlightEnd => {
                color_stack.pop();
            }
        }
    }

    let _ = out.reset();
    if !code.ends_with('\n') {
        let _ = writeln!(out);
    }
}
