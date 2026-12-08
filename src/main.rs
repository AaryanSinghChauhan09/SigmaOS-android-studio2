//! SigmaOS-android-studio2 — IDE manager CLI.
//!
//! Commands:
//!   editor <file> [--set TEXT] [--save]     open/edit/save buffer
//!   project open <name> <root> [--target name:binary|library|test]
//!   project list
//!   debug start <binary> [--bp file:line] [--pause|--resume|--stop]
//!   debug state | breakpoints
//!   console <info|warn|error> <msg...>      push + dump console
//!   plugins [--dir DIR]                     scan *.plugin.json

use android_studio2::{IDEConfig, IDE};
use std::path::PathBuf;
use std::process::ExitCode;

fn ide() -> anyhow::Result<IDE> {
    IDE::new()
}

fn positional(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--set" | "--bp" | "--target" | "--dir" | "--data-dir" => i += 2,
            s if s.starts_with("--") => i += 1,
            _ => {
                out.push(args[i].clone());
                i += 1;
            }
        }
    }
    out
}

fn flag_val<'a>(args: &'a [String], flag: &str) -> Option<&'a String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: android-studio2 editor|project|debug|console|plugins ...");
        return ExitCode::from(2);
    }
    let cmd = args[0].as_str();
    // editor takes the file directly; other commands take a subcommand
    let (sub, rest): (&str, &[String]) = if cmd == "editor" {
        ("", &args[1..])
    } else {
        (args[1].as_str(), &args[2..])
    };
    let pos = positional(rest);
    let result: anyhow::Result<()> = (|| {
        let mut ide = ide()?;
        match (cmd, sub) {
            ("editor", _) => {
                let Some(file) = pos.first() else {
                    anyhow::bail!("usage: editor <file> [--set TEXT] [--save]");
                };
                ide.editor.open(file)?;
                if let Some(text) = flag_val(rest, "--set") {
                    ide.editor.set_content(text)?;
                }
                let dirty = ide.editor.is_dirty();
                if rest.iter().any(|a| a == "--save") {
                    ide.editor.save()?;
                    println!("saved {}", file);
                } else {
                    let content = ide.editor.content().unwrap_or("");
                    let preview: String = content.chars().take(200).collect();
                    println!("open {} dirty={dirty} bytes={}", file, content.len());
                    if !preview.is_empty() {
                        println!("---\n{preview}");
                    }
                }
            }
            ("project", _) => {
                let mut pm = android_studio2::ProjectManager::new(IDEConfig::default())?;
                match sub {
                    "open" => {
                        if pos.len() < 2 {
                            anyhow::bail!("usage: project open <name> <root> [--target n:kind]");
                        }
                        pm.open(&pos[0], PathBuf::from(&pos[1]))?;
                        if let Some(spec) = flag_val(rest, "--target") {
                            let mut it = spec.splitn(2, ':');
                            let name = it.next().unwrap_or("");
                            let kind = match it.next().unwrap_or("binary") {
                                "library" => android_studio2::TargetKind::Library,
                                "test" => android_studio2::TargetKind::Test,
                                _ => android_studio2::TargetKind::Binary,
                            };
                            pm.add_target(android_studio2::BuildTarget {
                                name: name.to_string(),
                                kind,
                            })?;
                        }
                        let Some(p) = pm.active() else {
                            eprintln!("open failed: no active project");
                            return Ok(ExitCode::FAILURE);
                        };
                        println!(
                            "open {} root={} targets={}",
                            p.name,
                            p.root.display(),
                            p.targets.len()
                        );
                    }
                    _ => {
                        for p in pm.all() {
                            println!(
                                "{} {} targets={}",
                                p.name,
                                p.root.display(),
                                p.targets.len()
                            );
                        }
                    }
                }
            }
            ("debug", "start") => {
                let Some(bin) = pos.first() else {
                    anyhow::bail!("usage: debug start <binary> [--bp file:line]");
                };
                ide.debugger.start(bin)?;
                if let Some(bp) = flag_val(rest, "--bp") {
                    if let Some((f, l)) = bp.rsplit_once(':') {
                        if let Ok(line) = l.parse::<u32>() {
                            ide.debugger
                                .toggle_breakpoint(std::path::Path::new(f), line)?;
                        }
                    }
                }
                println!(
                    "state={:?} breakpoints={}",
                    ide.debugger.state(),
                    ide.debugger.breakpoint_count()
                );
            }
            ("debug", "state") => {
                println!(
                    "state={:?} breakpoints={}",
                    ide.debugger.state(),
                    ide.debugger.breakpoint_count()
                );
            }
            ("debug", "pause") | ("debug", "resume") | ("debug", "stop") => {
                match sub {
                    "pause" => ide.debugger.pause()?,
                    "resume" => ide.debugger.resume()?,
                    _ => ide.debugger.stop()?,
                }
                println!("state={:?}", ide.debugger.state());
            }
            ("console", _) => {
                let level = pos.first().map(String::as_str).unwrap_or("info");
                let msg = pos.get(1..).unwrap_or(&[]).join(" ");
                match level {
                    "warn" => ide.console.warn(&msg),
                    "error" => ide.console.error(&msg),
                    _ => ide.console.info(&msg),
                }
                for l in ide.console.lines() {
                    println!("{:?}: {}", l.level, l.text);
                }
            }
            ("plugins", _) => {
                if let Some(d) = flag_val(rest, "--dir") {
                    let cfg = IDEConfig {
                        data_dir: d.clone(),
                        ..Default::default()
                    };
                    let mut pm = android_studio2::PluginManager::new(cfg)?;
                    pm.rescan()?;
                    for p in pm.enabled() {
                        println!("{} {} v{}", p.id, p.name, p.version);
                    }
                } else {
                    anyhow::bail!("plugins needs --dir DIR");
                }
            }
            _ => anyhow::bail!("unknown command: {cmd} {sub}"),
        }
        Ok(())
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
