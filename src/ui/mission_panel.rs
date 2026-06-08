//! Assignment list and mission detail panel rendering.

use crate::data::{ApproachDef, MissionDef};
use crate::state::MissionStatus;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::RectExt;

use super::{components as uiw, theme, tutorial, UiAction, UiContext};

const JOURNAL_RECT: Rect = Rect {
    x: 18.0,
    y: 104.0,
    w: 896.0,
    h: 546.0,
};

pub fn draw_journal_screen(
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    tooltip: &mut Option<String>,
) {
    uiw::draw_panel_chrome(JOURNAL_RECT, "Quest Journal", "JRN");
    let objective_rect = Rect::new(
        JOURNAL_RECT.x + theme::PANEL_PAD,
        JOURNAL_RECT.y + 44.0,
        JOURNAL_RECT.w - theme::PANEL_PAD * 2.0,
        30.0,
    );
    draw_current_objective(ctx, objective_rect);

    let list_rect = Rect::new(
        JOURNAL_RECT.x + theme::PANEL_PAD,
        objective_rect.bottom() + 12.0,
        326.0,
        282.0,
    );
    draw_mission_list(ctx, list_rect, mouse, actions);

    let story_rect = Rect::new(
        list_rect.x,
        list_rect.bottom() + 14.0,
        list_rect.w,
        JOURNAL_RECT.bottom() - list_rect.bottom() - 30.0,
    );
    draw_journal_story_log(ctx, story_rect);

    let detail_rect = Rect::new(
        list_rect.right() + 16.0,
        list_rect.y,
        JOURNAL_RECT.right() - list_rect.right() - 32.0,
        list_rect.h,
    );
    draw_selected_mission(ctx, detail_rect, mouse, actions, tooltip);
}

fn draw_journal_story_log(ctx: &UiContext<'_>, rect: Rect) {
    uiw::draw_inner_panel(rect, theme::PANEL_DEEP, theme::BORDER_FAINT);
    draw_text_ex(
        "Recent Journal",
        rect.x + 12.0,
        rect.y + 18.0,
        TextStyle::new(13.0, theme::TEXT_MUTED).params(),
    );
    let mut y = rect.y + 34.0;
    for entry in ctx.session.story_log.iter().rev().take(3) {
        uiw::draw_text_ellipsis(
            &format!("Day {} - {}", entry.day, entry.title),
            rect.x + 12.0,
            y,
            rect.w - 24.0,
            12.0,
            theme::GOLD,
        );
        y += 15.0;
        uiw::draw_text_ellipsis(
            &entry.body,
            rect.x + 12.0,
            y,
            rect.w - 24.0,
            11.0,
            theme::TEXT_MUTED,
        );
        y += 24.0;
        if y > rect.bottom() - 8.0 {
            break;
        }
    }
}

fn draw_mission_list(ctx: &UiContext<'_>, rect: Rect, mouse: Vec2, actions: &mut Vec<UiAction>) {
    uiw::draw_inner_panel(rect, theme::PANEL_DEEP, theme::BORDER_FAINT);
    let row_h = 14.0;
    let gap = 1.2;
    for (index, mission) in ctx.data.ordered_missions().into_iter().enumerate() {
        let Some(state) = ctx.session.mission_state(&mission.id) else {
            continue;
        };
        let row = Rect::new(
            rect.x + 6.0,
            rect.y + 6.0 + index as f32 * (row_h + gap),
            rect.w - 12.0,
            row_h,
        );
        if row.bottom() > rect.bottom() - 4.0 {
            continue;
        }

        let is_selected = ctx
            .session
            .player
            .selected_mission
            .as_deref()
            .is_some_and(|selected_id| selected_id == mission.id);
        let is_hovered = row.contains_point(mouse);
        draw_surface(
            row,
            &SurfaceStyle::new(uiw::status_fill(state.status, is_selected, is_hovered))
                .with_border(1.0, uiw::status_color(state.status))
                .with_left_accent(4.0, uiw::status_color(state.status)),
        );
        draw_text_ex(
            &mission.name,
            row.x + 11.0,
            row.y + 11.0,
            TextStyle::new(
                10.5,
                if state.status == MissionStatus::Locked {
                    theme::TEXT_MUTED
                } else {
                    theme::TEXT
                },
            )
            .params(),
        );
        uiw::draw_badge_chip(
            Rect::new(row.right() - 72.0, row.y + 1.0, 62.0, 12.0),
            state.status.label(),
            Color::new(0.030, 0.030, 0.028, 0.90),
            if state.status == MissionStatus::Locked {
                theme::TEXT_MUTED
            } else {
                theme::TEXT_BRIGHT
            },
        );
        if is_hovered && is_mouse_button_released(MouseButton::Left) {
            actions.push(UiAction::SelectMission(mission.id.clone()));
        }
    }
}

fn draw_selected_mission(
    ctx: &UiContext<'_>,
    rect: Rect,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    tooltip: &mut Option<String>,
) {
    uiw::draw_inner_panel(rect, Color::new(0.060, 0.045, 0.042, 0.98), theme::BORDER);
    let Some(mission) = selected_mission(ctx) else {
        draw_text_centered_in_box(
            "No available assignment",
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            18.0,
            theme::TEXT_MUTED,
        );
        return;
    };

    let status = ctx
        .session
        .mission_state(&mission.id)
        .map_or(MissionStatus::Locked, |state| state.status);
    let header = Rect::new(rect.x + 10.0, rect.y + 8.0, rect.w - 20.0, 30.0);
    draw_surface(
        header,
        &SurfaceStyle::new(Color::new(0.045, 0.034, 0.032, 1.0))
            .with_border(1.0, theme::BORDER_FAINT)
            .with_left_accent(4.0, uiw::status_color(status)),
    );
    uiw::draw_text_ellipsis(
        &mission.name,
        header.x + 12.0,
        header.y + 20.0,
        header.w - 112.0,
        16.0,
        theme::GOLD,
    );
    uiw::draw_badge_chip(
        Rect::new(header.right() - 92.0, header.y + 5.0, 80.0, 20.0),
        status.label(),
        uiw::status_color(status),
        theme::TEXT_BRIGHT,
    );

    let button_count = mission.approaches.len().max(1) as f32;
    let button_gap = 5.0;
    let min_button_h = 40.0;
    let buttons_h = button_count * min_button_h + (button_count - 1.0).max(0.0) * button_gap;
    let first_button_y = rect.bottom() - 12.0 - buttons_h;
    let roles_rect = Rect::new(rect.x + 16.0, first_button_y - 43.0, rect.w - 32.0, 34.0);
    let desc_y = header.bottom() + 13.0;
    let desc_h = (roles_rect.y - desc_y - 10.0).max(36.0);
    draw_text_block(
        &mission.description,
        rect.x + 16.0,
        desc_y,
        rect.w - 32.0,
        desc_h,
        13.0,
        2.0,
        theme::TEXT,
    );

    draw_role_labels(ctx, mission, roles_rect);

    if let Err(reason) = ctx.session.can_run_mission(ctx.data, mission) {
        draw_text_block(
            &reason,
            rect.x + 16.0,
            (desc_y + desc_h + 15.0).min(roles_rect.y - 8.0),
            rect.w - 32.0,
            20.0,
            12.0,
            1.0,
            Color::new(0.930, 0.420, 0.340, 1.0),
        );
    }

    let enabled = ctx.session.can_run_mission(ctx.data, mission).is_ok();
    let mut y = first_button_y;
    for approach in &mission.approaches {
        let button_rect = Rect::new(rect.x + 16.0, y, rect.w - 32.0, min_button_h);
        if draw_approach_card(ctx, button_rect, mission, approach, enabled, mouse) {
            actions.push(UiAction::RunMission {
                mission_id: mission.id.clone(),
                approach_id: approach.id.clone(),
            });
        }
        if button_rect.contains_point(mouse) {
            *tooltip = Some(approach_tooltip(ctx, mission, approach));
        }
        y += min_button_h + button_gap;
    }
}

fn draw_approach_card(
    ctx: &UiContext<'_>,
    rect: Rect,
    mission: &MissionDef,
    approach: &ApproachDef,
    enabled: bool,
    mouse: Vec2,
) -> bool {
    let hovered = enabled && rect.contains_point(mouse);
    let pressed = hovered && is_mouse_button_down(MouseButton::Left);
    let activated = hovered && is_mouse_button_released(MouseButton::Left);
    let tone = approach_tone(approach);
    let (fill, border) = approach_card_colors(tone, enabled, hovered, pressed);
    let breakdown = ctx
        .session
        .mission_score_breakdown(ctx.data, mission, approach);
    draw_surface(
        rect,
        &SurfaceStyle::new(fill)
            .with_border(1.0, border)
            .with_left_accent(4.0, border)
            .with_top_highlight(1.0, Color::new(1.0, 0.88, 0.60, 0.13)),
    );

    uiw::draw_text_ellipsis(
        &approach.name,
        rect.x + 12.0,
        rect.y + 13.0,
        rect.w - 132.0,
        12.5,
        if enabled {
            theme::TEXT_BRIGHT
        } else {
            theme::TEXT_MUTED
        },
    );
    uiw::draw_badge_chip(
        Rect::new(rect.right() - 108.0, rect.y + 4.0, 94.0, 15.0),
        &posture_label(&approach.posture),
        Color::new(0.028, 0.026, 0.024, 0.92),
        if enabled {
            theme::GOLD
        } else {
            theme::TEXT_MUTED
        },
    );

    uiw::draw_text_ellipsis(
        &format!(
            "Risk: {} | Score {} vs {} | Team +{}",
            risk_label(mission.difficulty - breakdown.total),
            breakdown.total,
            mission.difficulty,
            breakdown.role_bonus + breakdown.bond_bonus
        ),
        rect.x + 12.0,
        rect.y + 26.0,
        rect.w - 24.0,
        10.5,
        theme::TEXT_MUTED,
    );
    uiw::draw_text_ellipsis(
        &format!("Likely: {}", approach_effects(approach)),
        rect.x + 12.0,
        rect.y + 38.0,
        rect.w - 24.0,
        10.5,
        if enabled {
            theme::TEXT
        } else {
            theme::TEXT_MUTED
        },
    );
    activated
}

fn draw_current_objective(ctx: &UiContext<'_>, rect: Rect) {
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.050, 0.041, 0.033, 1.0))
            .with_border(1.0, theme::BORDER_FAINT)
            .with_left_accent(4.0, theme::GOLD),
    );
    let (label, text, accent) = current_guidance(ctx);
    draw_text_ex(
        label,
        rect.x + 10.0,
        rect.y + 18.0,
        TextStyle::new(12.0, accent).params(),
    );
    uiw::draw_text_ellipsis(
        text,
        rect.x + 108.0,
        rect.y + 18.0,
        rect.w - 118.0,
        12.0,
        theme::TEXT_BRIGHT,
    );
}

fn current_guidance(ctx: &UiContext<'_>) -> (&'static str, &'static str, Color) {
    if let Some(step) = tutorial::tutorial_step(ctx.session.day) {
        return (step.label, step.body, theme::GOLD);
    }

    (
        "Current Goal:",
        "Survive exile and secure the first camp",
        theme::TEXT_MUTED,
    )
}

fn draw_role_labels(ctx: &UiContext<'_>, mission: &MissionDef, rect: Rect) {
    draw_line(
        rect.x,
        rect.y - 5.0,
        rect.right(),
        rect.y - 5.0,
        1.0,
        theme::BORDER_FAINT,
    );
    draw_text_ex(
        "Roles",
        rect.x,
        rect.y + 14.0,
        TextStyle::new(12.0, theme::TEXT_MUTED).params(),
    );

    let contributors = ctx.session.mission_contributors(ctx.data, mission);
    let mut next_x = rect.x + 56.0;
    let mut row_y = rect.y + 14.0;
    for role in &mission.recommended_roles {
        let contributor = contributors
            .iter()
            .find(|contribution| contribution.role == *role);
        let label = contributor.map_or_else(
            || format!("{role}: missing"),
            |contribution| {
                format!(
                    "{}: {} +{}",
                    role,
                    contribution.name,
                    contribution.total_bonus()
                )
            },
        );
        let role_width = measure_text(&label, None, 11, 1.0).width;
        if next_x + role_width + 14.0 > rect.right() && row_y < rect.y + 28.0 {
            next_x = rect.x + 56.0;
            row_y += 15.0;
        }
        if next_x + role_width + 14.0 > rect.right() {
            uiw::draw_text_ellipsis(
                "...",
                next_x,
                row_y,
                rect.right() - next_x,
                12.0,
                theme::TEXT_MUTED,
            );
            break;
        }
        let covered = contributor.is_some();
        draw_rectangle(
            next_x,
            row_y - 10.0,
            2.0,
            11.0,
            if covered {
                role_color(role)
            } else {
                theme::TEXT_FAINT
            },
        );
        draw_text_ex(
            &label,
            next_x + 7.0,
            row_y,
            TextStyle::new(
                11.0,
                if covered {
                    theme::TEXT
                } else {
                    theme::TEXT_MUTED
                },
            )
            .params(),
        );
        next_x += role_width + 20.0;
    }
}

fn selected_mission<'a>(ctx: &'a UiContext<'_>) -> Option<&'a MissionDef> {
    ctx.session
        .player
        .selected_mission
        .as_deref()
        .and_then(|id| ctx.data.actions.get(id))
        .or_else(|| {
            ctx.data.ordered_missions().into_iter().find(|mission| {
                ctx.session
                    .mission_state(&mission.id)
                    .is_some_and(|state| state.status == MissionStatus::Available)
            })
        })
}

fn approach_tone(approach: &ApproachDef) -> uiw::ChoiceTone {
    match approach.posture.as_str() {
        "stealth" | "spy" | "ambush" => uiw::ChoiceTone::Stealth,
        "intimidation" | "duel" | "intervention" => uiw::ChoiceTone::Aggressive,
        "diplomacy" | "rescue" | "defense" | "support" | "training" => uiw::ChoiceTone::Protective,
        _ => uiw::ChoiceTone::Neutral,
    }
}

fn approach_card_colors(
    tone: uiw::ChoiceTone,
    enabled: bool,
    hovered: bool,
    pressed: bool,
) -> (Color, Color) {
    if !enabled {
        return (Color::new(0.060, 0.058, 0.055, 1.0), theme::BORDER_FAINT);
    }
    match tone {
        uiw::ChoiceTone::Protective => (
            if pressed {
                Color::new(0.075, 0.135, 0.075, 1.0)
            } else if hovered {
                Color::new(0.145, 0.250, 0.125, 1.0)
            } else {
                Color::new(0.095, 0.165, 0.090, 1.0)
            },
            theme::GREEN,
        ),
        uiw::ChoiceTone::Stealth => (
            if pressed {
                Color::new(0.045, 0.072, 0.115, 1.0)
            } else if hovered {
                Color::new(0.095, 0.135, 0.200, 1.0)
            } else {
                Color::new(0.065, 0.094, 0.142, 1.0)
            },
            theme::BLUE,
        ),
        uiw::ChoiceTone::Aggressive => (
            if pressed {
                Color::new(0.175, 0.035, 0.032, 1.0)
            } else if hovered {
                Color::new(0.355, 0.078, 0.064, 1.0)
            } else {
                Color::new(0.235, 0.052, 0.046, 1.0)
            },
            theme::CRIMSON,
        ),
        uiw::ChoiceTone::Neutral => (
            if pressed {
                Color::new(0.085, 0.065, 0.040, 1.0)
            } else if hovered {
                Color::new(0.170, 0.130, 0.080, 1.0)
            } else {
                Color::new(0.115, 0.088, 0.055, 1.0)
            },
            theme::BRASS,
        ),
    }
}

fn posture_label(posture: &str) -> String {
    posture
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn risk_label(score_target: i32) -> &'static str {
    match score_target {
        i32::MIN..=5 => "Low",
        6..=8 => "Moderate",
        9..=11 => "High",
        _ => "Severe",
    }
}

fn approach_effects(approach: &ApproachDef) -> String {
    let delta = approach.resource_delta;
    let mut parts = Vec::new();
    push_delta(&mut parts, "food", delta.food);
    push_delta(&mut parts, "med", delta.medicine);
    push_delta(&mut parts, "coin", delta.coin);
    push_delta(&mut parts, "inf", delta.influence);
    push_delta(&mut parts, "sec", delta.secrecy);
    push_delta(&mut parts, "stab", delta.stability);
    push_delta(&mut parts, "insight", delta.bloodline_insight);
    push_delta(&mut parts, "aura", delta.territorial_aura);
    if let Some(doctrine) = &approach.doctrine {
        parts.push(format!("doctrine {}", doctrine));
    }
    if let Some(law) = &approach.law {
        parts.push(format!("law {}", law));
    }
    if approach.relationship_delta.trust != 0
        || approach.relationship_delta.respect != 0
        || approach.relationship_delta.security != 0
        || approach.relationship_delta.ideology != 0
        || approach.relationship_delta.desire != 0
    {
        parts.push("bonds".to_owned());
    }
    if parts.is_empty() {
        "story consequence".to_owned()
    } else {
        parts.join(", ")
    }
}

fn approach_tooltip(ctx: &UiContext<'_>, mission: &MissionDef, approach: &ApproachDef) -> String {
    let breakdown = ctx
        .session
        .mission_score_breakdown(ctx.data, mission, approach);
    let contributors = ctx.session.mission_contributors(ctx.data, mission);
    let people = if contributors.is_empty() {
        "People: no matching role coverage yet".to_owned()
    } else {
        format!(
            "People: {}",
            contributors
                .iter()
                .take(3)
                .map(|contribution| format!(
                    "{} covers {} (+{}, bond {})",
                    contribution.name,
                    contribution.role,
                    contribution.total_bonus(),
                    contribution.bond_average
                ))
                .collect::<Vec<_>>()
                .join("; ")
        )
    };

    format!(
        "{}\nLikely effects: {}\nScore: {} vs difficulty {} (approach {:+}, roles +{}, bonds +{}, facilities +{}, doctrine +{}, secrecy +{}, aura +{}, pressure -{})\n{}",
        approach.description,
        approach_effects(approach),
        breakdown.total,
        mission.difficulty,
        breakdown.approach_mod,
        breakdown.role_bonus,
        breakdown.bond_bonus,
        breakdown.facility_bonus,
        breakdown.doctrine_bonus,
        breakdown.secrecy_bonus,
        breakdown.aura_bonus,
        breakdown.pressure_penalty,
        people
    )
}

fn push_delta(parts: &mut Vec<String>, label: &str, value: i32) {
    if value != 0 {
        parts.push(format!("{:+} {}", value, label));
    }
}

fn role_color(role: &str) -> Color {
    match role {
        "Commander" => theme::CRIMSON_DARK,
        "Scout" | "Assassin" => theme::GREEN_DARK,
        "Scholar" | "Archivist" | "Ritualist" => Color::new(0.190, 0.100, 0.245, 1.0),
        "Barrier" | "Controller" => theme::BLUE_DARK,
        "Medic" => Color::new(0.100, 0.220, 0.175, 1.0),
        "Duelist" => Color::new(0.230, 0.110, 0.080, 1.0),
        _ => Color::new(0.110, 0.090, 0.062, 1.0),
    }
}
