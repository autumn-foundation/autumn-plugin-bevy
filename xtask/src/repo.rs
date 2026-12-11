//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

use std::path::Path;

use smop::prelude::*;

/// The specs of the `verus` task: files, or directories of `.rs` specs.
pub const VERUS_SPECS: &[&str] = &["verification"];

/// The CI gate job: fails when a required job did not pass. CI sets
/// `RESULTS` (the job results) and `NOT_PASSED`.
fn ci_gate(_root: &Path) -> Result<()> {
    let results = std::env::var("RESULTS").unwrap_or_default();
    println!("results: {results}");
    ensure!(
        std::env::var("NOT_PASSED").as_deref() != Ok("true"),
        "a required job did not pass"
    );
    Ok(())
}

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint each target with all features, then with no default features, warnings denied.",
        steps: &[
            Step::Cargo(&[
                "clippy",
                "--locked",
                "--all-targets",
                "--all-features",
                "--",
                "-D",
                "warnings",
            ]),
            Step::Cargo(&[
                "clippy",
                "--locked",
                "--all-targets",
                "--no-default-features",
                "--",
                "-D",
                "warnings",
            ]),
        ],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "test",
        about: "Run the tests with default features, the doc examples, then the tests with no default features.",
        steps: &[
            Step::Cargo(&["test", "--locked", "--all-targets"]),
            Step::Cargo(&["test", "--locked", "--doc"]),
            Step::Cargo(&["test", "--locked", "--all-targets", "--no-default-features"]),
        ],
    },
    Task {
        name: "coverage",
        about: "Run the tests with coverage. Fail under 85% of the lines. Writes lcov.info.",
        steps: &[Step::Cargo(&[
            "llvm-cov",
            "--locked",
            "--all-features",
            "--fail-under-lines",
            "85",
            "--lcov",
            "--output-path",
            "lcov.info",
        ])],
    },
    Task {
        name: "msrv",
        about: "Check each target with all features on the MSRV toolchain (1.97.0).",
        steps: &[Step::Toolchain(
            "1.97.0",
            &["check", "--locked", "--all-targets", "--all-features"],
        )],
    },
    Task {
        name: "doc",
        about: "Build the API docs with warnings denied.",
        steps: &[Step::CmdEnv(
            "warnings",
            &[("RUSTDOCFLAGS", "-D")],
            &["cargo", "doc", "--locked", "--no-deps", "--all-features"],
        )],
    },
    Task {
        name: "ci-gate",
        about: "CI only: fail when a required job did not pass (RESULTS, NOT_PASSED).",
        steps: &[Step::Run("ci-gate", ci_gate)],
    },
    Task {
        name: "verus",
        about: "Build Verus at the pinned commit and verify each spec in verification/.",
        steps: &[Step::Run("verus", crate::verus::run)],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &[
    "fmt",
    "clippy",
    "self-check",
    "test",
    "coverage",
    "msrv",
    "doc",
    "verus",
];

/// The tasks that only run locally. CI does not run them.
pub const LOCAL: &[&str] = &[];
