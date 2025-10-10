mod point;
use point::Point;

use nannou::prelude::*;
use nannou_egui::{Egui, egui};
use num_integer::gcd;

const WINDOW_WIDTH: u32 = 800;
const WINDOW_HEIGHT: u32 = 800;

fn main() {
    nannou::app(model).update(update).run();
}

struct Model {
    frequency_x: u32,
    frequency_y: u32,
    amplitude_x: f32,
    amplitude_y: f32,
    delta: f32,
    samples: usize,
    points: Vec<Point>,
    delay_effect: f32,
    stroke_size: f32,
    main_window_id: WindowId,
    egui: Egui,
}

fn model(app: &App) -> Model {
    let main_window_id = app
        .new_window()
        .raw_event(raw_window_event)
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .view(view)
        .build()
        .unwrap();

    let settings_window_id = app
        .new_window()
        .raw_event(raw_window_event)
        .size(400, 400)
        .view(ui_view)
        .build()
        .unwrap();

    let frequency_x = 3;
    let frequency_y = 5;
    let amplitude_x = 300.0;
    let amplitude_y = 300.0;
    let delta = PI * 0.5;
    let samples = 1000;

    let points = (0..samples)
        .map(|i| {
            let hue = i as f32 / (samples - 1) as f32;
            Point::new(vec2(0.0, 0.0), hsla(hue, 1.0, 0.5, 1.0))
        })
        .collect::<Vec<Point>>();

    let delay_effect = 0.5;
    let stroke_size = 0.5;

    let settings_window = app.window(settings_window_id).unwrap();
    let egui = nannou_egui::Egui::from_window(&settings_window);

    Model {
        frequency_x,
        frequency_y,
        amplitude_x,
        amplitude_y,
        delta,
        samples,
        points,
        delay_effect,
        stroke_size,
        main_window_id,
        egui,
    }
}

fn update_ui(_app: &App, model: &mut Model, update: Update) {
    let egui = &mut model.egui;
    egui.set_elapsed_time(update.since_start);
    let ctx = egui.begin_frame();

    egui::Window::new("Controls").show(&ctx, |ui| {
        ui.add(egui::Slider::new(&mut model.delay_effect, 0.0..=1.0).text("delay_effect"));
        ui.add(egui::Slider::new(&mut model.stroke_size, 0.0..=20.0).text("stroke_size"));

        ui.label("Frequencies");
        ui.add(egui::Slider::new(&mut model.frequency_x, 0..=20).text("frequency_x"));
        ui.add(egui::Slider::new(&mut model.frequency_y, 0..=20).text("frequency_y"));

        ui.label("Amplitudes");
        ui.add(
            egui::Slider::new(&mut model.amplitude_x, 0.0..=(WINDOW_WIDTH as f32) * 0.5)
                .text("amp_x"),
        );
        ui.add(
            egui::Slider::new(&mut model.amplitude_y, 0.0..=(WINDOW_HEIGHT as f32) * 0.5)
                .text("amp_y"),
        );
    });
}

fn update(app: &App, model: &mut Model, update: Update) {
    update_ui(app, model, update);

    for (i, point) in model.points.iter_mut().enumerate() {
        let greatest_common_factor = gcd(model.frequency_x, model.frequency_y);
        let period_angle = TAU / greatest_common_factor as f32;
        let time = app.time * 0.1;
        let t = (i as f32 / (model.samples - 1) as f32) * period_angle;

        point.lissajous(
            model.frequency_x as f32,
            model.frequency_y as f32,
            model.amplitude_x,
            model.amplitude_y,
            model.delta + time,
            t,
        );
    }
}

fn raw_window_event(_app: &App, model: &mut Model, event: &nannou::winit::event::WindowEvent) {
    model.egui.handle_raw_event(event);
}

fn view(app: &App, model: &Model, frame: Frame) {
    let draw = app.draw();

    let main_window = app.window(model.main_window_id).unwrap();

    draw.rect()
        .wh(main_window.rect().wh())
        .rgba(0.0, 0.0, 0.0, model.delay_effect);

    Point::draw_as_polyline(&model.points, &draw, model.stroke_size);

    draw.to_frame(app, &frame).unwrap();
}

fn ui_view(app: &App, model: &Model, frame: Frame) {
    let draw = app.draw();

    draw.background().color(BLACK);
    draw.to_frame(app, &frame).unwrap();

    model.egui.draw_to_frame(&frame).unwrap();
}
