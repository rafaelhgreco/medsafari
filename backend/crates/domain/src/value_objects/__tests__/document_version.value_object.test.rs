use super::*;

#[test]
fn ac_17_br_13_document_version_rejects_blank() {
    assert_eq!(
        DocumentVersion::new(""),
        Err(DomainError::InvalidDocumentVersion)
    );
    assert_eq!(
        DocumentVersion::new("   "),
        Err(DomainError::InvalidDocumentVersion)
    );
    assert_eq!(DocumentVersion::new("2026-11").unwrap().as_str(), "2026-11");
}
