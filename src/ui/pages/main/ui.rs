use crate::{
    config::{APP_SIDE_MARGIN, APP_TOP_MARGIN, ERROR_COLOR, HEADER_BOTTOM_MARGIN},
    logger::{LOGS, LogMessage},
    ui::{
        app::App,
        components::scanner::{ScanResponse, StorageScanner},
        pages::{entity, person, product, pubchem, storage, storelocation},
        state::{Action, Page},
    },
    utils::first_char,
};
use egui::{Margin, Rect, RichText, TextBuffer};
use egui_phosphor::regular as icons;
use elegance::{Button, ButtonSize, Popover, PopoverSide, TabBar, Theme, ThemeSwitcher};
use rust_i18n::t;

/// The height of the logo, left of the menu.
const LOGO_HEIGHT: f32 = 50.0;

/// The font size, which sizes the icon, and the vertical padding of the
/// storage scanner button: with them, the button is about as high as the
/// logo.
const SCANNER_BUTTON_FONT_SIZE: f32 = 26.0;
const SCANNER_BUTTON_PADDING: f32 = 8.0;

pub fn update(app: &mut App, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
    // ui.label(format!(
    //     "central_panel_rect: {:?}",
    //     app.state.central_panel_rect
    // ));
    // ui.label(format!("top_panel_rect: {:?}", app.state.top_panel_rect));
    // ui.label(format!(
    //     "bottom_panel_rect: {:?}",
    //     app.state.bottom_panel_rect
    // ));
    // let viewport_rect = ui.viewport_rect();
    // ui.label(format!("viewport_rect: {:?}", viewport_rect));

    let app_top_margin = APP_TOP_MARGIN;
    let app_side_margin = APP_SIDE_MARGIN;
    let header_bottom_margin = HEADER_BOTTOM_MARGIN;
    let error_color = ERROR_COLOR;

    let top_panel_response = egui::Panel::top("top_panel")
        .frame(
            egui::Frame::new()
                .fill(Theme::current(ui.ctx()).palette.bg)
                .inner_margin(Margin {
                    left: app_side_margin,
                    right: app_side_margin,
                    top: app_top_margin,
                    bottom: header_bottom_margin,
                }),
        )
        .show_separator_line(false)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // The locale, the interface size and the theme, on one line,
                // each named by its icon and its tooltip.
                ui.label(icons::TRANSLATE).on_hover_text(t!("locale"));
                if ui.add(Button::new("Fr").size(ButtonSize::Medium)).clicked() {
                    rust_i18n::set_locale("fr-FR");
                }
                if ui.add(Button::new("En").size(ButtonSize::Medium)).clicked() {
                    rust_i18n::set_locale("en-GB");
                }

                ui.separator();

                if ui
                    .add(Button::new(icons::MAGNIFYING_GLASS_MINUS).size(ButtonSize::Medium))
                    .on_hover_text(t!("interface_size"))
                    .clicked()
                {
                    app.state.zoom_factor -= 0.1;
                }
                if ui
                    .add(Button::new(icons::MAGNIFYING_GLASS_PLUS).size(ButtonSize::Medium))
                    .on_hover_text(t!("interface_size"))
                    .clicked()
                {
                    app.state.zoom_factor += 0.1;
                }

                ui.separator();

                ui.label(icons::PALETTE).on_hover_text(t!("theme"));
                ui.add(ThemeSwitcher::new(&mut app.state.active_theme));

                // User info and version info.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Version info.
                    if let Ok(maybe_version_info) = &app.get_version_info()
                        && let Some(version_info) = maybe_version_info
                    {
                        let trigger = ui.add(Button::new(icons::INFO));

                        Popover::new(t!("version"))
                            .side(PopoverSide::Left)
                            .title("Chimithèque")
                            .show(&trigger, |ui| {
                                ui.label(format!("version: {}", version_info.clone().version));
                                ui.label(format!(
                                    "build time: {}",
                                    version_info.clone().build_time
                                ));
                                ui.label(format!(
                                    "commit: {}",
                                    version_info.clone().git_commit.unwrap_or_default()
                                ));
                                ui.label(format!("rustc: {}", version_info.clone().rustc));
                                ui.label(format!("target: {}", version_info.clone().target));
                            });
                    }

                    // User info, and the logout button on its right, from right
                    // to left. Without Keycloak, as on the development page,
                    // there is no session to leave: the button is disabled.
                    if let Ok(maybe_connected_user) = app.get_connected_user()
                        && let Some(connected_user) = maybe_connected_user
                    {
                        let has_keycloak = crate::keycloak::has_keycloak();
                        if ui
                            .add(
                                Button::icon(first_char(icons::SIGN_OUT), t!("logout").to_string())
                                    .outline()
                                    .accent(elegance::Accent::Blue)
                                    .disabled_reason(
                                        (!has_keycloak)
                                            .then(|| t!("logout_without_keycloak").to_string()),
                                    ),
                            )
                            .clicked()
                        {
                            crate::keycloak::logout();
                        }

                        ui.label(connected_user.person_email.clone());
                    }
                });
            });

            ui.add_space(10.0);

            // Render logo and menu.
            ui.horizontal(|ui| {
                // Logo, in the focus color of the theme, named in its tooltip.
                // A click reloads the application.
                if let Some(logo) = app.textures.get("chimitheque_logo_simple")
                    && ui
                        .add(
                            egui::Image::new(logo)
                                .fit_to_exact_size(egui::vec2(
                                    LOGO_HEIGHT * logo.aspect_ratio(),
                                    LOGO_HEIGHT,
                                ))
                                .tint(app.state.active_theme.theme().palette.focus)
                                .sense(egui::Sense::click()),
                        )
                        .on_hover_text(format!("{}\n{}", t!("logo_tooltip"), t!("logo_reload")))
                        .clicked()
                {
                    crate::utils::reload_page();
                }

                ui.add_space(40.0);

                // The storage scanner, left of the menu, on every page. Larger
                // than the large buttons: about the height of the logo. The
                // theme sizes the buttons, so a larger one is installed for
                // it, and the theme restored after it. Its name, shown on hover
                // as the tooltip of an icon button, is given after the theme is
                // restored, for the tooltip to have the usual size.
                let theme = Theme::current(ui.ctx());
                let mut scanner_theme = theme.clone();
                scanner_theme.typography.body = SCANNER_BUTTON_FONT_SIZE;
                scanner_theme.control_padding_y = SCANNER_BUTTON_PADDING;
                scanner_theme.install(ui.ctx());
                let scan_button = ui.add(
                    Button::icon(first_char(icons::QR_CODE), "")
                        .outline()
                        .accent(elegance::Accent::Blue)
                        .size(ButtonSize::Large),
                );
                theme.install(ui.ctx());
                if scan_button.on_hover_text(t!("scanner_open")).clicked() {
                    app.storage_scanner = Some(StorageScanner::start());
                }

                ui.add_space(20.0);

                // Menu. The tab bar draws the tabs that are not selected in the
                // faint text color of the theme, and the selected one, with its
                // underline, in its focus color: it is given the text color for
                // both instead (black on the light themes), for the menu to
                // read better, and the theme is restored after it.
                let theme = Theme::current(ui.ctx());
                let mut menu_theme = theme.clone();
                menu_theme.palette.text_faint = theme.palette.text;
                menu_theme.palette.focus = theme.palette.text;
                menu_theme.install(ui.ctx());
                // The tab of the page, which may have been opened from another
                // tab, e.g. the storages of a product from its card.
                let page_tab = app.state.active_page.tab();
                app.state.active_tab = page_tab;
                app.state.previous_tab = page_tab;
                ui.add(
                    TabBar::new(
                        &mut app.state.active_tab,
                        [
                            t!("menu_bookmarks").as_str(),
                            t!("menu_products").as_str(),
                            t!("menu_storages").as_str(),
                            t!("menu_pubchem").as_str(),
                            t!("menu_storelocations").as_str(),
                            t!("menu_entities").as_str(),
                            t!("menu_people").as_str(),
                        ],
                    )
                    .font_size(theme.typography.heading),
                );
                theme.install(ui.ctx());

                if app.state.active_tab != app.state.previous_tab {
                    match app.state.active_tab {
                        0 => {
                            app.search_form.is_expanded = false;
                            // All the bookmarks, whatever the earlier search.
                            app.search_form.reset_filters();
                            app.search_form.reset_pagination();
                            app.state.action.push_back(Action::GetProducts(false));
                            app.state.active_page = Page::BookmarkList;
                        }
                        1 => {
                            app.search_form.is_expanded = false;
                            app.search_form.reset_pagination();
                            app.state.action.push_back(Action::GetProducts(false));
                            app.state.active_page = Page::ProductList;
                        }
                        2 => {
                            app.storage_state.history_storage_id = None;
                            app.search_form.reset_pagination();
                            app.state.action.push_back(Action::GetStorages(false));
                            app.state.active_page = Page::StorageList;
                        }
                        3 => {
                            app.state.active_page = Page::Pubchem;
                        }
                        4 => {
                            app.state.action.push_back(Action::GetStorelocations);
                            app.state.active_page = Page::StorelocationList;
                        }
                        5 => {
                            app.state.action.push_back(Action::GetEntities);
                            app.state.active_page = Page::EntityList;
                        }
                        6 => {
                            app.state.action.push_back(Action::GetPeople);
                            app.state.active_page = Page::PeopleList;
                        }
                        // The tab bar only has the seven tabs above.
                        _ => {}
                    }

                    app.state.previous_tab = app.state.active_tab;
                }
            });
        });

    // The storage scanner dialog, while it is open. Dropped, the scanner
    // releases the camera.
    if let Some(scanner) = &mut app.storage_scanner {
        match scanner.show(ui.ctx()) {
            ScanResponse::Open => (),
            ScanResponse::Closed => app.storage_scanner = None,
            ScanResponse::Scanned(storage_id) => {
                app.storage_scanner = None;
                app.show_scanned_storage(storage_id);
            }
        }
    }

    // Update top panel rect.
    app.state.top_panel_rect = top_panel_response.response.rect;

    //
    // Footer bar
    //
    let bottom_panel_response = egui::Panel::bottom("bottom_panel")
        .frame(
            egui::Frame::new()
                .fill(Theme::current(ui.ctx()).palette.bg)
                .inner_margin(egui::Margin::symmetric(0, 0)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label("© 2026 Chimithèque, released under the GPL-3.0 license.");
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let logs = LOGS
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);

                    if let Some(msg) = logs.back() {
                        match msg {
                            LogMessage::Info(text) => {
                                ui.label(RichText::new(text));
                            }
                            LogMessage::Error(text) => {
                                ui.label(RichText::new(text).color(error_color));
                            }
                            LogMessage::Debug(_) => (),
                        }
                    }
                });
            });
        });

    // Update bottom panel rect.
    app.state.bottom_panel_rect = bottom_panel_response.response.rect;

    //
    // Render active page.
    //
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(Theme::current(ui.ctx()).palette.bg)
                .inner_margin(Margin {
                    left: app_side_margin,
                    right: app_side_margin,
                    top: 0,
                    bottom: header_bottom_margin,
                }),
        )
        .show(ui, |ui| match app.state.active_page {
            Page::ProductList | Page::BookmarkList => {
                let state = &mut app.state;
                app.search_form.render(ui, state);

                product::list::update(app, ui, frame);
            }
            Page::StorageList => {
                let state = &mut app.state;
                app.search_form.render(ui, state);

                storage::list::update(app, ui, frame);
            }
            Page::StorelocationList => {
                storelocation::list::update(app, ui, frame);
            }
            Page::EntityList => {
                entity::list::update(app, ui, frame);
            }
            Page::Pubchem => {
                pubchem::search::update(app, ui, frame);
            }
            Page::PeopleList => {
                person::list::update(app, ui, frame);
            }
            // The form was filled in with the product to update when its edit
            // button was clicked.
            Page::ProductCreate | Page::ProductUpdate => {
                let state = &mut app.state;
                app.create_product_form.render(ui, state);
            }
            // The form was given the product to store when its store button was
            // clicked.
            // The form was filled in with the store location to update, or the
            // parent of the new one, when its button was clicked.
            // The form was filled in with the entity to update when its button
            // was clicked.
            Page::EntityCreate => {
                let state = &mut app.state;
                app.create_entity_form.render(ui, state);
            }
            // The form was filled in with the person to update when their
            // button was clicked.
            Page::PersonUpdate => {
                let state = &mut app.state;
                app.update_person_form.render(ui, state);
            }
            Page::StorelocationCreate => {
                let state = &mut app.state;
                app.create_store_location_form.render(ui, state);
            }
            Page::StorageCreate => {
                let state = &mut app.state;
                app.create_storage_form.render(ui, state);
            }
        });

    // Update central panel rect.
    app.state.central_panel_rect = Rect::from_points(&[
        app.state.top_panel_rect.left_bottom(),
        app.state.bottom_panel_rect.right_top(),
    ]);
}
