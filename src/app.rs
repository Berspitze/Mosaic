use std::{cell::RefCell, rc::Rc};

use elegance::{BadgeTone, Toast, Toasts};

use crate::{config::{ConfigManager, collections::CollectionMetadata}, data::collection::Collection, ui::UI};

pub struct Application {
    gui: UI,

    active_collection: Option<Rc<RefCell<Collection>>>,
    collection_list: Vec<CollectionMetadata>,
}

impl Application {
    pub fn new(ctx: &egui::Context, width: f32, height: f32) -> Self {
        let config = match ConfigManager::initialize() {
            Ok(ok) => ok,
            Err(err) => {
                eprintln!("Mosaic encountered a fatal error:\n{:#}", err);
                std::process::exit(1);
            },
        };

        let collection_list = match CollectionMetadata::load(&config.collections) {
            Ok(ok) => ok,
            Err(err) => {
                Toast::new("Failed to Load Saved Collections")
                    .tone(BadgeTone::Danger)
                    .description(format!(
                        "{err:#}, please fix \"{}\"", 
                        &config.collections.display()
                    ))
                    .persistent()
                    .show(ctx);

                Vec::new()
            },
        };
        

        let mut app = Self {
            gui: UI::new(ctx, width, height),
            active_collection: None,
            collection_list,
        };

        app.gui.set_registered_collections(&app.collection_list);

        return app;
    }

    fn update_navigation(&mut self) {

    }

    fn title_bar_background(ui: &mut egui::Ui) {
        if ui.input(|i| i.viewport().fullscreen.unwrap_or(false)) {
            return;
        }

        let fill = ui.visuals().panel_fill; // or any Color32

        egui::Panel::top("title_bg")
            .exact_size(28.0)
            .frame(egui::Frame::new().fill(fill))
            .show_separator_line(false)
            .show(ui, |ui| {
                let drag = ui.interact(
                    ui.max_rect(),
                    ui.unique_id().with("drag"),
                    egui::Sense::click_and_drag(),
                );
                if drag.drag_started_by(egui::PointerButton::Primary) {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
            });
    }
}

impl eframe::App for Application {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx();

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        Toasts::new().render(ui.ctx());

        egui::CentralPanel::default().show(ui, |ui| { 
            Self::title_bar_background(ui);
            self.gui.ui(ui);
        });
    }
}


