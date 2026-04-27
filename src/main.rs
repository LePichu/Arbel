use anyhow::{Context, Result};
use arbel::{transpile, TranspileOptions};
use clap::Parser;
use std::collections::HashMap;
use std::path::PathBuf;

/// arbel — VHDL 2019 → 2008 transpiler
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input VHDL source file(s)
    #[arg(required = true)]
    input: Vec<PathBuf>,

    /// Target VHDL standard (currently only 2008 is supported as output)
    #[arg(long, default_value = "2008")]
    std: String,

    /// Preprocessor defines (KEY=VALUE). May be repeated.
    #[arg(long = "define", short = 'D', value_name = "KEY=VALUE")]
    defines: Vec<String>,

    /// Output file (default: stdout)
    #[arg(long, short)]
    output: Option<PathBuf>,

    /// Suffix style for split record types
    #[arg(long, default_value = "fwd-rev", value_enum)]
    suffix_style: arbel::SuffixStyle,

    /// Only check; do not emit output (exit 0 if clean)
    #[arg(long)]
    check: bool,
}

fn parse_defines(raw: &[String]) -> Result<HashMap<String, String>> {
    let mut map = HashMap::new();
    for item in raw {
        let (k, v) = item
            .split_once('=')
            .with_context(|| format!("--define value must be KEY=VALUE, got: {item:?}"))?;
        map.insert(k.trim().to_string(), v.trim().to_string());
    }
    Ok(map)
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.std != "2008" {
        anyhow::bail!("Only --std 2008 output is currently supported");
    }

    let defines = parse_defines(&args.defines)?;

    let opts = TranspileOptions {
        defines,
        suffix_style: args.suffix_style,
        check_only: args.check,
    };

    for input_path in &args.input {
        let source = std::fs::read_to_string(input_path)
            .with_context(|| format!("Failed to read {}", input_path.display()))?;

        let output = transpile(&source, &opts)
            .with_context(|| format!("Transpilation failed for {}", input_path.display()))?;

        if args.check {
            continue;
        }

        match &args.output {
            Some(out_path) => {
                std::fs::write(out_path, &output)
                    .with_context(|| format!("Failed to write {}", out_path.display()))?;
            }
            None => {
                print!("{output}");
            }
        }
    }

    Ok(())
}
