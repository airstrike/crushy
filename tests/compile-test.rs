//! UI tests: run `crushy-driver` on each `tests/ui/*.rs` and compare its stderr with the
//! `.stderr` file beside it. A test without a `.stderr` file must produce no output.
//!
//! Run with `cargo uitest`; `cargo uibless` rewrites the `.stderr` files from the actual output.
//!
//! A test can depend on crates under `tests/ui/auxiliary/` with `//@aux-build:<name>.rs` lines,
//! listed in dependency order. Each is checked once as a library named after its file, and is
//! visible to the auxiliary crates after it and to the test.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

const UI_DIR: &str = "tests/ui";
const AUX_DIR: &str = "tests/ui/auxiliary";
const DRIVER: &str = env!("CARGO_BIN_EXE_crushy-driver");

#[test]
fn ui() {
    let bless = env::var_os("RUSTC_BLESS").is_some_and(|value| value != "0");
    let out_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ui");
    fs::create_dir_all(&out_dir).expect("create the UI test output directory");

    let mut tests: Vec<PathBuf> = fs::read_dir(UI_DIR)
        .expect("read tests/ui")
        .map(|entry| entry.expect("read a tests/ui entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    tests.sort();
    assert!(!tests.is_empty(), "no UI tests found in {UI_DIR}");

    let mut failures = String::new();
    for test in &tests {
        let source = fs::read_to_string(test).expect("read a UI test");
        let mut externs = Vec::new();
        for aux in aux_builds(&source) {
            externs.push(build_aux(aux, &externs, &out_dir));
        }

        let actual = run_driver(test, &externs, &out_dir);
        let expected_path = test.with_extension("stderr");
        let expected = fs::read_to_string(&expected_path).unwrap_or_default();
        if actual == expected {
            continue;
        }
        if bless {
            if actual.is_empty() {
                fs::remove_file(&expected_path).expect("remove a stale .stderr file");
            } else {
                fs::write(&expected_path, &actual).expect("write a .stderr file");
            }
            continue;
        }
        let _ = writeln!(
            failures,
            "\n=== {} ===\n--- expected ---\n{expected}--- actual ---\n{actual}",
            test.display()
        );
    }

    assert!(
        failures.is_empty(),
        "UI test output differs (run `cargo uibless` to accept):{failures}"
    );
}

/// The auxiliary crates a test names with `//@aux-build:<name>.rs`, in order.
fn aux_builds(source: &str) -> impl Iterator<Item = &str> {
    source
        .lines()
        .filter_map(|line| line.trim().strip_prefix("//@aux-build:"))
        .map(str::trim)
}

/// Checks `tests/ui/auxiliary/<file>` as a library and returns its `--extern` argument.
fn build_aux(file: &str, externs: &[String], out_dir: &Path) -> String {
    let name = Path::new(file)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .expect("auxiliary crate file name");
    let rmeta = out_dir.join(format!("lib{name}.rmeta"));
    let output = driver(externs, out_dir)
        .args(["--crate-name", name, "--cap-lints", "allow", "-o"])
        .arg(&rmeta)
        .arg(Path::new(AUX_DIR).join(file))
        .output()
        .expect("run crushy-driver on an auxiliary crate");
    assert!(
        output.status.success(),
        "auxiliary crate {file} failed to build:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    format!("{name}={}", rmeta.display())
}

/// Checks `test` and returns the driver's stderr.
fn run_driver(test: &Path, externs: &[String], out_dir: &Path) -> String {
    let name = test
        .file_stem()
        .and_then(|stem| stem.to_str())
        .expect("UI test file name");
    let output = driver(externs, out_dir)
        .args(["--crate-name", name, "-o"])
        .arg(out_dir.join(format!("lib{name}.rmeta")))
        .arg(test)
        .output()
        .expect("run crushy-driver on a UI test");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// `crushy-driver` in rustc-wrapper mode, checking a library with stable, colourless output.
fn driver(externs: &[String], out_dir: &Path) -> Command {
    let mut command = Command::new(DRIVER);
    command
        .arg("rustc")
        .args(["--edition", "2024", "--crate-type", "lib", "--emit=metadata"])
        .args(["--color", "never", "-Zui-testing"])
        .arg("-L")
        .arg(format!("dependency={}", out_dir.display()))
        .env("CRUSHY_CONF_DIR", UI_DIR)
        .env("RUSTC_ICE", "0")
        .env_remove("CRUSHY_ARGS");
    for extern_arg in externs {
        command.args(["--extern", extern_arg]);
    }
    command
}
