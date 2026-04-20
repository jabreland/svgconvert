# svgconvert

Small Rust CLI to convert an SVG file into a PNG at a target width.

The tool preserves the original SVG aspect ratio and computes height automatically.

## Usage

```bash
svgconvert --input path/to/image.svg --width 800
```

This writes `image.png` next to `image.svg`.

### Custom output path

```bash
svgconvert --input path/to/image.svg --width 800 --output path/to/output.png
```

## Install and run

```bash
cargo run -- --input path/to/image.svg --width 800
```

## CLI help

```bash
cargo run -- --help
```

## Tests

Run all automated tests:

```bash
cargo test
```

The suite includes:

- unit tests for path resolution logic
- integration tests for CLI success and error paths
- PNG dimension checks to verify aspect-ratio-preserving scaling

## Notes

- Width must be greater than 0.
- Output format is PNG.
- Text rendering depends on fonts available on your system.
