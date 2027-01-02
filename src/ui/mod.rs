use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use egui::{Pos2, Vec2};
use egui_extras::{Size, StripBuilder};

use crate::config::collections::CollectionMetadata;
use crate::data::collection::Collection;
use crate::media::icons::IconCache;
use crate::ui::panels::collection_search::CollectionSearch;
use crate::ui::panels::collections_list::CollectionsList;
use crate::ui::panels::{AppViewState, Screen};
use crate::ui::panels::information::Information;
use crate::ui::panels::navigation::Navigation;
use crate::ui::panels::page_selector::PageSelector;
use crate::ui::panels::preview::Preview;
use crate::ui::panels::search::Search;
use crate::ui::theme::Theme;

mod theme;
mod panels;
#[allow(non_snake_case)]
pub mod Widget;

pub struct UI {
    pub theme: Arc<Theme>,
    icon_cache: Rc<RefCell<IconCache>>,
    active_collection: Option<Rc<RefCell<Collection>>>,

    // panels
    navigation: Navigation,
    search_bar: Search,
    preview: Preview,
    page_selector: PageSelector,
    information: Information,

    collection_search: CollectionSearch,
    collections_list: CollectionsList,
    state: AppViewState,

    width: f32,
    height: f32,
}

impl UI {
    pub fn new(ctx: &egui::Context, width: f32, height: f32) -> Self {
        let theme = Arc::new(Theme::default());
        theme.apply(ctx);
        let _ = theme.setup_fonts(
            ctx,
            Path::new("../../res/fonts/Inter_18pt-Regular.ttf"),
            Path::new("../../res/fonts/Inter_18pt-SemiBold.ttf"),
        );
        let icon_cache = Rc::new(RefCell::new(IconCache::new(ctx)));

        return Self {
            navigation: Navigation::new(theme.clone(), icon_cache.clone()),
            search_bar: Search::new(theme.clone()),
            preview: Preview::new(theme.clone()),
            page_selector: PageSelector::new(theme.clone()),
            information: Information::new(theme.clone(), icon_cache.clone()),
            collections_list: CollectionsList::new(theme.clone(), icon_cache.clone()),
            collection_search: CollectionSearch::new(theme.clone()),

            state: AppViewState::COLLECTIONS,

            theme: theme,
            icon_cache: icon_cache,
            active_collection: None,

            width,
            height,
        };
    }

    pub fn set_registered_collections(&mut self, metadata: &[CollectionMetadata]) {
        self.collections_list.collections = metadata.to_vec();
    }

    fn update_information(&mut self) {
        // if let Some(tag) = self.information.consume_selected_flag() {
        //     // self.search_bar.tags.push(tag.to_string());
        // };
        //
        if let Some(_state) = self.navigation.consume_state() {
            println!("state changed");
        }

        if let Some(mut tags) = self.navigation.consume_tags() {
            println!("{:?}", tags);
            self.search_bar.insert_tags(&mut tags);
        }
    }

    // test suite
    fn test(&mut self, ctx: &egui::Context) {
        let images = vec![
            "./res/test/pinterest_e1_AfqPShw6Vye5R07nHwN5QKW_7Xz5xaZ51aYxvzO7RlUm4hC7ksol6A.jpg",
            "./res/test/pinterest_e1_AfqPShwB1GK9ncOipciob62txwOSqsSy_LLJZ0q1cXjYrCVk3aXfXQ.png",
            "./res/test/pinterest_e1_AfqPShwJP2K4zSfyZGx67RQ_1Z0hVnmLJVGXyzrhivchP6ksBqBeAA.jpg",
            "./res/test/pinterest_e1_AfqPShwv3CZVcLHrRh8QN-TxH1lXnPpC_1SKhFhAzEp-LGJSZ-Mx8Q.jpg",
            "./res/test/pinterest_e1_AfqPShx_7wnfqCa9dK6rJI7J_75rKOo7nrzxdHQMb81oCDCqV1BYyw.jpg",
            "./res/test/pinterest_e1_AfqPShxBcSwLSlGsMEyafMFCYwQMI3DcBXLgMmufYlcAMLLqZYXDOw.jpg",
            "./res/test/pinterest_e1_AfqPShxBhBpDl9MzNJUGc6dX654QQtGcIiTw3fkE_nMonh68lhtzdw.jpg",
            "./res/test/pinterest_e1_AfqPShxEJv7tvJStRDPwqPmqOi0zn7nKRpc6V4VXXIW51PjHU7ERrw.jpg",
            "./res/test/pinterest_e1_AfqPShxY05A3kCynzRXVGA9kKOF0hk6vSfdAyHi6wHcKlX6cKzVgLA.jpg",
            "./res/test/pinterest_e1_AfqPShyhO3_elWx-Hx66Zz5xaUX3ma9dULe-6ZIErSQml_2xKhExGg.jpg",
            "./res/test/pinterest_e1_AfqPShz3JvmyNZu26YnJLUT_a9zGWw26C285XphmNO_AayfcBPunNQ.jpg",
            "./res/test/pinterest_e1_AfqPShzbZq-nYfcrztZvCEhoajwAA9iH32eQ2cyNu1t7g3Jwkz61Eg.jpg",
            "./res/test/pinterest_e1_AfqPShzCUWvlw3YPTrVOKBLIjWd2AVT_hn2J06HmrLilv9Tkf5fcRw.jpg",
            "./res/test/pinterest_e1_AfqPShzKzPXiAjgWi9WxOg-IKKZAkcLAFAAeyQftXvZ6zVAVGyQ4_A.jpg",
            "./res/test/pinterest_e1_AfqPShzM_n1-L3QCOCa43ifn9Y44AWuTCjLhwJZtrFMtHYtAPlMhmA.jpg",
            "./res/test/pinterest_e1_AfqPShzNmPOtibjmoUulzpNqUL4qQO60bkg9tmrLQyI_4R_Y3CHpVA.jpg",
            "./res/test/pinterest_e1_AfqPShzO0g9I5oS_JJym0WPXJKXaLkS8dgUzj8wPBfVMq4oF7sZVmA.jpg",
        ];

        let mut textures = Vec::new();
        for i in images {
            let image = image::open(i).expect("Failed to load image");
            let size = [image.width() as usize, image.height() as usize];
            let image_buffer = image.to_rgba8();

            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                size,
                image_buffer.as_flat_samples().as_slice(),
            );

            textures.push(ctx.load_texture(
                "pinterest_image",
                color_image,
                egui::TextureOptions::LINEAR,
            ));
        }

        self.preview.set_textures(textures);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let padding = ui.style().spacing.item_spacing;
        let size: Vec2 = Vec2::new(
            ui.available_size().x + padding.x * 2.0, 
            ui.available_size().y + padding.y * 2.0
        );

        // nav bar
        ui.painter().rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(0.0, 0.0),
                Pos2{ x: size.x * 0.12 + 10.0, y: size.y },
            ),
            0.0,
            self.theme.colors.background
        );

        // inspector
        ui.painter().rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(size.x * 0.827, 0.0),
                Pos2{ x: size.x, y: size.y },
            ),
            0.0,
            self.theme.colors.background
        );

        match self.state {
            AppViewState::ALL_MEDIA => {
                StripBuilder::new(ui)
                    .size(Size::relative(0.12))
                    .size(Size::relative(0.7))
                    .size(Size::remainder())
                    .horizontal(|mut strip| {
                        strip.cell(|ui| {
                            self.navigation.ui(ui);
                        });
                        strip.strip(|builder| {
                            builder
                                .size(Size::exact((self.height * 0.1).clamp(90.0, 200.0)))
                                .size(Size::remainder())
                                .size(Size::exact(50.0))
                                .vertical(|mut strip| {
                                    strip.cell(|ui| { 
                                        egui::Frame::new()
                                            .inner_margin(egui::Margin::symmetric(4, 0))
                                            .show(ui, |ui| {
                                                self.search_bar.ui(ui);
                                            });

                                    });
                                    strip.cell(|ui| {
                                        self.preview.ui(ui);
                                    });
                                    strip.cell(|ui| { 
                                        self.page_selector.ui(ui); 
                                    });
                                });
                            });

                        strip.cell(|ui| {
                            self.information.ui(ui);
                        });
                    });
            },
            AppViewState::COLLECTIONS => {
                StripBuilder::new(ui)
                    .size(Size::relative(0.12))
                    .size(Size::remainder())
                    .horizontal(|mut strip| {
                        strip.cell(|ui| {
                            self.navigation.ui(ui);
                        });
                        strip.strip(|builder| {
                            builder
                                .size(Size::exact((self.height * 0.05).clamp(35.0, 200.0)))
                                .size(Size::remainder())
                                .vertical(|mut strip| {
                                    strip.cell(|ui| { 
                                        egui::Frame::new()
                                            .inner_margin(egui::Margin::symmetric(4, 0))
                                            .show(ui, |ui| {
                                                self.collection_search.ui(ui);
                                            });

                                    });
                                    strip.cell(|ui| {
                                        self.collections_list.ui(ui);
                                    });
                                });
                            });

                    });
            },
            AppViewState::SETTINGS => todo!(),
        }


        self.update_information();
    }
}
