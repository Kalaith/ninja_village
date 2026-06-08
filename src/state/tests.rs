use super::*;

#[test]
fn first_mission_sets_doctrine_and_unlocks_second() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::new(&data);

    let outcome = session
        .resolve_mission(&data, "exile_road", "sanctuary")
        .unwrap();

    assert_eq!(session.player.doctrine, "Sanctuary");
    assert!(outcome.score >= 0);
    assert_eq!(
        session.mission_state("first_bond").unwrap().status,
        MissionStatus::Available
    );
}

#[test]
fn unlocked_character_receives_the_mission_bond_delta() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::new(&data);
    session
        .resolve_mission(&data, "exile_road", "sanctuary")
        .unwrap();

    session
        .resolve_mission(&data, "first_bond", "trust_first")
        .unwrap();

    let yume = session.character_state("yume_dawn_vein").unwrap();
    assert_eq!(yume.status, CharacterStatus::Member);
    assert!(yume.relationship.trust > 18);
    assert!(yume.relationship.security > 18);
}

#[test]
fn active_character_bonds_contribute_to_matching_missions() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::new(&data);
    session
        .resolve_mission(&data, "exile_road", "sanctuary")
        .unwrap();
    session
        .resolve_mission(&data, "first_bond", "trust_first")
        .unwrap();

    let mission = data.actions.get("first_bond").unwrap();
    let approach = mission.approaches.first().unwrap();
    let breakdown = session.mission_score_breakdown(&data, mission, approach);

    assert!(breakdown.role_bonus >= 5);
    assert!(breakdown.bond_bonus >= 1);
}

#[test]
fn camp_actions_get_role_assists_from_active_characters() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::new(&data);
    session.unlock_character(&data, "elder_masao");
    let before_coin = session.resources.coin;

    let assists = session.camp_assists(&data, CampAction::Work);
    assert!(assists.iter().any(|assist| assist.name == "Masao"));

    session.perform_camp_action(&data, CampAction::Work);

    assert!(session.resources.coin >= before_coin + 10);
}

#[test]
fn building_facility_spends_resources_and_raises_capacity() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::new(&data);
    session.unlock_facility("house_of_heirs");
    session.resources.coin = 99;
    session.resources.bloodline_insight = 99;
    session.resources.medicine = 99;
    session.resources.food = 99;
    let before = session.population_cap(&data);

    session.build_facility(&data, "house_of_heirs").unwrap();

    assert!(session.population_cap(&data) > before);
    assert_eq!(session.facility_state("house_of_heirs").unwrap().level, 1);
}

#[test]
fn camp_actions_advance_day_and_recover_resources() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::new(&data);
    session.resources.food = 1;
    let starting_day = session.day;

    session.perform_camp_action(&data, CampAction::Forage);

    assert_eq!(session.day, starting_day + 1);
    assert!(session.resources.food > 1);
    assert!(session
        .story_log
        .iter()
        .any(|entry| entry.title == "Foraging Run"));
}

#[test]
fn current_save_round_trips_through_migration() {
    let data = GameData::load().unwrap();
    let session = GameSession::new(&data);
    let raw = serde_json::to_value(session.to_save(&data.config.version)).unwrap();

    let migrated = migrate_save_value(Some("1.0.0".to_owned()), raw, &data).unwrap();

    assert_eq!(migrated.version, "1.0.0");
    assert_eq!(migrated.day, 1);
}
