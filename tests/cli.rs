use std::{
    fs,
    process::{Command, Output},
};
use tempfile::tempdir;

fn run(binary: &str, args: &[&str]) -> Output {
    let path = match binary {
        "lls" => env!("CARGO_BIN_EXE_lls"),
        "ccat" => env!("CARGO_BIN_EXE_ccat"),
        "ttree" => env!("CARGO_BIN_EXE_ttree"),
        _ => panic!("unknown test binary"),
    };
    Command::new(path).args(args).output().expect("run command")
}

#[test]
fn lls_hides_dotfiles_unless_all_is_set() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("visible.txt"), "visible").unwrap();
    fs::write(dir.path().join(".hidden"), "hidden").unwrap();
    let path = dir.path().to_str().unwrap();

    let normal = run("lls", &["--no-color", path]);
    assert!(normal.status.success());
    let normal_stdout = String::from_utf8(normal.stdout).unwrap();
    assert!(normal_stdout.contains("visible.txt"));
    assert!(!normal_stdout.contains(".hidden"));

    let all = run("lls", &["--no-color", "--all", path]);
    assert!(all.status.success());
    let all_stdout = String::from_utf8(all.stdout).unwrap();
    assert!(all_stdout.contains(".hidden"));
}

#[test]
fn ccat_raw_preserves_arbitrary_bytes() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("binary.dat");
    let expected = [0x00, 0xff, 0x10, 0x0a, 0x80];
    fs::write(&file, expected).unwrap();

    let output = run("ccat", &["--raw", file.to_str().unwrap()]);
    assert!(output.status.success());
    assert_eq!(output.stdout, expected);
}

#[test]
fn ccat_raw_multiple_files_has_no_automatic_headers() {
    let dir = tempdir().unwrap();
    let first = dir.path().join("one.txt");
    let second = dir.path().join("two.txt");
    fs::write(&first, "one\n").unwrap();
    fs::write(&second, "two\n").unwrap();

    let output = run(
        "ccat",
        &["--raw", first.to_str().unwrap(), second.to_str().unwrap()],
    );
    assert!(output.status.success());
    assert_eq!(output.stdout, b"one\ntwo\n");
}

#[test]
fn ttree_level_zero_prints_only_the_root() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("child")).unwrap();
    fs::write(dir.path().join("file.txt"), "data").unwrap();

    let output = run("ttree", &["--no-color", "--level", "0", "--no-summary", dir.path().to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains(dir.path().to_str().unwrap()));
    assert!(!stdout.contains("child"));
    assert!(!stdout.contains("file.txt"));
}

#[test]
fn ttree_directories_only_excludes_files() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("folder")).unwrap();
    fs::write(dir.path().join("file.txt"), "data").unwrap();

    let output = run("ttree", &["--no-color", "--dirs-only", dir.path().to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("folder/"));
    assert!(!stdout.contains("file.txt"));
}
