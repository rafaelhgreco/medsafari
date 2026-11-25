use application::modules::profile::{ProfileRepository, StoredProfile};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::profile::{
    AcademicYear, Bio, FullName, InstitutionText, LattesUrl, Profile, Situation, UniversityRef,
};
use sqlx::{Row, postgres::PgRow};
use uuid::Uuid;

use crate::PgStore;
use crate::error::infra;

fn stored(message: impl std::fmt::Display) -> PortError {
    PortError::Infra(format!("stored profile is invalid: {message}"))
}

fn year(row: &PgRow, column: &str) -> Result<Option<AcademicYear>, PortError> {
    row.try_get::<Option<i32>, _>(column)
        .map_err(infra)?
        .map(|value| AcademicYear::parse(value).map_err(stored))
        .transpose()
}

fn profile_from_row(row: &PgRow) -> Result<StoredProfile, PortError> {
    let full_name: Option<String> = row.try_get("full_name").map_err(infra)?;
    let situation: Option<String> = row.try_get("situation").map_err(infra)?;
    let listed: Option<Uuid> = row.try_get("university_id").map_err(infra)?;
    let foreign: Option<String> = row.try_get("foreign_university").map_err(infra)?;
    let bio: Option<String> = row.try_get("bio").map_err(infra)?;
    let lattes: Option<String> = row.try_get("lattes_url").map_err(infra)?;
    let university = match (listed, foreign) {
        (Some(id), _) => Some(UniversityRef::Listed(id)),
        (None, Some(name)) => Some(UniversityRef::Foreign(
            InstitutionText::parse(&name).map_err(stored)?,
        )),
        (None, None) => None,
    };
    Ok(StoredProfile {
        profile: Profile {
            full_name: full_name
                .as_deref()
                .map(FullName::parse)
                .transpose()
                .map_err(stored)?,
            situation: situation
                .as_deref()
                .map(Situation::parse)
                .transpose()
                .map_err(stored)?,
            preparing_residency: row.try_get("preparing_residency").map_err(infra)?,
            university,
            admission_year: year(row, "admission_year")?,
            graduation_year: year(row, "graduation_year")?,
            bio: Bio::parse_optional(bio.as_deref()).map_err(stored)?,
            lattes: LattesUrl::parse_optional(lattes.as_deref()).map_err(stored)?,
        },
        full_name_locked: row.try_get("full_name_locked").map_err(infra)?,
    })
}

#[async_trait]
impl ProfileRepository for PgStore {
    async fn find(&self, user_id: UserId) -> Result<Option<StoredProfile>, PortError> {
        sqlx::query(
            "SELECT full_name, full_name_locked, bio, lattes_url, situation, preparing_residency,
                    university_id, foreign_university, admission_year, graduation_year
             FROM profiles WHERE user_id = $1",
        )
        .bind(user_id.0)
        .fetch_optional(self.pool())
        .await
        .map_err(infra)?
        .as_ref()
        .map(profile_from_row)
        .transpose()
    }

    async fn save(&self, user_id: UserId, profile: &Profile) -> Result<(), PortError> {
        let (listed, foreign) = match &profile.university {
            Some(UniversityRef::Listed(id)) => (Some(*id), None),
            Some(UniversityRef::Foreign(name)) => (None, Some(name.as_str())),
            None => (None, None),
        };
        sqlx::query(
            "INSERT INTO profiles
                (user_id, full_name, bio, lattes_url, situation, preparing_residency,
                 university_id, foreign_university, admission_year, graduation_year, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now())
             ON CONFLICT (user_id) DO UPDATE SET
                full_name = EXCLUDED.full_name,
                bio = EXCLUDED.bio,
                lattes_url = EXCLUDED.lattes_url,
                situation = EXCLUDED.situation,
                preparing_residency = EXCLUDED.preparing_residency,
                university_id = EXCLUDED.university_id,
                foreign_university = EXCLUDED.foreign_university,
                admission_year = EXCLUDED.admission_year,
                graduation_year = EXCLUDED.graduation_year,
                updated_at = now()",
        )
        .bind(user_id.0)
        .bind(profile.full_name.as_ref().map(FullName::as_str))
        .bind(profile.bio.as_ref().map(Bio::as_str))
        .bind(profile.lattes.as_ref().map(LattesUrl::as_str))
        .bind(profile.situation.map(|s| s.as_str()))
        .bind(profile.preparing_residency)
        .bind(listed)
        .bind(foreign)
        .bind(profile.admission_year.map(|y| y.value()))
        .bind(profile.graduation_year.map(|y| y.value()))
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }

    async fn lock_full_name(&self, user_id: UserId) -> Result<(), PortError> {
        sqlx::query("UPDATE profiles SET full_name_locked = true WHERE user_id = $1")
            .bind(user_id.0)
            .execute(self.pool())
            .await
            .map_err(infra)?;
        Ok(())
    }
}
