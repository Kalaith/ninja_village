//! Village pressure and facility panel rendering.

use crate::data::{CharacterDef, FacilityDef};
use crate::state::{CharacterState, CharacterStatus, RelationshipState};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::RectExt;

use super::{components as uiw, theme, UiAction, UiContext};

const VILLAGE_PANEL_RECT: Rect = Rect {
    x: 930.0,
    y: 104.0,
    w: 332.0,
    h: 546.0,
};
const VILLAGE_MAP_RECT: Rect = Rect {
    x: 18.0,
    y: 104.0,
    w: 896.0,
    h: 546.0,
};
const ROSTER_RECT: Rect = Rect {
    x: 18.0,
    y: 104.0,
    w: 1244.0,
    h: 546.0,
};
const FACILITY_NODES: [(&str, f32, f32); 7] = [
    ("house_of_heirs", 0.50, 0.30),
    ("training_yard", 0.29, 0.46),
    ("infirmary", 0.68, 0.47),
    ("archive", 0.43, 0.62),
    ("defensive_wards", 0.20, 0.68),
    ("council_hall", 0.58, 0.68),
    ("spy_den", 0.78, 0.30),
];

pub fn draw_village_screen(
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    tooltip: &mut Option<String>,
) {
    draw_village_map_panel(ctx, VILLAGE_MAP_RECT, mouse, actions, tooltip);
    draw_camp_overview_panel(ctx, VILLAGE_PANEL_RECT, mouse, tooltip);
}

pub fn draw_roster_screen(ctx: &UiContext<'_>, mouse: Vec2, tooltip: &mut Option<String>) {
    uiw::draw_panel_chrome(ROSTER_RECT, "Inner Circle", "CHR");
    let known: Vec<_> = ctx
        .data
        .ordered_characters()
        .into_iter()
        .filter(|character| {
            ctx.session
                .character_state(&character.id)
                .is_some_and(|state| state.status != CharacterStatus::Locked)
        })
        .collect();

    draw_text_ex(
        &format!(
            "{} known characters / {} named capacity",
            known.len(),
            ctx.session.named_cap(ctx.data)
        ),
        ROSTER_RECT.x + 24.0,
        ROSTER_RECT.y + 64.0,
        TextStyle::new(14.0, theme::TEXT_MUTED).params(),
    );

    let card_w = 380.0;
    let card_h = 150.0;
    let gap_x = 22.0;
    let gap_y = 16.0;
    let mut x = ROSTER_RECT.x + 24.0;
    let mut y = ROSTER_RECT.y + 84.0;
    for character in known {
        let card = Rect::new(x, y, card_w, card_h);
        draw_character_card(ctx, card, character, mouse, tooltip);
        x += card_w + gap_x;
        if x + card_w > ROSTER_RECT.right() - 20.0 {
            x = ROSTER_RECT.x + 24.0;
            y += card_h + gap_y;
        }
    }

    let locked_count = ctx
        .session
        .characters
        .iter()
        .filter(|state| state.status == CharacterStatus::Locked)
        .count();
    draw_text_right(
        &format!(
            "{} unrevealed leads remain in the journal and region map",
            locked_count
        ),
        ROSTER_RECT.right() - 24.0,
        ROSTER_RECT.bottom() - 18.0,
        TextStyle::new(12.0, theme::TEXT_FAINT),
    );
}

fn draw_village_map_panel(
    ctx: &UiContext<'_>,
    rect: Rect,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    tooltip: &mut Option<String>,
) {
    uiw::draw_panel_chrome(rect, "Hidden Camp", "VIL");
    let map_rect = Rect::new(rect.x + 24.0, rect.y + 60.0, 566.0, rect.h - 86.0);
    uiw::draw_inner_panel(map_rect, theme::PANEL_DEEP, theme::BORDER_FAINT);

    for index in 0..18 {
        let y = map_rect.y + index as f32 * 24.0;
        draw_line(
            map_rect.x + 12.0,
            y,
            map_rect.right() - 12.0,
            y + 12.0,
            1.0,
            Color::new(0.125, 0.095, 0.055, 0.10),
        );
    }
    let shrine = Rect::new(map_rect.x + 220.0, map_rect.y + 54.0, 126.0, 78.0);
    draw_surface(
        shrine,
        &SurfaceStyle::new(Color::new(0.092, 0.060, 0.050, 1.0))
            .with_border(1.0, theme::RED_BORDER)
            .with_top_highlight(1.0, theme::BRASS_DIM),
    );
    draw_text_centered_in_box_ex(
        "Hill Shrine",
        shrine.x,
        shrine.y + 22.0,
        shrine.w,
        24.0,
        TextStyle::new(14.0, theme::TEXT_BRIGHT),
    );
    draw_line(
        shrine.x + shrine.w * 0.5,
        shrine.bottom(),
        map_rect.x + 154.0,
        map_rect.bottom() - 68.0,
        4.0,
        Color::new(0.420, 0.320, 0.170, 0.55),
    );
    draw_line(
        shrine.x + shrine.w * 0.5,
        shrine.bottom(),
        map_rect.right() - 140.0,
        map_rect.bottom() - 82.0,
        4.0,
        Color::new(0.420, 0.320, 0.170, 0.55),
    );

    let mut highlighted = None;
    for (facility_id, nx, ny) in FACILITY_NODES {
        let Some(facility) = ctx.data.facilities.get(facility_id) else {
            continue;
        };
        let node = Rect::new(
            map_rect.x + nx * map_rect.w - 56.0,
            map_rect.y + ny * map_rect.h - 24.0,
            112.0,
            48.0,
        );
        if draw_facility_site(ctx, node, facility, mouse, actions, tooltip) {
            highlighted = Some(facility);
        }
    }

    let detail = highlighted
        .or_else(|| first_buildable_facility(ctx))
        .or_else(|| first_unlocked_facility(ctx))
        .or_else(|| ctx.data.ordered_facilities().into_iter().next());
    if let Some(facility) = detail {
        draw_facility_focus_card(
            ctx,
            Rect::new(
                map_rect.right() + 18.0,
                map_rect.y,
                rect.right() - map_rect.right() - 42.0,
                map_rect.h,
            ),
            facility,
            mouse,
            actions,
        );
    }
}

fn draw_camp_overview_panel(
    ctx: &UiContext<'_>,
    rect: Rect,
    mouse: Vec2,
    tooltip: &mut Option<String>,
) {
    uiw::draw_panel_chrome(rect, "Camp", "HUB");
    let content_x = rect.x + theme::PANEL_PAD;
    let content_w = rect.w - theme::PANEL_PAD * 2.0;
    let mut y = rect.y + 50.0;

    uiw::draw_labeled_meter(
        Rect::new(content_x, y, content_w, 32.0),
        "STABILITY",
        ctx.session.resources.stability,
        theme::GREEN,
    );
    y += 42.0;
    uiw::draw_labeled_meter(
        Rect::new(content_x, y, content_w, 32.0),
        "SECRECY",
        ctx.session.resources.secrecy,
        theme::BLUE,
    );
    y += 48.0;

    let status = Rect::new(content_x, y, content_w, 78.0);
    uiw::draw_inner_panel(status, theme::ROW, theme::BORDER_FAINT);
    draw_text_ex(
        "Current Camp Focus",
        status.x + 12.0,
        status.y + 18.0,
        TextStyle::new(13.0, theme::TEXT_MUTED).params(),
    );
    draw_text_ex(
        &ctx.session.village.stage,
        status.x + 12.0,
        status.y + 42.0,
        TextStyle::new(18.0, theme::TEXT_BRIGHT).params(),
    );
    draw_text_ex(
        &format!(
            "Pop {} / {} | sites {} | quests {}",
            ctx.session.village.population,
            ctx.session.population_cap(ctx.data),
            ctx.session.built_facility_count(),
            ctx.session.completed_mission_count()
        ),
        status.x + 12.0,
        status.y + 64.0,
        TextStyle::new(12.0, theme::TEXT_MUTED).params(),
    );
    y += 92.0;

    let members = Rect::new(content_x, y, content_w, 146.0);
    draw_members_section(ctx, members, mouse, tooltip);
    y += 160.0;

    let note = Rect::new(content_x, y, content_w, rect.bottom() - y - 16.0);
    uiw::draw_inner_panel(note, theme::PANEL_DEEP, theme::BORDER_FAINT);
    draw_text_block(
        "Use Village for facilities and people, Region for travel, Journal for quests, and Roster for character detail.",
        note.x + 12.0,
        note.y + 14.0,
        note.w - 24.0,
        note.h - 20.0,
        13.0,
        3.0,
        theme::TEXT_MUTED,
    );
}

fn draw_facility_site(
    ctx: &UiContext<'_>,
    rect: Rect,
    facility: &FacilityDef,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    tooltip: &mut Option<String>,
) -> bool {
    let Some(state) = ctx.session.facility_state(&facility.id) else {
        return false;
    };
    let hovered = rect.contains_point(mouse);
    let buildable = ctx.session.can_build_facility(facility);
    let (status, status_fill) =
        uiw::facility_status(state.level, state.unlocked, facility.max_level);
    let fill = if buildable {
        Color::new(0.132, 0.104, 0.056, 1.0)
    } else if state.level > 0 {
        Color::new(0.074, 0.090, 0.064, 1.0)
    } else if state.unlocked {
        theme::ROW
    } else {
        Color::new(0.035, 0.034, 0.033, 0.86)
    };
    draw_surface(
        rect,
        &SurfaceStyle::new(if hovered { theme::ROW_HOVERED } else { fill })
            .with_border(
                1.0,
                if hovered {
                    theme::GOLD
                } else {
                    theme::BORDER_FAINT
                },
            )
            .with_left_accent(4.0, status_fill),
    );
    draw_circle(rect.x + 16.0, rect.y + 18.0, 9.0, status_fill);
    draw_text_centered_in_box_ex(
        if state.level > 0 {
            "B"
        } else if state.unlocked {
            "+"
        } else {
            "L"
        },
        rect.x + 7.0,
        rect.y + 10.0,
        18.0,
        18.0,
        TextStyle::new(10.0, theme::TEXT_BRIGHT),
    );
    uiw::draw_text_ellipsis(
        &facility.name,
        rect.x + 30.0,
        rect.y + 18.0,
        rect.w - 38.0,
        11.5,
        if state.unlocked {
            theme::TEXT_BRIGHT
        } else {
            theme::TEXT_MUTED
        },
    );
    uiw::draw_text_ellipsis(
        status,
        rect.x + 30.0,
        rect.y + 34.0,
        rect.w - 38.0,
        10.0,
        theme::TEXT_MUTED,
    );
    if hovered {
        *tooltip = Some(format!(
            "{}\nCost: {}\nBenefit: {}\nRequirement: {}",
            facility.description,
            uiw::format_cost(facility.cost.scaled_cost(state.level)),
            facility_benefit(facility),
            facility_requirement(ctx, facility)
        ));
        if buildable && is_mouse_button_released(MouseButton::Left) {
            actions.push(UiAction::BuildFacility(facility.id.clone()));
        }
    }
    hovered
}

fn draw_facility_focus_card(
    ctx: &UiContext<'_>,
    rect: Rect,
    facility: &FacilityDef,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let Some(state) = ctx.session.facility_state(&facility.id) else {
        return;
    };
    uiw::draw_inner_panel(
        rect,
        Color::new(0.046, 0.041, 0.036, 0.98),
        theme::BORDER_FAINT,
    );
    draw_text_ex(
        "Village Site",
        rect.x + 16.0,
        rect.y + 22.0,
        TextStyle::new(13.0, theme::TEXT_MUTED).params(),
    );
    uiw::draw_text_ellipsis(
        &facility.name,
        rect.x + 16.0,
        rect.y + 54.0,
        rect.w - 32.0,
        22.0,
        theme::TEXT_BRIGHT,
    );
    let (status, status_fill) =
        uiw::facility_status(state.level, state.unlocked, facility.max_level);
    uiw::draw_badge_chip(
        Rect::new(rect.x + 16.0, rect.y + 68.0, 112.0, 22.0),
        status,
        status_fill,
        theme::TEXT_BRIGHT,
    );
    draw_text_block(
        &facility.description,
        rect.x + 16.0,
        rect.y + 106.0,
        rect.w - 32.0,
        90.0,
        13.0,
        3.0,
        theme::TEXT,
    );
    let cost = facility.cost.scaled_cost(state.level);
    draw_text_block(
        &format!(
            "Cost: {}\nRequirement: {}\nBenefit: {}",
            uiw::format_cost(cost),
            facility_requirement(ctx, facility),
            facility_benefit(facility)
        ),
        rect.x + 16.0,
        rect.y + 214.0,
        rect.w - 32.0,
        96.0,
        13.0,
        4.0,
        theme::TEXT_MUTED,
    );
    let buildable = ctx.session.can_build_facility(facility);
    if state.unlocked && state.level < facility.max_level {
        let button = Rect::new(rect.x + 16.0, rect.bottom() - 48.0, rect.w - 32.0, 32.0);
        if uiw::ui_button(
            button,
            "Build / Upgrade",
            buildable,
            ButtonTone::Positive,
            mouse,
        ) {
            actions.push(UiAction::BuildFacility(facility.id.clone()));
        }
    }
}

fn draw_character_card(
    ctx: &UiContext<'_>,
    rect: Rect,
    character: &CharacterDef,
    mouse: Vec2,
    tooltip: &mut Option<String>,
) {
    let Some(state) = ctx.session.character_state(&character.id) else {
        return;
    };
    let hovered = rect.contains_point(mouse);
    draw_surface(
        rect,
        &SurfaceStyle::new(if hovered {
            theme::ROW_HOVERED
        } else {
            theme::ROW
        })
        .with_border(
            1.0,
            if hovered {
                theme::GOLD
            } else {
                theme::BORDER_FAINT
            },
        )
        .with_left_accent(4.0, member_color(state.status)),
    );
    let portrait = Rect::new(rect.x + 14.0, rect.y + 16.0, 58.0, 58.0);
    draw_circle(
        portrait.x + 29.0,
        portrait.y + 29.0,
        28.0,
        Color::new(0.020, 0.018, 0.016, 1.0),
    );
    draw_circle(
        portrait.x + 29.0,
        portrait.y + 29.0,
        24.0,
        member_color(state.status),
    );
    draw_text_centered_in_box_ex(
        &initials(&character.name),
        portrait.x,
        portrait.y + 8.0,
        portrait.w,
        portrait.h,
        TextStyle::new(20.0, theme::TEXT_BRIGHT),
    );
    uiw::draw_text_ellipsis(
        &character.name,
        rect.x + 84.0,
        rect.y + 25.0,
        rect.w - 102.0,
        18.0,
        theme::TEXT_BRIGHT,
    );
    uiw::draw_text_ellipsis(
        &format!("{} | {}", character.role, state.status.label()),
        rect.x + 84.0,
        rect.y + 46.0,
        rect.w - 102.0,
        12.0,
        theme::GOLD,
    );
    draw_text_block(
        &character.summary,
        rect.x + 84.0,
        rect.y + 60.0,
        rect.w - 102.0,
        34.0,
        11.0,
        2.0,
        theme::TEXT_MUTED,
    );
    uiw::draw_text_ellipsis(
        &character_impact_note(ctx, character, state),
        rect.x + 84.0,
        rect.y + 106.0,
        rect.w - 102.0,
        11.0,
        theme::GOLD,
    );
    draw_relationship_bars(
        Rect::new(rect.x + 84.0, rect.y + 118.0, rect.w - 102.0, 24.0),
        &state.relationship,
    );
    draw_text_ex(
        &format!("Bond {}", state.relationship.average()),
        portrait.x + 6.0,
        rect.bottom() - 15.0,
        TextStyle::new(11.0, theme::TEXT_MUTED).params(),
    );
    if hovered {
        *tooltip = Some(format!("{}\n{}", character.alias, character.bloodline));
    }
}

fn draw_relationship_bars(rect: Rect, relationship: &RelationshipState) {
    let tracks = [
        ("T", relationship.trust, theme::GREEN),
        ("R", relationship.respect, theme::GOLD),
        ("S", relationship.security, theme::BLUE),
        ("I", relationship.ideology, theme::PURPLE),
    ];
    let track_w = (rect.w - 18.0) / 4.0;
    for (index, (label, value, accent)) in tracks.into_iter().enumerate() {
        let x = rect.x + index as f32 * (track_w + 6.0);
        draw_text_ex(
            label,
            x,
            rect.y + 9.0,
            TextStyle::new(9.0, theme::TEXT_FAINT).params(),
        );
        let bar = Rect::new(x + 12.0, rect.y + 2.0, track_w - 12.0, 7.0);
        draw_surface(
            bar,
            &SurfaceStyle::new(Color::new(0.025, 0.024, 0.022, 1.0))
                .with_border(1.0, theme::BORDER_FAINT),
        );
        draw_rectangle(
            bar.x + 1.0,
            bar.y + 1.0,
            (bar.w - 2.0) * (value as f32 / 100.0).clamp(0.0, 1.0),
            bar.h - 2.0,
            Color::new(accent.r, accent.g, accent.b, 0.78),
        );
    }
}

fn character_impact_note(
    ctx: &UiContext<'_>,
    character: &CharacterDef,
    state: &CharacterState,
) -> String {
    let open_matches = ctx
        .data
        .ordered_missions()
        .into_iter()
        .filter(|mission| mission.recommended_roles.contains(&character.role))
        .filter(|mission| {
            ctx.session
                .mission_state(&mission.id)
                .is_some_and(|mission_state| {
                    mission_state.status == crate::state::MissionStatus::Available
                })
        })
        .count();
    let bond_bonus = match state.relationship.average() {
        65..=100 => 3,
        40..=64 => 2,
        20..=39 => 1,
        _ => 0,
    };

    if open_matches > 0 {
        format!(
            "Covers {} on {} open quest(s); bond bonus +{}",
            character.role, open_matches, bond_bonus
        )
    } else {
        format!(
            "Covers {} when that role is needed; bond bonus +{}",
            character.role, bond_bonus
        )
    }
}

fn first_buildable_facility<'a>(ctx: &'a UiContext<'_>) -> Option<&'a FacilityDef> {
    ctx.data
        .ordered_facilities()
        .into_iter()
        .find(|facility| ctx.session.can_build_facility(facility))
}

fn first_unlocked_facility<'a>(ctx: &'a UiContext<'_>) -> Option<&'a FacilityDef> {
    ctx.data.ordered_facilities().into_iter().find(|facility| {
        ctx.session
            .facility_state(&facility.id)
            .is_some_and(|state| state.unlocked)
    })
}

fn draw_members_section(
    ctx: &UiContext<'_>,
    rect: Rect,
    mouse: Vec2,
    tooltip: &mut Option<String>,
) {
    uiw::draw_inner_panel(rect, theme::ROW, theme::BORDER_FAINT);
    draw_text_ex(
        "Camp Members",
        rect.x + 10.0,
        rect.y + 16.0,
        TextStyle::new(13.0, theme::TEXT_BRIGHT).params(),
    );
    draw_text_right(
        &format!(
            "{} / {} named",
            ctx.session.active_named_count(),
            ctx.session.named_cap(ctx.data)
        ),
        rect.right() - 10.0,
        rect.y + 16.0,
        TextStyle::new(11.0, theme::TEXT_MUTED),
    );

    let visible: Vec<_> = ctx
        .data
        .ordered_characters()
        .into_iter()
        .filter(|character| {
            ctx.session
                .character_state(&character.id)
                .is_some_and(|state| state.status != CharacterStatus::Locked)
        })
        .collect();
    let mut x = rect.x + 10.0;
    let y = rect.y + 25.0;
    for character in visible.iter().take(3) {
        let member_rect = Rect::new(x, y, 88.0, 50.0);
        draw_member_chip(ctx, member_rect, character, mouse, tooltip);
        x += 94.0;
    }
    if visible.len() > 3 {
        draw_text_ex(
            &format!("+{}", visible.len() - 3),
            rect.right() - 22.0,
            rect.y + 58.0,
            TextStyle::new(13.0, theme::TEXT_MUTED).params(),
        );
    }
}

fn draw_member_chip(
    ctx: &UiContext<'_>,
    rect: Rect,
    character: &CharacterDef,
    mouse: Vec2,
    tooltip: &mut Option<String>,
) {
    let Some(state) = ctx.session.character_state(&character.id) else {
        return;
    };
    let hovered = rect.contains_point(mouse);
    draw_surface(
        rect,
        &SurfaceStyle::new(if hovered {
            theme::ROW_HOVERED
        } else {
            theme::PANEL_DEEP
        })
        .with_border(1.0, theme::BORDER_FAINT),
    );
    let icon = Rect::new(rect.x + 6.0, rect.y + 7.0, 22.0, 22.0);
    draw_circle(
        icon.x + 11.0,
        icon.y + 11.0,
        10.0,
        member_color(state.status),
    );
    draw_circle_lines(icon.x + 11.0, icon.y + 11.0, 10.0, 1.0, theme::GOLD);
    draw_text_centered_in_box_ex(
        &initials(&character.name),
        icon.x,
        icon.y + 2.0,
        icon.w,
        icon.h,
        TextStyle::new(10.0, theme::TEXT_BRIGHT),
    );
    uiw::draw_text_ellipsis(
        &character.name,
        rect.x + 32.0,
        rect.y + 17.0,
        rect.w - 36.0,
        11.5,
        theme::TEXT_BRIGHT,
    );
    uiw::draw_text_ellipsis(
        &character.role,
        rect.x + 32.0,
        rect.y + 31.0,
        rect.w - 36.0,
        10.0,
        theme::TEXT_MUTED,
    );
    uiw::draw_text_ellipsis(
        state.status.label(),
        rect.x + 7.0,
        rect.y + 44.0,
        rect.w - 12.0,
        10.0,
        theme::GOLD,
    );

    if hovered {
        *tooltip = Some(format!(
            "{}\n{}\nBond average: {}",
            character.alias,
            character.summary,
            state.relationship.average()
        ));
    }
}

fn member_color(status: CharacterStatus) -> Color {
    match status {
        CharacterStatus::Member => theme::CRIMSON,
        CharacterStatus::HeirAcclimating | CharacterStatus::HeirReady => theme::GOLD,
        CharacterStatus::Supporter => theme::GREEN,
        CharacterStatus::Specialist => theme::BLUE,
        CharacterStatus::RivalKnown => Color::new(0.620, 0.110, 0.085, 1.0),
        CharacterStatus::Locked => theme::TEXT_FAINT,
    }
}

fn initials(name: &str) -> String {
    let mut initials = String::new();
    for word in name.split_whitespace().take(2) {
        if let Some(ch) = word.chars().next() {
            initials.push(ch.to_ascii_uppercase());
        }
    }
    if initials.is_empty() {
        "?".to_owned()
    } else {
        initials
    }
}

fn facility_requirement(ctx: &UiContext<'_>, facility: &FacilityDef) -> String {
    let Some(state) = ctx.session.facility_state(&facility.id) else {
        return "Unknown".to_owned();
    };
    if state.unlocked {
        return "Unlocked".to_owned();
    }
    ctx.data
        .ordered_missions()
        .into_iter()
        .find(|mission| mission.unlock_facility.as_deref() == Some(facility.id.as_str()))
        .map_or_else(
            || "story progress".to_owned(),
            |mission| format!("Complete {}", mission.name),
        )
}

fn facility_benefit(facility: &FacilityDef) -> String {
    let mut parts = Vec::new();
    if facility.capacity_bonus > 0 {
        parts.push(format!("cap +{}", facility.capacity_bonus));
    }
    if facility.mission_bonus > 0 {
        parts.push(format!("missions +{}", facility.mission_bonus));
    }
    push_effect(&mut parts, "food", facility.effects.food);
    push_effect(&mut parts, "med", facility.effects.medicine);
    push_effect(&mut parts, "coin", facility.effects.coin);
    push_effect(&mut parts, "inf", facility.effects.influence);
    push_effect(&mut parts, "sec", facility.effects.secrecy);
    push_effect(&mut parts, "stab", facility.effects.stability);
    push_effect(&mut parts, "insight", facility.effects.bloodline_insight);
    push_effect(&mut parts, "aura", facility.effects.territorial_aura);
    if parts.is_empty() {
        "story utility".to_owned()
    } else {
        parts.join(", ")
    }
}

fn push_effect(parts: &mut Vec<String>, label: &str, value: i32) {
    if value != 0 {
        parts.push(format!("{:+} {}", value, label));
    }
}
