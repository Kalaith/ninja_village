//! Blocking action-result panel shown after consequential player actions.

use crate::data::ResourceBundle;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;

use super::{components as uiw, theme, ActionResult, UiAction, LOGICAL_HEIGHT, LOGICAL_WIDTH};

const RESULT_RECT: Rect = Rect {
    x: 348.0,
    y: 138.0,
    w: 584.0,
    h: 430.0,
};

pub fn draw_action_result(result: &ActionResult, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.0, 0.0, 0.0, 0.55),
    );
    draw_rectangle(
        RESULT_RECT.x + 5.0,
        RESULT_RECT.y + 6.0,
        RESULT_RECT.w,
        RESULT_RECT.h,
        theme::SHADOW,
    );
    draw_surface(
        RESULT_RECT,
        &SurfaceStyle::new(Color::new(0.045, 0.037, 0.034, 0.98))
            .with_border(1.0, theme::GOLD)
            .with_header(48.0, theme::PANEL_HEADER)
            .with_header_divider(1.0, theme::BORDER)
            .with_left_accent(5.0, theme::CRIMSON)
            .with_top_highlight(1.0, Color::new(1.0, 0.64, 0.32, 0.25)),
    );
    uiw::draw_corner_marks(RESULT_RECT, theme::BORDER);

    draw_text_ex(
        &result.title,
        RESULT_RECT.x + 24.0,
        RESULT_RECT.y + 30.0,
        TextStyle::new(23.0, theme::TEXT_BRIGHT).params(),
    );
    uiw::draw_badge_chip(
        Rect::new(
            RESULT_RECT.right() - 178.0,
            RESULT_RECT.y + 14.0,
            150.0,
            25.0,
        ),
        &result.subtitle,
        Color::new(0.105, 0.060, 0.048, 1.0),
        theme::GOLD,
    );

    let body_rect = Rect::new(
        RESULT_RECT.x + 24.0,
        RESULT_RECT.y + 68.0,
        RESULT_RECT.w - 48.0,
        112.0,
    );
    draw_text_block(
        &result.body,
        body_rect.x,
        body_rect.y,
        body_rect.w,
        body_rect.h,
        15.0,
        4.0,
        theme::TEXT,
    );

    let delta_rect = Rect::new(
        RESULT_RECT.x + 24.0,
        body_rect.bottom() + 12.0,
        RESULT_RECT.w - 48.0,
        68.0,
    );
    draw_delta_section(delta_rect, result.resource_delta);

    let people_rect = Rect::new(
        RESULT_RECT.x + 24.0,
        delta_rect.bottom() + 12.0,
        RESULT_RECT.w - 48.0,
        54.0,
    );
    draw_people_section(people_rect, &result.character_notes);

    let unlock_rect = Rect::new(
        RESULT_RECT.x + 24.0,
        people_rect.bottom() + 12.0,
        RESULT_RECT.w - 48.0,
        58.0,
    );
    draw_unlock_section(unlock_rect, &result.unlocks);

    let button = Rect::new(
        RESULT_RECT.right() - 154.0,
        RESULT_RECT.bottom() - 52.0,
        126.0,
        34.0,
    );
    if uiw::ui_button(button, "Continue", true, ButtonTone::Primary, mouse) {
        actions.push(UiAction::ContinueResult);
    }
}

fn draw_people_section(rect: Rect, notes: &[String]) {
    uiw::draw_inner_panel(rect, theme::PANEL_DEEP, theme::BORDER_FAINT);
    draw_text_ex(
        "People",
        rect.x + 12.0,
        rect.y + 18.0,
        TextStyle::new(13.0, theme::TEXT_MUTED).params(),
    );

    if notes.is_empty() {
        draw_text_ex(
            "No notable character change.",
            rect.x + 76.0,
            rect.y + 18.0,
            TextStyle::new(12.0, theme::TEXT_FAINT).params(),
        );
        return;
    }

    let mut x = rect.x + 76.0;
    for note in notes.iter().take(3) {
        let width = (measure_text(note, None, 12, 1.0).width + 18.0).min(180.0);
        uiw::draw_badge_chip(
            Rect::new(x, rect.y + 8.0, width, 20.0),
            note,
            Color::new(0.060, 0.050, 0.040, 1.0),
            theme::TEXT_BRIGHT,
        );
        x += width + 8.0;
        if x > rect.right() - 80.0 {
            break;
        }
    }
}

fn draw_delta_section(rect: Rect, delta: ResourceBundle) {
    uiw::draw_inner_panel(rect, theme::PANEL_DEEP, theme::BORDER_FAINT);
    draw_text_ex(
        "Resource Changes",
        rect.x + 12.0,
        rect.y + 18.0,
        TextStyle::new(13.0, theme::TEXT_MUTED).params(),
    );

    let values = [
        ("Food", delta.food, theme::GREEN),
        ("Med", delta.medicine, theme::PURPLE),
        ("Coin", delta.coin, theme::GOLD),
        ("Influence", delta.influence, theme::BLUE),
        ("Secrecy", delta.secrecy, theme::BLUE),
        ("Stability", delta.stability, theme::GREEN),
        ("Insight", delta.bloodline_insight, theme::PURPLE),
        ("Aura", delta.territorial_aura, theme::CRIMSON),
    ];
    let mut shown = 0;
    let mut x = rect.x + 12.0;
    let mut y = rect.y + 30.0;
    for (label, value, accent) in values {
        if value == 0 {
            continue;
        }
        let chip = Rect::new(x, y, 118.0, 18.0);
        draw_delta_chip(chip, label, value, accent);
        shown += 1;
        x += 126.0;
        if x + 118.0 > rect.right() - 10.0 {
            x = rect.x + 12.0;
            y += 23.0;
        }
    }

    if shown == 0 {
        draw_text_ex(
            "No immediate resource change.",
            rect.x + 12.0,
            rect.y + 48.0,
            TextStyle::new(13.0, theme::TEXT_MUTED).params(),
        );
    }
}

fn draw_delta_chip(rect: Rect, label: &str, value: i32, accent: Color) {
    let positive = value > 0;
    draw_surface(
        rect,
        &SurfaceStyle::new(if positive {
            Color::new(accent.r * 0.34, accent.g * 0.34, accent.b * 0.34, 1.0)
        } else {
            Color::new(0.150, 0.045, 0.040, 1.0)
        })
        .with_border(1.0, Color::new(accent.r, accent.g, accent.b, 0.42))
        .with_left_accent(3.0, accent),
    );
    draw_text_ex(
        &format!("{} {:+}", label, value),
        rect.x + 8.0,
        rect.y + 13.0,
        TextStyle::new(12.0, theme::TEXT_BRIGHT).params(),
    );
}

fn draw_unlock_section(rect: Rect, unlocks: &[String]) {
    uiw::draw_inner_panel(rect, theme::PANEL_DEEP, theme::BORDER_FAINT);
    draw_text_ex(
        "Progress",
        rect.x + 12.0,
        rect.y + 18.0,
        TextStyle::new(13.0, theme::TEXT_MUTED).params(),
    );

    if unlocks.is_empty() {
        draw_text_ex(
            "No new unlocks. The story log records the consequence.",
            rect.x + 12.0,
            rect.y + 45.0,
            TextStyle::new(13.0, theme::TEXT).params(),
        );
        return;
    }

    let mut y = rect.y + 35.0;
    for unlock in unlocks.iter().take(2) {
        draw_circle(rect.x + 18.0, y - 4.0, 3.0, theme::GOLD);
        uiw::draw_text_ellipsis(
            unlock,
            rect.x + 28.0,
            y,
            rect.w - 40.0,
            13.0,
            theme::TEXT_BRIGHT,
        );
        y += 19.0;
    }
}
