//! Pass 1 — Conditional Analysis Filter
//!
//! Processes VHDL-2019 `--?if` / `--?elsif` / `--?else` / `--?end if` directives
//! *before* the Tree-sitter parser is invoked. Operates on the raw line stream.
//!
//! Only lines belonging to the active (true) branch are emitted; all directive
//! lines are stripped. The result is plain VHDL with no `--?` tokens.

use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CondError {
    #[error("line {line}: unexpected `--?{directive}` (no matching `--?if`)")]
    UnexpectedDirective { line: usize, directive: String },

    #[error("line {line}: unterminated `--?if` block (missing `--?end if`)")]
    UnterminatedBlock { line: usize },

    #[error("line {line}: expression parse error: {msg}")]
    ExprError { line: usize, msg: String },
}

/// Process `source` through the conditional analysis filter.
///
/// `defines` is the map of KEY → VALUE pairs supplied via `--define` flags.
pub fn process(source: &str, defines: &HashMap<String, String>) -> Result<String, CondError> {
    let mut output = String::with_capacity(source.len());
    let mut stack: Vec<(usize, bool, bool)> = Vec::new();

    for (idx, line) in source.lines().enumerate() {
        let lineno = idx + 1;
        let trimmed = line.trim_start();

        if let Some(rest) = trimmed.strip_prefix("--?") {
            let rest = rest.trim();

            if let Some(expr_str) = rest.strip_prefix("if").and_then(|s| {
                if s.is_empty() || s.starts_with(|c: char| c.is_whitespace()) {
                    Some(s.trim())
                } else {
                    None
                }
            }) {
                let expr_str = expr_str
                    .strip_suffix("then")
                    .map(|s| s.trim())
                    .unwrap_or(expr_str);

                let outer_emit = stack.last().map(|e| e.2).unwrap_or(true);
                let result = if outer_emit {
                    eval_expr(expr_str, defines)
                        .map_err(|msg| CondError::ExprError { line: lineno, msg })?
                } else {
                    false
                };
                stack.push((lineno, result, result && outer_emit));
            } else if let Some(expr_str) = rest.strip_prefix("elsif").and_then(|s| {
                if s.is_empty() || s.starts_with(|c: char| c.is_whitespace()) {
                    Some(s.trim())
                } else {
                    None
                }
            }) {
                let expr_str = expr_str
                    .strip_suffix("then")
                    .map(|s| s.trim())
                    .unwrap_or(expr_str);

                if stack.is_empty() {
                    return Err(CondError::UnexpectedDirective {
                        line: lineno,
                        directive: "elsif".into(),
                    });
                }
                let outer_emit = if stack.len() >= 2 {
                    stack[stack.len() - 2].2
                } else {
                    true
                };
                let branch_taken = stack.last().unwrap().1;
                if branch_taken {
                    *stack.last_mut().unwrap() = (lineno, true, false);
                } else {
                    let result = if outer_emit {
                        eval_expr(expr_str, defines)
                            .map_err(|msg| CondError::ExprError { line: lineno, msg })?
                    } else {
                        false
                    };
                    *stack.last_mut().unwrap() = (lineno, result, result && outer_emit);
                }
            } else if rest == "else" {
                let (_, branch_taken, _) =
                    stack.last().ok_or_else(|| CondError::UnexpectedDirective {
                        line: lineno,
                        directive: "else".into(),
                    })?;
                let outer_emit = if stack.len() >= 2 {
                    stack[stack.len() - 2].2
                } else {
                    true
                };
                let was_taken = *branch_taken;
                *stack.last_mut().unwrap() = (lineno, true, !was_taken && outer_emit);
            } else if rest == "end if" || rest == "end  if" {
                stack.pop().ok_or_else(|| CondError::UnexpectedDirective {
                    line: lineno,
                    directive: "end if".into(),
                })?;
            } else {
                let emit = stack.last().map(|e| e.2).unwrap_or(true);
                if emit {
                    output.push_str(line);
                    output.push('\n');
                }
            }
        } else {
            let emit = stack.last().map(|e| e.2).unwrap_or(true);
            if emit {
                output.push_str(line);
                output.push('\n');
            }
        }
    }

    if let Some((start, _, _)) = stack.last() {
        return Err(CondError::UnterminatedBlock { line: *start });
    }

    if !source.ends_with('\n') && output.ends_with('\n') {
        output.pop();
    }

    Ok(output)
}

/// A simple value type for the expression evaluator.
#[derive(Debug, Clone, PartialEq)]
enum Val {
    Str(String),
    Int(i64),
    Bool(bool),
}

impl Val {
    fn as_bool(&self) -> bool {
        match self {
            Val::Bool(b) => *b,
            Val::Int(n) => *n != 0,
            Val::Str(s) => !s.is_empty(),
        }
    }
}

struct Parser<'a> {
    input: &'a [u8],
    pos: usize,
    defines: &'a HashMap<String, String>,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str, defines: &'a HashMap<String, String>) -> Self {
        Self {
            input: input.as_bytes(),
            pos: 0,
            defines,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.input.len() && self.input[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }

    fn peek_str(&self, s: &str) -> bool {
        self.input[self.pos..].starts_with(s.as_bytes())
    }

    fn consume(&mut self, n: usize) {
        self.pos += n;
    }

    fn parse_expr(&mut self) -> Result<Val, String> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Val, String> {
        let mut lhs = self.parse_and()?;
        loop {
            self.skip_ws();
            if self.peek_keyword("or") {
                self.consume(2);
                let rhs = self.parse_and()?;
                lhs = Val::Bool(lhs.as_bool() || rhs.as_bool());
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<Val, String> {
        let mut lhs = self.parse_not()?;
        loop {
            self.skip_ws();
            if self.peek_keyword("and") {
                self.consume(3);
                let rhs = self.parse_not()?;
                lhs = Val::Bool(lhs.as_bool() && rhs.as_bool());
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    fn parse_not(&mut self) -> Result<Val, String> {
        self.skip_ws();
        if self.peek_keyword("not") {
            self.consume(3);
            let v = self.parse_not()?;
            return Ok(Val::Bool(!v.as_bool()));
        }
        self.parse_cmp()
    }

    fn parse_cmp(&mut self) -> Result<Val, String> {
        let lhs = self.parse_primary()?;
        self.skip_ws();

        let op = if self.peek_str("/=") {
            self.consume(2);
            "/="
        } else if self.peek_str("=") {
            self.consume(1);
            "="
        } else if self.peek_str("<=") {
            self.consume(2);
            "<="
        } else if self.peek_str(">=") {
            self.consume(2);
            ">="
        } else if self.peek_str("<") {
            self.consume(1);
            "<"
        } else if self.peek_str(">") {
            self.consume(1);
            ">"
        } else {
            return Ok(lhs);
        };

        self.skip_ws();
        let rhs = self.parse_primary()?;

        let (lhs, rhs) = match (lhs, rhs) {
            (Val::Int(a), Val::Str(ref s)) => {
                if let Ok(b) = s.parse::<i64>() {
                    (Val::Int(a), Val::Int(b))
                } else {
                    (Val::Str(a.to_string()), Val::Str(s.clone()))
                }
            }
            (Val::Str(ref s), Val::Int(b)) => {
                if let Ok(a) = s.parse::<i64>() {
                    (Val::Int(a), Val::Int(b))
                } else {
                    (Val::Str(s.clone()), Val::Str(b.to_string()))
                }
            }
            pair => pair,
        };
        let result = match (&lhs, &rhs) {
            (Val::Int(a), Val::Int(b)) => match op {
                "=" => a == b,
                "/=" => a != b,
                "<" => a < b,
                ">" => a > b,
                "<=" => a <= b,
                ">=" => a >= b,
                _ => unreachable!(),
            },
            (Val::Str(a), Val::Str(b)) => match op {
                "=" => a == b,
                "/=" => a != b,
                _ => return Err(format!("operator {op} not supported for strings")),
            },
            _ => return Err(format!("type mismatch in comparison: {lhs:?} {op} {rhs:?}")),
        };

        Ok(Val::Bool(result))
    }

    fn parse_primary(&mut self) -> Result<Val, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'(') => {
                self.consume(1);
                let v = self.parse_expr()?;
                self.skip_ws();
                if self.peek() != Some(b')') {
                    return Err("expected closing ')'".into());
                }
                self.consume(1);
                Ok(v)
            }
            Some(b'"') => {
                self.consume(1);
                let start = self.pos;
                while self.pos < self.input.len() && self.input[self.pos] != b'"' {
                    self.pos += 1;
                }
                let s = std::str::from_utf8(&self.input[start..self.pos])
                    .map_err(|e| e.to_string())?
                    .to_string();
                if self.pos < self.input.len() {
                    self.consume(1);
                }
                Ok(Val::Str(s))
            }
            Some(c) if c.is_ascii_digit() || c == b'-' => {
                let start = self.pos;
                if c == b'-' {
                    self.consume(1);
                }
                while self.pos < self.input.len() && self.input[self.pos].is_ascii_digit() {
                    self.pos += 1;
                }
                let s =
                    std::str::from_utf8(&self.input[start..self.pos]).map_err(|e| e.to_string())?;
                let n: i64 = s
                    .parse()
                    .map_err(|e: std::num::ParseIntError| e.to_string())?;
                Ok(Val::Int(n))
            }
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => {
                let start = self.pos;
                while self.pos < self.input.len()
                    && (self.input[self.pos].is_ascii_alphanumeric()
                        || self.input[self.pos] == b'_')
                {
                    self.pos += 1;
                }
                let ident =
                    std::str::from_utf8(&self.input[start..self.pos]).map_err(|e| e.to_string())?;
                if ident.eq_ignore_ascii_case("true") {
                    return Ok(Val::Bool(true));
                }
                if ident.eq_ignore_ascii_case("false") {
                    return Ok(Val::Bool(false));
                }
                if let Some(val) = self.defines.get(ident) {
                    if let Ok(n) = val.parse::<i64>() {
                        return Ok(Val::Int(n));
                    }
                    return Ok(Val::Str(val.clone()));
                }
                Ok(Val::Str(String::new()))
            }
            other => Err(format!("unexpected character: {other:?}")),
        }
    }

    /// Returns true if the next bytes are the keyword `kw` followed by a
    /// non-alphanumeric character (or end of input).
    fn peek_keyword(&self, kw: &str) -> bool {
        let kb = kw.as_bytes();
        if !self.input[self.pos..].starts_with(kb) {
            return false;
        }
        let after = self.pos + kb.len();
        if after >= self.input.len() {
            return true;
        }
        let c = self.input[after];
        !c.is_ascii_alphanumeric() && c != b'_'
    }
}

fn eval_expr(expr: &str, defines: &HashMap<String, String>) -> Result<bool, String> {
    if expr.is_empty() {
        return Err("empty expression".into());
    }
    let mut p = Parser::new(expr, defines);
    let val = p.parse_expr()?;
    p.skip_ws();
    if p.pos != p.input.len() {
        return Err(format!(
            "unexpected trailing input: {:?}",
            std::str::from_utf8(&p.input[p.pos..]).unwrap_or("?")
        ));
    }
    Ok(val.as_bool())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn simple_if_true() {
        let src = "--?if TOOL = \"ghdl\" then\nsignal x : std_logic;\n--?end if\n";
        let out = process(src, &def(&[("TOOL", "ghdl")])).unwrap();
        assert_eq!(out, "signal x : std_logic;\n");
    }

    #[test]
    fn simple_if_false() {
        let src = "--?if TOOL = \"vivado\" then\nsignal x : std_logic;\n--?end if\n";
        let out = process(src, &def(&[("TOOL", "ghdl")])).unwrap();
        assert_eq!(out, "");
    }

    #[test]
    fn elsif_chain() {
        let src = concat!(
            "--?if TOOL = \"vivado\" then\n",
            "signal a : std_logic;\n",
            "--?elsif TOOL = \"ghdl\" then\n",
            "signal b : std_logic;\n",
            "--?else\n",
            "signal c : std_logic;\n",
            "--?end if\n",
        );
        let out = process(src, &def(&[("TOOL", "ghdl")])).unwrap();
        assert_eq!(out, "signal b : std_logic;\n");
    }

    #[test]
    fn else_branch() {
        let src = concat!(
            "--?if TOOL = \"vivado\" then\n",
            "signal a : std_logic;\n",
            "--?else\n",
            "signal b : std_logic;\n",
            "--?end if\n",
        );
        let out = process(src, &def(&[("TOOL", "ghdl")])).unwrap();
        assert_eq!(out, "signal b : std_logic;\n");
    }

    #[test]
    fn nested_blocks() {
        let src = concat!(
            "--?if TOOL = \"ghdl\" then\n",
            "  --?if SIM = 1 then\n",
            "  signal dbg : std_logic;\n",
            "  --?end if\n",
            "--?end if\n",
        );
        let out = process(src, &def(&[("TOOL", "ghdl"), ("SIM", "1")])).unwrap();
        assert_eq!(out, "  signal dbg : std_logic;\n");
    }

    #[test]
    fn nested_outer_false() {
        let src = concat!(
            "--?if TOOL = \"vivado\" then\n",
            "  --?if SIM = 1 then\n",
            "  signal dbg : std_logic;\n",
            "  --?end if\n",
            "--?end if\n",
        );
        let out = process(src, &def(&[("TOOL", "ghdl"), ("SIM", "1")])).unwrap();
        assert_eq!(out, "");
    }

    #[test]
    fn passthrough_no_directives() {
        let src = "signal x : std_logic;\nsignal y : integer;\n";
        let out = process(src, &def(&[])).unwrap();
        assert_eq!(out, src);
    }

    #[test]
    fn unterminated_block_error() {
        let src = "--?if TOOL = \"ghdl\" then\nsignal x : std_logic;\n";
        assert!(process(src, &def(&[("TOOL", "ghdl")])).is_err());
    }

    #[test]
    fn unexpected_end_if_error() {
        let src = "--?end if\n";
        assert!(process(src, &def(&[])).is_err());
    }

    #[test]
    fn integer_comparison() {
        let src = "--?if VERSION > 2 then\nsignal x : std_logic;\n--?end if\n";
        let out = process(src, &def(&[("VERSION", "3")])).unwrap();
        assert_eq!(out, "signal x : std_logic;\n");
    }

    #[test]
    fn logical_and() {
        let src = "--?if TOOL = \"ghdl\" and SIM = 1 then\nsignal x : std_logic;\n--?end if\n";
        let out = process(src, &def(&[("TOOL", "ghdl"), ("SIM", "1")])).unwrap();
        assert_eq!(out, "signal x : std_logic;\n");
    }

    #[test]
    fn logical_not() {
        let src = "--?if not TOOL = \"vivado\" then\nsignal x : std_logic;\n--?end if\n";
        let out = process(src, &def(&[("TOOL", "ghdl")])).unwrap();
        assert_eq!(out, "signal x : std_logic;\n");
    }

    #[test]
    fn undefined_define_is_falsy() {
        let src = "--?if UNDEFINED then\nsignal x : std_logic;\n--?end if\n";
        let out = process(src, &def(&[])).unwrap();
        assert_eq!(out, "");
    }
}
