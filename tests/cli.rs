use std::{
    fs,
    io::Write,
    process::{Command, Output, Stdio},
};
use tempfile::tempdir;

fn run(binary: &str, args: &[&str]) -> Output {
    let path = match binary {
        "lls" => env!("CARGO_BIN_EXE_lls"),
        "ccat" => env!("CARGO_BIN_EXE_ccat"),
        "ttree" => env!("CARGO_BIN_EXE_ttree"),
        "rutils" => env!("CARGO_BIN_EXE_rutils"),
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
    assert_eq!(output.stdout.as_slice(), expected.as_slice());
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
    assert_eq!(output.stdout.as_slice(), b"one\ntwo\n");
}

#[test]
fn ttree_level_zero_prints_only_the_root() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("child")).unwrap();
    fs::write(dir.path().join("file.txt"), "data").unwrap();

    let output = run(
        "ttree",
        &[
            "--no-color",
            "--level",
            "0",
            "--no-summary",
            dir.path().to_str().unwrap(),
        ],
    );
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

    let output = run(
        "ttree",
        &["--no-color", "--dirs-only", dir.path().to_str().unwrap()],
    );
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("folder/"));
    assert!(!stdout.contains("file.txt"));
}

#[test]
fn ccat_numbered_output_preserves_non_utf8_bytes() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("bytes.txt");
    fs::write(&file, [0xff, 10, 0xfe]).unwrap();

    let output = run(
        "ccat",
        &["--no-color", "--line-numbers", file.to_str().unwrap()],
    );
    assert!(output.status.success());

    let mut expected = b"   1 | ".to_vec();
    expected.extend([0xff, 10]);
    expected.extend_from_slice(b"   2 | ");
    expected.push(0xfe);
    assert_eq!(output.stdout.as_slice(), expected.as_slice());
}

#[cfg(unix)]
#[test]
fn ttree_follow_links_does_not_recurse_into_symlink_cycles() {
    use std::os::unix::fs::symlink;

    let dir = tempdir().unwrap();
    symlink(dir.path(), dir.path().join("back-to-root")).unwrap();

    let output = run(
        "ttree",
        &["--no-color", "--follow-links", dir.path().to_str().unwrap()],
    );
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("back-to-root@ ->"));
    assert_eq!(stdout.matches("back-to-root").count(), 1);
}

#[test]
fn lls_accepts_a_single_file_path() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("single.txt");
    fs::write(&file, "content").unwrap();

    let output = run("lls", &["--no-color", file.to_str().unwrap()]);
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), "single.txt");
}

#[test]
fn ccat_reads_standard_input_when_no_files_are_given() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ccat"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"stdin content")
        .unwrap();

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout.as_slice(), b"stdin content");
}

#[test]
fn every_binary_exposes_help_and_version() {
    for binary in ["rutils", "lls", "ccat", "ttree"] {
        let help = run(binary, &["--help"]);
        assert!(help.status.success(), "{binary} --help failed");

        let version = run(binary, &["--version"]);
        assert!(version.status.success(), "{binary} --version failed");
    }
}

#[test]
fn lls_size_sort_keeps_directories_before_files() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("folder")).unwrap();
    fs::write(dir.path().join("small.txt"), "x").unwrap();
    fs::write(dir.path().join("large.txt"), "a much larger file").unwrap();

    let output = run(
        "lls",
        &["--no-color", "--size-sort", dir.path().to_str().unwrap()],
    );
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let names = stdout.lines().collect::<Vec<_>>();
    assert_eq!(names.first(), Some(&"folder/"));
    assert_eq!(names.get(1), Some(&"large.txt"));
    assert_eq!(names.get(2), Some(&"small.txt"));
}

#[test]
fn rutils_list_renders_all_commands() {
    let output = run("rutils", &["--list"]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("lls"));
    assert!(stdout.contains("ccat"));
    assert!(stdout.contains("ttree"));
    assert!(stdout.contains("Colorized directory listing"));
}

#[test]
fn lls_table_mode_renders_rich_columns_and_entries() {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("documents")).unwrap();
    fs::write(dir.path().join("notes.txt"), "hello").unwrap();

    let output = run(
        "lls",
        &["--no-color", "--table", dir.path().to_str().unwrap()],
    );
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Name"));
    assert!(stdout.contains("Type"));
    assert!(stdout.contains("Size"));
    assert!(stdout.contains("documents"));
    assert!(stdout.contains("Directory"));
    assert!(stdout.contains("notes.txt"));
    assert!(stdout.contains("File"));
}

#[test]
fn ttree_level_one_shows_children_but_not_grandchildren() {
    let dir = tempdir().unwrap();
    let nested = dir.path().join("src");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join("main.rs"), "fn main() {}").unwrap();

    let output = run(
        "ttree",
        &[
            "--no-color",
            "--level",
            "1",
            "--no-summary",
            dir.path().to_str().unwrap(),
        ],
    );
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("src/"));
    assert!(!stdout.contains("main.rs"));
}

#[test]
fn ttree_escapes_markup_like_file_names() {
    let dir = tempdir().unwrap();
    let name = "[bold red]notes.txt";
    fs::write(dir.path().join(name), "content").unwrap();

    let output = run(
        "ttree",
        &["--no-color", "--no-summary", dir.path().to_str().unwrap()],
    );
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains(name));
}

