use super::*;
use crate::modules::verification::VerificationError;

const PDF: &[u8] = b"%PDF-1.7 conteudo";
const PNG: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3];
const JPG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3];

#[test]
fn ac_28_br_22_accepts_pdf_jpg_and_png() {
    assert_eq!(
        EvidenceFile::validate(PDF, "application/pdf")
            .unwrap()
            .content_type(),
        "application/pdf"
    );
    assert_eq!(
        EvidenceFile::validate(JPG, "image/jpeg")
            .unwrap()
            .content_type(),
        "image/jpeg"
    );
    assert_eq!(
        EvidenceFile::validate(PNG, "image/png").unwrap().len(),
        PNG.len()
    );
}

#[test]
fn ac_28_br_22_rejects_docx_and_over_5mb() {
    let docx = EvidenceFile::validate(
        b"PK\x03\x04docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    );
    let mut big = b"%PDF-".to_vec();
    big.resize(5 * 1024 * 1024 + 1, 0);

    assert_eq!(docx, Err(VerificationError::UnsupportedFileType));
    assert_eq!(
        EvidenceFile::validate(&big, "application/pdf"),
        Err(VerificationError::FileTooLarge)
    );
}

#[test]
fn ac_28_br_22_rejects_pdf_extension_with_png_bytes() {
    assert_eq!(
        EvidenceFile::validate(PNG, "application/pdf"),
        Err(VerificationError::UnsupportedFileType)
    );
}

#[test]
fn ac_28_br_22_rejects_empty_file_and_accepts_exactly_5mb() {
    let mut exact = b"%PDF-".to_vec();
    exact.resize(5 * 1024 * 1024, 0);

    assert_eq!(
        EvidenceFile::validate(b"", "application/pdf"),
        Err(VerificationError::EmptyFile)
    );
    assert!(EvidenceFile::validate(&exact, "application/pdf").is_ok());
}

#[test]
fn ac_30_br_22_content_type_is_sniffed_from_the_bytes() {
    assert_eq!(EvidenceFile::sniff(PDF), Some("application/pdf"));
    assert_eq!(EvidenceFile::sniff(PNG), Some("image/png"));
    assert_eq!(EvidenceFile::sniff(JPG), Some("image/jpeg"));
    assert_eq!(EvidenceFile::sniff(b"texto"), None);
}
