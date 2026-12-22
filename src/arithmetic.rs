//! A deliberately closed expression grammar. The caller verifies the entire
//! surrounding module, including imports, signature, and return statement.
use anyhow::{Result, bail, ensure};
use std::collections::BTreeSet;

pub fn validate(input: &str, callees: &BTreeSet<String>, bend: bool) -> Result<()> {
    let mut parser = Parser {
        rest: input,
        bend,
        callees,
        used: BTreeSet::new(),
    };
    parser.expression(0)?;
    ensure!(
        parser.rest.trim_matches(' ').is_empty(),
        "unexpected tokens after expression"
    );
    if let Some(missing) = callees.difference(&parser.used).next() {
        bail!("missing required call {missing}");
    }
    Ok(())
}

struct Parser<'a> {
    rest: &'a str,
    bend: bool,
    callees: &'a BTreeSet<String>,
    used: BTreeSet<String>,
}

impl Parser<'_> {
    fn consume(&mut self, token: &str) -> bool {
        if let Some(after) = self.rest.trim_start_matches(' ').strip_prefix(token) {
            self.rest = after;
            true
        } else {
            false
        }
    }

    // expr := x | decimal | callee(expr) | (expr op expr)
    // No generic identifier, member access, escape, comment, or statement rule.
    fn expression(&mut self, depth: usize) -> Result<()> {
        ensure!(depth <= 64, "expression nesting exceeds 64");
        if self.consume("(") {
            self.expression(depth + 1)?;
            ensure!(
                self.consume("+") || self.consume("-") || self.consume("*"),
                "expected +, - or *"
            );
            self.expression(depth + 1)?;
            if self.bend {
                ensure!(self.consume(": U32"), "Bend operators require : U32");
            }
            ensure!(self.consume(")"), "expected closing parenthesis");
            return Ok(());
        }
        self.rest = self.rest.trim_start_matches(' ');
        let n = self.rest.bytes().take_while(u8::is_ascii_digit).count();
        if n > 0 {
            let (digits, after) = self.rest.split_at(n);
            ensure!(
                (n == 1 || !digits.starts_with('0')) && digits.parse::<i32>().is_ok(),
                "expected canonical decimal 0..2147483647"
            );
            self.rest = after;
            return Ok(());
        }
        let n = self
            .rest
            .bytes()
            .take_while(|b| {
                b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.') || (!self.bend && *b == b':')
            })
            .count();
        let (word, after) = self.rest.split_at(n);
        self.rest = after;
        if word == "x" {
            return Ok(());
        }
        ensure!(!word.is_empty(), "expected arithmetic operand");
        ensure!(
            self.callees.contains(word),
            "undeclared call or identifier {word}"
        );
        self.used.insert(word.to_owned());
        ensure!(
            self.rest.starts_with('(') && self.consume("("),
            "expected '(' directly after callee"
        );
        self.expression(depth + 1)?;
        ensure!(self.consume(")"), "expected end of call");
        Ok(())
    }
}
