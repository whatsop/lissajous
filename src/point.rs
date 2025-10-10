use nannou::prelude::*;

#[derive(Clone, Copy)]
pub struct Point {
    pub position: Vec2,
    pub color: Hsla,
}

impl Point {
    pub fn new(position: Vec2, color: Hsla) -> Self {
        Self { position, color }
    }
    pub fn lissajous(
        &mut self,
        frequency_x: f32,
        frequency_y: f32,
        amplitude_x: f32,
        amplitude_y: f32,
        delta: f32,
        t: f32,
    ) {
        self.position.x = amplitude_x * (frequency_x * t + delta).sin();
        self.position.y = amplitude_y * (frequency_y * t).sin();
    }

    pub fn draw_as_polyline(points: &[Self], draw: &Draw, stroke_weight: f32) {
        let points_data = points
            .iter()
            .map(|point| (point.position, point.color))
            .collect::<Vec<(Vec2, Hsla)>>();
        draw.polyline()
            .stroke_weight(stroke_weight)
            .points_colored(points_data);
    }
}
