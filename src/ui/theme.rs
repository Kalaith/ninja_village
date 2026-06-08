//! Bloodline Exile UI color and spacing constants.

use macroquad::prelude::*;

pub const BACKDROP: Color = Color::new(0.018, 0.017, 0.016, 1.0);
pub const PANEL: Color = Color::new(0.046, 0.044, 0.041, 0.98);
pub const PANEL_DEEP: Color = Color::new(0.026, 0.025, 0.024, 0.98);
pub const PANEL_HEADER: Color = Color::new(0.075, 0.052, 0.046, 1.0);
pub const ROW: Color = Color::new(0.064, 0.061, 0.056, 1.0);
pub const ROW_HOVERED: Color = Color::new(0.102, 0.090, 0.074, 1.0);
pub const ROW_SELECTED: Color = Color::new(0.185, 0.070, 0.060, 1.0);
pub const ROW_LOCKED: Color = Color::new(0.042, 0.041, 0.041, 1.0);

pub const TEXT: Color = Color::new(0.835, 0.786, 0.686, 1.0);
pub const TEXT_BRIGHT: Color = Color::new(0.965, 0.910, 0.790, 1.0);
pub const TEXT_MUTED: Color = Color::new(0.610, 0.560, 0.490, 1.0);
pub const TEXT_FAINT: Color = Color::new(0.410, 0.390, 0.360, 1.0);

pub const BRASS: Color = Color::new(0.650, 0.490, 0.250, 1.0);
pub const BRASS_DIM: Color = Color::new(0.430, 0.330, 0.185, 1.0);
pub const GOLD: Color = Color::new(0.875, 0.620, 0.245, 1.0);
pub const CRIMSON: Color = Color::new(0.600, 0.105, 0.095, 1.0);
pub const CRIMSON_DARK: Color = Color::new(0.220, 0.045, 0.042, 1.0);
pub const GREEN: Color = Color::new(0.335, 0.560, 0.275, 1.0);
pub const GREEN_DARK: Color = Color::new(0.100, 0.210, 0.105, 1.0);
pub const BLUE: Color = Color::new(0.240, 0.390, 0.620, 1.0);
pub const BLUE_DARK: Color = Color::new(0.060, 0.115, 0.205, 1.0);
pub const PURPLE: Color = Color::new(0.420, 0.245, 0.520, 1.0);

pub const BORDER: Color = Color::new(0.510, 0.375, 0.190, 0.72);
pub const BORDER_FAINT: Color = Color::new(0.510, 0.375, 0.190, 0.30);
pub const RED_BORDER: Color = Color::new(0.710, 0.130, 0.105, 0.82);
pub const SHADOW: Color = Color::new(0.0, 0.0, 0.0, 0.35);

pub const PANEL_PAD: f32 = 16.0;
