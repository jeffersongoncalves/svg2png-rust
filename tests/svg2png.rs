use std::path::PathBuf;
use std::process::Command;

const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="20"><rect width="10" height="20" fill="red"/></svg>"#;

fn tmp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("svg2png-test-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.svg"), SVG).unwrap();
    dir
}

fn svg2png(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_svg2png"))
        .args(args)
        .output()
        .unwrap()
}

/// Width and height from the PNG IHDR chunk.
fn png_size(path: &PathBuf) -> (u32, u32) {
    let b = std::fs::read(path).unwrap();
    assert_eq!(&b[..8], b"\x89PNG\r\n\x1a\n");
    let n = |i: usize| u32::from_be_bytes(b[i..i + 4].try_into().unwrap());
    (n(16), n(20))
}

#[test]
fn writes_png_next_to_svg() {
    let dir = tmp("default");
    let out = svg2png(&[dir.join("a.svg").to_str().unwrap()]);
    assert!(out.status.success());
    let png = dir.join("a.png");
    assert_eq!(png_size(&png), (10, 20));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let size = std::fs::metadata(&png).unwrap().len();
    assert_eq!(stdout.trim(), format!("{} ({size} bytes)", png.display()));
}

#[test]
fn explicit_output_and_size() {
    let dir = tmp("size");
    let svg = dir.join("a.svg");
    let png = dir.join("out.png");
    let (svg, png_s) = (svg.to_str().unwrap(), png.to_str().unwrap());

    assert!(svg2png(&[svg, png_s, "--width", "100"]).status.success());
    assert_eq!(png_size(&png), (100, 200));

    assert!(svg2png(&[svg, png_s, "--height", "40"]).status.success());
    assert_eq!(png_size(&png), (20, 40));

    // both: fits inside the box, keeping the aspect ratio
    assert!(
        svg2png(&[svg, png_s, "--width", "100", "--height", "100"])
            .status
            .success()
    );
    assert_eq!(png_size(&png), (50, 100));
}

#[test]
fn missing_file_fails() {
    let out = svg2png(&["does-not-exist.svg"]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(stderr.trim(), "error: does-not-exist.svg not found");
}

#[test]
fn usage_error_exits_2() {
    assert_eq!(svg2png(&[]).status.code(), Some(2));
}
