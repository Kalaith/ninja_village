//! Region map panel rendering and selection hit tests.

use crate::data::{GameData, LocationDef, MissionDef};
use crate::state::MissionStatus;
use macroquad::prelude::*;
use macroquad_toolkit::grid::{FogState, TilePos};
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::RectExt;

use super::{components as uiw, theme, UiAction, UiContext, UiScreen};

const REGION_SCREEN_RECT: Rect = Rect {
    x: 18.0,
    y: 104.0,
    w: 896.0,
    h: 546.0,
};
const REGION_GRID_RECT: Rect = Rect {
    x: 42.0,
    y: 156.0,
    w: 554.0,
    h: 356.0,
};
const MAP_ROUTES: [(&str, &str); 8] = [
    ("forest_trail", "bandit_road"),
    ("forest_trail", "hill_shrine"),
    ("bandit_road", "rice_town"),
    ("rice_town", "hill_shrine"),
    ("hill_shrine", "hidden_spring"),
    ("hill_shrine", "watchtower"),
    ("watchtower", "border_estate"),
    ("hill_shrine", "border_estate"),
];

#[derive(Debug, Clone, Copy)]
struct MapMetrics {
    origin: Vec2,
    tile_size: f32,
}

pub fn draw_region_screen(
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    tooltip: &mut Option<String>,
) {
    let card = Rect::new(
        REGION_GRID_RECT.x,
        REGION_GRID_RECT.bottom() + 12.0,
        REGION_GRID_RECT.w,
        108.0,
    );
    draw_region_panel_at(
        ctx,
        mouse,
        actions,
        tooltip,
        REGION_SCREEN_RECT,
        REGION_GRID_RECT,
        card,
    );
    draw_region_assignment_card(
        ctx,
        Rect::new(
            REGION_GRID_RECT.right() + 18.0,
            REGION_GRID_RECT.y,
            REGION_SCREEN_RECT.right() - REGION_GRID_RECT.right() - 42.0,
            REGION_SCREEN_RECT.bottom() - REGION_GRID_RECT.y - 22.0,
        ),
        actions,
        mouse,
    );
}

fn draw_region_panel_at(
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    tooltip: &mut Option<String>,
    panel_rect: Rect,
    grid_rect: Rect,
    card_rect: Rect,
) {
    uiw::draw_panel_chrome(panel_rect, "Moonfall Region", "MAP");
    let hovered_location = location_from_mouse_in(ctx, mouse, grid_rect);
    draw_region_grid(ctx, grid_rect, hovered_location);

    if is_mouse_button_released(MouseButton::Left) {
        if let Some(tile) = hovered_location.or_else(|| selected_tile_from_mouse(ctx, grid_rect)) {
            actions.push(UiAction::SelectTile(tile));
        }
    }

    draw_location_card(ctx, card_rect);

    if let Some(tile) = hovered_location {
        if let Some(location) = location_at_tile(ctx.data, tile) {
            let mission_hint = location_mission(ctx, &location.id).map_or_else(
                || "No local assignment yet".to_owned(),
                |(mission, status)| {
                    format!("Local assignment: {} ({})", mission.name, status.label())
                },
            );
            *tooltip = Some(format!(
                "{}\n{}\n{}",
                location.name, location.description, mission_hint
            ));
        }
    } else if grid_rect.contains_point(mouse) {
        *tooltip = Some("Select a region node or move the scout focus with arrow keys.".to_owned());
    }
}

fn draw_region_grid(ctx: &UiContext<'_>, rect: Rect, hovered_location: Option<TilePos>) {
    uiw::draw_inner_panel(rect, theme::PANEL_DEEP, theme::BORDER_FAINT);
    let metrics = map_metrics(ctx, rect);
    let grid = &ctx.session.world.fog;
    let selected = ctx.session.player.selected_tile;

    for (pos, fog) in grid.iter_with_pos() {
        let tile_rect = Rect::new(
            metrics.origin.x + pos.x as f32 * metrics.tile_size,
            metrics.origin.y + pos.y as f32 * metrics.tile_size,
            (metrics.tile_size - 1.0).max(6.0),
            (metrics.tile_size - 1.0).max(6.0),
        );
        if !rect.overlaps(&tile_rect) {
            continue;
        }

        let pattern = ((pos.x * 17 + pos.y * 31).abs() % 5) as f32 * 0.006;
        let base = match fog {
            FogState::Hidden => Color::new(0.028 + pattern, 0.031 + pattern, 0.031, 1.0),
            FogState::Revealed => Color::new(0.070 + pattern, 0.064 + pattern, 0.050, 1.0),
            FogState::Visible => Color::new(0.095 + pattern, 0.115 + pattern, 0.075, 1.0),
        };
        let fill = if ctx.session.world.reachable.contains(&pos) {
            Color::new(base.r + 0.035, base.g + 0.030, base.b + 0.014, 1.0)
        } else {
            base
        };
        draw_rectangle(tile_rect.x, tile_rect.y, tile_rect.w, tile_rect.h, fill);
        draw_rectangle_lines(
            tile_rect.x,
            tile_rect.y,
            tile_rect.w,
            tile_rect.h,
            1.0,
            Color::new(0.165, 0.140, 0.105, 0.20),
        );

        if pos == selected {
            draw_rectangle_lines(
                tile_rect.x - 1.0,
                tile_rect.y - 1.0,
                tile_rect.w + 2.0,
                tile_rect.h + 2.0,
                2.0,
                theme::GOLD,
            );
        }
    }

    draw_map_routes(ctx, metrics, rect);
    draw_map_legend(rect);
    for location in ordered_locations(ctx.data) {
        draw_location_node(ctx, location, metrics, rect, selected, hovered_location);
    }
}

fn draw_map_routes(ctx: &UiContext<'_>, metrics: MapMetrics, rect: Rect) {
    for (from_id, to_id) in MAP_ROUTES {
        let Some(from_location) = ctx.data.locations.get(from_id) else {
            continue;
        };
        let Some(to_location) = ctx.data.locations.get(to_id) else {
            continue;
        };
        let start = location_center(metrics, from_location);
        let end = location_center(metrics, to_location);
        if !rect.contains_point(start) || !rect.contains_point(end) {
            continue;
        }
        draw_line(
            start.x,
            start.y,
            end.x,
            end.y,
            2.0,
            Color::new(0.530, 0.390, 0.210, 0.70),
        );
        draw_line(
            start.x,
            start.y,
            end.x,
            end.y,
            1.0,
            Color::new(0.920, 0.680, 0.340, 0.42),
        );
        let mid = (start + end) * 0.5;
        draw_circle(mid.x, mid.y, 2.4, theme::BRASS);
    }
}

fn draw_location_node(
    ctx: &UiContext<'_>,
    location: &LocationDef,
    metrics: MapMetrics,
    rect: Rect,
    selected: TilePos,
    hovered_location: Option<TilePos>,
) {
    let pos = TilePos::new(location.x, location.y);
    let center = location_center(metrics, location);
    if !rect.contains_point(center) {
        return;
    }

    let is_selected = pos == selected;
    let is_hovered = hovered_location.is_some_and(|hovered| hovered == pos);
    let color = uiw::location_color(location.kind.as_str());
    let mission_status = location_mission(ctx, &location.id).map(|(_, status)| status);
    let ring_color = mission_status.map_or(theme::BORDER, uiw::status_color);
    let radius = if is_selected { 13.0 } else { 8.5 };
    draw_circle(
        center.x,
        center.y,
        radius + 5.0,
        Color::new(0.0, 0.0, 0.0, 0.48),
    );
    draw_circle(center.x, center.y, radius + 2.0, theme::PANEL_DEEP);
    draw_circle(center.x, center.y, radius, color);
    if mission_status == Some(MissionStatus::Available) {
        draw_circle_lines(center.x, center.y, radius + 9.0, 2.0, theme::GREEN);
    }
    draw_circle_lines(
        center.x,
        center.y,
        radius + if is_selected { 7.0 } else { 3.0 },
        if is_selected || is_hovered { 2.5 } else { 1.0 },
        if is_selected || is_hovered {
            theme::GOLD
        } else {
            ring_color
        },
    );
    draw_location_marker(center, location, mission_status);

    if !is_selected && !is_hovered && location.kind != "Camp" {
        return;
    }

    let label_rect = location_label_rect(location, metrics, rect, is_selected || is_hovered);
    draw_rectangle(
        label_rect.x,
        label_rect.y,
        label_rect.w,
        label_rect.h,
        Color::new(0.020, 0.019, 0.018, 0.82),
    );
    draw_rectangle_lines(
        label_rect.x,
        label_rect.y,
        label_rect.w,
        label_rect.h,
        1.0,
        if is_selected {
            theme::GOLD
        } else {
            theme::BORDER_FAINT
        },
    );
    uiw::draw_text_ellipsis(
        &short_location_name(location),
        label_rect.x + 7.0,
        label_rect.y + 14.0,
        label_rect.w - 14.0,
        if is_selected || is_hovered {
            13.0
        } else {
            11.0
        },
        if is_selected || is_hovered {
            theme::TEXT_BRIGHT
        } else {
            theme::TEXT
        },
    );
}

fn draw_map_legend(rect: Rect) {
    let legend = Rect::new(rect.x + 8.0, rect.y + 8.0, 198.0, 20.0);
    draw_rectangle(
        legend.x,
        legend.y,
        legend.w,
        legend.h,
        Color::new(0.018, 0.017, 0.016, 0.72),
    );
    let items = [
        ("A", "Available", theme::GREEN),
        ("L", "Locked", theme::TEXT_MUTED),
        ("!", "Threat", theme::CRIMSON),
        ("H", "Camp", theme::GOLD),
    ];
    let mut x = legend.x + 6.0;
    for (marker, label, color) in items {
        draw_circle(x + 5.0, legend.y + 10.0, 5.0, color);
        draw_text_centered_in_box_ex(
            marker,
            x,
            legend.y + 2.0,
            10.0,
            12.0,
            TextStyle::new(8.0, theme::PANEL_DEEP),
        );
        draw_text_ex(
            label,
            x + 13.0,
            legend.y + 13.0,
            TextStyle::new(9.5, theme::TEXT_MUTED).params(),
        );
        x += match label {
            "Available" => 58.0,
            "Locked" => 46.0,
            "Threat" => 46.0,
            _ => 42.0,
        };
    }
}

fn draw_location_marker(
    center: Vec2,
    location: &LocationDef,
    mission_status: Option<MissionStatus>,
) {
    let (label, fill, text_color) = if location.kind == "Camp" {
        ("H", theme::GOLD, theme::PANEL_DEEP)
    } else if location.kind == "Threat" {
        ("!", theme::CRIMSON, theme::TEXT_BRIGHT)
    } else {
        match mission_status {
            Some(MissionStatus::Available) => ("A", theme::GREEN, theme::PANEL_DEEP),
            Some(MissionStatus::Locked) => ("L", theme::TEXT_MUTED, theme::PANEL_DEEP),
            Some(MissionStatus::Completed) => ("C", theme::BLUE, theme::TEXT_BRIGHT),
            None => ("?", theme::BRASS_DIM, theme::TEXT_BRIGHT),
        }
    };
    let badge = Rect::new(center.x + 8.0, center.y - 18.0, 15.0, 15.0);
    draw_circle(badge.x + 7.5, badge.y + 7.5, 8.0, theme::PANEL_DEEP);
    draw_circle(badge.x + 7.5, badge.y + 7.5, 6.5, fill);
    draw_text_centered_in_box_ex(
        label,
        badge.x,
        badge.y + 1.0,
        badge.w,
        badge.h,
        TextStyle::new(9.5, text_color),
    );
}

fn draw_location_card(ctx: &UiContext<'_>, rect: Rect) {
    uiw::draw_inner_panel(
        rect,
        Color::new(0.035, 0.033, 0.031, 0.98),
        theme::BORDER_FAINT,
    );
    let location = location_at_tile(ctx.data, ctx.session.player.selected_tile);
    match location {
        Some(selected_location) => {
            draw_rectangle(
                rect.x,
                rect.y,
                4.0,
                rect.h,
                uiw::location_color(selected_location.kind.as_str()),
            );
            draw_text_ex(
                &selected_location.name,
                rect.x + 14.0,
                rect.y + 20.0,
                TextStyle::new(16.0, theme::TEXT_BRIGHT).params(),
            );
            uiw::draw_badge_chip(
                Rect::new(rect.right() - 112.0, rect.y + 9.0, 96.0, 22.0),
                &selected_location.kind,
                Color::new(0.120, 0.090, 0.050, 1.0),
                theme::TEXT,
            );
            let mission_line = location_mission(ctx, &selected_location.id).map_or_else(
                || "Local Assignment: None active here".to_owned(),
                |(mission, status)| {
                    format!("Local Assignment: {} - {}", mission.name, status.label())
                },
            );
            let mission_color = location_mission(ctx, &selected_location.id)
                .map_or(theme::TEXT_MUTED, |(_, status)| uiw::status_color(status));
            uiw::draw_text_ellipsis(
                &mission_line,
                rect.x + 14.0,
                rect.y + 40.0,
                rect.w - 28.0,
                12.5,
                mission_color,
            );
            uiw::draw_text_ellipsis(
                &selected_location.description,
                rect.x + 14.0,
                rect.y + 56.0,
                rect.w - 28.0,
                12.0,
                theme::TEXT_MUTED,
            );
        }
        None => {
            draw_text_block(
                "Scout focus is between known sites. Select a marked node to inspect local risks and opportunities.",
                rect.x + 14.0,
                rect.y + 14.0,
                rect.w - 28.0,
                rect.h - 14.0,
                13.0,
                2.0,
                theme::TEXT_MUTED,
            );
        }
    }
}

fn draw_region_assignment_card(
    ctx: &UiContext<'_>,
    rect: Rect,
    actions: &mut Vec<UiAction>,
    mouse: Vec2,
) {
    uiw::draw_inner_panel(rect, Color::new(0.050, 0.045, 0.040, 0.98), theme::BORDER);
    let location = location_at_tile(ctx.data, ctx.session.player.selected_tile);
    let Some(location) = location else {
        draw_text_block(
            "Select a named place on the region map to inspect local quests, threats, and travel reasons.",
            rect.x + 18.0,
            rect.y + 22.0,
            rect.w - 36.0,
            rect.h - 44.0,
            14.0,
            3.0,
            theme::TEXT_MUTED,
        );
        return;
    };

    draw_text_ex(
        "Local Focus",
        rect.x + 18.0,
        rect.y + 26.0,
        TextStyle::new(13.0, theme::TEXT_MUTED).params(),
    );
    draw_text_ex(
        &location.name,
        rect.x + 18.0,
        rect.y + 54.0,
        TextStyle::new(22.0, theme::TEXT_BRIGHT).params(),
    );
    uiw::draw_badge_chip(
        Rect::new(rect.x + 18.0, rect.y + 70.0, 118.0, 22.0),
        &location.kind,
        Color::new(0.120, 0.090, 0.050, 1.0),
        theme::TEXT,
    );
    draw_text_block(
        &location.description,
        rect.x + 18.0,
        rect.y + 106.0,
        rect.w - 36.0,
        72.0,
        13.0,
        3.0,
        theme::TEXT,
    );

    let mission_rect = Rect::new(rect.x + 18.0, rect.y + 194.0, rect.w - 36.0, 152.0);
    uiw::draw_inner_panel(mission_rect, theme::PANEL_DEEP, theme::BORDER_FAINT);
    if let Some((mission, status)) = location_mission(ctx, &location.id) {
        draw_rectangle(
            mission_rect.x,
            mission_rect.y,
            4.0,
            mission_rect.h,
            uiw::status_color(status),
        );
        uiw::draw_text_ellipsis(
            &mission.name,
            mission_rect.x + 14.0,
            mission_rect.y + 24.0,
            mission_rect.w - 118.0,
            17.0,
            theme::GOLD,
        );
        uiw::draw_badge_chip(
            Rect::new(
                mission_rect.right() - 94.0,
                mission_rect.y + 10.0,
                76.0,
                20.0,
            ),
            status.label(),
            uiw::status_color(status),
            theme::TEXT_BRIGHT,
        );
        draw_text_block(
            &mission.description,
            mission_rect.x + 14.0,
            mission_rect.y + 40.0,
            mission_rect.w - 28.0,
            58.0,
            12.0,
            2.0,
            theme::TEXT,
        );
        uiw::draw_text_ellipsis(
            &format!("Roles: {}", mission.recommended_roles.join(", ")),
            mission_rect.x + 14.0,
            mission_rect.y + 111.0,
            mission_rect.w - 28.0,
            12.0,
            theme::TEXT_MUTED,
        );
        if uiw::ui_button(
            Rect::new(
                mission_rect.right() - 122.0,
                mission_rect.bottom() - 30.0,
                104.0,
                22.0,
            ),
            "Open Journal",
            true,
            ButtonTone::Secondary,
            mouse,
        ) {
            actions.push(UiAction::SetScreen(UiScreen::Journal));
        }
    } else {
        draw_text_block(
            "No assignment is currently anchored here. Check another location or advance the day.",
            mission_rect.x + 14.0,
            mission_rect.y + 20.0,
            mission_rect.w - 28.0,
            mission_rect.h - 32.0,
            13.0,
            3.0,
            theme::TEXT_MUTED,
        );
    }
}

fn selected_tile_from_mouse(ctx: &UiContext<'_>, grid_rect: Rect) -> Option<TilePos> {
    let mouse = ctx.ui.mouse_position();
    if !grid_rect.contains_point(mouse) {
        return None;
    }

    let metrics = map_metrics(ctx, grid_rect);
    let x = ((mouse.x - metrics.origin.x) / metrics.tile_size).floor() as i32;
    let y = ((mouse.y - metrics.origin.y) / metrics.tile_size).floor() as i32;
    let pos = TilePos::new(x, y);
    ctx.session.world.fog.is_valid(pos).then_some(pos)
}

fn map_metrics(ctx: &UiContext<'_>, rect: Rect) -> MapMetrics {
    let grid = &ctx.session.world.fog;
    let base_tile = (rect.w / grid.width as f32)
        .min(rect.h / grid.height as f32)
        .floor()
        .max(12.0);
    let tile_size = (base_tile * ctx.camera_zoom).clamp(12.0, 40.0);
    let grid_w = grid.width as f32 * tile_size;
    let grid_h = grid.height as f32 * tile_size;
    let origin = vec2(
        rect.x + (rect.w - grid_w) * 0.5 - ctx.camera_target.x * 0.08,
        rect.y + (rect.h - grid_h) * 0.5 - ctx.camera_target.y * 0.08,
    );
    MapMetrics { origin, tile_size }
}

fn location_center(metrics: MapMetrics, location: &LocationDef) -> Vec2 {
    vec2(
        metrics.origin.x + location.x as f32 * metrics.tile_size + metrics.tile_size * 0.5,
        metrics.origin.y + location.y as f32 * metrics.tile_size + metrics.tile_size * 0.5,
    )
}

fn location_from_mouse_in(ctx: &UiContext<'_>, mouse: Vec2, grid_rect: Rect) -> Option<TilePos> {
    if !grid_rect.contains_point(mouse) {
        return None;
    }

    let metrics = map_metrics(ctx, grid_rect);
    for location in ordered_locations(ctx.data) {
        let pos = TilePos::new(location.x, location.y);
        let center = location_center(metrics, location);
        let label_rect = location_label_rect(
            location,
            metrics,
            grid_rect,
            ctx.session.player.selected_tile == pos,
        );
        if center.distance(mouse) <= 18.0 || label_rect.contains_point(mouse) {
            return Some(pos);
        }
    }
    None
}

fn location_at_tile(data: &GameData, tile: TilePos) -> Option<&LocationDef> {
    data.locations
        .iter()
        .map(|(_, location)| location)
        .find(|location| location.x == tile.x && location.y == tile.y)
}

fn location_mission<'a>(
    ctx: &'a UiContext<'_>,
    location_id: &str,
) -> Option<(&'a MissionDef, MissionStatus)> {
    let missions: Vec<&MissionDef> = ctx
        .data
        .ordered_missions()
        .into_iter()
        .filter(|mission| mission.location_id == location_id)
        .collect();

    [
        MissionStatus::Available,
        MissionStatus::Locked,
        MissionStatus::Completed,
    ]
    .into_iter()
    .find_map(|wanted_status| {
        missions.iter().find_map(|mission| {
            let status = ctx
                .session
                .mission_state(&mission.id)
                .map_or(MissionStatus::Locked, |state| state.status);
            (status == wanted_status).then_some((*mission, status))
        })
    })
}

fn ordered_locations(data: &GameData) -> Vec<&LocationDef> {
    let mut locations: Vec<&LocationDef> = data
        .locations
        .iter()
        .map(|(_, location)| location)
        .collect();
    locations.sort_by_key(|location| location.id.as_str());
    locations
}

fn short_location_name(location: &LocationDef) -> String {
    location
        .name
        .replace("Abandoned ", "")
        .replace("Moonfall ", "")
        .replace("Border Clan ", "Border ")
        .replace("Old ", "")
}

fn location_label_rect(
    location: &LocationDef,
    metrics: MapMetrics,
    rect: Rect,
    prominent: bool,
) -> Rect {
    let center = location_center(metrics, location);
    let label = short_location_name(location);
    let font_size = if prominent { 13.0 } else { 11.0 };
    let measured = measure_text(&label, None, font_size as u16, 1.0).width;
    let label_w = (measured + 14.0).min(if prominent { 156.0 } else { 104.0 });
    let label_x = if prominent {
        (center.x - label_w * 0.5).clamp(rect.x + 6.0, rect.right() - label_w - 6.0)
    } else {
        (center.x + 10.0).min(rect.right() - label_w - 8.0)
    };
    let label_y = if prominent {
        (center.y + 16.0).min(rect.bottom() - 22.0)
    } else {
        center.y - 9.0
    };
    Rect::new(label_x, label_y, label_w, 19.0)
}
