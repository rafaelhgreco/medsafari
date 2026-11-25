use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use application::modules::verification::FileStorage;
use bootstrap::LocalFileStorage;
use uuid::Uuid;

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("medsafari-storage-{}", Uuid::new_v4())))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn storage(scratch: &Scratch) -> LocalFileStorage {
    LocalFileStorage::new(scratch.0.join("private"))
}

#[tokio::test]
async fn ac_28_br_22_storage_roundtrip_in_a_private_directory() {
    let scratch = Scratch::new();
    let storage = storage(&scratch);

    storage
        .put(
            "evidence-1".into(),
            b"conteudo".to_vec(),
            "application/pdf".into(),
        )
        .await
        .unwrap();

    assert_eq!(
        storage.get("evidence-1".into()).await.unwrap(),
        Some(b"conteudo".to_vec())
    );
    storage.delete("evidence-1".into()).await.unwrap();
    assert_eq!(storage.get("evidence-1".into()).await.unwrap(), None);
}

#[tokio::test]
async fn ac_28_br_22_files_and_directory_are_private_to_the_owner() {
    let scratch = Scratch::new();
    let storage = storage(&scratch);

    storage
        .put("evidence-1".into(), b"x".to_vec(), "application/pdf".into())
        .await
        .unwrap();

    let dir = std::fs::metadata(scratch.0.join("private"))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    let file = std::fs::metadata(scratch.0.join("private/evidence-1"))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(dir, 0o700);
    assert_eq!(file, 0o600);
}

#[tokio::test]
async fn ac_30_br_22_storage_rejects_path_traversal_keys() {
    let scratch = Scratch::new();
    let storage = storage(&scratch);

    for key in [
        "",
        "../fora",
        "a/b",
        "a.b",
        "..",
        "/etc/passwd",
        "um espaco",
    ] {
        assert!(
            storage
                .put(key.into(), b"x".to_vec(), "application/pdf".into())
                .await
                .is_err(),
            "put {key:?}"
        );
        assert!(storage.get(key.into()).await.is_err(), "get {key:?}");
        assert!(storage.delete(key.into()).await.is_err(), "delete {key:?}");
    }
}

#[tokio::test]
async fn ac_29_br_22_storage_delete_missing_key_is_ok_and_get_is_none() {
    let scratch = Scratch::new();
    let storage = storage(&scratch);

    assert!(storage.delete("nao-existe".into()).await.is_ok());
    assert_eq!(storage.get("nao-existe".into()).await.unwrap(), None);
}

#[tokio::test]
async fn ac_28_br_22_put_overwrites_the_same_key() {
    let scratch = Scratch::new();
    let storage = storage(&scratch);

    storage
        .put("k".into(), b"um".to_vec(), "application/pdf".into())
        .await
        .unwrap();
    storage
        .put("k".into(), b"dois".to_vec(), "application/pdf".into())
        .await
        .unwrap();

    assert_eq!(
        storage.get("k".into()).await.unwrap(),
        Some(b"dois".to_vec())
    );
}
