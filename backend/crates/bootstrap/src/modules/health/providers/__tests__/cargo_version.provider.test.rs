use super::*;

#[test]
fn ac_01_br_04_cargo_version_reads_package_version() {
    let version = CargoVersion.version().unwrap();

    assert_eq!(version.as_str(), env!("CARGO_PKG_VERSION"));
}
