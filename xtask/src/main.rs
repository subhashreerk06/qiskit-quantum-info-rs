//! Repository orchestration binary for `qiskit-quantum-info-rs`.

use std::env;
use std::process::{Command, ExitStatus};

use anyhow::{bail, Context, Result};

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        print_usage();
        return Ok(());
    };

    match command.as_str() {
        "lint" => {
            run_checked("cargo", &["fmt", "--check"])?;
            run_checked(
                "cargo",
                &[
                    "clippy",
                    "--workspace",
                    "--all-targets",
                    "--all-features",
                    "--",
                    "-D",
                    "warnings",
                ],
            )?;
        }
        "test" => {
            run_checked("cargo", &["test", "--workspace"])?;
            run_checked("cargo", &["nextest", "run", "--workspace"])?;
        }
        "docs" => {
            run_checked("cargo", &["doc", "--workspace", "--no-deps"])?;
        }
        "bench-smoke" => {
            run_checked(
                "cargo",
                &[
                    "bench",
                    "-p",
                    "qi-bench",
                    "--bench",
                    "smoke",
                    "--",
                    "--sample-size",
                    "10",
                ],
            )?;
        }
        "qa" => {
            run_checked("cargo", &["fmt", "--check"])?;
            run_checked(
                "cargo",
                &[
                    "clippy",
                    "--workspace",
                    "--all-targets",
                    "--all-features",
                    "--",
                    "-D",
                    "warnings",
                ],
            )?;
            run_checked("cargo", &["test", "--workspace"])?;
        }
        _ => {
            bail!("unknown xtask command: {command}");
        }
    }

    Ok(())
}

fn run_checked(program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("failed to spawn `{program}`"))?;
    ensure_success(program, args, status)
}

fn ensure_success(program: &str, args: &[&str], status: ExitStatus) -> Result<()> {
    if status.success() {
        Ok(())
    } else {
        bail!(
            "command `{program} {}` exited with status {status}",
            args.join(" ")
        )
    }
}

fn print_usage() {
    eprintln!("usage: cargo xtask <lint|test|docs|bench-smoke|qa>");
}
