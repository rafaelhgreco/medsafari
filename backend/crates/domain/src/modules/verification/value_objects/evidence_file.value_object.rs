use crate::modules::verification::VerificationError;

const MAX_BYTES: usize = 5 * 1024 * 1024;

/// Comprovante aceito: PDF, JPG ou PNG de até 5 MB, conferido pelos primeiros bytes
/// e não apenas pelo tipo declarado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceFile {
    content_type: &'static str,
    len: usize,
}

impl EvidenceFile {
    pub fn validate(bytes: &[u8], declared_content_type: &str) -> Result<Self, VerificationError> {
        if bytes.is_empty() {
            return Err(VerificationError::EmptyFile);
        }
        if bytes.len() > MAX_BYTES {
            return Err(VerificationError::FileTooLarge);
        }
        let detected = Self::sniff(bytes).ok_or(VerificationError::UnsupportedFileType)?;
        if !declared_content_type.trim().eq_ignore_ascii_case(detected) {
            return Err(VerificationError::UnsupportedFileType);
        }
        Ok(Self {
            content_type: detected,
            len: bytes.len(),
        })
    }

    /// Tipo do conteúdo pelos primeiros bytes; `None` se não for PDF, JPG ou PNG.
    pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
        detect(bytes)
    }

    pub fn content_type(&self) -> &'static str {
        self.content_type
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

fn detect(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"%PDF-") {
        Some("application/pdf")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("image/png")
    } else {
        None
    }
}

#[cfg(test)]
#[path = "__tests__/evidence_file.value_object.test.rs"]
mod tests;
