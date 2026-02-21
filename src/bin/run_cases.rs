use serde::Deserialize;
use std::{env, fs, io};

use deterministic_finite_state_machine::Dfsm;

#[derive(Debug, Deserialize)]
struct Suite {
    #[serde(default)]
    version: Option<u32>,
    cases: Vec<Case>,
}

#[derive(Debug, Deserialize)]
struct Case {
    name: String,
    dfsm: DfsmSpec,
    run: RunSpec,
}

#[derive(Debug, Deserialize)]
struct DfsmSpec {
    num_states: usize,
    start: usize,
    accept: Vec<usize>,
    // transitions[state] = Vec<(byte-as-String, to)>
    transitions: Vec<Vec<(String, usize)>>,
}

#[derive(Debug, Deserialize)]
struct RunSpec {
    inputs: Vec<String>,
    expected: Vec<bool>,
}

fn build_dfsm(spec: &DfsmSpec) -> Result<Dfsm, String> {
    if spec.num_states == 0 {
        return Err("num_states must be > 0".into());
    }
    if spec.start >= spec.num_states {
        return Err(format!("start {} out of range 0..{}", spec.start, spec.num_states));
    }
    if spec.transitions.len() != spec.num_states {
        return Err(format!(
            "expected {} transition rows, got {}",
            spec.num_states,
            spec.transitions.len()
        ));
    }

    let mut dfsm = Dfsm::new(spec.num_states, spec.start);
    for &a in &spec.accept {
        if a >= spec.num_states {
            return Err(format!("accepting state {} out of range", a));
        }
        dfsm.add_accept(a);
    }

    for (s, row) in spec.transitions.iter().enumerate() {
        for (bstr, to) in row {
            let bytes = bstr.as_bytes();
            if bytes.len() != 1 {
                return Err(format!("byte {:?} at state {} must be 1 char", bstr, s));
            }
            if *to >= spec.num_states {
                return Err(format!("transition from {} on {:?} -> {} out of range", s, bstr, to));
            }
            dfsm.add_transition(s, bytes[0], *to);
        }
    }

    Ok(dfsm)
}

fn load_suite(path: &str) -> Result<Suite, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {}: {}", path, e))?;
    toml::from_str::<Suite>(&text).map_err(|e| format!("parse TOML: {}", e))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "cases/cases.toml".to_string());

    let suite = load_suite(&path).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    let version = suite.version.unwrap_or(1);
    const SUPPORTED: u32 = 1;
    if version != SUPPORTED {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("unsupported suite version {version}; expected {SUPPORTED}"),
        ).into());
    }

    let mut total = 0usize;
    let mut passed = 0usize;

    for case in &suite.cases {
        if case.run.inputs.len() != case.run.expected.len() {
            eprintln!(
                "Case '{}' has mismatched inputs/expected lengths ({} vs {})",
                case.name,
                case.run.inputs.len(),
                case.run.expected.len()
            );
            continue;
        }

        let dfsm = match build_dfsm(&case.dfsm) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("Case '{}': invalid DFSM: {}", case.name, e);
                continue;
            }
        };

        println!("== Case: {} ==", case.name);
        for (i, (inp, &exp)) in case
            .run
            .inputs
            .iter()
            .zip(case.run.expected.iter())
            .enumerate()
        {
            let got = dfsm.accepts(inp.as_bytes());
            let ok = got == exp;
            total += 1;
            if ok {
                passed += 1;
            }
            println!(
                "  [{}] input={:?} expected={} got={} {}",
                i,
                inp,
                exp,
                got,
                if ok { "PASS" } else { "FAIL" }
            );
        }
        println!();
    }

    println!("Summary: {}/{} passed", passed, total);
    if passed != total {
        std::process::exit(1);
    }
    Ok(())
}