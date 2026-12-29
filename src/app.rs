use std::{cell::RefCell, path::Path, rc::Rc};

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
}

impl eframe::App for Application {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx();

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }


        egui::CentralPanel::default().show(ui, |ui| { 
            self.gui.ui(ui);
        });
    }
}


