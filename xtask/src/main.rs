//! Automatisierung für das Repository (`cargo xtask <befehl>`).
//!
//! - `check-deps`: prüft, dass Abhängigkeiten nur nach unten zeigen (Plan 4.2, `FR-ARC`-Schichten).
//! - `check-forbidden-apis`: prüft, dass reine Crates keine Zeit-, Datei-, Netz- oder Zufallsaufrufe nutzen.
//! - `check`: beides.
//!
//! Die Schichttabelle ist hier die einzige Quelle. Neue Crates müssen eingetragen werden,
//! sonst schlägt die Prüfung fehl.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde_json::Value;

/// Schicht jedes Produkt-Crates (Plan Kap. 4.2). Niedrigere Zahl = tiefere Schicht.
const LAYERS: &[(&str, u8)] = &[
    ("ruxy-core", 0),
    ("ruxy-text", 1),
    ("ruxy-tokens", 1),
    ("ruxy-detect", 1),
    ("ruxy-actions", 1),
    ("ruxy-template", 1),
    ("ruxy-pipeline", 1),
    ("ruxy-store", 2),
    ("ruxy-capture", 2),
    ("ruxy-platform", 2),
    ("ruxy-ipc", 3),
    ("ruxyd", 4),
    ("ruxy-cli", 4),
    ("ruxy-ui", 4),
];
/// Testhilfen: nur als Dev-Abhängigkeit erlaubt, dürfen selbst alles nutzen.
const HILFS_CRATES: &[&str] = &["ruxy-testkit"];
/// Automatisierungswerkzeuge außerhalb des Produktgraphen.
const SCHICHTFREI: &[&str] = &["xtask"];
/// Das einzige, was `ruxy-ui` von internen Crates verwenden darf (Plan 4.2, E4).
const UI_ERLAUBT: &[&str] = &["ruxy-core", "ruxy-text", "ruxy-ipc"];
/// Crates ohne Ein-/Ausgabe, Zeit und Zufall (FR-ENG-004, Plan Architektur-Fitness 3).
const REINE_CRATES: &[&str] = &["ruxy-text", "ruxy-actions"];
/// Muster, die in reinen Crates nicht vorkommen dürfen.
const VERBOTEN: &[&str] = &[
    "std::fs",
    "std::net",
    "std::process",
    "std::env",
    "SystemTime",
    "Instant::now",
    "std::io::stdin",
    "thread_rng",
    "rand::",
    "tokio",
];

fn main() -> ExitCode {
    let befehl = std::env::args().nth(1).unwrap_or_default();
    let root = match Path::new(env!("CARGO_MANIFEST_DIR")).parent() {
        Some(root) => root.to_path_buf(),
        None => PathBuf::from("."),
    };
    let verstoesse = match befehl.as_str() {
        "check-deps" => check_deps(&root),
        "check-forbidden-apis" => check_forbidden_apis(&root),
        "check" => {
            let mut all = check_deps(&root);
            all.extend(check_forbidden_apis(&root));
            all
        }
        _ => {
            eprintln!("Verwendung: cargo xtask <check-deps|check-forbidden-apis|check>");
            return ExitCode::from(2);
        }
    };
    if verstoesse.is_empty() {
        println!("xtask {befehl}: keine Verstöße");
        ExitCode::SUCCESS
    } else {
        for v in &verstoesse {
            eprintln!("VERSTOSS: {v}");
        }
        eprintln!("xtask {befehl}: {} Verstöße", verstoesse.len());
        ExitCode::FAILURE
    }
}

fn layer_of(name: &str) -> Option<u8> {
    LAYERS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, layer)| *layer)
}

/// Liest `cargo metadata` und prüft die Schichtregeln.
fn check_deps(root: &Path) -> Vec<String> {
    match cargo_metadata(root) {
        Ok(meta) => analyze(&meta),
        Err(msg) => vec![msg],
    }
}

/// Reine Auswertung der Metadaten (ohne Prozessaufruf), damit sie testbar ist.
fn analyze(meta: &Value) -> Vec<String> {
    let packages = meta["packages"].as_array().cloned().unwrap_or_default();
    let names: BTreeSet<String> = packages
        .iter()
        .filter_map(|p| p["name"].as_str().map(str::to_owned))
        .collect();
    let mut out = Vec::new();

    for pkg in &packages {
        let Some(name) = pkg["name"].as_str() else {
            continue;
        };
        if SCHICHTFREI.contains(&name) || HILFS_CRATES.contains(&name) {
            continue;
        }
        let Some(own) = layer_of(name) else {
            out.push(format!(
                "{name}: nicht in der Schichttabelle (xtask/src/main.rs) eingetragen"
            ));
            continue;
        };
        for dep in pkg["dependencies"].as_array().into_iter().flatten() {
            let Some(dep_name) = dep["name"].as_str() else {
                continue;
            };
            if !names.contains(dep_name) {
                continue;
            }
            let kind = dep["kind"].as_str().unwrap_or("normal");
            if HILFS_CRATES.contains(&dep_name) {
                if kind != "dev" {
                    out.push(format!(
                        "{name}: {dep_name} darf nur als Dev-Abhängigkeit verwendet werden"
                    ));
                }
                continue;
            }
            if name == "ruxy-ui" {
                if !UI_ERLAUBT.contains(&dep_name) {
                    out.push(format!(
                        "ruxy-ui darf {dep_name} nicht verwenden (erlaubt: {UI_ERLAUBT:?})"
                    ));
                }
                continue;
            }
            match layer_of(dep_name) {
                Some(dep_layer) if dep_layer <= own => {}
                Some(dep_layer) => out.push(format!(
                    "{name} (E{own}) hängt von {dep_name} (E{dep_layer}) ab; Abhängigkeiten zeigen nur nach unten"
                )),
                None => out.push(format!("{name}: Abhängigkeit {dep_name} fehlt in der Schichttabelle")),
            }
        }
    }
    out
}

fn cargo_metadata(root: &Path) -> Result<Value, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("cargo metadata nicht startbar: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata fehlgeschlagen: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("cargo metadata: ungültiges JSON: {e}"))
}

/// Durchsucht die Quellen reiner Crates nach verbotenen APIs.
fn check_forbidden_apis(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for krate in REINE_CRATES {
        let mut files = Vec::new();
        collect_rs(&root.join("crates").join(krate).join("src"), &mut files);
        for file in files {
            match fs::read_to_string(&file) {
                Ok(text) => out.extend(scan_source(&file.display().to_string(), &text)),
                Err(e) => out.push(format!("{}: nicht lesbar: {e}", file.display())),
            }
        }
    }
    out
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Sucht verbotene Muster zeilenweise. Kommentarzeilen werden übersprungen.
fn scan_source(label: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        for pattern in VERBOTEN {
            if line.contains(pattern) {
                out.push(format!("{label}:{}: verbotene API `{pattern}`", index + 1));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn layered_dependencies_pass() {
        let meta = json!({"packages": [
            {"name": "ruxy-store", "dependencies": [{"name": "ruxy-core", "kind": null}]},
            {"name": "ruxy-core", "dependencies": []}
        ]});
        assert!(analyze(&meta).is_empty());
    }

    #[test]
    fn upward_dependency_is_reported() {
        let meta = json!({"packages": [
            {"name": "ruxy-text", "dependencies": [{"name": "ruxy-store", "kind": null}]},
            {"name": "ruxy-store", "dependencies": []}
        ]});
        assert_eq!(analyze(&meta).len(), 1);
    }

    #[test]
    fn ui_may_only_use_its_allowlist() {
        let meta = json!({"packages": [
            {"name": "ruxy-ui", "dependencies": [{"name": "ruxy-store", "kind": null}]},
            {"name": "ruxy-store", "dependencies": []}
        ]});
        assert_eq!(analyze(&meta).len(), 1);
    }

    #[test]
    fn testkit_is_allowed_as_dev_dependency_only() {
        let dev = json!({"packages": [
            {"name": "ruxy-text", "dependencies": [{"name": "ruxy-testkit", "kind": "dev"}]},
            {"name": "ruxy-testkit", "dependencies": []}
        ]});
        assert!(analyze(&dev).is_empty());
        let normal = json!({"packages": [
            {"name": "ruxy-text", "dependencies": [{"name": "ruxy-testkit", "kind": null}]},
            {"name": "ruxy-testkit", "dependencies": []}
        ]});
        assert_eq!(analyze(&normal).len(), 1);
    }

    #[test]
    fn unregistered_crate_is_reported() {
        let meta = json!({"packages": [{"name": "ruxy-neu", "dependencies": []}]});
        assert_eq!(analyze(&meta).len(), 1);
    }

    #[test]
    fn forbidden_api_in_code_is_found_but_comments_are_ignored() {
        let src =
            "use std::fs;\n// std::fs in einem Kommentar ist erlaubt\nlet t = SystemTime::now();";
        assert_eq!(scan_source("x.rs", src).len(), 2);
    }
}
