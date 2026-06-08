//! Immediate-mode main screen UI for Bloodline Exile.

mod chrome;
mod components;
mod input;
mod map_panel;
mod mission_panel;
mod result_panel;
mod theme;
mod tutorial;
mod village_panel;

use crate::data::{GameData, ResourceBundle};
use crate::state::{CampAction, GameSession};
use macroquad::prelude::*;
use macroquad_toolkit::grid::TilePos;

use components as uiw;

pub use input::tile_move_from_keys;

pub const LOGICAL_WIDTH: f32 = 1280.0;
pub const LOGICAL_HEIGHT: f32 = 720.0;

#[derive(Debug, Clone, Copy)]
pub struct UiSpace {
    logical_width: f32,
    logical_height: f32,
}

impl UiSpace {
    pub fn new(logical_width: f32, logical_height: f32) -> Self {
        Self {
            logical_width,
            logical_height,
        }
    }

    pub fn mouse_position(&self) -> Vec2 {
        let (screen_x, screen_y) = mouse_position();
        vec2(
            screen_x * self.logical_width / screen_width().max(1.0),
            screen_y * self.logical_height / screen_height().max(1.0),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    NewGame,
    Save,
    Load,
    DeleteSave,
    ContinueResult,
    SetScreen(UiScreen),
    OpenSettings,
    CloseSettings,
    CampAction(CampAction),
    SelectTile(TilePos),
    SelectMission(String),
    BuildFacility(String),
    RunMission {
        mission_id: String,
        approach_id: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiScreen {
    Village,
    Region,
    Journal,
    Roster,
}

impl UiScreen {
    pub fn label(self) -> &'static str {
        match self {
            Self::Village => "Village",
            Self::Region => "Region",
            Self::Journal => "Journal",
            Self::Roster => "Roster",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActionResult {
    pub title: String,
    pub subtitle: String,
    pub body: String,
    pub resource_delta: ResourceBundle,
    pub character_notes: Vec<String>,
    pub unlocks: Vec<String>,
}

pub struct UiContext<'a> {
    pub data: &'a GameData,
    pub session: &'a GameSession,
    pub action_result: Option<&'a ActionResult>,
    pub screen: UiScreen,
    pub settings_open: bool,
    pub save_exists: bool,
    pub save_slots: &'a [String],
    pub loaded_assets: usize,
    pub camera_target: Vec2,
    pub camera_zoom: f32,
    pub ui: &'a UiSpace,
}

pub fn draw_game_ui(ctx: UiContext<'_>) -> Vec<UiAction> {
    let mut actions = Vec::new();
    let mut tooltip = None;
    let mouse = ctx.ui.mouse_position();

    uiw::draw_backdrop(LOGICAL_WIDTH, LOGICAL_HEIGHT);
    chrome::draw_header(&ctx, mouse, &mut tooltip);
    match ctx.screen {
        UiScreen::Village => {
            village_panel::draw_village_screen(&ctx, mouse, &mut actions, &mut tooltip)
        }
        UiScreen::Region => map_panel::draw_region_screen(&ctx, mouse, &mut actions, &mut tooltip),
        UiScreen::Journal => {
            mission_panel::draw_journal_screen(&ctx, mouse, &mut actions, &mut tooltip)
        }
        UiScreen::Roster => village_panel::draw_roster_screen(&ctx, mouse, &mut tooltip),
    }
    chrome::draw_footer(&ctx, mouse, &mut actions, &mut tooltip);

    if let Some(result) = ctx.action_result {
        actions.clear();
        result_panel::draw_action_result(result, mouse, &mut actions);
        return actions;
    }

    if ctx.settings_open {
        actions.clear();
        chrome::draw_settings_menu(&ctx, mouse, &mut actions);
        return actions;
    }

    if let Some(text) = tooltip {
        uiw::draw_hover_tooltip(mouse, &text, LOGICAL_WIDTH, LOGICAL_HEIGHT);
    }

    actions
}
