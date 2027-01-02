pub mod preview;
pub mod navigation;
pub mod information;
pub mod search;
pub mod page_selector;
pub mod collections_list;
pub mod collections_information;
pub mod collection_search;

pub mod tag;
pub mod widgets;

#[allow(non_camel_case_types)]
pub enum AppViewState {
    ALL_MEDIA,
    COLLECTIONS,
    SETTINGS,
}

pub trait Screen {
    fn ui(&mut self, ui: &mut egui::Ui);
}
