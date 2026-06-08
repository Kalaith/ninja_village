//! Embedded game data and asset manifests.

use macroquad_toolkit::assets::TextureConfig;
use macroquad_toolkit::data_loader::{
    load_embedded_json, load_embedded_json_labeled, DataRegistry,
};
use serde::{Deserialize, Serialize};

const GAME_CONFIG_JSON: &str = include_str!("../../assets/data/game_config.json");
const ACTIONS_JSON: &str = include_str!("../../assets/data/actions.json");
const CHARACTERS_JSON: &str = include_str!("../../assets/data/characters.json");
const FACILITIES_JSON: &str = include_str!("../../assets/data/facilities.json");
const LOCATIONS_JSON: &str = include_str!("../../assets/data/locations.json");
const TEXTURE_MANIFEST_JSON: &str = include_str!("../../assets/data/texture_manifest.json");

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResourceBundle {
    pub food: i32,
    pub medicine: i32,
    pub coin: i32,
    pub influence: i32,
    pub secrecy: i32,
    pub stability: i32,
    pub bloodline_insight: i32,
    pub territorial_aura: i32,
}

impl ResourceBundle {
    pub const ZERO: Self = Self {
        food: 0,
        medicine: 0,
        coin: 0,
        influence: 0,
        secrecy: 0,
        stability: 0,
        bloodline_insight: 0,
        territorial_aura: 0,
    };

    pub fn can_pay(&self, cost: &Self) -> bool {
        self.food >= cost.food
            && self.medicine >= cost.medicine
            && self.coin >= cost.coin
            && self.influence >= cost.influence
            && self.secrecy >= cost.secrecy
            && self.stability >= cost.stability
            && self.bloodline_insight >= cost.bloodline_insight
            && self.territorial_aura >= cost.territorial_aura
    }

    pub fn apply_delta(&mut self, delta: &Self) {
        self.food = (self.food + delta.food).max(0);
        self.medicine = (self.medicine + delta.medicine).max(0);
        self.coin = (self.coin + delta.coin).max(0);
        self.influence = (self.influence + delta.influence).max(0);
        self.secrecy = (self.secrecy + delta.secrecy).clamp(0, 100);
        self.stability = (self.stability + delta.stability).clamp(0, 100);
        self.bloodline_insight = (self.bloodline_insight + delta.bloodline_insight).max(0);
        self.territorial_aura = (self.territorial_aura + delta.territorial_aura).max(0);
    }

    pub fn scaled_cost(&self, level: u32) -> Self {
        let scale = level as i32 + 1;
        Self {
            food: self.food * scale,
            medicine: self.medicine * scale,
            coin: self.coin * scale,
            influence: self.influence * scale,
            secrecy: self.secrecy * scale,
            stability: self.stability * scale,
            bloodline_insight: self.bloodline_insight * scale,
            territorial_aura: self.territorial_aura * scale,
        }
    }
}

impl Default for ResourceBundle {
    fn default() -> Self {
        Self::ZERO
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct RelationshipDelta {
    pub trust: i32,
    pub desire: i32,
    pub respect: i32,
    pub security: i32,
    pub ideology: i32,
}

impl Default for RelationshipDelta {
    fn default() -> Self {
        Self {
            trust: 0,
            desire: 0,
            respect: 0,
            security: 0,
            ideology: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfig {
    pub game_name: String,
    pub display_name: String,
    pub save_slot: String,
    pub version: String,
    pub starting_resources: ResourceBundle,
    pub starting_population: u32,
    pub hidden_camp_population_cap: u32,
    pub hidden_camp_named_cap: u32,
    pub world_width: usize,
    pub world_height: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApproachDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub score_mod: i32,
    pub posture: String,
    pub resource_delta: ResourceBundle,
    pub relationship_delta: RelationshipDelta,
    pub doctrine: Option<String>,
    pub law: Option<String>,
    pub report: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionDef {
    pub id: String,
    pub name: String,
    pub chapter: u32,
    pub location_id: String,
    pub description: String,
    pub recommended_roles: Vec<String>,
    pub difficulty: i32,
    pub required_mission: Option<String>,
    pub required_facility: Option<String>,
    pub unlock_character: Option<String>,
    pub unlock_facility: Option<String>,
    pub approaches: Vec<ApproachDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterDef {
    pub id: String,
    pub name: String,
    pub alias: String,
    pub kind: String,
    pub age_label: String,
    pub former_faction: String,
    pub bloodline: String,
    pub role: String,
    pub summary: String,
    pub starting_status: String,
    pub romance_available: bool,
    pub adult: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FacilityDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub cost: ResourceBundle,
    pub effects: ResourceBundle,
    pub capacity_bonus: u32,
    pub mission_bonus: i32,
    pub starting_level: u32,
    pub max_level: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationDef {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub x: i32,
    pub y: i32,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct GameData {
    pub config: GameConfig,
    pub actions: DataRegistry<MissionDef>,
    pub characters: DataRegistry<CharacterDef>,
    pub facilities: DataRegistry<FacilityDef>,
    pub locations: DataRegistry<LocationDef>,
    pub texture_manifest: Vec<TextureConfig>,
}

impl GameData {
    pub fn load() -> Result<Self, String> {
        let config = load_embedded_json_labeled("game_config", GAME_CONFIG_JSON)?;
        let actions = DataRegistry::from_embedded_json(ACTIONS_JSON, "id")?;
        let characters = DataRegistry::from_embedded_json(CHARACTERS_JSON, "id")?;
        let facilities = DataRegistry::from_embedded_json(FACILITIES_JSON, "id")?;
        let locations = DataRegistry::from_embedded_json(LOCATIONS_JSON, "id")?;
        let texture_manifest = load_embedded_json(TEXTURE_MANIFEST_JSON)?;

        Ok(Self {
            config,
            actions,
            characters,
            facilities,
            locations,
            texture_manifest,
        })
    }

    pub fn ordered_missions(&self) -> Vec<&MissionDef> {
        let mut missions: Vec<&MissionDef> =
            self.actions.iter().map(|(_, mission)| mission).collect();
        missions.sort_by_key(|mission| (mission.chapter, mission.id.as_str()));
        missions
    }

    pub fn ordered_characters(&self) -> Vec<&CharacterDef> {
        let mut characters: Vec<&CharacterDef> = self
            .characters
            .iter()
            .map(|(_, character)| character)
            .collect();
        characters.sort_by_key(|character| character.id.as_str());
        characters
    }

    pub fn ordered_facilities(&self) -> Vec<&FacilityDef> {
        let mut facilities: Vec<&FacilityDef> = self
            .facilities
            .iter()
            .map(|(_, facility)| facility)
            .collect();
        facilities.sort_by_key(|facility| facility.id.as_str());
        facilities
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_data_loads() {
        let data = GameData::load().unwrap();

        assert_eq!(data.config.game_name, "ninja_village");
        assert!(data.actions.contains("first_bond"));
        assert!(data.characters.contains("yume_dawn_vein"));
        assert!(data.facilities.contains("house_of_heirs"));
        assert!(data.locations.contains("hill_shrine"));
        assert_eq!(data.ordered_missions().len(), 10);
    }

    #[test]
    fn resource_delta_clamps_pressure_tracks() {
        let mut resources = ResourceBundle {
            secrecy: 98,
            stability: 2,
            ..ResourceBundle::ZERO
        };
        resources.apply_delta(&ResourceBundle {
            secrecy: 10,
            stability: -9,
            ..ResourceBundle::ZERO
        });

        assert_eq!(resources.secrecy, 100);
        assert_eq!(resources.stability, 0);
    }
}
