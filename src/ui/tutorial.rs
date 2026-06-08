//! Early-day onboarding copy.

#[derive(Debug, Clone, Copy)]
pub struct TutorialStep {
    pub label: &'static str,
    pub body: &'static str,
}

pub fn tutorial_step(day: u32) -> Option<TutorialStep> {
    match day {
        1 => Some(TutorialStep {
            label: "Tutorial 1/5",
            body: "Click Forest Trail, then run Exile Road.",
        }),
        2 => Some(TutorialStep {
            label: "Tutorial 2/5",
            body: "Travel to Hidden Spring and run First Bond.",
        }),
        3 => Some(TutorialStep {
            label: "Tutorial 3/5",
            body: "Travel to the Hill Shrine and claim camp.",
        }),
        4 => Some(TutorialStep {
            label: "Tutorial 4/5",
            body: "Travel to Rice Town for food, or use Food/Coin.",
        }),
        5 => Some(TutorialStep {
            label: "Tutorial 5/5",
            body: "Use the map for assignments; End Day to recover.",
        }),
        _ => None,
    }
}
