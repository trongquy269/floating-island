#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IslandState {
    Compact,
    Hovered,
    Expanded,
}

#[derive(Clone, Copy, Debug)]
pub struct IslandGeometry {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug)]
pub enum IslandEvent {
    PointerEntered,
    PointerLeft,
    Clicked,
    ExpandRequested,
    CollapseRequested,
    ContentChanged,
}