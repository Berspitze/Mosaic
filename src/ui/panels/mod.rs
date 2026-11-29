pub mod launch_page;
pub mod dashboard;
pub mod preview;
pub mod navigation;
pub mod information;
pub mod search;
pub mod page_selector;

pub mod tag;
pub mod widgets;

#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ScreenId {
    MAIN_MENU,
    GAME_OVERLAY,

    // Single player
    SINGLE_PLAYER,

    // Online/Multiplayer
    MULTIPLAYER_MENU,
    SERVER_BROWSER, 
    DIRECT_CONNECT,
    HOST_SERVER, // all screens to connect
    LOADING_SCREEN,
    CLIENT_LOBBY,
    HOST_LOBBY, // advanced control + options
    MAP_SELECTION,
    GAME_RESULTS,

    // General
    SETTINGS,
    EXTRAS,
    QUIT,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq)]
pub enum UiCommand {
    // Navigation
    Push(ScreenId), 
    Pop, // go back button
    PopTo(ScreenId), // pop to n(usually to main menu root)

    // System
    Quit,

    None,
}

pub trait Screen {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<UiCommand>;
}
