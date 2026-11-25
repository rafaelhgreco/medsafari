//! Garante a regra de dependência da arquitetura hexagonal lendo o `cargo metadata`.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

use serde_json::Value;

/// Dependências internas permitidas por crate: domain <- application <- adapters <- bootstrap.
const ALLOWED: &[(&str, &[&str])] = &[
    ("domain", &[]),
    ("application", &["domain"]),
    ("adapters-http", &["application", "domain"]),
    ("adapters-postgres", &["application", "domain"]),
    (
        "bootstrap",
        &[
            "adapters-http",
            "adapters-postgres",
            "application",
            "domain",
        ],
    ),
];

/// Nome de cada membro do workspace e de todas as suas dependências diretas.
fn direct_dependencies() -> BTreeMap<String, BTreeSet<String>> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "cargo metadata failed");

    let metadata: Value = serde_json::from_slice(&output.stdout).unwrap();
    metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|package| {
            let name = package["name"].as_str().unwrap().to_string();
            let deps = package["dependencies"]
                .as_array()
                .unwrap()
                .iter()
                .map(|dep| dep["name"].as_str().unwrap().to_string())
                .collect();
            (name, deps)
        })
        .collect()
}

#[test]
fn ac_04_br_02_layers_only_depend_inward() {
    let packages = direct_dependencies();

    let members: BTreeSet<&str> = packages.keys().map(String::as_str).collect();
    let expected: BTreeSet<&str> = ALLOWED.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        members, expected,
        "every crate must be classified in ALLOWED"
    );

    for (name, allowed) in ALLOWED {
        let internal: BTreeSet<&str> = packages[*name]
            .iter()
            .map(String::as_str)
            .filter(|dep| expected.contains(dep))
            .collect();
        let allowed: BTreeSet<&str> = allowed.iter().copied().collect();
        assert!(
            internal.is_subset(&allowed),
            "{name} depends on {internal:?}, only {allowed:?} is allowed"
        );
    }
}

#[test]
fn ac_04_br_03_domain_has_no_framework_or_runtime_dependency() {
    let packages = direct_dependencies();

    let forbidden = ["axum", "tokio", "utoipa", "sqlx", "async-trait", "serde"];
    let found: Vec<&String> = packages["domain"]
        .iter()
        .filter(|dep| forbidden.contains(&dep.as_str()))
        .collect();
    assert!(found.is_empty(), "domain must not depend on {found:?}");
}

#[test]
fn ac_13_br_11_postgres_adapter_depends_only_inward() {
    let packages = direct_dependencies();

    assert!(packages.contains_key("adapters-postgres"));
    let users: Vec<&String> = packages
        .iter()
        .filter(|(_, deps)| deps.contains("sqlx"))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        users,
        ["adapters-postgres"],
        "only adapters-postgres may use sqlx"
    );
}

// ---------------------------------------------------------------------------
// Estrutura em módulos: cada crate organiza o código em `modules/<modulo>/<tipo>/` e `shared/`.
// ---------------------------------------------------------------------------

use std::fs;
use std::path::{Path, PathBuf};

/// Pastas que podem existir na raiz de `src/` de um crate.
const ROOT_DIRS: &[&str] = &["modules", "shared", "__tests__", "bin"];

/// Arquivos que ficam soltos na raiz de `src/` (além de `lib.rs` e `main.rs`).
const ROOT_FILES: &[&str] = &[
    "lib.rs",
    "main.rs",
    "settings.rs",
    "config.rs",
    "dotenv.rs",
    "jobs.rs",
    "wiring.rs",
    "router.rs",
    "state.rs",
    "account_state.rs",
    "staff_state.rs",
    "account_test_support.rs",
    "openapi.rs",
    "error.rs",
    "json.rs",
    "database.rs",
    "pg_store.rs",
    "client_ip.rs",
    "cookie.rs",
    "user_agent_label.rs",
    "test_support.rs",
];

/// Dependências permitidas entre módulos. O grafo precisa ficar sem ciclos:
/// `auth` e `notifications` são a base; `profile`, `badges`, `verification`,
/// `privacy` e `account` dependem só do que está abaixo deles.
const ALLOWED_MODULE_EDGES: &[(&str, &str)] = &[
    ("progress", "auth"),
    ("profile", "auth"),
    ("notifications", "auth"),
    ("badges", "auth"),
    ("badges", "notifications"),
    ("verification", "auth"),
    ("verification", "profile"),
    ("verification", "badges"),
    ("verification", "notifications"),
    ("privacy", "auth"),
    ("privacy", "profile"),
    ("privacy", "badges"),
    ("privacy", "notifications"),
    ("account", "auth"),
    ("account", "verification"),
    ("account", "notifications"),
    ("staff", "auth"),
    ("staff", "profile"),
    ("staff", "verification"),
];

fn crate_sources() -> Vec<(String, PathBuf)> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut sources: Vec<(String, PathBuf)> = fs::read_dir(crates)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join("src").is_dir())
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, path.join("src"))
        })
        .collect();
    sources.sort();
    sources
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn br_02_no_kind_folder_outside_modules_and_shared() {
    let mut violations = Vec::new();
    for (name, src) in crate_sources() {
        for entry in fs::read_dir(&src).unwrap() {
            let path = entry.unwrap().path();
            let file_name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() && !ROOT_DIRS.contains(&file_name.as_str()) {
                violations.push(format!("{name}/src/{file_name}/"));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "folders outside modules/ and shared/: {violations:?}"
    );
}

#[test]
fn br_02_only_declared_root_files_stay_loose() {
    let mut violations = Vec::new();
    for (name, src) in crate_sources() {
        for entry in fs::read_dir(&src).unwrap() {
            let path = entry.unwrap().path();
            let file_name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_file() && !ROOT_FILES.contains(&file_name.as_str()) {
                violations.push(format!("{name}/src/{file_name}"));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "root files not in the allowed list: {violations:?}"
    );
}

/// Módulos referenciados (`crate|domain|application::modules::<modulo>`) por cada módulo
/// e por `shared`, juntando todos os crates. A chave `shared` representa o código de `shared/`.
fn module_references() -> BTreeMap<String, BTreeSet<String>> {
    let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (_, src) in crate_sources() {
        for owner in ["modules", "shared"] {
            let base = src.join(owner);
            if !base.is_dir() {
                continue;
            }
            let owners: Vec<(String, PathBuf)> = if owner == "shared" {
                vec![("shared".to_string(), base)]
            } else {
                fs::read_dir(&base)
                    .unwrap()
                    .map(|entry| entry.unwrap().path())
                    .filter(|path| path.is_dir())
                    .map(|path| {
                        (
                            path.file_name().unwrap().to_string_lossy().into_owned(),
                            path,
                        )
                    })
                    .collect()
            };
            for (module, dir) in owners {
                let mut files = Vec::new();
                rust_files(&dir, &mut files);
                for file in files {
                    let text = fs::read_to_string(file).unwrap();
                    for target in referenced_modules(&text) {
                        if target != module {
                            graph.entry(module.clone()).or_default().insert(target);
                        }
                    }
                }
            }
        }
    }
    graph
}

fn referenced_modules(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for prefix in [
        "crate::modules::",
        "domain::modules::",
        "application::modules::",
    ] {
        for (index, _) in text.match_indices(prefix) {
            let rest = &text[index + prefix.len()..];
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                found.push(name);
            }
        }
    }
    found
}

#[test]
fn br_04_modules_only_depend_on_declared_edges() {
    let graph = module_references();
    let mut undeclared = Vec::new();
    for (from, targets) in &graph {
        if from == "shared" {
            continue;
        }
        for to in targets {
            if !ALLOWED_MODULE_EDGES.contains(&(from.as_str(), to.as_str())) {
                undeclared.push(format!("{from} -> {to}"));
            }
        }
    }
    assert!(
        undeclared.is_empty(),
        "module dependencies not declared: {undeclared:?}"
    );
}

#[test]
fn br_04_module_graph_has_no_cycle() {
    let graph = module_references();

    fn visit(
        node: &str,
        graph: &BTreeMap<String, BTreeSet<String>>,
        path: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        if let Some(position) = path.iter().position(|seen| seen == node) {
            return Some(path[position..].to_vec());
        }
        path.push(node.to_string());
        for next in graph.get(node).into_iter().flatten() {
            if let Some(cycle) = visit(next, graph, path) {
                return Some(cycle);
            }
        }
        path.pop();
        None
    }

    for node in graph.keys() {
        assert!(
            visit(node, &graph, &mut Vec::new()).is_none(),
            "cycle between modules starting at {node}"
        );
    }
}

#[test]
fn br_04_shared_depends_on_no_module() {
    let graph = module_references();
    let targets = graph.get("shared").cloned().unwrap_or_default();
    assert!(
        targets.is_empty(),
        "shared/ must not depend on modules: {targets:?}"
    );
}
