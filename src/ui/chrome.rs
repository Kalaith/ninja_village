//! Header and footer chrome for the main screen.

use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::RectExt;

use crate::state::CampAction;

use super::{
    components as uiw, theme, UiAction, UiContext, UiScreen, LOGICAL_HEIGHT, LOGICAL_WIDTH,
};

const HEADER_RECT: Rect = Rect {
    x: 14.0,
    y: 12.0,
    w: LOGICAL_WIDTH - 28.0,
    h: 78.0,
};
const FOOTER_RECT: Rect = Rect {
    x: 18.0,
    y: 664.0,
    w: LOGICAL_WIDTH - 36.0,
    h: 44.0,
};

pub fn draw_header(ctx: &UiContext<'_>, mouse: Vec2, tooltip: &mut Option<String>) {
    draw_surface(
        HEADER_RECT,
        &SurfaceStyle::new(theme::PANEL_DEEP)
            .with_border(1.0, theme::RED_BORDER)
            .with_top_highlight(2.0, Color::new(1.0, 0.380, 0.220, 0.22)),
    );
    uiw::draw_corner_marks(HEADER_RECT, theme::BORDER_FAINT);

    let seal = Rect::new(28.0, 22.0, 52.0, 58.0);
    draw_surface(
        seal,
        &SurfaceStyle::new(theme::CRIMSON_DARK)
            .with_border(1.0, theme::RED_BORDER)
            .with_top_highlight(1.0, theme::BRASS_DIM),
    );
    draw_text_centered_in_box_ex(
        "BE",
        seal.x,
        seal.y + 3.0,
        seal.w,
        seal.h,
        TextStyle::new(24.0, theme::GOLD),
    );

    draw_text_ex(
        &ctx.data.config.display_name,
        104.0,
        43.0,
        TextStyle::new(29.0, theme::TEXT_BRIGHT).params(),
    );
    draw_text_ex(
        "Moonfall Valley",
        106.0,
        68.0,
        TextStyle::new(16.0, Color::new(0.900, 0.315, 0.255, 1.0)).params(),
    );

    let resources = &ctx.session.resources;
    let caps = [
        (
            "DAY",
            ctx.session.day.to_string(),
            theme::CRIMSON,
            format!(
                "Campaign day {}. Completing assignments advances the village timeline.",
                ctx.session.day
            ),
        ),
        (
            "CAMP",
            ctx.session.village.stage.clone(),
            theme::BRASS,
            format!(
                "{} with population {}/{}.",
                ctx.session.village.stage,
                ctx.session.village.population,
                ctx.session.population_cap(ctx.data)
            ),
        ),
        (
            "FOOD",
            resources.food.to_string(),
            theme::GREEN,
            "Food supports population pressure and some mission choices.".to_owned(),
        ),
        (
            "MEDICINE",
            resources.medicine.to_string(),
            theme::PURPLE,
            "Medicine pays for healing, ritual safety, and some defensive choices.".to_owned(),
        ),
        (
            "COIN",
            resources.coin.to_string(),
            theme::GOLD,
            "Coin funds facilities, bribes, supplies, and practical village growth.".to_owned(),
        ),
        (
            "INFLUENCE",
            resources.influence.to_string(),
            theme::BLUE,
            "Influence measures local leverage, favors, and political reach.".to_owned(),
        ),
        (
            "SECRECY",
            resources.secrecy.to_string(),
            theme::BLUE,
            "Secrecy tracks how hidden the sect remains from enemies and rivals.".to_owned(),
        ),
        (
            "STABILITY",
            format!("{}%", resources.stability),
            theme::GREEN,
            "Stability tracks internal order, confidence, and social pressure.".to_owned(),
        ),
    ];
    let widths = [76.0, 136.0, 78.0, 98.0, 78.0, 104.0, 98.0, 102.0];
    let mut x = 386.0;
    for ((label, value, accent, tip), width) in caps.into_iter().zip(widths) {
        let rect = Rect::new(x, 27.0, width, 42.0);
        uiw::draw_status_capsule(rect, label, &value, accent);
        if rect.contains_point(mouse) {
            *tooltip = Some(tip);
        }
        x += width + 10.0;
    }
}

pub fn draw_footer(
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    tooltip: &mut Option<String>,
) {
    draw_surface(
        FOOTER_RECT,
        &SurfaceStyle::new(theme::PANEL_DEEP)
            .with_border(1.0, theme::BORDER)
            .with_top_highlight(1.0, theme::RED_BORDER),
    );
    uiw::draw_corner_marks(FOOTER_RECT, theme::BORDER_FAINT);

    let buttons = [
        UiScreen::Village,
        UiScreen::Region,
        UiScreen::Journal,
        UiScreen::Roster,
    ];
    let mut x = FOOTER_RECT.x + 12.0;
    for screen in buttons {
        if uiw::ui_button(
            Rect::new(x, FOOTER_RECT.y + 8.0, 84.0, 28.0),
            screen.label(),
            true,
            if ctx.screen == screen {
                ButtonTone::Primary
            } else {
                ButtonTone::Secondary
            },
            mouse,
        ) {
            actions.push(UiAction::SetScreen(screen));
        }
        x += 92.0;
    }
    if uiw::ui_button(
        Rect::new(x, FOOTER_RECT.y + 8.0, 72.0, 28.0),
        "Menu",
        true,
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::OpenSettings);
    }

    draw_camp_actions(ctx, mouse, actions, tooltip);

    draw_text_right(
        "Camp actions advance one day",
        FOOTER_RECT.right() - 12.0,
        FOOTER_RECT.y + 25.0,
        TextStyle::new(12.0, theme::TEXT_FAINT),
    );

    let saves = if ctx.save_slots.is_empty() {
        "no save slots".to_owned()
    } else {
        format!("slots: {}", ctx.save_slots.join(", "))
    };
    draw_text_right(
        &format!("assets {} | {}", ctx.loaded_assets, saves),
        FOOTER_RECT.right() - 12.0,
        FOOTER_RECT.y + 39.0,
        TextStyle::new(11.0, theme::TEXT_FAINT),
    );
}

fn draw_camp_actions(
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    tooltip: &mut Option<String>,
) {
    draw_text_ex(
        "Camp Actions",
        FOOTER_RECT.x + 520.0,
        FOOTER_RECT.y + 25.0,
        TextStyle::new(12.0, theme::TEXT_MUTED).params(),
    );

    let buttons = [
        ("Food", CampAction::Forage, ButtonTone::Positive, 58.0),
        ("Coin", CampAction::Work, ButtonTone::Secondary, 58.0),
        ("Med", CampAction::Tend, ButtonTone::Secondary, 52.0),
        ("Hide", CampAction::Hide, ButtonTone::Primary, 54.0),
        ("End Day", CampAction::Rest, ButtonTone::Secondary, 78.0),
    ];
    let mut x = FOOTER_RECT.x + 614.0;
    for (label, action, tone, width) in buttons {
        let rect = Rect::new(x, FOOTER_RECT.y + 8.0, width, 28.0);
        if uiw::ui_button(rect, label, true, tone, mouse) {
            actions.push(UiAction::CampAction(action));
        }
        if rect.contains_point(mouse) {
            *tooltip = Some(camp_action_tooltip(ctx, action));
        }
        x += width + 8.0;
    }
}

pub fn draw_settings_menu(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.0, 0.0, 0.0, 0.58),
    );
    let rect = Rect::new(440.0, 126.0, 400.0, 462.0);
    draw_rectangle(rect.x + 5.0, rect.y + 6.0, rect.w, rect.h, theme::SHADOW);
    draw_surface(
        rect,
        &SurfaceStyle::new(theme::PANEL)
            .with_border(1.0, theme::GOLD)
            .with_header(52.0, theme::PANEL_HEADER)
            .with_header_divider(1.0, theme::BORDER)
            .with_top_highlight(1.0, theme::RED_BORDER),
    );
    uiw::draw_corner_marks(rect, theme::BORDER);
    draw_text_ex(
        "Settings",
        rect.x + 26.0,
        rect.y + 33.0,
        TextStyle::new(24.0, theme::TEXT_BRIGHT).params(),
    );
    draw_text_ex(
        "Campaign controls moved out of the main camp view.",
        rect.x + 26.0,
        rect.y + 78.0,
        TextStyle::new(13.0, theme::TEXT_MUTED).params(),
    );

    let mut y = rect.y + 106.0;
    let buttons = [
        (
            "Continue",
            UiAction::CloseSettings,
            true,
            ButtonTone::Primary,
        ),
        ("Save Campaign", UiAction::Save, true, ButtonTone::Positive),
        (
            "Load Autosave",
            UiAction::Load,
            ctx.save_exists,
            ButtonTone::Secondary,
        ),
        ("New Game", UiAction::NewGame, true, ButtonTone::Secondary),
        (
            "Delete Save",
            UiAction::DeleteSave,
            ctx.save_exists,
            ButtonTone::Danger,
        ),
    ];
    for (label, action, enabled, tone) in buttons {
        if uiw::ui_button(
            Rect::new(rect.x + 42.0, y, rect.w - 84.0, 36.0),
            label,
            enabled,
            tone,
            mouse,
        ) {
            actions.push(action);
        }
        y += 48.0;
    }

    let saves = if ctx.save_slots.is_empty() {
        "No save slots found.".to_owned()
    } else {
        format!("Known slots: {}", ctx.save_slots.join(", "))
    };
    draw_text_block(
        &format!(
            "Esc opens or closes this menu.\nS and L still work as quick save/load shortcuts.\n{}",
            saves
        ),
        rect.x + 42.0,
        rect.bottom() - 86.0,
        rect.w - 84.0,
        64.0,
        12.0,
        2.0,
        theme::TEXT_MUTED,
    );
}

fn camp_action_tooltip(ctx: &UiContext<'_>, action: CampAction) -> String {
    let upkeep = ctx.session.village.population;
    let assist_delta = ctx.session.camp_assist_resource_delta(ctx.data, action);
    let assists = ctx.session.camp_assists(ctx.data, action);
    let assist_line = if assists.is_empty() {
        "Character assists: none yet".to_owned()
    } else {
        format!(
            "Character assists: {}",
            assists
                .iter()
                .take(3)
                .map(|assist| assist.note.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        )
    };
    format!(
        "{}\nAssist bonus: {}\n{}\nCurrent daily food upkeep: {}",
        action.tooltip(),
        uiw::format_resource_delta(assist_delta),
        assist_line,
        upkeep
    )
}
