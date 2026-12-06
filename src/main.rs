//! sigmaos-ports — SigmaOS ports tree database CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_ports::PortsDb`.
//! DB persists via `PortsDb::save` at `default_db_path()`.

use sigmaos_ports::{default_db_path, Port, PortState, PortsDb};
use std::env;
use std::path::PathBuf;
use std::process::exit;

fn db_file() -> PathBuf {
    default_db_path().unwrap_or_else(|| {
        let mut p = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("/tmp/.local/share"));
        p.push("sigmaos/ports/db.json");
        p
    })
}

fn load() -> PortsDb {
    let path = db_file();
    if path.exists() {
        if let Ok(db) = PortsDb::load(&path) {
            return db;
        }
    }
    PortsDb::default()
}

fn save(db: &PortsDb) -> Result<(), String> {
    db.save(&db_file()).map_err(|e| e.to_string())
}

fn parse_state(s: &str) -> Result<PortState, String> {
    match s.to_lowercase().as_str() {
        "available" => Ok(PortState::Available),
        "building" => Ok(PortState::Building),
        "installed" => Ok(PortState::Installed),
        "failed" => Ok(PortState::Failed),
        other => Err(format!("invalid state '{other}'")),
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-ports <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <name> <category> <version> <description> [dep,dep...] [license]");
    eprintln!("  get <name>");
    eprintln!("  category <cat>");
    eprintln!("  categories");
    eprintln!("  plan <name>                   dependency build order");
    eprintln!("  state <name> <available|building|installed|failed>");
    eprintln!("  by-state <state>");
    eprintln!("  search <query>");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut db = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() < 5 {
                    return Err("usage: sigmaos-ports add <name> <category> <version> <description> [dep,dep...] [license]".into());
                }
                let depends: Vec<String> = args
                    .get(5)
                    .map(|d| {
                        d.split(',')
                            .filter(|s| !s.is_empty())
                            .map(String::from)
                            .collect()
                    })
                    .unwrap_or_default();
                let port = Port {
                    name: args[1].clone(),
                    category: args[2].clone(),
                    version: args[3].clone(),
                    description: args[4].clone(),
                    depends,
                    license: args.get(6).cloned().unwrap_or_default(),
                    state: PortState::Available,
                    maintainer: String::new(),
                };
                db.add(port).map_err(|e| e.to_string())?;
                save(&db)?;
                println!("added port '{}'", args[1]);
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-ports get <name>".into());
                }
                match db.get(&args[1]) {
                    Some(p) => {
                        println!("name: {}", p.name);
                        println!("category: {}", p.category);
                        println!("version: {}", p.version);
                        println!("description: {}", p.description);
                        println!("state: {:?}", p.state);
                        println!("depends: {}", p.depends.join(", "));
                        println!("license: {}", p.license);
                    }
                    None => return Err(format!("port '{}' not found", args[1])),
                }
            }
            "category" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-ports category <cat>".into());
                }
                for p in db.in_category(&args[1]) {
                    println!("{} {} [{:?}]", p.name, p.version, p.state);
                }
            }
            "categories" => {
                for c in db.list_categories() {
                    println!("{c}");
                }
            }
            "plan" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-ports plan <name>".into());
                }
                for name in db.build_plan(&args[1]).map_err(|e| e.to_string())? {
                    println!("{name}");
                }
            }
            "state" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-ports state <name> <state>".into());
                }
                db.set_state(&args[1], parse_state(&args[2])?)
                    .map_err(|e| e.to_string())?;
                save(&db)?;
                println!("{} -> {}", args[1], args[2]);
            }
            "by-state" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-ports by-state <state>".into());
                }
                for p in db.by_state(parse_state(&args[1])?) {
                    println!("{} {}", p.name, p.version);
                }
            }
            "search" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-ports search <query>".into());
                }
                for p in db.search(&args[1]) {
                    println!("{} — {}", p.name, p.description);
                }
            }
            "path" => println!("{}", db_file().display()),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-ports: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
