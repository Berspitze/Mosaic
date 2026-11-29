use std::{path::Path, sync::Arc};

use crate::{database::collection::Collection, ui::{self, UI}};

pub struct Application {
    gui: UI,
}

impl Application {
    pub fn new(cc: &egui::Context, width: f32, height: f32) -> Self {
        let collection = Collection::open(Path::new("/Users/bearn/Documents/.vid/")).unwrap();

        return Self {
            gui: UI::new(cc, width, height),
        };
    }
}

impl eframe::App for Application {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {

        egui::CentralPanel::default().show(ui, |ui| { 
            self.gui.ui(ui);
        });
    }
}


