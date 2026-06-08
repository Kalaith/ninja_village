//! High-level game loop, state transitions, and toolkit integration.

use crate::data::{GameData, ResourceBundle};
use crate::state::{
    migrate_save_value, CharacterStatus, GameSession, MissionStatus, RelationshipState, SaveData,
};
use crate::ui::{self, ActionResult, UiAction, UiContext, UiScreen};
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::camera::{Camera2D, Camera2DConfig, CameraBounds};
use macroquad_toolkit::events::EventBus;
use macroquad_toolkit::notifications::{
    NotificationAnchor, NotificationManager, NotificationRenderConfig,
};
use macroquad_toolkit::persistence::{
    delete_slot, get_save_slots, load_from_slot_with_migration, save_to_slot_with_version,
    slot_exists,
};
use macroquad_toolkit::prelude::{dark, InputState};
use std::collections::{HashMap, HashSet};

pub struct Game {
    data: GameData,
    session: GameSession,
    assets: AssetManager,
    notifications: NotificationManager,
    camera: Camera2D,
    events: EventBus<UiAction>,
    save_exists: bool,
    save_slots: Vec<String>,
    action_result: Option<ActionResult>,
    screen: UiScreen,
    settings_open: bool,
}

#[derive(Debug, Clone)]
struct ProgressSnapshot {
    known_characters: HashSet<String>,
    unlocked_facilities: HashSet<String>,
    available_missions: HashSet<String>,
    doctrine: String,
    law: Option<String>,
    village_stage: String,
    chapter_complete: bool,
}

#[derive(Debug, Clone)]
struct CharacterSnapshot {
    status: CharacterStatus,
    relationship: RelationshipState,
}

impl Game {
    pub async fn new() -> Self {
        let data = GameData::load().unwrap_or_else(|err| {
            panic!("Bloodline Exile embedded data failed to load: {}", err);
        });

        let mut assets = AssetManager::new();
        let placeholder = Image::gen_image_color(16, 16, Color::new(0.55, 0.12, 0.18, 1.0));
        assets.set_placeholder_texture_direct(Texture2D::from_image(&placeholder));
        let _ = assets.load_asset_pack("assets.zip").await;
        let loaded_assets = assets.load_texture_configs(&data.texture_manifest).await;

        let mut notifications = NotificationManager::new();
        notifications.info(format!(
            "Moonfall Valley loaded with toolkit systems; {} manifest textures loaded",
            loaded_assets
        ));

        let session = GameSession::new(&data);
        let camera = Camera2D::with_config(
            vec2(0.0, 0.0),
            1.0,
            Camera2DConfig {
                drag_button: Some(MouseButton::Right),
                min_zoom: 0.75,
                max_zoom: 1.75,
                bounds: Some(CameraBounds::new(vec2(-240.0, -160.0), vec2(240.0, 160.0))),
                ..Default::default()
            },
        );

        let mut game = Self {
            data,
            session,
            assets,
            notifications,
            camera,
            events: EventBus::new(),
            save_exists: false,
            save_slots: Vec::new(),
            action_result: None,
            screen: UiScreen::Village,
            settings_open: false,
        };
        game.refresh_save_state();
        game
    }

    pub fn update(&mut self, dt: f32) {
        self.notifications.update(dt);

        let input = InputState::capture();
        if self.action_result.is_some() {
            if input.escape_pressed || input.space_pressed {
                self.events.push(UiAction::ContinueResult);
            }
        } else {
            if input.escape_pressed {
                if self.settings_open {
                    self.events.push(UiAction::CloseSettings);
                } else {
                    self.events.push(UiAction::OpenSettings);
                }
            }
            if !self.settings_open && input.space_pressed {
                if let Some(mission_id) = self.session.player.selected_mission.clone() {
                    if let Some(mission) = self.data.actions.get(&mission_id) {
                        if let Some(approach) = mission.approaches.first() {
                            self.events.push(UiAction::RunMission {
                                mission_id,
                                approach_id: approach.id.clone(),
                            });
                        }
                    }
                }
            }
            if !self.settings_open {
                if let Some((dx, dy)) = ui::tile_move_from_keys() {
                    self.session.move_selection(dx, dy);
                }
            }
        }
        if is_key_pressed(KeyCode::S) {
            self.events.push(UiAction::Save);
        }
        if is_key_pressed(KeyCode::L) {
            self.events.push(UiAction::Load);
        }

        self.camera.update(dt, false);

        let actions: Vec<UiAction> = self.events.drain().collect();
        for action in actions {
            self.apply_action(action);
        }
    }

    pub fn draw(&mut self) {
        clear_background(dark::BACKGROUND);

        let ui_camera = macroquad::camera::Camera2D {
            target: vec2(ui::LOGICAL_WIDTH * 0.5, ui::LOGICAL_HEIGHT * 0.5),
            zoom: vec2(2.0 / ui::LOGICAL_WIDTH, 2.0 / ui::LOGICAL_HEIGHT),
            ..Default::default()
        };
        set_camera(&ui_camera);

        let ui_space = ui::UiSpace::new(ui::LOGICAL_WIDTH, ui::LOGICAL_HEIGHT);
        let ctx = UiContext {
            data: &self.data,
            session: &self.session,
            action_result: self.action_result.as_ref(),
            screen: self.screen,
            settings_open: self.settings_open,
            save_exists: self.save_exists,
            save_slots: &self.save_slots,
            loaded_assets: self.assets.len(),
            camera_target: self.camera.target,
            camera_zoom: self.camera.zoom,
            ui: &ui_space,
        };

        let actions = ui::draw_game_ui(ctx);
        set_default_camera();

        for action in actions {
            self.events.push(action);
        }

        self.notifications
            .draw_with_config(&NotificationRenderConfig {
                anchor: NotificationAnchor::BottomRight,
                ..Default::default()
            });
    }

    fn apply_action(&mut self, action: UiAction) {
        match action {
            UiAction::ContinueResult => {
                self.action_result = None;
            }
            UiAction::SetScreen(screen) => {
                self.screen = screen;
                self.settings_open = false;
            }
            UiAction::OpenSettings => {
                self.settings_open = true;
            }
            UiAction::CloseSettings => {
                self.settings_open = false;
            }
            UiAction::NewGame => {
                self.session = GameSession::new(&self.data);
                self.action_result = None;
                self.settings_open = false;
                self.screen = UiScreen::Village;
                self.notifications.info("Started a fresh Moonfall campaign");
            }
            UiAction::Save => self.save_game(),
            UiAction::Load => self.load_game(),
            UiAction::DeleteSave => self.delete_save(),
            UiAction::CampAction(action) => {
                let before_resources = self.session.resources;
                let before_progress = self.progress_snapshot();
                let before_characters = self.character_snapshot();
                let mut character_notes = self.camp_character_notes(action);
                let outcome = self.session.perform_camp_action(&self.data, action);
                let unlocks = self.progress_changes(&before_progress);
                character_notes.extend(self.character_changes(&before_characters));
                dedupe_notes(&mut character_notes);
                self.action_result = Some(ActionResult {
                    title: outcome.title,
                    subtitle: "Camp Action".to_owned(),
                    body: outcome.body,
                    resource_delta: resource_delta(before_resources, self.session.resources),
                    character_notes,
                    unlocks,
                });
                self.notifications
                    .info(format!("{} complete", action.label()));
            }
            UiAction::SelectTile(tile) => {
                self.session.select_tile(tile);
                let selected_location = self
                    .data
                    .locations
                    .iter()
                    .map(|(_, location)| location)
                    .find(|location| location.x == tile.x && location.y == tile.y);

                let Some(location) = selected_location else {
                    self.notifications
                        .info(format!("Selected tile {}, {}", tile.x, tile.y));
                    return;
                };

                let local_assignment = [MissionStatus::Available, MissionStatus::Locked]
                    .into_iter()
                    .find_map(|wanted_status| {
                        self.data
                            .ordered_missions()
                            .into_iter()
                            .find_map(|mission| {
                                if mission.location_id != location.id {
                                    return None;
                                }
                                let status = self
                                    .session
                                    .mission_state(&mission.id)
                                    .map_or(MissionStatus::Locked, |state| state.status);
                                (status == wanted_status).then(|| {
                                    (mission.id.clone(), mission.name.clone(), status.label())
                                })
                            })
                    });

                if let Some((mission_id, mission_name, status_label)) = local_assignment {
                    if status_label == MissionStatus::Available.label() {
                        self.session.select_mission(mission_id);
                        self.notifications.info(format!(
                            "Travel focus: {} - selected local assignment {}",
                            location.name, mission_name
                        ));
                    } else {
                        self.notifications.info(format!(
                            "Travel focus: {} - local assignment locked ({})",
                            location.name, mission_name
                        ));
                    }
                } else {
                    self.notifications.info(format!(
                        "Travel focus: {} - scout for opportunities",
                        location.name
                    ));
                }
            }
            UiAction::SelectMission(mission_id) => {
                self.session.select_mission(mission_id);
            }
            UiAction::BuildFacility(facility_id) => {
                let before_resources = self.session.resources;
                let before_progress = self.progress_snapshot();
                let before_characters = self.character_snapshot();
                match self.session.build_facility(&self.data, &facility_id) {
                    Ok(message) => {
                        let mut unlocks = self.progress_changes(&before_progress);
                        if let Some(facility) = self.data.facilities.get(&facility_id) {
                            let level = self
                                .session
                                .facility_state(&facility_id)
                                .map_or(0, |state| state.level);
                            unlocks.insert(
                                0,
                                format!("Facility operational: {} level {}", facility.name, level),
                            );
                        }
                        let body = self
                            .session
                            .story_log
                            .last()
                            .map_or(message.clone(), |entry| entry.body.clone());
                        self.action_result = Some(ActionResult {
                            title: message.clone(),
                            subtitle: "Facility Built".to_owned(),
                            body,
                            resource_delta: resource_delta(
                                before_resources,
                                self.session.resources,
                            ),
                            character_notes: self.character_changes(&before_characters),
                            unlocks,
                        });
                        self.notifications.success(message)
                    }
                    Err(err) => self.notifications.warning(err),
                }
            }
            UiAction::RunMission {
                mission_id,
                approach_id,
            } => {
                let before_resources = self.session.resources;
                let before_progress = self.progress_snapshot();
                let before_characters = self.character_snapshot();
                let mut character_notes = self.mission_character_notes(&mission_id);
                match self
                    .session
                    .resolve_mission(&self.data, &mission_id, &approach_id)
                {
                    Ok(outcome) => {
                        let mut unlocks = self.progress_changes(&before_progress);
                        unlocks.insert(0, format!("Assignment completed: {}", outcome.title));
                        character_notes.extend(self.character_changes(&before_characters));
                        dedupe_notes(&mut character_notes);
                        self.action_result = Some(ActionResult {
                            title: outcome.title.clone(),
                            subtitle: format!("{} - score {}", outcome.outcome, outcome.score),
                            body: outcome.body.clone(),
                            resource_delta: resource_delta(
                                before_resources,
                                self.session.resources,
                            ),
                            character_notes,
                            unlocks,
                        });
                        self.notifications.success(format!(
                            "{}: {} (score {})",
                            outcome.title, outcome.outcome, outcome.score
                        ));
                    }
                    Err(err) => self.notifications.warning(err),
                }
            }
        }
    }

    fn save_game(&mut self) {
        let save = self.session.to_save(&self.data.config.version);
        match save_to_slot_with_version(
            &self.data.config.game_name,
            &self.data.config.save_slot,
            &save,
            &self.data.config.version,
        ) {
            Ok(()) => {
                self.notifications.success("Saved Moonfall campaign");
                self.refresh_save_state();
            }
            Err(err) => self.notifications.danger(format!("Save failed: {}", err)),
        }
    }

    fn load_game(&mut self) {
        let loaded: Result<SaveData, String> = load_from_slot_with_migration(
            &self.data.config.game_name,
            &self.data.config.save_slot,
            &self.data.config.version,
            |version, value| migrate_save_value(version, value, &self.data),
        );

        match loaded {
            Ok(save) => {
                self.session = GameSession::from_save(save, &self.data);
                self.action_result = None;
                self.settings_open = false;
                self.notifications.success("Loaded Moonfall campaign");
                self.refresh_save_state();
            }
            Err(err) => self.notifications.warning(format!("Load failed: {}", err)),
        }
    }

    fn delete_save(&mut self) {
        match delete_slot(&self.data.config.game_name, &self.data.config.save_slot) {
            Ok(()) => {
                self.action_result = None;
                self.settings_open = false;
                self.notifications.info("Deleted Moonfall autosave");
                self.refresh_save_state();
            }
            Err(err) => self.notifications.danger(format!("Delete failed: {}", err)),
        }
    }

    fn refresh_save_state(&mut self) {
        self.save_exists = slot_exists(&self.data.config.game_name, &self.data.config.save_slot);
        self.save_slots = get_save_slots(&self.data.config.game_name);
    }

    fn progress_snapshot(&self) -> ProgressSnapshot {
        ProgressSnapshot {
            known_characters: self
                .session
                .characters
                .iter()
                .filter(|character| character.status != CharacterStatus::Locked)
                .map(|character| character.id.clone())
                .collect(),
            unlocked_facilities: self
                .session
                .facilities
                .iter()
                .filter(|facility| facility.unlocked)
                .map(|facility| facility.id.clone())
                .collect(),
            available_missions: self
                .session
                .missions
                .iter()
                .filter(|mission| mission.status == MissionStatus::Available)
                .map(|mission| mission.id.clone())
                .collect(),
            doctrine: self.session.player.doctrine.clone(),
            law: self.session.player.founding_law.clone(),
            village_stage: self.session.village.stage.clone(),
            chapter_complete: self.session.village.chapter_complete,
        }
    }

    fn progress_changes(&self, before: &ProgressSnapshot) -> Vec<String> {
        let mut changes = Vec::new();

        for character in self.data.ordered_characters() {
            if before.known_characters.contains(&character.id) {
                continue;
            }
            let Some(state) = self.session.character_state(&character.id) else {
                continue;
            };
            if state.status != CharacterStatus::Locked {
                changes.push(format!(
                    "Character revealed: {} - {}",
                    character.name, character.alias
                ));
            }
        }

        for facility in self.data.ordered_facilities() {
            if before.unlocked_facilities.contains(&facility.id) {
                continue;
            }
            if self
                .session
                .facility_state(&facility.id)
                .is_some_and(|state| state.unlocked)
            {
                changes.push(format!("Facility unlocked: {}", facility.name));
            }
        }

        for mission in self.data.ordered_missions() {
            if before.available_missions.contains(&mission.id) {
                continue;
            }
            if self
                .session
                .mission_state(&mission.id)
                .is_some_and(|state| state.status == MissionStatus::Available)
            {
                changes.push(format!("Assignment unlocked: {}", mission.name));
            }
        }

        if self.session.player.doctrine != before.doctrine {
            changes.push(format!("Doctrine set: {}", self.session.player.doctrine));
        }
        if self.session.player.founding_law != before.law {
            if let Some(law) = &self.session.player.founding_law {
                changes.push(format!("Founding law set: {}", law));
            }
        }
        if self.session.village.stage != before.village_stage {
            changes.push(format!(
                "Camp status changed: {}",
                self.session.village.stage
            ));
        }
        if self.session.village.chapter_complete && !before.chapter_complete {
            changes.push("Chapter complete: Moonfall Valley founded".to_owned());
        }

        changes
    }

    fn character_snapshot(&self) -> HashMap<String, CharacterSnapshot> {
        self.session
            .characters
            .iter()
            .map(|character| {
                (
                    character.id.clone(),
                    CharacterSnapshot {
                        status: character.status,
                        relationship: character.relationship.clone(),
                    },
                )
            })
            .collect()
    }

    fn character_changes(&self, before: &HashMap<String, CharacterSnapshot>) -> Vec<String> {
        let mut notes = Vec::new();
        for character in self.data.ordered_characters() {
            let Some(after) = self.session.character_state(&character.id) else {
                continue;
            };
            if !after.status.is_active() {
                continue;
            }
            let Some(previous) = before.get(&character.id) else {
                continue;
            };
            let before_average = if previous.status.is_active() {
                previous.relationship.average()
            } else {
                18
            };
            let after_average = after.relationship.average();
            let delta = after_average - before_average;
            if previous.status == CharacterStatus::Locked {
                notes.push(format!("{} bond {}", character.name, after_average));
            } else if delta != 0 {
                notes.push(format!("{} bond {:+}", character.name, delta));
            }
        }
        notes
    }

    fn mission_character_notes(&self, mission_id: &str) -> Vec<String> {
        let Some(mission) = self.data.actions.get(mission_id) else {
            return Vec::new();
        };
        let contributors = self.session.mission_contributors(&self.data, mission);
        if contributors.is_empty() {
            return vec!["No role cover".to_owned()];
        }
        contributors
            .into_iter()
            .take(3)
            .map(|contribution| {
                if contribution.bond_bonus > 0 {
                    format!(
                        "{} +{} {}",
                        contribution.name,
                        contribution.total_bonus(),
                        contribution.role
                    )
                } else {
                    format!(
                        "{} +{} {}",
                        contribution.name, contribution.role_bonus, contribution.role
                    )
                }
            })
            .collect()
    }

    fn camp_character_notes(&self, action: crate::state::CampAction) -> Vec<String> {
        self.session
            .camp_assists(&self.data, action)
            .into_iter()
            .take(3)
            .map(|assist| {
                let delta = short_resource_delta(assist.resource_delta);
                if delta.is_empty() {
                    format!("{} settles", assist.name)
                } else {
                    format!("{} {}", assist.name, delta)
                }
            })
            .collect()
    }
}

fn resource_delta(before: ResourceBundle, after: ResourceBundle) -> ResourceBundle {
    ResourceBundle {
        food: after.food - before.food,
        medicine: after.medicine - before.medicine,
        coin: after.coin - before.coin,
        influence: after.influence - before.influence,
        secrecy: after.secrecy - before.secrecy,
        stability: after.stability - before.stability,
        bloodline_insight: after.bloodline_insight - before.bloodline_insight,
        territorial_aura: after.territorial_aura - before.territorial_aura,
    }
}

fn short_resource_delta(delta: ResourceBundle) -> String {
    let values = [
        ("food", delta.food),
        ("med", delta.medicine),
        ("coin", delta.coin),
        ("inf", delta.influence),
        ("sec", delta.secrecy),
        ("stab", delta.stability),
        ("insight", delta.bloodline_insight),
        ("aura", delta.territorial_aura),
    ];
    values
        .into_iter()
        .filter(|(_, value)| *value != 0)
        .take(2)
        .map(|(label, value)| format!("{:+} {}", value, label))
        .collect::<Vec<_>>()
        .join(" ")
}

fn dedupe_notes(notes: &mut Vec<String>) {
    let mut seen = HashSet::new();
    notes.retain(|note| seen.insert(note.clone()));
    notes.truncate(4);
}
