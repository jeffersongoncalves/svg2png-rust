use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use resvg::{tiny_skia, usvg};

/// Convert an SVG file to PNG.
#[derive(Parser)]
#[command(name = "svg2png", version)]
struct Args {
    /// Path to the source .svg file
    svg: PathBuf,
    /// Output .png path (default: same name as SVG)
    png: Option<PathBuf>,
    /// Output width in px (default: SVG's own size)
    #[arg(long)]
    width: Option<u32>,
    /// Output height in px (default: SVG's own size)
    #[arg(long)]
    height: Option<u32>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match convert(&args.svg, args.png, args.width, args.height) {
        Ok((output, bytes)) => {
            println!("{} ({bytes} bytes)", output.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Renders `svg` to `png` (default: the SVG path with a `.png` extension).
/// `--width`/`--height` scale the image keeping its aspect ratio, like resvg-py;
/// 0 means "not given", as in the Python version.
fn convert(
    svg: &Path,
    png: Option<PathBuf>,
    width: Option<u32>,
    height: Option<u32>,
) -> Result<(PathBuf, usize), String> {
    if !svg.exists() {
        return Err(format!("{} not found", svg.display()));
    }
    let output = png.unwrap_or_else(|| svg.with_extension("png"));
    let data = std::fs::read(svg).map_err(|e| format!("{}: {e}", svg.display()))?;

    let opt = usvg::Options {
        resources_dir: svg.parent().map(Path::to_path_buf),
        ..Default::default()
    };
    // system fonts load lazily, only when the SVG has text
    let fonts = usvg::FontdbResolver::system();
    let resolvers = usvg::Resolvers {
        font: &fonts,
        ..Default::default()
    };
    let tree = usvg::Tree::from_data(&data, &opt, &resolvers)
        .map_err(|e| format!("{}: {e}", svg.display()))?;

    let size = tree.size().to_int_size();
    let target = match (width.filter(|w| *w > 0), height.filter(|h| *h > 0)) {
        (Some(w), Some(h)) => tiny_skia::IntSize::from_wh(w, h).map(|t| size.scale_to(t)),
        (Some(w), None) => size.scale_to_width(w),
        (None, Some(h)) => size.scale_to_height(h),
        (None, None) => Some(size),
    }
    .ok_or("invalid output size")?;

    let mut pixmap =
        tiny_skia::Pixmap::new(target.width(), target.height()).ok_or("invalid output size")?;
    let transform = tiny_skia::Transform::from_scale(
        target.width() as f32 / size.width() as f32,
        target.height() as f32 / size.height() as f32,
    );
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let bytes = pixmap.encode_png().map_err(|e| e.to_string())?;
    std::fs::write(&output, &bytes).map_err(|e| format!("{}: {e}", output.display()))?;
    Ok((output, bytes.len()))
}
