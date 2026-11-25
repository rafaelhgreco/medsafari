use super::*;

#[test]
fn ac_40_br_10_priority_follows_the_card_order() {
    let order = [
        BadgeType::Estudante,
        BadgeType::Medico,
        BadgeType::Residente,
        BadgeType::Especialista,
        BadgeType::Mestre,
        BadgeType::Doutor,
    ];

    assert!(
        order
            .windows(2)
            .all(|pair| pair[0].priority() < pair[1].priority())
    );
}

#[test]
fn br_08_badge_types_round_trip() {
    for kind in [
        BadgeType::Estudante,
        BadgeType::Medico,
        BadgeType::Residente,
        BadgeType::Especialista,
        BadgeType::Mestre,
        BadgeType::Doutor,
    ] {
        assert_eq!(BadgeType::parse(kind.as_str()), Some(kind));
    }
    assert_eq!(BadgeType::parse("lenda"), None);
}
