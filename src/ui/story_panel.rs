//! Story log panel rendering.

use crate::state::StoryEntry;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;

use super::{components as uiw, theme, tutorial, UiContext};

const STORY_PANEL_RECT: Rect = Rect {
    x: 18.0,
    y: 474.0,
    w: 456.0,
    h: 176.0,
};

pub fn draw_story_panel(ctx: &UiContext<'_>) {
    uiw::draw_panel_chrome(STORY_PANEL_RECT, "Story Log", "LOG");
    let mut y = STORY_PANEL_RECT.y + 48.0;
    let log_limit = if let Some(step) = tutorial::tutorial_step(ctx.session.day) {
        let rect = Rect::new(
            STORY_PANEL_RECT.x + 22.0,
            y,
            STORY_PANEL_RECT.w - 44.0,
            52.0,
        );
        draw_tutorial_entry(rect, step.label, step.body);
        y += 60.0;
        1
    } else {
        2
    };

    for (index, entry) in ctx
        .session
        .story_log
        .iter()
        .rev()
        .take(log_limit)
        .enumerate()
    {
        let row_h = if index == 0 { 64.0 } else { 42.0 };
        let row = Rect::new(
            STORY_PANEL_RECT.x + 22.0,
            y,
            STORY_PANEL_RECT.w - 44.0,
            row_h,
        );
        draw_story_entry(entry, row, index == 0);
        y += row_h + 8.0;
    }
}

fn draw_tutorial_entry(rect: Rect, label: &str, body: &str) {
    uiw::draw_inner_panel(
        rect,
        Color::new(0.130, 0.095, 0.040, 0.92),
        Color::new(theme::GOLD.r, theme::GOLD.g, theme::GOLD.b, 0.72),
    );
    draw_rectangle(rect.x, rect.y, 4.0, rect.h, theme::GOLD);
    draw_text_ex(
        label,
        rect.x + 16.0,
        rect.y + 18.0,
        TextStyle::new(13.0, theme::GOLD).params(),
    );
    draw_text_block(
        body,
        rect.x + 16.0,
        rect.y + 21.0,
        rect.w - 28.0,
        25.0,
        12.0,
        1.0,
        theme::TEXT_BRIGHT,
    );
}

fn draw_story_entry(entry: &StoryEntry, rect: Rect, is_newest: bool) {
    let fill = if is_newest {
        Color::new(0.145, 0.055, 0.048, 0.90)
    } else {
        Color::new(0.040, 0.040, 0.038, 0.72)
    };
    uiw::draw_inner_panel(
        rect,
        fill,
        if is_newest {
            theme::RED_BORDER
        } else {
            theme::BORDER_FAINT
        },
    );
    draw_circle(
        rect.x + 13.0,
        rect.y + 14.0,
        4.0,
        if is_newest {
            theme::GOLD
        } else {
            theme::TEXT_FAINT
        },
    );
    uiw::draw_text_ellipsis(
        &format!("Day {} - {}", entry.day, entry.title),
        rect.x + 26.0,
        rect.y + 16.0,
        rect.w - 34.0,
        13.0,
        if is_newest { theme::GOLD } else { theme::TEXT },
    );
    if is_newest {
        draw_text_block(
            &entry.body,
            rect.x + 26.0,
            rect.y + 22.0,
            rect.w - 34.0,
            34.0,
            12.0,
            1.0,
            theme::TEXT,
        );
    } else {
        uiw::draw_text_ellipsis(
            &entry.body,
            rect.x + 26.0,
            rect.y + 34.0,
            rect.w - 34.0,
            12.0,
            theme::TEXT_MUTED,
        );
    }
}
