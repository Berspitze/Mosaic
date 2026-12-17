use std::{path::Path, sync::Arc};

use crate::{database::collection::Collection, ui::{self, UI}};

pub struct Application {
    gui: UI,

    collections: Vec<Collection>,
}

impl Application {
    pub fn new(cc: &egui::Context, width: f32, height: f32) -> Self {
        let app =  Self {
            gui: UI::new(cc, width, height),
            collections: Vec::new(),
        };



        return app;
    }

    fn update_navigation(&mut self) {

    }
}

impl eframe::App for Application {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {

        egui::CentralPanel::default().show(ui, |ui| { 
            self.gui.ui(ui);
        });
    }
}


