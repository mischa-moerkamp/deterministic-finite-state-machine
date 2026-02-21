use serde::Deserialize;
use std::{
    collections::HashMap,
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Deserialize)]
struct Suite {
    #[serde(default)]
    _version: Option<u32>,
    cases: Vec<Case>,
}

#[derive(Debug, Deserialize)]
struct Case {
    name: String,
    dfsm: DfsmSpec,
}

#[derive(Debug, Deserialize)]
struct DfsmSpec {
    num_states: usize,
    start: usize,
    accept: Vec<usize>,
    // transitions[state] = Vec<(byte-as-String, to)>
    transitions: Vec<Vec<(String, usize)>>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // CLI: [path] [--out dir] [--format svg|dot] [--dot path/to/dot]
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    let path = if !args.is_empty() && !args[0].starts_with("--") {
        args.remove(0)
    } else {
        "cases/cases.toml".to_string()
    };
    let mut out_dir = "diagrams".to_string();
    let mut format = "svg".to_string();
    let mut dot_override: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" if i + 1 < args.len() => {
                out_dir = args[i + 1].clone();
                i += 2;
            }
            "--format" if i + 1 < args.len() => {
                format = args[i + 1].clone();
                i += 2;
            }
            "--dot" if i + 1 < args.len() => {
                dot_override = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            other => {
                eprintln!("Unknown arg: {other}");
                std::process::exit(2);
            }
        }
    }

    if format != "svg" && format != "dot" {
        eprintln!("Unsupported format '{format}'. Allowed values: svg, dot");
        std::process::exit(2);
    }

    let suite = load_suite(&path)?;

    // Ensure output folders exist
    let dot_dir = Path::new(&out_dir).join("dot");
    fs::create_dir_all(&dot_dir)?;
    let svg_dir = Path::new(&out_dir).join("svg");
    if format == "svg" {
        fs::create_dir_all(&svg_dir)?;
    }

    // Resolve dot
    let dot_cmd = if format == "svg" {
        dot_override.or_else(find_dot)
    } else {
        None
    };

    for case in &suite.cases {
        let dot_text = to_dot(&case.name, &case.dfsm)?;
        let slug = slugify(&case.name);

        // write DOT
        let dot_path = dot_dir.join(format!("{slug}.dot"));
        fs::write(&dot_path, dot_text)?;

        // optionally render SVG
        if format == "svg" {
            if let Some(dot) = &dot_cmd {
                let out_path = svg_dir.join(format!("{slug}.svg"));
                let status = Command::new(dot)
                    .args(["-T", "svg", "-o"])
                    .arg(&out_path)
                    .arg(&dot_path)
                    .status();
                match status {
                    Ok(s) if s.success() => println!("Rendered svg/{}", slug),
                    Ok(s) => eprintln!("dot exited with status {s:?} for {slug}"),
                    Err(e) => eprintln!("Failed to run dot for {slug}: {e}"),
                }
            } else {
                eprintln!("Graphviz not found; skipped rendering for {}", slug);
            }
        }
    }

    if format == "svg" {
        if dot_cmd.is_some() {
            println!(
                "Done. DOT files in: {}.  Rendered SVGs in: {}",
                dot_dir.display(),
                svg_dir.display()
            );
        } else {
            println!(
                "Done. DOT files in: {}.  (skipped svg: Graphviz not found)",
                dot_dir.display()
            );
        }
    } else {
        println!("Done. DOT files in: {}.", dot_dir.display());
    }

    Ok(())
}

fn load_suite(path: &str) -> Result<Suite, io::Error> {
    let text = fs::read_to_string(path)?;
    toml::from_str::<Suite>(&text).map_err(|e| io::Error::new(io::ErrorKind::Other, e))
}

fn find_dot() -> Option<PathBuf> {
    // 1) Try PATH
    if Command::new("dot").arg("-V").output().is_ok() {
        return Some(PathBuf::from("dot"));
    }
    // 2) Common Windows locations
    let candidates = [
        r"C:\Program Files\Graphviz\bin\dot.exe",
        r"C:\Program Files (x86)\Graphviz\bin\dot.exe",
        r"C:\Program Files (x86)\Graphviz2.38\bin\dot.exe",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn slugify(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' => c,
            _ => '-',
        })
        .collect::<String>()
        .trim_matches('-')
        .to_lowercase()
}

fn to_dot(case_name: &str, spec: &DfsmSpec) -> Result<String, String> {
    if spec.transitions.len() != spec.num_states {
        return Err(format!(
            "expected {} transition rows, got {}",
            spec.num_states,
            spec.transitions.len()
        ));
    }
    if spec.start >= spec.num_states {
        return Err(format!("start {} out of range 0..{}", spec.start, spec.num_states));
    }

    // group labels by (from,to)
    let mut grouped: HashMap<(usize, usize), Vec<String>> = HashMap::new();
    for (from, row) in spec.transitions.iter().enumerate() {
        for (sym, to) in row {
            if *to >= spec.num_states {
                return Err(format!(
                    "transition from {} on {:?} -> {} out of range",
                    from, sym, to
                ));
            }
            grouped.entry((from, *to)).or_default().push(sym.clone());
        }
    }

    let mut out = String::new();
    out.push_str("digraph DFSM {\n");
    out.push_str("  rankdir=LR;\n");
    out.push_str("  labelloc=\"t\";\n");
    out.push_str(&format!("  label=\"{}\";\n", dot_escape(case_name)));
    out.push_str("  node [shape=circle, fontname=\"Helvetica\"];\n");

    for s in 0..spec.num_states {
        let shape = if spec.accept.contains(&s) { "doublecircle" } else { "circle" };
        out.push_str(&format!("  s{s} [shape={shape}, label=\"{s}\"];\n"));
    }

    out.push_str("  __start [shape=point, label=\"\"];\n");
    out.push_str(&format!("  __start -> s{};\n", spec.start));

    let mut keys = grouped.keys().cloned().collect::<Vec<_>>();
    keys.sort_unstable();
    for (from, to) in keys {
        let mut labels = grouped.get(&(from, to)).unwrap().clone();
        labels.sort();
        let joined = labels.join(", ");
        out.push_str(&format!(
            "  s{from} -> s{to} [label=\"{}\", fontname=\"Helvetica\"];\n",
            dot_escape(&joined)
        ));
    }

    out.push_str("}\n");
    Ok(out)
}

fn dot_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}