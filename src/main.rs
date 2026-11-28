use egui::Color32;

pub mod app;
pub mod ui;
pub mod database;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 600.0])
            .with_min_inner_size([500.0, 300.0]),
        ..Default::default()
    };

    return eframe::run_native(
        "Mosaic",
        options,
        Box::new(|cc| {
            let mut theme = elegance::Theme::charcoal();

            let search_bg = Color32::from_rgb(43, 45, 56);

            theme.palette.bg = search_bg;
            theme.palette.input_bg = search_bg;
            theme.palette.card = Color32::from_rgb(53, 55, 68);
            theme.palette.border = Color32::from_rgb(48, 50, 62);

            theme.install(&cc.egui_ctx);

            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            #[cfg(debug_assertions)] {
                cc.egui_ctx.set_debug_on_hover(true);
            }
            Ok(Box::new(app::Application::new()))
        }),
    );
}
