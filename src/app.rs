use crate::ui::UI;

pub struct Application {
    gui: UI,
}

impl Application {
    pub fn new() -> Self {


        return Self {
            gui: UI::new(),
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


