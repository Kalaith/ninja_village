//! Reusable immediate-mode widgets for the Bloodline Exile main screen.

use crate::data::ResourceBundle;
use crate::state::MissionStatus;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::RectExt;

use super::theme;

pub fn draw_backdrop(width: f32, height: f32) {
    draw_rectangle(0.0, 0.0, width, height, theme::BACKDROP);
    for index in 0..28 {
        let y = index as f32 * 29.0;
        draw_line(
            0.0,
            y,
            width,
            y + 18.0,
            1.0,
            Color::new(0.120, 0.070, 0.045, 0.08),
        );
    }
    draw_rectangle_lines(
        6.0,
        6.0,
        width - 12.0,
        height - 12.0,
        1.0,
        theme::BORDER_FAINT,
    );
}

pub fn draw_panel_chrome(rect: Rect, title: &str, marker: &str) {
    draw_rectangle(rect.x + 3.0, rect.y + 4.0, rect.w, rect.h, theme::SHADOW);
    draw_surface_with_title(
        rect,
        Some(title),
        &SurfaceStyle::new(theme::PANEL)
            .with_border(1.0, theme::BORDER)
            .with_header(38.0, theme::PANEL_HEADER)
            .with_header_divider(1.0, theme::BORDER_FAINT)
            .with_top_highlight(1.0, theme::RED_BORDER),
        TextStyle::new(18.0, theme::TEXT_BRIGHT),
    );
    draw_text_ex(
        marker,
        rect.x + 16.0,
        rect.y + 25.0,
        TextStyle::new(17.0, theme::BRASS).params(),
    );
    draw_corner_marks(rect, theme::BORDER_FAINT);
}

pub fn draw_inner_panel(rect: Rect, fill: Color, border: Color) {
    draw_surface(rect, &SurfaceStyle::new(fill).with_border(1.0, border));
}

pub fn draw_corner_marks(rect: Rect, color: Color) {
    let size = 10.0;
    for (x, y, sx, sy) in [
        (rect.x, rect.y, 1.0, 1.0),
        (rect.right(), rect.y, -1.0, 1.0),
        (rect.x, rect.bottom(), 1.0, -1.0),
        (rect.right(), rect.bottom(), -1.0, -1.0),
    ] {
        draw_line(x, y, x + size * sx, y, 1.0, color);
        draw_line(x, y, x, y + size * sy, 1.0, color);
    }
}

pub fn draw_status_capsule(rect: Rect, label: &str, value: &str, accent: Color) {
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.040, 0.038, 0.036, 0.98))
            .with_border(1.0, Color::new(accent.r, accent.g, accent.b, 0.42))
            .with_left_accent(3.0, accent),
    );
    draw_text_ex(
        label,
        rect.x + 11.0,
        rect.y + 13.0,
        TextStyle::new(11.0, theme::TEXT_MUTED).params(),
    );
    draw_text_ex(
        value,
        rect.x + 11.0,
        rect.y + 34.0,
        TextStyle::new(18.0, theme::TEXT_BRIGHT).params(),
    );
}

pub fn draw_badge_chip(rect: Rect, text: &str, fill: Color, text_color: Color) {
    draw_surface(
        rect,
        &SurfaceStyle::new(fill).with_border(1.0, Color::new(0.850, 0.710, 0.430, 0.22)),
    );
    draw_text_centered_in_box_ex(
        text,
        rect.x + 4.0,
        rect.y,
        rect.w - 8.0,
        rect.h,
        TextStyle::new(12.0, text_color),
    );
}

pub fn draw_text_ellipsis(
    text: &str,
    x: f32,
    y: f32,
    max_width: f32,
    font_size: f32,
    color: Color,
) {
    let fitted = ellipsize_text(text, max_width, font_size);
    draw_text_ex(&fitted, x, y, TextStyle::new(font_size, color).params());
}

pub fn draw_labeled_meter(rect: Rect, label: &str, value: i32, accent: Color) {
    draw_text_ex(
        label,
        rect.x,
        rect.y + 12.0,
        TextStyle::new(12.0, theme::TEXT_MUTED).params(),
    );
    draw_text_right(
        &format!("{}%", value),
        rect.right(),
        rect.y + 12.0,
        TextStyle::new(12.0, theme::TEXT_BRIGHT),
    );

    let track = Rect::new(rect.x, rect.y + 19.0, rect.w, 15.0);
    draw_surface(
        track,
        &SurfaceStyle::new(Color::new(0.025, 0.026, 0.025, 1.0))
            .with_border(1.0, Color::new(accent.r, accent.g, accent.b, 0.30)),
    );
    let fill_w = (track.w - 4.0) * (value as f32 / 100.0).clamp(0.0, 1.0);
    draw_rectangle(
        track.x + 2.0,
        track.y + 2.0,
        fill_w,
        track.h - 4.0,
        Color::new(accent.r, accent.g, accent.b, 0.82),
    );
    draw_line(
        track.x + 2.0,
        track.y + 3.0,
        track.x + 2.0 + fill_w,
        track.y + 3.0,
        1.0,
        Color::new(1.0, 0.92, 0.70, 0.22),
    );
}

pub fn draw_hover_tooltip(anchor: Vec2, text: &str, logical_width: f32, logical_height: f32) {
    let font_size = 13.0;
    let padding = 10.0;
    let max_width = 280.0;
    let lines = wrap_tooltip_text(text, max_width - padding * 2.0, font_size);
    let content_width = lines
        .iter()
        .map(|line| measure_text(line, None, font_size as u16, 1.0).width)
        .fold(0.0, f32::max);
    let content_height =
        lines.len() as f32 * font_size + lines.len().saturating_sub(1) as f32 * 4.0;
    let width = (content_width + padding * 2.0).min(max_width);
    let height = content_height + padding * 2.0;

    let mut rect = Rect::new(anchor.x + 20.0, anchor.y + 20.0, width, height);
    if rect.right() > logical_width - 8.0 {
        rect.x = (anchor.x - rect.w - 20.0).max(8.0);
    }
    if rect.bottom() > logical_height - 8.0 {
        rect.y = (anchor.y - rect.h - 20.0).max(8.0);
    }

    draw_rectangle(rect.x + 4.0, rect.y + 4.0, rect.w, rect.h, theme::SHADOW);
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.028, 0.026, 0.024, 0.98))
            .with_border(1.0, theme::GOLD)
            .with_left_accent(3.0, theme::CRIMSON),
    );

    let mut y = rect.y + padding + font_size;
    for line in lines {
        draw_text_ex(
            &line,
            rect.x + padding + 2.0,
            y,
            TextStyle::new(font_size, theme::TEXT_BRIGHT).params(),
        );
        y += font_size + 4.0;
    }
}

pub fn ui_button(rect: Rect, text: &str, enabled: bool, tone: ButtonTone, mouse: Vec2) -> bool {
    let style = ButtonStyle::from_tone(tone);
    let hovered = enabled && rect.contains_point(mouse);
    let pressed = hovered && is_mouse_button_down(MouseButton::Left);
    let activated = hovered && is_mouse_button_released(MouseButton::Left);
    let mut fill = if !enabled {
        style.disabled
    } else if pressed {
        style.pressed
    } else if hovered {
        style.hovered
    } else {
        style.normal
    };
    if matches!(tone, ButtonTone::Primary) && enabled {
        fill = if hovered {
            Color::new(0.560, 0.130, 0.105, 1.0)
        } else {
            Color::new(0.330, 0.070, 0.060, 1.0)
        };
    }
    draw_surface(
        rect,
        &SurfaceStyle::new(fill)
            .with_border(
                1.0,
                if enabled {
                    style.border
                } else {
                    theme::BORDER_FAINT
                },
            )
            .with_top_highlight(1.0, Color::new(1.0, 0.78, 0.48, 0.24)),
    );
    draw_text_centered_in_box_ex(
        text,
        rect.x + 6.0,
        rect.y + if pressed { 1.0 } else { 0.0 },
        rect.w - 12.0,
        rect.h,
        TextStyle::new(
            13.0,
            if enabled {
                style.text_color
            } else {
                theme::TEXT_MUTED
            },
        ),
    );
    activated
}

pub fn status_color(status: MissionStatus) -> Color {
    match status {
        MissionStatus::Locked => Color::new(0.255, 0.255, 0.260, 1.0),
        MissionStatus::Available => theme::GREEN,
        MissionStatus::Completed => theme::BLUE,
    }
}

pub fn status_fill(status: MissionStatus, is_selected: bool, is_hovered: bool) -> Color {
    if is_selected {
        return theme::ROW_SELECTED;
    }
    if is_hovered && status != MissionStatus::Locked {
        return theme::ROW_HOVERED;
    }
    match status {
        MissionStatus::Locked => theme::ROW_LOCKED,
        MissionStatus::Available => theme::ROW,
        MissionStatus::Completed => Color::new(0.050, 0.066, 0.078, 1.0),
    }
}

pub fn location_color(kind: &str) -> Color {
    match kind {
        "Camp" => theme::CRIMSON,
        "Settlement" => theme::GREEN,
        "Threat" => Color::new(0.740, 0.170, 0.140, 1.0),
        "Recruit Lead" => theme::PURPLE,
        "Upgrade Lead" => theme::BLUE,
        "Ritual Site" => theme::GOLD,
        "Approach" => Color::new(0.520, 0.650, 0.395, 1.0),
        _ => theme::TEXT_MUTED,
    }
}

pub fn facility_status(level: u32, unlocked: bool, max_level: u32) -> (&'static str, Color) {
    if !unlocked {
        ("Locked", theme::ROW_LOCKED)
    } else if level >= max_level {
        ("Max", theme::BLUE_DARK)
    } else if level > 0 {
        ("Operational", theme::GREEN_DARK)
    } else {
        ("Ready", Color::new(0.220, 0.165, 0.070, 1.0))
    }
}

pub fn format_cost(cost: ResourceBundle) -> String {
    let mut parts = Vec::new();
    push_cost(&mut parts, "food", cost.food);
    push_cost(&mut parts, "med", cost.medicine);
    push_cost(&mut parts, "coin", cost.coin);
    push_cost(&mut parts, "inf", cost.influence);
    push_cost(&mut parts, "insight", cost.bloodline_insight);
    push_cost(&mut parts, "aura", cost.territorial_aura);
    if parts.is_empty() {
        "free".to_owned()
    } else {
        parts.join(", ")
    }
}

pub fn format_resource_delta(delta: ResourceBundle) -> String {
    let mut parts = Vec::new();
    push_delta(&mut parts, "food", delta.food);
    push_delta(&mut parts, "med", delta.medicine);
    push_delta(&mut parts, "coin", delta.coin);
    push_delta(&mut parts, "inf", delta.influence);
    push_delta(&mut parts, "sec", delta.secrecy);
    push_delta(&mut parts, "stab", delta.stability);
    push_delta(&mut parts, "insight", delta.bloodline_insight);
    push_delta(&mut parts, "aura", delta.territorial_aura);
    if parts.is_empty() {
        "none".to_owned()
    } else {
        parts.join(", ")
    }
}

fn push_cost(parts: &mut Vec<String>, label: &str, value: i32) {
    if value > 0 {
        parts.push(format!("{} {}", value, label));
    }
}

fn push_delta(parts: &mut Vec<String>, label: &str, value: i32) {
    if value != 0 {
        parts.push(format!("{:+} {}", value, label));
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ChoiceTone {
    Protective,
    Stealth,
    Aggressive,
    Neutral,
}

fn wrap_tooltip_text(text: &str, max_width: f32, font_size: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_owned()
            } else {
                format!("{} {}", current, word)
            };
            if measure_text(&candidate, None, font_size as u16, 1.0).width <= max_width {
                current = candidate;
            } else {
                if !current.is_empty() {
                    lines.push(current);
                }
                current = word.to_owned();
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    if lines.is_empty() {
        lines.push(text.to_owned());
    }
    lines
}

fn ellipsize_text(text: &str, max_width: f32, font_size: f32) -> String {
    if measure_text(text, None, font_size as u16, 1.0).width <= max_width {
        return text.to_owned();
    }

    let mut fitted = String::new();
    for ch in text.chars() {
        let candidate = format!("{}{}...", fitted, ch);
        if measure_text(&candidate, None, font_size as u16, 1.0).width > max_width {
            break;
        }
        fitted.push(ch);
    }
    if fitted.is_empty() {
        "...".to_owned()
    } else {
        format!("{}...", fitted.trim_end())
    }
}
