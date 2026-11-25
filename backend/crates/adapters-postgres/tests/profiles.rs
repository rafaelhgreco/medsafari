mod support;

use adapters_postgres::PgStore;
use application::modules::profile::{
    CrmRegistrationRepository, PostgraduateRepository, ProfileRepository, ResidencyRepository,
    SpecialtyRepository, UniversityRepository,
};
use application::shared::PortError;
use domain::modules::auth::UserId;
use domain::modules::profile::{
    AcademicYear, Bio, BrazilianUf, CrmNumber, CrmRegistration, FullName, InstitutionText,
    LattesUrl, Postgraduate, PostgraduateKind, Profile, ProgramStatus, Residency, Situation,
    UniversityRef,
};
use support::{TestDb, test_db};
use uuid::Uuid;

async fn user(db: &TestDb, email: &str) -> UserId {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, email, email_verified_at, created_at) VALUES ($1, $2, now(), now())",
    )
    .bind(id)
    .bind(email)
    .execute(&db.pool)
    .await
    .unwrap();
    UserId(id)
}

async fn store() -> (PgStore, TestDb) {
    let db = test_db().await;
    (PgStore::new(db.pool.clone()), db)
}

fn year(value: i32) -> AcademicYear {
    AcademicYear::parse(value).unwrap()
}

async fn some_university(db: &TestDb) -> Uuid {
    sqlx::query_scalar("SELECT id FROM universities ORDER BY name LIMIT 1")
        .fetch_one(&db.pool)
        .await
        .unwrap()
}

async fn some_specialty(db: &TestDb) -> Uuid {
    sqlx::query_scalar("SELECT id FROM medical_specialties ORDER BY name LIMIT 1")
        .fetch_one(&db.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn ac_01_br_01_find_without_profile_returns_none() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;

    assert_eq!(store.find(owner).await.unwrap(), None);
}

#[tokio::test]
async fn ac_02_br_02_save_and_find_roundtrip() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let university = some_university(&db).await;
    let profile = Profile {
        full_name: Some(FullName::parse("Ana Souza").unwrap()),
        situation: Some(Situation::Medico),
        preparing_residency: true,
        university: Some(UniversityRef::Listed(university)),
        admission_year: Some(year(2016)),
        graduation_year: Some(year(2021)),
        bio: Bio::parse_optional(Some("Cardiologista")).unwrap(),
        lattes: LattesUrl::parse_optional(Some("http://lattes.cnpq.br/1")).unwrap(),
    };

    store.save(owner, &profile).await.unwrap();

    let stored = store.find(owner).await.unwrap().unwrap();
    assert_eq!(stored.profile, profile);
    assert!(!stored.full_name_locked);
}

#[tokio::test]
async fn ac_02_br_02_save_twice_updates_the_same_row() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let mut profile = Profile {
        full_name: Some(FullName::parse("Ana Souza").unwrap()),
        ..Profile::default()
    };
    store.save(owner, &profile).await.unwrap();
    profile.full_name = Some(FullName::parse("Ana Souza Lima").unwrap());

    store.save(owner, &profile).await.unwrap();

    let stored = store.find(owner).await.unwrap().unwrap();
    assert_eq!(stored.profile.full_name.unwrap().as_str(), "Ana Souza Lima");
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM profiles")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
}

#[tokio::test]
async fn ac_22_br_17_name_lock_flag_is_returned_and_survives_a_save() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let profile = Profile {
        full_name: Some(FullName::parse("Ana Souza").unwrap()),
        ..Profile::default()
    };
    store.save(owner, &profile).await.unwrap();

    store.lock_full_name(owner).await.unwrap();
    store.save(owner, &profile).await.unwrap();

    assert!(store.find(owner).await.unwrap().unwrap().full_name_locked);
}

#[tokio::test]
async fn ac_08_br_05_foreign_university_roundtrip() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let profile = Profile {
        university: Some(UniversityRef::Foreign(
            InstitutionText::parse("Universidad de Buenos Aires").unwrap(),
        )),
        ..Profile::default()
    };

    store.save(owner, &profile).await.unwrap();

    assert_eq!(store.find(owner).await.unwrap().unwrap().profile, profile);
}

fn crm(n: u128, number: &str, uf: &str) -> CrmRegistration {
    CrmRegistration::new(
        Uuid::from_u128(n),
        CrmNumber::parse(number).unwrap(),
        BrazilianUf::parse(uf).unwrap(),
    )
}

#[tokio::test]
async fn ac_09_br_06_two_crm_registrations_for_one_user() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;

    CrmRegistrationRepository::insert(&store, owner, &crm(1, "111", "SP"))
        .await
        .unwrap();
    CrmRegistrationRepository::insert(&store, owner, &crm(2, "222", "RJ"))
        .await
        .unwrap();

    let listed = CrmRegistrationRepository::list(&store, owner)
        .await
        .unwrap();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].number.as_str(), "111");
}

#[tokio::test]
async fn br_06_duplicate_crm_registration_is_a_conflict() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    CrmRegistrationRepository::insert(&store, owner, &crm(1, "111", "SP"))
        .await
        .unwrap();

    let result = CrmRegistrationRepository::insert(&store, owner, &crm(2, "111", "SP")).await;

    assert!(matches!(result, Err(PortError::Conflict(_))));
}

#[tokio::test]
async fn br_06_delete_removes_only_the_owners_entry() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let other = user(&db, "bia@exemplo.com").await;
    CrmRegistrationRepository::insert(&store, owner, &crm(1, "111", "SP"))
        .await
        .unwrap();

    let by_other = CrmRegistrationRepository::delete(&store, other, Uuid::from_u128(1))
        .await
        .unwrap();
    let by_owner = CrmRegistrationRepository::delete(&store, owner, Uuid::from_u128(1))
        .await
        .unwrap();
    let again = CrmRegistrationRepository::delete(&store, owner, Uuid::from_u128(1))
        .await
        .unwrap();

    assert_eq!((by_other, by_owner, again), (false, true, false));
}

#[tokio::test]
async fn br_06_residency_roundtrip_and_delete() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let specialty = some_specialty(&db).await;
    let residency = Residency::new(
        Uuid::from_u128(5),
        specialty,
        InstitutionText::parse("Hospital X").unwrap(),
        year(2024),
        Some(year(2027)),
        ProgramStatus::EmCurso,
    )
    .unwrap();

    ResidencyRepository::insert(&store, owner, &residency)
        .await
        .unwrap();

    let listed = ResidencyRepository::list(&store, owner).await.unwrap();
    assert_eq!(listed, vec![residency]);
    assert!(
        ResidencyRepository::delete(&store, owner, Uuid::from_u128(5))
            .await
            .unwrap()
    );
    assert!(
        ResidencyRepository::list(&store, owner)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn ac_26_br_21_postgraduate_roundtrip_and_delete() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let postgraduate = Postgraduate {
        id: Uuid::from_u128(6),
        kind: PostgraduateKind::Doutorado,
        area: InstitutionText::parse("Cardiologia").unwrap(),
        institution: InstitutionText::parse("USP").unwrap(),
        year: Some(year(2022)),
        status: ProgramStatus::Concluida,
    };

    PostgraduateRepository::insert(&store, owner, &postgraduate)
        .await
        .unwrap();

    let listed = PostgraduateRepository::list(&store, owner).await.unwrap();
    assert_eq!(listed, vec![postgraduate]);
    assert!(
        PostgraduateRepository::delete(&store, owner, Uuid::from_u128(6))
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn br_05_university_search_filters_by_name_and_respects_the_limit() {
    let (store, _db) = store().await;

    let federal = store.search(Some("federal".into()), 10).await.unwrap();
    let all = store.search(None, 2).await.unwrap();
    let none = store.search(Some("%".into()), 10).await.unwrap();

    assert_eq!(federal.len(), 2);
    assert!(
        federal
            .iter()
            .all(|u| u.name.to_lowercase().contains("federal"))
    );
    assert_eq!(all.len(), 2);
    assert!(none.is_empty());
}

#[tokio::test]
async fn br_05_university_exists() {
    let (store, db) = store().await;
    let id = some_university(&db).await;

    assert!(UniversityRepository::exists(&store, id).await.unwrap());
    assert!(
        !UniversityRepository::exists(&store, Uuid::new_v4())
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn br_06_specialties_are_listed_by_name_and_exist() {
    let (store, db) = store().await;

    let listed = SpecialtyRepository::list(&store).await.unwrap();

    assert!(listed.len() >= 5);
    assert!(listed.windows(2).all(|pair| pair[0].name <= pair[1].name));
    assert!(
        SpecialtyRepository::exists(&store, some_specialty(&db).await)
            .await
            .unwrap()
    );
    assert!(
        !SpecialtyRepository::exists(&store, Uuid::new_v4())
            .await
            .unwrap()
    );
}
