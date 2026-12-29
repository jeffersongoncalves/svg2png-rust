![svg2png-rust](banners/svg2png-rust.png)

# svg2png-rust

Convert SVG to PNG from the command line: one native `svg2png` binary built on [resvg](https://github.com/linebender/resvg). No Cairo, Inkscape, Python or DLLs to install, so it works out of the box on Windows.

```console
> svg2png banner.svg --width 1200 --height 630
banner.png (48213 bytes)
```

It replaces [svg2png-cli](https://github.com/jeffersongoncalves/svg2png-cli), the Python version: same command, no runtime. If you have it, run `pip uninstall svg2png-cli` first so the two `svg2png` commands don't clash.

## Install

**Scoop**

```console
scoop bucket add svg2png-rust https://github.com/jeffersongoncalves/svg2png-rust
scoop install svg2png-rust
```

**winget**

```console
winget install JeffersonGoncalves.Svg2pngRust
```

**Cargo**

```console
cargo install jeffersongoncalves-svg2png-rust
```

**Download**: grab the archive for your machine from [Releases](https://github.com/jeffersongoncalves/svg2png-rust/releases) (`x86_64-pc-windows-msvc` for most PCs, `aarch64-pc-windows-msvc` for ARM) and put `svg2png.exe` in a folder on your `PATH`. Linux (static musl) and macOS builds are there too.

## Usage

```console
svg2png banner.svg                     # writes banner.png next to it
svg2png banner.svg out.png             # explicit output path
svg2png banner.svg out.png --width 1200 --height 630
```

| Argument | Required | Description |
|---|---|---|
| `svg` | yes | Path to the source `.svg` file |
| `png` | no | Output `.png` path (default: same name as the SVG, `.png` extension) |
| `--width` | no | Output width in px (default: the SVG's own size) |
| `--height` | no | Output height in px (default: the SVG's own size) |

`--width` or `--height` alone scales the image to that size keeping the aspect ratio; with both, the image is scaled to fit inside that box. Text uses the fonts installed on the system; relative `<image>` paths resolve from the SVG's folder.

On success it prints the output path and file size:

```
banner.png (48213 bytes)
```

### Exit codes

| Code | |
|------|--|
| 0 | success |
| 1 | the input file doesn't exist, isn't a valid SVG, or the PNG can't be written |
| 2 | usage error |

## Development

```console
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release      # target/release/svg2png(.exe)
```

Releases: bump `version` in `Cargo.toml`, commit, then push a tag with the same version (`git tag 0.2.0 && git push origin 0.2.0`). The workflow builds every target, publishes the release with all archives, and updates the Scoop manifest.

## License

MIT. See [LICENSE.md](LICENSE.md). Rendering by [resvg](https://github.com/linebender/resvg), Apache-2.0 OR MIT.
