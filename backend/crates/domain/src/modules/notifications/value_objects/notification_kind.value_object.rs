#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Email,
    Site,
}

/// Eventos do módulo que avisam o usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationKind {
    InstitutionalCode,
    ProofReceived,
    VerificationDecided,
    BadgeRevoked,
    StudentBadgeExpiring,
    DisplayModeChanged,
    AccountDeactivated,
    DeletionScheduled,
    DeletionCompleted,
    ExportReady,
}

impl NotificationKind {
    pub const ALL: [Self; 10] = [
        Self::InstitutionalCode,
        Self::ProofReceived,
        Self::VerificationDecided,
        Self::BadgeRevoked,
        Self::StudentBadgeExpiring,
        Self::DisplayModeChanged,
        Self::AccountDeactivated,
        Self::DeletionScheduled,
        Self::DeletionCompleted,
        Self::ExportReady,
    ];

    pub fn channels(&self) -> &'static [Channel] {
        match self {
            Self::ProofReceived | Self::DisplayModeChanged => &[Channel::Site],
            Self::VerificationDecided | Self::BadgeRevoked | Self::StudentBadgeExpiring => {
                &[Channel::Email, Channel::Site]
            }
            Self::InstitutionalCode
            | Self::AccountDeactivated
            | Self::DeletionScheduled
            | Self::DeletionCompleted
            | Self::ExportReady => &[Channel::Email],
        }
    }

    /// Com a conta desativada só seguem os avisos ligados à própria conta.
    pub fn account_related(&self) -> bool {
        matches!(
            self,
            Self::AccountDeactivated
                | Self::DeletionScheduled
                | Self::DeletionCompleted
                | Self::ExportReady
        )
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InstitutionalCode => "institutional_code",
            Self::ProofReceived => "proof_received",
            Self::VerificationDecided => "verification_decided",
            Self::BadgeRevoked => "badge_revoked",
            Self::StudentBadgeExpiring => "student_badge_expiring",
            Self::DisplayModeChanged => "display_mode_changed",
            Self::AccountDeactivated => "account_deactivated",
            Self::DeletionScheduled => "deletion_scheduled",
            Self::DeletionCompleted => "deletion_completed",
            Self::ExportReady => "export_ready",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == raw)
    }
}

#[cfg(test)]
#[path = "__tests__/notification_kind.value_object.test.rs"]
mod tests;
