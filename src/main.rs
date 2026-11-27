pub mod app;
pub mod ui;
pub mod database;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([770.0, 450.0])
            .with_min_inner_size([500.0, 325.0]),
        ..Default::default()
    };

    return eframe::run_native(
        "Mosaic",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            #[cfg(debug_assertions)] {
                cc.egui_ctx.set_debug_on_hover(true);
            }
            Ok(Box::new(app::Application::new()))
        }),
    );
}
