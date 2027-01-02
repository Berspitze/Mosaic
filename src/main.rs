use egui::Color32;

pub mod app;
pub mod ui;
pub mod data;
pub mod media;
pub mod config;

fn main() -> eframe::Result {
    let width = 1000.0;
    let height = 600.0;

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
            .with_inner_size([width, height])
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
            egui_extras::install_image_loaders(&cc.egui_ctx);
            #[cfg(debug_assertions)] {
                cc.egui_ctx.set_debug_on_hover(true);
            }
            Ok(Box::new(app::Application::new(&cc.egui_ctx, width, height)))
        }),
    );
}
