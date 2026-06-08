//! Runtime state, save data, and save migration helpers.

mod model;
#[cfg(test)]
mod tests;

pub use model::*;

use crate::data::{
    ApproachDef, CharacterDef, FacilityDef, GameData, MissionDef, RelationshipDelta, ResourceBundle,
};
use macroquad_toolkit::grid::{
    calculate_visible_tiles, update_flat_fog_states, FlatGrid, FogState, TilePos,
};
use serde_json::Value;
use std::collections::HashSet;

impl GameSession {
    pub fn new(data: &GameData) -> Self {
        let config = &data.config;
        let start = TilePos::new(
            (config.world_width / 2) as i32,
            (config.world_height / 2) as i32,
        );

        let characters = data
            .ordered_characters()
            .into_iter()
            .map(|character| {
                let status = CharacterStatus::from_data(&character.starting_status);
                CharacterState {
                    id: character.id.clone(),
                    status,
                    relationship: RelationshipState::new(status),
                    days_in_sect: u32::from(status.is_active()),
                }
            })
            .collect();

        let facilities = data
            .ordered_facilities()
            .into_iter()
            .map(|facility| FacilityState {
                id: facility.id.clone(),
                level: facility.starting_level,
                unlocked: facility.starting_level > 0,
            })
            .collect();

        let missions = data
            .ordered_missions()
            .into_iter()
            .map(|mission| MissionState {
                id: mission.id.clone(),
                status: if mission.required_mission.is_none() {
                    MissionStatus::Available
                } else {
                    MissionStatus::Locked
                },
                last_score: None,
                last_outcome: None,
                completed_day: None,
            })
            .collect();

        let mut session = Self {
            day: 1,
            player: PlayerState {
                doctrine: "Unwritten".to_owned(),
                founding_law: None,
                selected_tile: start,
                selected_mission: Some("exile_road".to_owned()),
            },
            village: VillageState {
                stage: "Hidden camp".to_owned(),
                population: config.starting_population,
                supporters: 0,
                chapter_complete: false,
            },
            resources: config.starting_resources,
            characters,
            facilities,
            missions,
            world: WorldState {
                fog: FlatGrid::new(config.world_width, config.world_height, FogState::Hidden),
                reachable: HashSet::new(),
            },
            story_log: vec![StoryEntry {
                day: 1,
                title: "Public Disgrace".to_owned(),
                body: "Renjiro reaches Moonfall Valley with no title, one hidden trail, and enough supplies to survive only if the first choices matter.".to_owned(),
            }],
        };
        session.refresh_visibility();
        session
    }

    pub fn from_save(save: SaveData, data: &GameData) -> Self {
        let mut session = Self {
            day: save.day.max(1),
            player: save.player,
            village: save.village,
            resources: save.resources,
            characters: save.characters,
            facilities: save.facilities,
            missions: save.missions,
            world: save.world,
            story_log: save.story_log,
        };
        session.repair_loaded_data(data);
        session.refresh_unlocks(data);
        session.refresh_visibility();
        session
    }

    pub fn to_save(&self, version: &str) -> SaveData {
        SaveData {
            version: version.to_owned(),
            day: self.day,
            player: self.player.clone(),
            village: self.village.clone(),
            resources: self.resources,
            characters: self.characters.clone(),
            facilities: self.facilities.clone(),
            missions: self.missions.clone(),
            world: self.world.clone(),
            story_log: self.story_log.clone(),
        }
    }

    pub fn select_tile(&mut self, next: TilePos) {
        if self.world.fog.is_valid(next) {
            self.player.selected_tile = next;
            self.refresh_visibility();
        }
    }

    pub fn move_selection(&mut self, dx: i32, dy: i32) {
        self.select_tile(TilePos::new(
            self.player.selected_tile.x + dx,
            self.player.selected_tile.y + dy,
        ));
    }

    pub fn select_mission(&mut self, mission_id: String) {
        self.player.selected_mission = Some(mission_id);
    }

    pub fn mission_state(&self, id: &str) -> Option<&MissionState> {
        self.missions.iter().find(|mission| mission.id == id)
    }

    pub fn mission_state_mut(&mut self, id: &str) -> Option<&mut MissionState> {
        self.missions.iter_mut().find(|mission| mission.id == id)
    }

    pub fn character_state(&self, id: &str) -> Option<&CharacterState> {
        self.characters.iter().find(|character| character.id == id)
    }

    pub fn facility_state(&self, id: &str) -> Option<&FacilityState> {
        self.facilities.iter().find(|facility| facility.id == id)
    }

    pub fn facility_state_mut(&mut self, id: &str) -> Option<&mut FacilityState> {
        self.facilities
            .iter_mut()
            .find(|facility| facility.id == id)
    }

    pub fn built_facility_count(&self) -> usize {
        self.facilities
            .iter()
            .filter(|facility| facility.level > 0)
            .count()
    }

    pub fn completed_mission_count(&self) -> usize {
        self.missions
            .iter()
            .filter(|mission| mission.status == MissionStatus::Completed)
            .count()
    }

    pub fn active_named_count(&self) -> u32 {
        self.characters
            .iter()
            .filter(|character| character.status.is_active())
            .count() as u32
    }

    pub fn mission_contributors(
        &self,
        data: &GameData,
        mission: &MissionDef,
    ) -> Vec<CharacterContribution> {
        let mut contributors: Vec<_> = self
            .characters
            .iter()
            .filter(|state| state.status.is_active())
            .filter_map(|state| {
                let character = data.characters.get(&state.id)?;
                if !mission.recommended_roles.contains(&character.role) {
                    return None;
                }
                let role_bonus = if character.kind == "Protagonist" {
                    3
                } else {
                    2
                };
                let bond_bonus = if character.kind == "Protagonist" {
                    0
                } else {
                    relationship_mission_bonus(&state.relationship)
                };
                Some(CharacterContribution {
                    name: character.name.clone(),
                    role: character.role.clone(),
                    role_bonus,
                    bond_bonus,
                    bond_average: state.relationship.average(),
                })
            })
            .collect();

        contributors.sort_by_key(|contribution| {
            (
                -contribution.total_bonus(),
                contribution.role.clone(),
                contribution.name.clone(),
            )
        });
        contributors
    }

    pub fn mission_score_breakdown(
        &self,
        data: &GameData,
        mission: &MissionDef,
        approach: &ApproachDef,
    ) -> MissionScoreBreakdown {
        let contributors = self.mission_contributors(data, mission);
        let role_bonus = contributors
            .iter()
            .map(|contribution| contribution.role_bonus)
            .sum();
        let bond_bonus = contributors
            .iter()
            .map(|contribution| contribution.bond_bonus)
            .sum::<i32>()
            .min(5);
        let facility_bonus = self.facility_bonus(data);
        let doctrine_bonus = self.doctrine_bonus(&approach.posture);
        let pressure_penalty = self.pressure_penalty(data);
        let secrecy_bonus = if self.resources.secrecy >= 70 && approach.posture == "stealth" {
            2
        } else {
            0
        };
        let aura_bonus = if self.resources.territorial_aura >= 10
            && matches!(
                approach.posture.as_str(),
                "defense" | "intimidation" | "intervention" | "duel"
            ) {
            3
        } else {
            0
        };
        let total = role_bonus
            + bond_bonus
            + facility_bonus
            + doctrine_bonus
            + secrecy_bonus
            + aura_bonus
            + approach.score_mod
            - pressure_penalty;

        MissionScoreBreakdown {
            role_bonus,
            bond_bonus,
            facility_bonus,
            doctrine_bonus,
            secrecy_bonus,
            aura_bonus,
            approach_mod: approach.score_mod,
            pressure_penalty,
            total,
        }
    }

    pub fn camp_assists(&self, data: &GameData, action: CampAction) -> Vec<CampAssist> {
        let mut assists: Vec<_> = self
            .characters
            .iter()
            .filter(|state| state.status.is_active())
            .filter_map(|state| {
                let character = data.characters.get(&state.id)?;
                let (resource_delta, relationship_delta, note) =
                    camp_assist_for(action, character, state)?;
                Some(CampAssist {
                    character_id: character.id.clone(),
                    name: character.name.clone(),
                    role: character.role.clone(),
                    resource_delta,
                    relationship_delta,
                    note,
                })
            })
            .collect();
        assists.sort_by_key(|assist| {
            (
                -resource_weight(assist.resource_delta),
                assist.role.clone(),
                assist.name.clone(),
            )
        });
        assists
    }

    pub fn camp_assist_resource_delta(
        &self,
        data: &GameData,
        action: CampAction,
    ) -> ResourceBundle {
        let mut total = ResourceBundle::ZERO;
        for assist in self.camp_assists(data, action) {
            add_raw_resources(&mut total, assist.resource_delta);
        }
        total
    }

    pub fn population_cap(&self, data: &GameData) -> u32 {
        data.config.hidden_camp_population_cap
            + self
                .facilities
                .iter()
                .filter_map(|state| {
                    let def = data.facilities.get(&state.id)?;
                    Some(def.capacity_bonus * state.level)
                })
                .sum::<u32>()
    }

    pub fn named_cap(&self, data: &GameData) -> u32 {
        data.config.hidden_camp_named_cap
            + self
                .facilities
                .iter()
                .filter_map(|state| {
                    let def = data.facilities.get(&state.id)?;
                    Some((def.capacity_bonus / 2) * state.level)
                })
                .sum::<u32>()
    }

    pub fn can_build_facility(&self, facility: &FacilityDef) -> bool {
        let Some(state) = self.facility_state(&facility.id) else {
            return false;
        };
        state.unlocked
            && state.level < facility.max_level
            && self
                .resources
                .can_pay(&facility.cost.scaled_cost(state.level))
    }

    pub fn build_facility(&mut self, data: &GameData, facility_id: &str) -> Result<String, String> {
        let facility = data
            .facilities
            .get(facility_id)
            .ok_or_else(|| format!("Unknown facility: {facility_id}"))?;
        if !self.can_build_facility(facility) {
            return Err(format!("Cannot build {}", facility.name));
        }

        let level = self
            .facility_state(facility_id)
            .map_or(0, |state| state.level);
        let cost = facility.cost.scaled_cost(level);
        self.resources.apply_delta(&negated(cost));
        if let Some(state) = self.facility_state_mut(facility_id) {
            state.level += 1;
        }
        self.story_log.push(StoryEntry {
            day: self.day,
            title: format!("{} Level {}", facility.name, level + 1),
            body: format!(
                "{} The hidden camp can now support {} people.",
                facility.description,
                self.population_cap(data)
            ),
        });
        self.refresh_unlocks(data);

        Ok(format!("Built {} level {}", facility.name, level + 1))
    }

    pub fn perform_camp_action(&mut self, data: &GameData, action: CampAction) -> CampOutcome {
        let (title, body, delta) = match action {
            CampAction::Forage => (
                "Foraging Run",
                "Scouts sweep the forest paths for rice, roots, and anything the camp can cook.",
                ResourceBundle {
                    food: 7,
                    secrecy: -1,
                    ..ResourceBundle::ZERO
                },
            ),
            CampAction::Work => (
                "Quiet Work",
                "The sect takes discreet guard work and trades favors for coin.",
                ResourceBundle {
                    coin: 6,
                    influence: 1,
                    secrecy: -2,
                    ..ResourceBundle::ZERO
                },
            ),
            CampAction::Tend => (
                "Tend The Camp",
                "Herbs are sorted, bandages boiled, and the injured get a quieter day.",
                ResourceBundle {
                    medicine: 4,
                    stability: 1,
                    ..ResourceBundle::ZERO
                },
            ),
            CampAction::Hide => (
                "Lay Low",
                "Smoke is buried, tracks are brushed away, and no one leaves obvious signs.",
                ResourceBundle {
                    secrecy: 6,
                    stability: 1,
                    ..ResourceBundle::ZERO
                },
            ),
            CampAction::Rest => (
                "Camp Holds",
                "The camp keeps watches, eats what it must, and lets the day pass.",
                ResourceBundle {
                    stability: 1,
                    ..ResourceBundle::ZERO
                },
            ),
        };

        let assists = self.camp_assists(data, action);
        self.resources.apply_delta(&delta);
        for assist in &assists {
            self.resources.apply_delta(&assist.resource_delta);
            self.apply_relationship_delta_to(
                data,
                &assist.character_id,
                &assist.relationship_delta,
            );
        }
        self.advance_day(data);
        self.refresh_unlocks(data);
        self.select_next_available_mission();
        let log_body = if assists.is_empty() {
            format!("{} Daily upkeep has been applied.", body)
        } else {
            format!(
                "{} {} Daily upkeep has been applied.",
                body,
                camp_assist_summary(&assists)
            )
        };
        self.story_log.push(StoryEntry {
            day: self.day,
            title: title.to_owned(),
            body: log_body.clone(),
        });
        CampOutcome {
            title: title.to_owned(),
            body: log_body,
        }
    }

    pub fn can_run_mission(&self, data: &GameData, mission: &MissionDef) -> Result<(), String> {
        let Some(state) = self.mission_state(&mission.id) else {
            return Err("Mission state missing".to_owned());
        };
        if state.status == MissionStatus::Completed {
            return Err("Already completed".to_owned());
        }
        if state.status != MissionStatus::Available {
            return Err("Locked by story progress".to_owned());
        }
        if let Some(required_facility) = &mission.required_facility {
            let has_facility = self
                .facility_state(required_facility)
                .is_some_and(|facility| facility.level > 0);
            if !has_facility {
                let name = data
                    .facilities
                    .get(required_facility)
                    .map_or(required_facility.as_str(), |facility| {
                        facility.name.as_str()
                    });
                return Err(format!("Requires {}", name));
            }
        }
        if self.village.population > self.population_cap(data) {
            return Err("Population exceeds camp capacity".to_owned());
        }
        Ok(())
    }

    pub fn resolve_mission(
        &mut self,
        data: &GameData,
        mission_id: &str,
        approach_id: &str,
    ) -> Result<MissionOutcome, String> {
        let mission = data
            .actions
            .get(mission_id)
            .ok_or_else(|| format!("Unknown mission: {mission_id}"))?;
        self.can_run_mission(data, mission)?;

        let approach = mission
            .approaches
            .iter()
            .find(|approach| approach.id == approach_id)
            .ok_or_else(|| format!("Unknown approach: {approach_id}"))?;
        let score = self.mission_score(data, mission, approach);
        let margin = score - mission.difficulty;
        let outcome = if margin >= 5 {
            "Clean success"
        } else if margin >= 0 {
            "Success with pressure"
        } else {
            "Partial success"
        }
        .to_owned();

        self.resources.apply_delta(&approach.resource_delta);
        if margin < 0 {
            self.resources.apply_delta(&ResourceBundle {
                medicine: -1,
                secrecy: -2,
                stability: -4,
                ..ResourceBundle::ZERO
            });
        } else if margin >= 5 {
            self.resources.apply_delta(&ResourceBundle {
                influence: 1,
                stability: 1,
                ..ResourceBundle::ZERO
            });
        }

        self.apply_relationship_delta(data, &approach.relationship_delta);
        if let Some(doctrine) = &approach.doctrine {
            self.player.doctrine = doctrine.clone();
        }
        if let Some(law) = &approach.law {
            self.player.founding_law = Some(law.clone());
        }

        let completed_day = self.day;
        if let Some(state) = self.mission_state_mut(mission_id) {
            state.status = MissionStatus::Completed;
            state.last_score = Some(score);
            state.last_outcome = Some(outcome.clone());
            state.completed_day = Some(completed_day);
        }

        if let Some(character_id) = &mission.unlock_character {
            let was_locked = self
                .character_state(character_id)
                .is_some_and(|state| state.status == CharacterStatus::Locked);
            self.unlock_character(data, character_id);
            if was_locked {
                self.apply_relationship_delta_to(data, character_id, &approach.relationship_delta);
            }
        }
        if let Some(facility_id) = &mission.unlock_facility {
            self.unlock_facility(facility_id);
        }
        if mission.id == "founding_vow" {
            self.village.chapter_complete = true;
            self.village.stage = "Fortified shrine".to_owned();
        }

        self.advance_day(data);
        self.refresh_unlocks(data);
        self.select_next_available_mission();

        let body = format!(
            "{}\n\nResult: {} (score {} vs difficulty {}).",
            approach.report, outcome, score, mission.difficulty
        );
        self.story_log.push(StoryEntry {
            day: self.day,
            title: mission.name.clone(),
            body: body.clone(),
        });

        Ok(MissionOutcome {
            title: mission.name.clone(),
            score,
            outcome,
            body,
        })
    }

    fn mission_score(&self, data: &GameData, mission: &MissionDef, approach: &ApproachDef) -> i32 {
        self.mission_score_breakdown(data, mission, approach).total
    }

    fn facility_bonus(&self, data: &GameData) -> i32 {
        self.facilities
            .iter()
            .filter(|state| state.level > 0)
            .filter_map(|state| {
                let def = data.facilities.get(&state.id)?;
                Some(def.mission_bonus * state.level as i32)
            })
            .sum::<i32>()
            / 2
    }

    fn doctrine_bonus(&self, posture: &str) -> i32 {
        match (self.player.doctrine.as_str(), posture) {
            ("Sanctuary", "rescue" | "diplomacy" | "support") => 3,
            ("Shadow", "stealth" | "spy" | "ambush") => 3,
            ("Lion", "defense" | "intimidation" | "intervention" | "duel") => 3,
            ("Bloodline", "ritual" | "training" | "law") => 3,
            ("Council", "diplomacy" | "support" | "law") => 2,
            _ => 0,
        }
    }

    fn pressure_penalty(&self, data: &GameData) -> i32 {
        let overcrowding = self
            .village
            .population
            .saturating_sub(self.population_cap(data)) as i32
            * 3;
        let instability = if self.resources.stability < 35 { 3 } else { 0 };
        let exposed = if self.resources.secrecy < 25 { 2 } else { 0 };
        overcrowding + instability + exposed
    }

    fn apply_relationship_delta(&mut self, data: &GameData, delta: &RelationshipDelta) {
        for state in &mut self.characters {
            let Some(def) = data.characters.get(&state.id) else {
                continue;
            };
            if !state.status.is_active() || def.kind == "Protagonist" {
                continue;
            }
            state.relationship.apply(delta, def.romance_available);
        }
    }

    fn apply_relationship_delta_to(
        &mut self,
        data: &GameData,
        character_id: &str,
        delta: &RelationshipDelta,
    ) {
        let Some(def) = data.characters.get(character_id) else {
            return;
        };
        if def.kind == "Protagonist" {
            return;
        }
        let Some(state) = self
            .characters
            .iter_mut()
            .find(|state| state.id == character_id)
        else {
            return;
        };
        if state.status.is_active() {
            state.relationship.apply(delta, def.romance_available);
        }
    }

    fn unlock_character(&mut self, data: &GameData, character_id: &str) {
        let Some(def) = data.characters.get(character_id) else {
            return;
        };
        let Some(state) = self
            .characters
            .iter_mut()
            .find(|state| state.id == character_id)
        else {
            return;
        };
        if state.status != CharacterStatus::Locked {
            return;
        }

        state.status = status_for_unlocked_character(def);
        state.days_in_sect = 0;
        state.relationship = RelationshipState::new(state.status);

        match def.kind.as_str() {
            "Rival" => {}
            "Supporter" => {
                self.village.supporters += 2;
                self.village.population += 2;
            }
            _ => self.village.population += 1,
        }
    }

    fn unlock_facility(&mut self, facility_id: &str) {
        if let Some(state) = self.facility_state_mut(facility_id) {
            state.unlocked = true;
        }
    }

    fn advance_day(&mut self, data: &GameData) {
        self.day += 1;
        self.resources.apply_delta(&ResourceBundle {
            food: -(self.village.population as i32),
            ..ResourceBundle::ZERO
        });

        if self.resources.food == 0 {
            self.resources.apply_delta(&ResourceBundle {
                stability: -5,
                ..ResourceBundle::ZERO
            });
        }

        for facility_state in &self.facilities {
            if facility_state.level == 0 {
                continue;
            }
            let Some(facility) = data.facilities.get(&facility_state.id) else {
                continue;
            };
            for _ in 0..facility_state.level {
                self.resources.apply_delta(&facility.effects);
            }
        }

        let mut acclimated = Vec::new();
        for state in &mut self.characters {
            if state.status.is_active() {
                state.days_in_sect += 1;
            }
            if state.status == CharacterStatus::HeirAcclimating && state.days_in_sect >= 1 {
                state.status = CharacterStatus::HeirReady;
                acclimated.push(state.id.clone());
            }
        }

        for character_id in acclimated {
            if let Some(character) = data.characters.get(&character_id) {
                self.story_log.push(StoryEntry {
                    day: self.day,
                    title: format!("{} Acclimates", character.name),
                    body: format!(
                        "{} can now take basic support roles, but remains protected by the House of Heirs rule.",
                        character.alias
                    ),
                });
            }
        }
    }

    fn refresh_unlocks(&mut self, data: &GameData) {
        let completed: HashSet<String> = self
            .missions
            .iter()
            .filter(|mission| mission.status == MissionStatus::Completed)
            .map(|mission| mission.id.clone())
            .collect();

        for mission in &mut self.missions {
            if mission.status != MissionStatus::Locked {
                continue;
            }
            let Some(def) = data.actions.get(&mission.id) else {
                continue;
            };
            let story_ready = match def.required_mission.as_deref() {
                Some(required) => completed.contains(required),
                None => true,
            };
            if story_ready {
                mission.status = MissionStatus::Available;
            }
        }
    }

    fn select_next_available_mission(&mut self) {
        if let Some(current) = &self.player.selected_mission {
            let still_available = self
                .mission_state(current)
                .is_some_and(|mission| mission.status == MissionStatus::Available);
            if still_available {
                return;
            }
        }
        self.player.selected_mission = self
            .missions
            .iter()
            .find(|mission| mission.status == MissionStatus::Available)
            .map(|mission| mission.id.clone());
    }

    fn repair_loaded_data(&mut self, data: &GameData) {
        for character in data.ordered_characters() {
            if self.characters.iter().all(|state| state.id != character.id) {
                let status = CharacterStatus::from_data(&character.starting_status);
                self.characters.push(CharacterState {
                    id: character.id.clone(),
                    status,
                    relationship: RelationshipState::new(status),
                    days_in_sect: u32::from(status.is_active()),
                });
            }
        }
        for facility in data.ordered_facilities() {
            if self.facilities.iter().all(|state| state.id != facility.id) {
                self.facilities.push(FacilityState {
                    id: facility.id.clone(),
                    level: facility.starting_level,
                    unlocked: facility.starting_level > 0,
                });
            }
        }
        for mission in data.ordered_missions() {
            if self.missions.iter().all(|state| state.id != mission.id) {
                self.missions.push(MissionState {
                    id: mission.id.clone(),
                    status: MissionStatus::Locked,
                    last_score: None,
                    last_outcome: None,
                    completed_day: None,
                });
            }
        }
    }

    fn refresh_visibility(&mut self) {
        let visible = calculate_visible_tiles(self.player.selected_tile, 3, |_| false);
        update_flat_fog_states(&mut self.world.fog, &visible);
        self.world.reachable =
            self.world
                .fog
                .flood_fill(self.player.selected_tile, false, |_, fog| {
                    *fog != FogState::Hidden
                });
    }
}

fn status_for_unlocked_character(character: &CharacterDef) -> CharacterStatus {
    match character.kind.as_str() {
        "Heir" => CharacterStatus::HeirAcclimating,
        "Rival" => CharacterStatus::RivalKnown,
        "Supporter" => CharacterStatus::Supporter,
        "Specialist" => CharacterStatus::Specialist,
        _ => CharacterStatus::Member,
    }
}

fn negated(resources: ResourceBundle) -> ResourceBundle {
    ResourceBundle {
        food: -resources.food,
        medicine: -resources.medicine,
        coin: -resources.coin,
        influence: -resources.influence,
        secrecy: -resources.secrecy,
        stability: -resources.stability,
        bloodline_insight: -resources.bloodline_insight,
        territorial_aura: -resources.territorial_aura,
    }
}

fn relationship_mission_bonus(relationship: &RelationshipState) -> i32 {
    match relationship.average() {
        65..=100 => 3,
        40..=64 => 2,
        20..=39 => 1,
        _ => 0,
    }
}

fn camp_assist_for(
    action: CampAction,
    character: &CharacterDef,
    state: &CharacterState,
) -> Option<(ResourceBundle, RelationshipDelta, String)> {
    let mut relationship_delta = RelationshipDelta::default();
    let resource_delta = match action {
        CampAction::Forage => match character.role.as_str() {
            "Commander" => ResourceBundle {
                food: 1,
                stability: 1,
                ..ResourceBundle::ZERO
            },
            "Duelist" => ResourceBundle {
                food: 2,
                ..ResourceBundle::ZERO
            },
            "Diplomat" => ResourceBundle {
                food: 1,
                influence: 1,
                ..ResourceBundle::ZERO
            },
            "Assassin" => ResourceBundle {
                food: 1,
                secrecy: 1,
                ..ResourceBundle::ZERO
            },
            _ => return None,
        },
        CampAction::Work => match character.role.as_str() {
            "Diplomat" => ResourceBundle {
                coin: 4,
                influence: 1,
                ..ResourceBundle::ZERO
            },
            "Commander" => ResourceBundle {
                coin: 1,
                influence: 1,
                ..ResourceBundle::ZERO
            },
            "Oracle" => ResourceBundle {
                influence: 2,
                ..ResourceBundle::ZERO
            },
            _ => return None,
        },
        CampAction::Tend => match character.role.as_str() {
            "Medic" => ResourceBundle {
                medicine: 4,
                stability: 2,
                ..ResourceBundle::ZERO
            },
            "Ritualist" => ResourceBundle {
                medicine: 1,
                bloodline_insight: 1,
                ..ResourceBundle::ZERO
            },
            "Oracle" => ResourceBundle {
                medicine: 1,
                stability: 1,
                ..ResourceBundle::ZERO
            },
            _ => return None,
        },
        CampAction::Hide => match character.role.as_str() {
            "Assassin" => ResourceBundle {
                secrecy: 5,
                ..ResourceBundle::ZERO
            },
            "Oracle" => ResourceBundle {
                secrecy: 2,
                bloodline_insight: 1,
                ..ResourceBundle::ZERO
            },
            "Ritualist" => ResourceBundle {
                secrecy: 2,
                ..ResourceBundle::ZERO
            },
            "Commander" => ResourceBundle {
                stability: 1,
                ..ResourceBundle::ZERO
            },
            _ => return None,
        },
        CampAction::Rest => {
            if character.kind == "Protagonist" {
                return None;
            }
            ResourceBundle::ZERO
        }
    };

    if character.kind != "Protagonist" {
        relationship_delta = match action {
            CampAction::Forage | CampAction::Hide => RelationshipDelta {
                security: 1,
                ..RelationshipDelta::default()
            },
            CampAction::Work => RelationshipDelta {
                respect: 1,
                ..RelationshipDelta::default()
            },
            CampAction::Tend => RelationshipDelta {
                trust: 1,
                security: 1,
                ..RelationshipDelta::default()
            },
            CampAction::Rest => RelationshipDelta {
                trust: 1,
                security: if state.status == CharacterStatus::HeirAcclimating {
                    3
                } else {
                    1
                },
                ..RelationshipDelta::default()
            },
        };
    }

    Some((
        resource_delta,
        relationship_delta,
        camp_assist_note(action, character),
    ))
}

fn camp_assist_note(action: CampAction, character: &CharacterDef) -> String {
    match action {
        CampAction::Forage => format!(
            "{} helps secure supplies as {}.",
            character.name, character.role
        ),
        CampAction::Work => format!("{} turns contacts into usable support.", character.name),
        CampAction::Tend => format!("{} improves recovery work around the camp.", character.name),
        CampAction::Hide => format!("{} helps the camp leave fewer traces.", character.name),
        CampAction::Rest => format!("{} gets time to settle and trust the camp.", character.name),
    }
}

fn camp_assist_summary(assists: &[CampAssist]) -> String {
    let names: Vec<_> = assists
        .iter()
        .filter(|assist| assist.name != "Renjiro")
        .map(|assist| assist.name.as_str())
        .take(2)
        .collect();
    match names.as_slice() {
        [] => "Renjiro keeps the work coordinated.".to_owned(),
        [one] => format!("{one} shapes the day's work."),
        [one, two] => format!("{one} and {two} shape the day's work."),
        _ => unreachable!(),
    }
}

fn add_raw_resources(total: &mut ResourceBundle, delta: ResourceBundle) {
    total.food += delta.food;
    total.medicine += delta.medicine;
    total.coin += delta.coin;
    total.influence += delta.influence;
    total.secrecy += delta.secrecy;
    total.stability += delta.stability;
    total.bloodline_insight += delta.bloodline_insight;
    total.territorial_aura += delta.territorial_aura;
}

fn resource_weight(resources: ResourceBundle) -> i32 {
    resources.food
        + resources.medicine
        + resources.coin
        + resources.influence * 2
        + resources.secrecy
        + resources.stability
        + resources.bloodline_insight * 2
        + resources.territorial_aura
}

pub fn migrate_save_value(
    detected_version: Option<String>,
    value: Value,
    data: &GameData,
) -> Result<SaveData, String> {
    let payload = value.get("data").cloned().unwrap_or(value);

    if let Ok(mut current) = serde_json::from_value::<SaveData>(payload) {
        current.version = data.config.version.clone();
        return Ok(current);
    }

    let mut fresh = GameSession::new(data).to_save(&data.config.version);
    fresh.story_log.push(StoryEntry {
        day: 1,
        title: "Save Migrated".to_owned(),
        body: format!(
            "An older save shape ({:?}) could not be mapped directly, so a new Moonfall Valley campaign was started.",
            detected_version
        ),
    });
    Ok(fresh)
}
