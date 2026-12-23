use std::path::Path;
use std::process::{Command, Output};

use image::{Rgba, RgbaImage};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_image-diff"))
        .args(args)
        .output()
        .unwrap()
}

fn write_image(path: &Path, color: [u8; 4]) {
    RgbaImage::from_pixel(10, 10, Rgba(color)).save(path).unwrap();
}

#[test]
fn json_still_writes_output_image() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b, out) = (
        dir.path().join("a.png"),
        dir.path().join("b.png"),
        dir.path().join("diff.png"),
    );
    write_image(&a, [255, 255, 255, 255]);
    write_image(&b, [0, 0, 0, 255]);

    let res = run(&[
        a.to_str().unwrap(),
        b.to_str().unwrap(),
        "--json",
        "--preview",
        "--output",
        out.to_str().unwrap(),
    ]);

    assert!(res.status.success());
    let json: serde_json::Value = serde_json::from_slice(&res.stdout).unwrap();
    assert_eq!(json["diff_pixels"], 100);
    assert_eq!(image::open(&out).unwrap().width(), 10);
    assert!(String::from_utf8_lossy(&res.stderr).contains("--preview is ignored"));
}

#[test]
fn unreadable_file_fails_directory_check() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (dir.path().join("a"), dir.path().join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    write_image(&a.join("same.png"), [1, 2, 3, 255]);
    write_image(&b.join("same.png"), [1, 2, 3, 255]);
    let (a_str, b_str) = (a.to_str().unwrap(), b.to_str().unwrap());

    assert_eq!(run(&[a_str, b_str, "--fail-on-diff"]).status.code(), Some(0));

    write_image(&a.join("bad.png"), [1, 2, 3, 255]);
    std::fs::write(b.join("bad.png"), b"not an image").unwrap();

    assert_eq!(run(&[a_str, b_str]).status.code(), Some(0));
    assert_eq!(run(&[a_str, b_str, "--fail-on-diff"]).status.code(), Some(1));
    assert_eq!(run(&[a_str, b_str, "--fail-on-diff", "--json"]).status.code(), Some(1));
}
