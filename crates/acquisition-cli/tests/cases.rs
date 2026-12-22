//! The cases written as data: every file of `tests/cases/`, a world, the
//! commands run over it and what each must say, run here and nowhere
//! else. A file is a transcript as the goldens are (`harness`,
//! `Transcript`), with the world and every check in it:
//!
//! | line | what it says |
//! | --- | --- |
//! | `# <text>` | why, with the ruling's id; no check begins so but those below |
//! | `@ <a world's line>` | what the store holds, or what lands before the next command |
//! | `$ acq <args>` | a command run, its streams and its exit recorded under it |
//! | `? acq <args>` | a command run and only checked: its words are no golden's |
//! | `# holds <json string>` | either stream holds it |
//! | `# lacks <json string>` | neither does |
//! | `# json <check>` | its one JSON document, as `world.rs`'s `differs` reads a check |
//! | `# exit <n>` | it exits so: a `?` command with no such line exits 0 |
//!
//! A world's lines are `acquisition-client/tests/harness/world.rs`'s, its
//! instant the test's now. The lines a person writes are kept as they
//! are; `ACQ_UPDATE_FIXTURES=1` writes the streams again and nothing else.

use std::path::{Path, PathBuf};

use crate::harness;
use harness::seeded::world::{World, differs};
use harness::seeded::worlds;
use harness::{Transcript, shell_words, sole_json, unified};

/// The lines up to a command, the command, and its checks.
#[derive(Default)]
struct Step {
    before: Vec<String>,
    command: Option<String>,
    checks: Vec<String>,
}

/// A case's steps: every line of it outside a recorded stream.
fn steps(text: &str) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    let mut recorded = false;
    for line in text.lines() {
        let starts = |all: &[&str]| all.iter().any(|start| line.starts_with(start));
        recorded = starts(&["--- "]) || recorded && !starts(&["$ acq ", "? acq ", "@ ", "# "]);
        if recorded || line.is_empty() {
            continue;
        }
        let check = starts(&["# holds ", "# lacks ", "# json ", "# exit "]);
        if steps
            .last()
            .is_none_or(|step| step.command.is_some() && !check)
        {
            steps.push(Step::default());
        }
        let step = steps.last_mut().expect("the step just pushed");
        match line {
            line if check => {
                assert!(step.command.is_some(), "a check of no command: {line}");
                step.checks.push(line.to_string());
            }
            line if starts(&["$ ", "? "]) => step.command = Some(line.to_string()),
            line => step.before.push(line.to_string()),
        }
    }
    steps
}

/// What is not so of one case, `text` its file's.
fn faults(name: &str, shown: &str, path: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    let scratch = harness::scratch(name);
    let mut world = World::new(worlds());
    let mut t = Transcript::new(&scratch.0);
    let mut faults = Vec::new();
    for step in steps(&text) {
        let lands: Vec<&str> = step
            .before
            .iter()
            .filter(|l| !l.starts_with('#'))
            .map(|l| l.strip_prefix("@ ").unwrap_or(l))
            .collect();
        if !lands.is_empty() {
            world.add(&lands.join("\n"));
            world.write(&scratch.0.join("store"), harness::now());
            world.written();
        }
        let command = step.command.expect("lines after the last command");
        let words = shell_words(&command["$ acq ".len()..]);
        let args: Vec<&str> = words.iter().map(String::as_str).collect();
        let out = t.output(&args, None);
        let mut fault = |check: &str, (says, stood): (String, String)| {
            faults.push(format!(
                "  {command}\n  {check}\n    - {says}\n    + {stood}"
            ));
        };
        let mut exits = 0;
        for check in &step.checks {
            let (kind, rest) = check[2..].split_once(' ').expect("a check's words");
            let said: String = match kind {
                "json" => {
                    if let Some(found) = differs(&sole_json(&out), rest) {
                        fault(check, found);
                    }
                    continue;
                }
                "exit" => {
                    exits = rest.parse().expect("an exit status");
                    continue;
                }
                _ => serde_json::from_str(rest).expect("a check's JSON string"),
            };
            if Transcript::holds(&out, &said) != (kind == "holds") {
                fault(check, (check[2..].to_string(), harness::text(&out)));
            }
        }
        if !t.text.is_empty() {
            t.text.push('\n');
        }
        for line in step.before.iter().chain([&command]).chain(&step.checks) {
            t.text.push_str(line);
            t.text.push('\n');
        }
        if command.starts_with('$') {
            // a golden names what a reader must find (C122)
            assert!(
                !step.checks.is_empty(),
                "{command}: recorded, and nothing checked"
            );
            t.streams(&out);
        } else if out.status.code() != Some(exits) {
            fault("its exit", (exits.to_string(), harness::text(&out)));
        }
    }
    let actual = t.normalised();
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::write(path, &actual).unwrap();
    } else if actual != text {
        faults.push(format!(
            "{}\n  if this is meant, ACQ_UPDATE_FIXTURES=1 cargo nextest run -p \
             acquisition-cli --test main cases writes {shown}'s streams again",
            unified(&text, &actual)
        ));
    }
    faults
}

#[test]
fn every_case_says_what_its_file_says() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases");
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort();
    // at once, each over a world of its own; one that panics fails as
    // itself, its words printed as it does
    let said: Vec<String> = std::thread::scope(|scope| {
        let run = |path: &PathBuf| {
            let path = path.clone();
            scope.spawn(move || {
                let name = path.file_stem().unwrap().to_str().unwrap().to_string();
                let shown = format!("tests/cases/{name}.case");
                let faults = std::panic::catch_unwind(|| faults(&name, &shown, &path))
                    .unwrap_or_else(|_| vec!["  it panicked: its words are above".to_string()]);
                (!faults.is_empty())
                    .then(|| format!("FAILED ROW {name} ({shown})\n{}\n", faults.join("\n")))
            })
        };
        let running: Vec<_> = files.iter().map(run).collect();
        running
            .into_iter()
            .filter_map(|run| run.join().unwrap())
            .collect()
    });
    assert!(
        said.is_empty(),
        "- the case, + this build\n\n{}",
        said.join("\n")
    );
}
