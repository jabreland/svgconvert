use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

fn copy_fixture(temp: &TempDir, fixture_name: &str, dest_name: &str) -> PathBuf {
    let fixture = Path::new("tests").join("fixtures").join(fixture_name);
    let dest = temp.path().join(dest_name);
    fs::copy(&fixture, &dest).expect("failed to copy fixture into temp directory");
    dest
}

fn png_dimensions(path: &Path) -> (u32, u32) {
    let image = image::ImageReader::open(path)
        .expect("failed to open png")
        .decode()
        .expect("failed to decode png");
    (image.width(), image.height())
}

#[test]
fn converts_svg_with_default_output_name() {
    let temp = TempDir::new().expect("failed to create temp directory");
    let input = copy_fixture(&temp, "basic.svg", "diagram.svg");

    Command::cargo_bin("svgconvert")
        .expect("binary should build")
        .args([
            "--input",
            input
                .to_str()
                .expect("temp input path should be valid utf-8"),
            "--width",
            "300",
        ])
        .assert()
        .success();

    let output = temp.path().join("diagram.png");
    assert!(output.exists(), "expected default output png to exist");

    let (w, h) = png_dimensions(&output);
    assert_eq!(w, 300);
    assert_eq!(h, 150);
}

#[test]
fn converts_svg_with_explicit_output_path() {
    let temp = TempDir::new().expect("failed to create temp directory");
    let input = copy_fixture(&temp, "basic.svg", "icon.svg");
    let output = temp.path().join("nested").join("custom.png");

    Command::cargo_bin("svgconvert")
        .expect("binary should build")
        .args([
            "--input",
            input
                .to_str()
                .expect("temp input path should be valid utf-8"),
            "--width",
            "120",
            "--output",
            output
                .to_str()
                .expect("temp output path should be valid utf-8"),
        ])
        .assert()
        .success();

    assert!(output.exists(), "expected custom output png to exist");

    let (w, h) = png_dimensions(&output);
    assert_eq!(w, 120);
    assert_eq!(h, 60);
}

#[test]
fn rejects_zero_width() {
    let temp = TempDir::new().expect("failed to create temp directory");
    let input = copy_fixture(&temp, "basic.svg", "zero.svg");

    Command::cargo_bin("svgconvert")
        .expect("binary should build")
        .args([
            "--input",
            input
                .to_str()
                .expect("temp input path should be valid utf-8"),
            "--width",
            "0",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("invalid value '0'"));
}

#[test]
fn rejects_invalid_svg_file() {
    let temp = TempDir::new().expect("failed to create temp directory");
    let input = copy_fixture(&temp, "invalid.svg", "broken.svg");
    let output = temp.path().join("broken.png");

    Command::cargo_bin("svgconvert")
        .expect("binary should build")
        .args([
            "--input",
            input
                .to_str()
                .expect("temp input path should be valid utf-8"),
            "--width",
            "100",
            "--output",
            output
                .to_str()
                .expect("temp output path should be valid utf-8"),
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Failed to parse SVG"));
}
