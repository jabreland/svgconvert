use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use resvg::{tiny_skia, usvg};

pub fn resolve_output_path(input: &Path, output: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(path) = output {
        return Ok(path);
    }

    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| anyhow!("Cannot derive output file name from input path"))?;

    let mut out = input.to_path_buf();
    out.set_file_name(format!("{stem}.png"));
    Ok(out)
}

pub fn convert_svg_to_png(input: &Path, output: &Path, target_width: u32) -> Result<()> {
    let svg_data = fs::read(input)
        .with_context(|| format!("Failed to read input SVG: {}", input.display()))?;

    let opt = usvg::Options::default();

    let tree = usvg::Tree::from_data(&svg_data, &opt)
        .with_context(|| format!("Failed to parse SVG: {}", input.display()))?;

    let size = tree.size();
    let intrinsic_width = size.width();
    let intrinsic_height = size.height();

    if intrinsic_width <= 0.0 || intrinsic_height <= 0.0 {
        bail!("SVG has invalid intrinsic dimensions")
    }

    let scale = target_width as f32 / intrinsic_width;
    let target_height = (intrinsic_height * scale).round() as u32;
    let target_height = target_height.max(1);

    let mut pixmap = tiny_skia::Pixmap::new(target_width, target_height)
        .ok_or_else(|| anyhow!("Failed to allocate output image buffer"))?;

    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create output directory: {}", parent.display()))?;
    }

    pixmap
        .save_png(output)
        .with_context(|| format!("Failed to write PNG: {}", output.display()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_output_file_name_from_input_path() {
        let out = resolve_output_path(Path::new("assets/icon.svg"), None).unwrap();
        assert_eq!(out, PathBuf::from("assets/icon.png"));
    }

    #[test]
    fn uses_explicit_output_path_when_provided() {
        let out = resolve_output_path(
            Path::new("assets/icon.svg"),
            Some(PathBuf::from("build/output.png")),
        )
        .unwrap();
        assert_eq!(out, PathBuf::from("build/output.png"));
    }
}
