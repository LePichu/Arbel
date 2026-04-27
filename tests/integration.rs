//! Integration tests — run the full pipeline and compare output to golden files.
//!
//! Run with:
//!   cargo test --test integration -- --nocapture
//!
//! Each test prints a syntax-highlighted [BEFORE] / [AFTER] view. Tests are
//! serialised via a Mutex so blocks are never interleaved across threads.
//! The Mutex is released *before* the assert so a test failure never poisons
//! it and freezes subsequent tests.

use arbel::{highlight, transpile, SuffixStyle, TranspileOptions};
use std::sync::Mutex;

static PRINT_LOCK: Mutex<()> = Mutex::new(());

fn opts_with_defines(pairs: &[(&str, &str)]) -> TranspileOptions {
    TranspileOptions {
        defines: pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        suffix_style: SuffixStyle::FwdRev,
        check_only: false,
    }
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

/// Run the pipeline, print a highlighted diff, then assert equality to golden.
///
/// The print lock is dropped *before* the assert so that a mismatch never
/// poisons the mutex and hangs the remaining tests.
fn check(label: &str, input: &str, expected: &str, opts: &TranspileOptions) {
    let result =
        transpile(input, opts).unwrap_or_else(|e| panic!("{label}: transpile failed: {e}"));

    {
        let _guard = PRINT_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        highlight::print_transform(label, input, &result);
    }

    assert_eq!(
        result, expected,
        "{label}: output did not match golden file"
    );
}

#[test]
fn conditional_ghdl_branch() {
    let src = read("tests/conditional/basic.vhd");
    let expected = read("tests/conditional/basic_ghdl.expected");
    check(
        "basic.vhd  →  TOOL=ghdl",
        &src,
        &expected,
        &opts_with_defines(&[("TOOL", "ghdl")]),
    );
}

#[test]
fn conditional_vivado_branch() {
    let src = read("tests/conditional/basic.vhd");
    let expected = read("tests/conditional/basic_vivado.expected");
    check(
        "basic.vhd  →  TOOL=vivado",
        &src,
        &expected,
        &opts_with_defines(&[("TOOL", "vivado")]),
    );
}

#[test]
fn identity_passthrough_no_directives() {
    let src = "library ieee;\nuse ieee.std_logic_1164.all;\n\nentity foo is end entity;\n";
    check(
        "plain VHDL (no directives)",
        src,
        src,
        &opts_with_defines(&[]),
    );
}

#[test]
fn uart_ghdl_synthesis() {
    let src = read("tests/conditional/uart_tool_specific.vhd");
    let expected = read("tests/conditional/uart_tool_specific_ghdl_syn.expected");
    check(
        "uart_rx.vhd  →  TOOL=ghdl  (synthesis)",
        &src,
        &expected,
        &opts_with_defines(&[("TOOL", "ghdl")]),
    );
}

#[test]
fn uart_ghdl_simulation() {
    let src = read("tests/conditional/uart_tool_specific.vhd");
    let expected = read("tests/conditional/uart_tool_specific_ghdl_sim.expected");
    check(
        "uart_rx.vhd  →  TOOL=ghdl  SIM=1  (simulation)",
        &src,
        &expected,
        &opts_with_defines(&[("TOOL", "ghdl"), ("SIM", "1")]),
    );
}

#[test]
fn uart_vivado_synthesis() {
    let src = read("tests/conditional/uart_tool_specific.vhd");
    let expected = read("tests/conditional/uart_tool_specific_vivado_syn.expected");
    check(
        "uart_rx.vhd  →  TOOL=vivado  (synthesis)",
        &src,
        &expected,
        &opts_with_defines(&[("TOOL", "vivado")]),
    );
}
