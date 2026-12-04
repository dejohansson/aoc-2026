use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

const CHECKS: [&[&str]; 2] = [&["fmt", "--check"], &["clippy", "--", "-D", "warnings"]];

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("ci") => ci(),
        Some("day") => day(args.next().as_deref()),
        Some("start") => start(args.next().as_deref()),
        _ => {
            eprintln!("usage: cargo ci | cargo day <number> | cargo start [--release]");
            ExitCode::FAILURE
        }
    }
}

fn ci() -> ExitCode {
    let steps: Vec<&[&str]> = CHECKS.iter().copied().chain([&["build"][..]]).collect();
    run_steps("ci", &steps)
}

fn start(flag: Option<&str>) -> ExitCode {
    let release = match flag {
        None => false,
        Some("--release") => true,
        Some(other) => {
            eprintln!("unknown argument: {other}\nusage: cargo start [--release]");
            return ExitCode::FAILURE;
        }
    };
    if !in_day_folder() {
        eprintln!("cargo start only works inside a day folder, e.g. `cd day01 && cargo start`");
        return ExitCode::FAILURE;
    }
    let build: &[&str] = if release {
        &["build", "--release"]
    } else {
        &["build"]
    };
    let run: &[&str] = if release {
        &["run", "--release"]
    } else {
        &["run"]
    };
    let steps: Vec<&[&str]> = CHECKS.iter().copied().chain([build, run]).collect();
    run_steps("start", &steps)
}

fn in_day_folder() -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (Ok(root), Ok(cwd)) = (root.canonicalize(), std::env::current_dir()) else {
        return false;
    };
    cwd.parent() == Some(root.as_path())
        && cwd
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("day"))
}

fn run_steps(name: &str, steps: &[&[&str]]) -> ExitCode {
    for step in steps {
        let label = step.join(" ");
        eprintln!("==> cargo {label}");
        match Command::new("cargo").args(*step).status() {
            Ok(status) if status.success() => {}
            Ok(_) => {
                eprintln!("{name} failed at: cargo {label}");
                return ExitCode::FAILURE;
            }
            Err(err) => {
                eprintln!("could not run cargo {label}: {err}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

fn day(arg: Option<&str>) -> ExitCode {
    let Some(number) = arg
        .and_then(|a| a.parse::<u32>().ok())
        .filter(|n| (1..=99).contains(n))
    else {
        eprintln!("usage: cargo day <number 1-99>");
        return ExitCode::FAILURE;
    };
    let name = format!("day{number:02}");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let dir = root.join(&name);
    if dir.exists() {
        eprintln!("{name} already exists");
        return ExitCode::FAILURE;
    }

    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition.workspace = true\n\
         rust-version.workspace = true\n\n[lints]\nworkspace = true\n"
    );
    let main_rs = include_str!("../templates/main.rs");

    let result = fs::create_dir_all(dir.join("src"))
        .and_then(|()| fs::write(dir.join("Cargo.toml"), manifest))
        .and_then(|()| fs::write(dir.join("src/main.rs"), main_rs))
        .and_then(|()| fs::write(dir.join("input.txt"), ""))
        .and_then(|()| fs::write(dir.join("example.txt"), ""));
    match result {
        Ok(()) => {
            eprintln!("created {name}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("failed to create {name}: {err}");
            ExitCode::FAILURE
        }
    }
}
