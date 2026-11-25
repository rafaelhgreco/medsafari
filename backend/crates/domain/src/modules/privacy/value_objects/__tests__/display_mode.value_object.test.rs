use super::*;

#[test]
fn ac_45_br_29_default_display_mode_is_hidden() {
    assert_eq!(DisplayMode::default(), DisplayMode::Oculto);
}

#[test]
fn br_29_display_mode_round_trips() {
    assert_eq!(DisplayMode::parse("publico"), Some(DisplayMode::Publico));
    assert_eq!(DisplayMode::Oculto.as_str(), "oculto");
    assert_eq!(DisplayMode::parse("amigos"), None);
}
