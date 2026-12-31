use std::{cell::RefCell, rc::Rc};

use crate::{data::collection::Collection, ui::UI};

pub struct Application {
    gui: UI,

    active_collection: Option<Rc<RefCell<Collection>>>,
}

impl Application {
    pub fn new(cc: &egui::Context, width: f32, height: f32) -> Self {
        let app = Self {
            gui: UI::new(cc, width, height),
            active_collection: None,
        };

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
            .exact_size(28.0) // standard macOS title bar height; adjust if needed
            .frame(egui::Frame::new().fill(fill))
            .show_separator_line(false)
            .show(ui, |ui| {
                let drag = ui.interact(
                    ui.max_rect(),
                    ui.id().with("drag"),
                    egui::Sense::click_and_drag(),
                );
                if drag.drag_started_by(egui::PointerButton::Primary) {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
            });
    }
}

impl eframe::App for Application {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx();

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }


        egui::CentralPanel::default().show(ui, |ui| { 
            Self::title_bar_background(ui);
            self.gui.ui(ui);
        });
    }
}


