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
