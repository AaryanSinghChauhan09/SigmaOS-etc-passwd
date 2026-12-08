#![forbid(unsafe_code)]
//! sigmaos-etc-passwd — inspect and validate /etc/passwd, /etc/shadow,
//! and /etc/group (Debian account databases).

use etc_passwd::accounts as acct;
use std::process::exit;

const DEFAULT_PASSWD: &str = "/etc/passwd";
const DEFAULT_SHADOW: &str = "/etc/shadow";
const DEFAULT_GROUP: &str = "/etc/group";

fn opt_value(args: &[String], flag: &str, default: &str) -> String {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].clone())
        .unwrap_or_else(|| default.to_string())
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

fn print_lines(lines: impl Iterator<Item = String>) {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for l in lines {
        let _ = writeln!(out, "{l}");
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-etc-passwd <command> [--passwd F] [--shadow F] [--group F]");
    eprintln!("commands:");
    eprintln!("  users                     list passwd entries");
    eprintln!("  user <name>               show one passwd entry");
    eprintln!("  shadow                    list shadow entries (hashes masked)");
    eprintln!("  groups                    list group entries");
    eprintln!("  check                     consistency check (pwck-lite)");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "users" => {
                let file = opt_value(&args, "--passwd", DEFAULT_PASSWD);
                let entries = acct::parse_passwd(&read(&file)?).map_err(|e| e.to_string())?;
                print_lines(entries.iter().map(|e| {
                    format!(
                        "{}:{}:{}:{}:{}:{}",
                        e.name, e.uid, e.gid, e.gecos, e.home, e.shell
                    )
                }));
            }
            "user" => {
                if args.len() < 2 {
                    return Err("usage: user <name>".into());
                }
                let file = opt_value(&args, "--passwd", DEFAULT_PASSWD);
                let entries = acct::parse_passwd(&read(&file)?).map_err(|e| e.to_string())?;
                match entries.iter().find(|e| e.name == args[1]) {
                    Some(e) => println!("{}", e.to_line()),
                    None => return Err(format!("{}: no such user", args[1])),
                }
            }
            "shadow" => {
                let file = opt_value(&args, "--shadow", DEFAULT_SHADOW);
                let entries = acct::parse_shadow(&read(&file)?).map_err(|e| e.to_string())?;
                print_lines(
                    entries
                        .iter()
                        .map(|e| format!("{}:{}", e.name, e.masked_password())),
                );
            }
            "groups" => {
                let file = opt_value(&args, "--group", DEFAULT_GROUP);
                let entries = acct::parse_group(&read(&file)?).map_err(|e| e.to_string())?;
                for e in &entries {
                    println!(
                        "{}:{}:{}:{}",
                        e.name,
                        e.gid,
                        e.password,
                        e.members.join(",")
                    );
                }
            }
            "check" => {
                let pfile = opt_value(&args, "--passwd", DEFAULT_PASSWD);
                let sfile = opt_value(&args, "--shadow", DEFAULT_SHADOW);
                let passwd = match acct::parse_passwd(&read(&pfile)?) {
                    Ok(v) => v,
                    Err(e) => return Err(format!("{pfile}: {e}")),
                };
                let shadow = match acct::parse_shadow(&read(&sfile)?) {
                    Ok(v) => v,
                    Err(e) => return Err(format!("{sfile}: {e}")),
                };
                let problems = acct::check_consistency(&passwd, &shadow);
                if problems.is_empty() {
                    println!(
                        "ok: {} passwd, {} shadow entries consistent",
                        passwd.len(),
                        shadow.len()
                    );
                } else {
                    for p in &problems {
                        println!("{p}");
                    }
                    return Err(format!("{} problem(s) found", problems.len()));
                }
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-etc-passwd: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
