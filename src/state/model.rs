//! Serializable state shapes used by the campaign runtime.

use crate::data::{RelationshipDelta, ResourceBundle};
use macroquad_toolkit::grid::{FlatGrid, FogState, TilePos};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum CharacterStatus {
    Locked,
    Member,
    HeirAcclimating,
    HeirReady,
    Supporter,
    Specialist,
    RivalKnown,
}

impl CharacterStatus {
    pub fn from_data(value: &str) -> Self {
        match value {
            "member" => Self::Member,
            "supporter" => Self::Supporter,
            "specialist" => Self::Specialist,
            "rival" => Self::RivalKnown,
            _ => Self::Locked,
        }
    }

    pub fn is_active(self) -> bool {
        matches!(
            self,
            Self::Member
                | Self::HeirAcclimating
                | Self::HeirReady
                | Self::Supporter
                | Self::Specialist
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Locked => "Unknown",
            Self::Member => "Member",
            Self::HeirAcclimating => "Acclimating",
            Self::HeirReady => "Ready Heir",
            Self::Supporter => "Supporter",
            Self::Specialist => "Specialist",
            Self::RivalKnown => "Rival",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum MissionStatus {
    Locked,
    Available,
    Completed,
}

impl MissionStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Locked => "Locked",
            Self::Available => "Available",
            Self::Completed => "Completed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampAction {
    Forage,
    Work,
    Tend,
    Hide,
    Rest,
}

impl CampAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::Forage => "Forage",
            Self::Work => "Work",
            Self::Tend => "Tend",
            Self::Hide => "Hide",
            Self::Rest => "End Day",
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::Forage => "Gain Food, then advance one day. Daily food upkeep still applies.",
            Self::Work => {
                "Gain Coin and a little Influence, but lose some Secrecy. Advances one day."
            }
            Self::Tend => "Gather medicine and steady the camp. Advances one day.",
            Self::Hide => "Lay low to recover Secrecy and Stability. Advances one day.",
            Self::Rest => "Advance one day without a special camp task. Food upkeep still applies.",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipState {
    pub trust: i32,
    pub desire: i32,
    pub respect: i32,
    pub security: i32,
    pub ideology: i32,
}

impl RelationshipState {
    pub fn new(status: CharacterStatus) -> Self {
        let base = if status.is_active() { 18 } else { 0 };
        Self {
            trust: base,
            desire: 0,
            respect: base,
            security: base,
            ideology: base,
        }
    }

    pub fn apply(&mut self, delta: &RelationshipDelta, allow_desire: bool) {
        self.trust = (self.trust + delta.trust).clamp(0, 100);
        if allow_desire {
            self.desire = (self.desire + delta.desire).clamp(0, 100);
        }
        self.respect = (self.respect + delta.respect).clamp(0, 100);
        self.security = (self.security + delta.security).clamp(0, 100);
        self.ideology = (self.ideology + delta.ideology).clamp(0, 100);
    }

    pub fn average(&self) -> i32 {
        (self.trust + self.respect + self.security + self.ideology) / 4
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterState {
    pub id: String,
    pub status: CharacterStatus,
    pub relationship: RelationshipState,
    pub days_in_sect: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FacilityState {
    pub id: String,
    pub level: u32,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionState {
    pub id: String,
    pub status: MissionStatus,
    pub last_score: Option<i32>,
    pub last_outcome: Option<String>,
    pub completed_day: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub doctrine: String,
    pub founding_law: Option<String>,
    pub selected_tile: TilePos,
    pub selected_mission: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VillageState {
    pub stage: String,
    pub population: u32,
    pub supporters: u32,
    pub chapter_complete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub fog: FlatGrid<FogState>,
    pub reachable: HashSet<TilePos>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryEntry {
    pub day: u32,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct CharacterContribution {
    pub name: String,
    pub role: String,
    pub role_bonus: i32,
    pub bond_bonus: i32,
    pub bond_average: i32,
}

impl CharacterContribution {
    pub fn total_bonus(&self) -> i32 {
        self.role_bonus + self.bond_bonus
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MissionScoreBreakdown {
    pub role_bonus: i32,
    pub bond_bonus: i32,
    pub facility_bonus: i32,
    pub doctrine_bonus: i32,
    pub secrecy_bonus: i32,
    pub aura_bonus: i32,
    pub approach_mod: i32,
    pub pressure_penalty: i32,
    pub total: i32,
}

#[derive(Debug, Clone)]
pub struct CampAssist {
    pub character_id: String,
    pub name: String,
    pub role: String,
    pub resource_delta: ResourceBundle,
    pub relationship_delta: RelationshipDelta,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveData {
    pub version: String,
    pub day: u32,
    pub player: PlayerState,
    pub village: VillageState,
    pub resources: ResourceBundle,
    pub characters: Vec<CharacterState>,
    pub facilities: Vec<FacilityState>,
    pub missions: Vec<MissionState>,
    pub world: WorldState,
    pub story_log: Vec<StoryEntry>,
}

#[derive(Debug, Clone)]
pub struct MissionOutcome {
    pub title: String,
    pub score: i32,
    pub outcome: String,
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct CampOutcome {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct GameSession {
    pub day: u32,
    pub player: PlayerState,
    pub village: VillageState,
    pub resources: ResourceBundle,
    pub characters: Vec<CharacterState>,
    pub facilities: Vec<FacilityState>,
    pub missions: Vec<MissionState>,
    pub world: WorldState,
    pub story_log: Vec<StoryEntry>,
}
