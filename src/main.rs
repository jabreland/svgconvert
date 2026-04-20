use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use svgconvert::{convert_svg_to_png, resolve_output_path};

#[derive(Debug, Parser)]
#[command(
    name = "svgconvert",
    version,
    about = "Convert an SVG file to PNG at a target width"
)]
struct Cli {
    /// Input SVG file path
    #[arg(short, long)]
    input: PathBuf,

    /// Output PNG width in pixels
    #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..))]
    width: u32,

    /// Output PNG path. Defaults to <input_stem>.png next to the input file.
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    let output_path = resolve_output_path(&cli.input, cli.output)?;
    convert_svg_to_png(&cli.input, &output_path, cli.width)?;

    println!(
        "Wrote PNG to {} (width: {}px)",
        output_path.display(),
        cli.width
    );

    Ok(())
}
