use egui::{Color32, Response, Stroke, TextBuffer};
use egui_phosphor::regular as icons;
use egui_select2::select2::EguiSelect2;
use egui_taffy::{
    TuiBuilderLogic,
    taffy::{
        self,
        prelude::{flex, length},
    },
    tui,
};
use elegance::{Accent, Button, ButtonSize, CollapsingSection, SegmentedControl, SegmentedSize};
use rust_i18n::t;
use std::sync::Arc;

use crate::{
    api::symbol::format_suggestion,
    config::{
        APP_CORNER_RADIUS, APP_SIDE_MARGIN, HEADER_BOTTOM_MARGIN, INPUT_FILLED_STROKE,
        SEARCH_FORM_WIDGET_HORIZONTAL_SPACING, SEARCH_FORM_WIDGET_VERTICAL_SPACING,
        SEARCH_FORM_WIDTH, SELECT2_BORDER_WHEN_SELECTED_CORNER_RADIUS,
        SELECT2_BORDER_WHEN_SELECTED_MARGIN, SELECT2_BORDER_WHEN_SELECTED_STROKE,
    },
    types::ProductType,
    ui::components::card::list_card,
    ui::components::listsearch::LIST_SEARCH_DEBOUNCE_DELAY,
    ui::state::{Action, ApplicationState, Page},
    utils::first_char,
};

/// The product types of the product type selector, in the order of its
/// segments.
const SEARCH_PRODUCT_TYPES: [ProductType; 4] = [
    ProductType::All,
    ProductType::Chemical,
    ProductType::Biological,
    ProductType::Consumable,
];

#[derive(Default)]
pub struct SearchForm {
    pub is_expanded: bool,
    pub search_offset: usize,
    pub search_limit: usize,

    pub search_store_location_widget: EguiSelect2,
    pub search_name_widget: EguiSelect2,
    pub search_entity_widget: EguiSelect2,
    pub search_producer_ref_widget: EguiSelect2,
    pub search_signal_word_widget: EguiSelect2,
    pub search_category_widget: EguiSelect2,
    pub search_cas_number_widget: EguiSelect2,
    pub search_empirical_formula_widget: EguiSelect2,
    pub search_hazard_statement_widget: EguiSelect2,
    pub search_precautionary_statement_widget: EguiSelect2,
    pub search_symbol_widget: EguiSelect2,
    pub search_tag_widget: EguiSelect2,

    pub search_part_of_name: String,
    pub search_barecode: String,
    /// Time of the last edit of a text input not searched yet: it is searched
    /// `LIST_SEARCH_DEBOUNCE_DELAY` after it.
    pub search_text_last_edit: Option<f64>,
    pub search_product_cmr: bool,
    pub search_product_to_destroy: bool,
    pub search_product_borrowed: bool,
    pub search_product_type: ProductType,
    /// Id of the only product to show, set after a product is created or
    /// updated; cleared by a new search.
    pub search_product_id: Option<u64>,
}

impl SearchForm {
    pub fn apply_layout(&mut self) {
        let layout = egui_select2::select2::SelectedLayout {
            show_border_when_selected: true,
            border_when_selected_stroke: *SELECT2_BORDER_WHEN_SELECTED_STROKE.get().unwrap_or(
                &Stroke {
                    width: 0.0,
                    color: Color32::TRANSPARENT,
                },
            ),
            border_when_selected_margin: SELECT2_BORDER_WHEN_SELECTED_MARGIN,
            border_when_selected_corner_radius: SELECT2_BORDER_WHEN_SELECTED_CORNER_RADIUS,
        };

        self.search_store_location_widget.selected_layout = layout.clone();
        self.search_name_widget.selected_layout = layout.clone();
        self.search_entity_widget.selected_layout = layout.clone();
        self.search_producer_ref_widget.selected_layout = layout.clone();
        self.search_signal_word_widget.selected_layout = layout.clone();
        self.search_category_widget.selected_layout = layout.clone();
        self.search_cas_number_widget.selected_layout = layout.clone();
        self.search_empirical_formula_widget.selected_layout = layout.clone();
        self.search_hazard_statement_widget.selected_layout = layout.clone();
        self.search_precautionary_statement_widget.selected_layout = layout.clone();
        self.search_symbol_widget.selected_layout = layout.clone();
        self.search_tag_widget.selected_layout = layout;
    }

    /// Shows the first page of results, of the default size.
    pub fn reset_pagination(&mut self) {
        self.search_offset = 0;
        self.search_limit = SEARCH_DEFAULT_LIMIT;
    }

    /// Clears all the search filters, and shows the results from the first one.
    pub fn reset_filters(&mut self) {
        self.search_offset = 0;

        self.search_product_id = None;
        self.search_product_type = ProductType::default();
        self.search_part_of_name = String::new();
        self.search_name_widget.clear_selected_items();
        self.search_barecode = String::new();
        self.search_cas_number_widget.clear_selected_items();
        self.search_empirical_formula_widget.clear_selected_items();
        self.search_producer_ref_widget.clear_selected_items();
        self.search_entity_widget.clear_selected_items();
        self.search_store_location_widget.clear_selected_items();
        self.search_signal_word_widget.clear_selected_items();
        self.search_symbol_widget.clear_selected_items();
        self.search_hazard_statement_widget.clear_selected_items();
        self.search_precautionary_statement_widget
            .clear_selected_items();
        self.search_product_borrowed = false;
        self.search_product_to_destroy = false;
        self.search_product_cmr = false;
    }

    /// The filters chosen with a selection (product type, select2 widgets and
    /// checkboxes), to tell when one changes. The text inputs are not part of
    /// them: they are searched a while after their last edit.
    fn selected_filters(&self) -> (ProductType, [bool; 3], Vec<Vec<Option<u64>>>) {
        (
            self.search_product_type,
            [
                self.search_product_cmr,
                self.search_product_borrowed,
                self.search_product_to_destroy,
            ],
            [
                &self.search_store_location_widget,
                &self.search_name_widget,
                &self.search_entity_widget,
                &self.search_producer_ref_widget,
                &self.search_signal_word_widget,
                &self.search_category_widget,
                &self.search_cas_number_widget,
                &self.search_empirical_formula_widget,
                &self.search_hazard_statement_widget,
                &self.search_precautionary_statement_widget,
                &self.search_symbol_widget,
                &self.search_tag_widget,
            ]
            .iter()
            .map(|widget| widget.selected.iter().map(|item| item.id).collect())
            .collect(),
        )
    }

    pub fn new() -> Self {
        let translations = egui_select2::select2::Translations {
            loading: t!("select2_loading").to_string(),
            no_results: t!("select2_no_results").to_string(),
            add: t!("select2_add").to_string(),
            new: t!("select2_new").to_string(),
            remove: t!("select2_remove").to_string(),
            load_more: t!("select2_load_more").to_string(),
            ..Default::default()
        };

        // We can not set selected_layout as when new is called statics (in config.rs) have not been initialized yet.
        SearchForm {
            search_store_location_widget: EguiSelect2::new(
                Arc::new(|shared_suggestions, limit, offset, query| {
                    crate::api::storelocation::load_suggestions(
                        false,
                        None,
                        shared_suggestions,
                        limit,
                        offset,
                        query,
                    );
                }),
                t!("select2_hint_store_location").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                None,
                None,
            ),
            search_name_widget: EguiSelect2::new(
                Arc::new(crate::api::name::load_suggestions),
                t!("select2_hint_name").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                None,
                None,
            ),
            search_entity_widget: EguiSelect2::new(
                Arc::new(crate::api::entity::load_suggestions),
                t!("select2_hint_entity").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                None,
                None,
            ),
            search_producer_ref_widget: EguiSelect2::new(
                Arc::new(|shared_suggestions, limit, offset, query| {
                    crate::api::producerref::load_suggestions(
                        None,
                        shared_suggestions,
                        limit,
                        offset,
                        query,
                    );
                }),
                t!("select2_hint_producer_ref").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                None,
                None,
            ),
            search_signal_word_widget: EguiSelect2::new(
                Arc::new(crate::api::signalword::load_suggestions),
                t!("select2_hint_signal_word").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                None,
                None,
            ),
            search_category_widget: EguiSelect2::new(
                Arc::new(crate::api::category::load_suggestions),
                t!("select2_hint_category").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                None,
                None,
            ),
            search_cas_number_widget: EguiSelect2::new(
                Arc::new(crate::api::casnumber::load_suggestions),
                t!("select2_hint_cas_number").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                None,
                None,
            ),
            search_empirical_formula_widget: EguiSelect2::new(
                Arc::new(crate::api::empiricalformula::load_suggestions),
                t!("select2_hint_empirical_formula").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                None,
                None,
            ),
            search_hazard_statement_widget: EguiSelect2::new(
                Arc::new(crate::api::hazardstatement::load_suggestions),
                t!("select2_hint_hazard_statement").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                None,
                None,
            ),
            search_precautionary_statement_widget: EguiSelect2::new(
                Arc::new(crate::api::precautionarystatement::load_suggestions),
                t!("select2_hint_precautionary_statement").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                None,
                None,
            ),
            search_symbol_widget: EguiSelect2::new(
                Arc::new(crate::api::symbol::load_suggestions),
                t!("select2_hint_symbol").as_str(),
                Some(translations.clone()),
                Some(Box::new(format_suggestion)),
                None,
                None,
                None,
                None,
            ),
            search_tag_widget: EguiSelect2::new(
                Arc::new(crate::api::tag::load_suggestions),
                t!("select2_hint_tag").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                None,
                None,
            ),

            is_expanded: false,
            search_offset: 0,
            search_limit: SEARCH_DEFAULT_LIMIT,
            search_part_of_name: String::default(),
            search_barecode: String::default(),
            search_text_last_edit: None,
            search_product_cmr: Default::default(),
            search_product_to_destroy: Default::default(),
            search_product_borrowed: Default::default(),
            search_product_type: ProductType::default(),
            search_product_id: None,
        }
    }

    pub fn render(
        &mut self,
        ui: &mut egui::Ui,
        application_state: &mut ApplicationState,
    ) -> Response {
        // Get config values from static OnceLock variables
        let search_form_width = SEARCH_FORM_WIDTH;
        let search_form_widget_vertical_spacing = SEARCH_FORM_WIDGET_VERTICAL_SPACING;

        // Calculate search form outer x margin to center it horizontally. In
        // a window too narrow for it, the form fits the page margins.
        let search_form_outer_x_margin =
            ((application_state.central_panel_rect.width() - search_form_width) / 2.0)
                .max(f32::from(APP_SIDE_MARGIN));

        // Calculate search form size and position (ie. rect).
        let search_form_top_left = application_state.central_panel_rect.left_bottom()
            + egui::vec2(search_form_outer_x_margin, 0.0);
        let search_form_bottom_right = application_state.central_panel_rect.right_top()
            - egui::vec2(search_form_outer_x_margin, 0.0);
        let search_form_rec =
            egui::Rect::from_two_pos(search_form_top_left, search_form_bottom_right);

        application_state.search_rect = search_form_rec;

        // The list shown under the form is fetched again when a selection
        // changes, when the filters are reset, or a while after a text input
        // was last edited.
        let selected_filters = self.selected_filters();
        let mut filters_reset = false;
        let mut text_edited = false;

        // The bottom of the form, when it is expanded.
        let mut form_bottom = None;

        let response = ui.vertical(|ui| {
            ui.scope_builder(egui::UiBuilder::new().max_rect(search_form_rec), |ui| {
                if self.is_expanded {
                    // Compact, like the cards of the lists.
                    let card = list_card(ui).show(ui, |ui| {
                        // The product type, and the buttons of the form.
                        ui.horizontal(|ui| {
                            // The selected segment is the index of the
                            // product type in SEARCH_PRODUCT_TYPES.
                            let mut product_type_index = SEARCH_PRODUCT_TYPES
                                .iter()
                                .position(|product_type| *product_type == self.search_product_type)
                                .unwrap_or_default();
                            ui.add(
                                SegmentedControl::new(
                                    &mut product_type_index,
                                    [
                                        t!("search_form_product_type_all"),
                                        t!("search_form_product_type_chemical"),
                                        t!("search_form_product_type_biological"),
                                        t!("search_form_product_type_consumable"),
                                    ],
                                )
                                .size(SegmentedSize::Medium),
                            );
                            self.search_product_type = SEARCH_PRODUCT_TYPES
                                .get(product_type_index)
                                .copied()
                                .unwrap_or_default();

                            // The Search, reset filter and shrink buttons, on
                            // the right.
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add(
                                            Button::icon_text(
                                                first_char(icons::LIST_MAGNIFYING_GLASS),
                                                t!("search_form_action_search").to_string(),
                                            )
                                            .accent(Accent::Green)
                                            .size(ButtonSize::Medium),
                                        )
                                        .clicked()
                                    {
                                        self.search_offset = 0;
                                        self.search_product_id = None;
                                        application_state
                                            .action
                                            .push_back(Action::GetProducts(false));
                                        // A search from the bookmarks stays among them.
                                        if !matches!(
                                            application_state.active_page,
                                            Page::BookmarkList
                                        ) {
                                            application_state.active_page = Page::ProductList;
                                        }
                                    }

                                    if ui
                                        .add(
                                            Button::icon(
                                                first_char(icons::ERASER),
                                                t!("search_form_action_reset_filter").to_string(),
                                            )
                                            .outline()
                                            .accent(Accent::Blue)
                                            .size(ButtonSize::Medium),
                                        )
                                        .clicked()
                                    {
                                        self.reset_filters();
                                        filters_reset = true;
                                    }

                                    if ui
                                        .add(
                                            Button::icon(
                                                first_char(icons::ARROWS_IN),
                                                t!("search_form_shrink").to_string(),
                                            )
                                            .outline()
                                            .accent(Accent::Blue)
                                            .size(ButtonSize::Medium),
                                        )
                                        .clicked()
                                    {
                                        self.is_expanded = false;
                                    }
                                },
                            );
                        });

                        ui.add_space(search_form_widget_vertical_spacing);

                        // The main search fields, in equal columns. The cells stretch to
                        // the column width, so the widgets only fill `available_width`.
                        tui(ui, ui.scope_id().with("search_form_grid"))
                            .reserve_available_width()
                            .style(search_form_grid_style())
                            .show(|tui| {
                                // part of name
                                tui.ui(|ui| {
                                    filled_frame(ui, !self.search_part_of_name.is_empty(), |ui| {
                                        text_edited |= ui
                                            .add(
                                                egui::TextEdit::singleline(
                                                    &mut self.search_part_of_name,
                                                )
                                                .hint_text(t!("search_input_part_of_name"))
                                                .min_size(egui::vec2(ui.available_width(), 0.0)),
                                            )
                                            .changed();
                                    });
                                });

                                // name
                                tui.ui(|ui| {
                                    self.search_name_widget.configuration.min_size =
                                        egui::vec2(ui.available_width(), 0.0);
                                    self.search_name_widget.ui(ui);
                                });

                                // barecode
                                tui.ui(|ui| {
                                    filled_frame(ui, !self.search_barecode.is_empty(), |ui| {
                                        text_edited |= ui
                                            .add(
                                                egui::TextEdit::singleline(
                                                    &mut self.search_barecode,
                                                )
                                                .hint_text(t!("search_input_barecode")),
                                            )
                                            .changed();
                                    });
                                });

                                // cas number
                                tui.ui(|ui| {
                                    self.search_cas_number_widget.configuration.min_size =
                                        egui::vec2(ui.available_width(), 0.0);
                                    self.search_cas_number_widget.ui(ui);
                                });

                                // empirical formula
                                tui.ui(|ui| {
                                    self.search_empirical_formula_widget.configuration.min_size =
                                        egui::vec2(ui.available_width(), 0.0);
                                    self.search_empirical_formula_widget.ui(ui);
                                });

                                // producer ref
                                tui.ui(|ui| {
                                    self.search_producer_ref_widget.configuration.min_size =
                                        egui::vec2(ui.available_width(), 0.0);
                                    self.search_producer_ref_widget.ui(ui);
                                });
                            });

                        ui.add_space(search_form_widget_vertical_spacing);

                        // Not egui's collapsing header: its opening animation
                        // changes the height of the grid every frame, which
                        // makes egui_taffy discard each of these frames.
                        CollapsingSection::new("advanced_search", t!("advanced_search")).show(
                            ui,
                            |ui| {
                                ui.add_space(search_form_widget_vertical_spacing);

                                // The advanced search fields, in equal columns.
                                tui(ui, ui.scope_id().with("advanced_search_form_grid"))
                                    .reserve_available_width()
                                    .style(search_form_grid_style())
                                    .show(|tui| {
                                        // entity
                                        tui.ui(|ui| {
                                            self.search_entity_widget.configuration.min_size =
                                                egui::vec2(ui.available_width(), 0.0);
                                            self.search_entity_widget.ui(ui);
                                        });

                                        // store location
                                        tui.ui(|ui| {
                                            self.search_store_location_widget
                                                .configuration
                                                .min_size = egui::vec2(ui.available_width(), 0.0);
                                            self.search_store_location_widget.ui(ui);
                                        });

                                        // signal word
                                        tui.ui(|ui| {
                                            self.search_signal_word_widget.configuration.min_size =
                                                egui::vec2(ui.available_width(), 0.0);
                                            self.search_signal_word_widget.ui(ui);
                                        });

                                        // symbol
                                        tui.ui(|ui| {
                                            self.search_symbol_widget.configuration.min_size =
                                                egui::vec2(ui.available_width(), 0.0);
                                            self.search_symbol_widget.ui(ui);
                                        });

                                        // hazard statement
                                        tui.ui(|ui| {
                                            self.search_hazard_statement_widget
                                                .configuration
                                                .min_size = egui::vec2(ui.available_width(), 0.0);
                                            self.search_hazard_statement_widget.ui(ui);
                                        });

                                        // precautionary statement
                                        tui.ui(|ui| {
                                            self.search_precautionary_statement_widget
                                                .configuration
                                                .min_size = egui::vec2(ui.available_width(), 0.0);
                                            self.search_precautionary_statement_widget.ui(ui);
                                        });

                                        // cmr, borrowed and to destroy, in one cell.
                                        tui.ui(|ui| {
                                            ui.horizontal_wrapped(|ui| {
                                                for (checked, label) in [
                                                    (
                                                        &mut self.search_product_cmr,
                                                        t!("search_form_product_cmr"),
                                                    ),
                                                    (
                                                        &mut self.search_product_borrowed,
                                                        t!("search_form_product_borrowed"),
                                                    ),
                                                    (
                                                        &mut self.search_product_to_destroy,
                                                        t!("search_form_product_to_destroy"),
                                                    ),
                                                ] {
                                                    filled_frame(ui, *checked, |ui| {
                                                        ui.add(egui::Checkbox::new(checked, label));
                                                    });
                                                }
                                            });
                                        });
                                    });
                            },
                        );
                    });
                    form_bottom = Some(card.response.rect.bottom());
                }
            });
        });

        // The same margin under the expanded form as above it.
        if let Some(form_bottom) = form_bottom {
            let margin = form_bottom + f32::from(HEADER_BOTTOM_MARGIN) - ui.cursor().top();
            if margin > 0.0 {
                ui.add_space(margin);
            }
        }

        let now = ui.input(|input| input.time);
        if text_edited {
            self.search_text_last_edit = Some(now);
        }
        let text_to_search = match self.search_text_last_edit {
            Some(last_edit) if now - last_edit >= LIST_SEARCH_DEBOUNCE_DELAY => true,
            Some(last_edit) => {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(
                        LIST_SEARCH_DEBOUNCE_DELAY - (now - last_edit),
                    ));
                false
            }
            None => false,
        };

        if filters_reset || text_to_search || self.selected_filters() != selected_filters {
            self.search_text_last_edit = None;
            self.search_offset = 0;
            self.search_product_id = None;
            let action = if matches!(application_state.active_page, Page::StorageList) {
                Action::GetStorages(false)
            } else {
                Action::GetProducts(false)
            };
            application_state.action.push_back(action);
        }

        response.response
    }
}

/// The number of results of a page.
const SEARCH_DEFAULT_LIMIT: usize = 20;

/// The number of columns of the search form grids: the 6 main fields in 2
/// full rows, lined up with the advanced ones.
const SEARCH_FORM_COLUMNS: usize = 3;

/// The `egui_taffy` style of the search form grids: equal columns filling
/// the available width, with cells stretched to the column width.
fn search_form_grid_style() -> taffy::Style {
    taffy::Style {
        display: taffy::Display::Grid,
        grid_template_columns: vec![flex(1.0); SEARCH_FORM_COLUMNS],
        gap: taffy::Size {
            width: length(SEARCH_FORM_WIDGET_HORIZONTAL_SPACING),
            height: length(SEARCH_FORM_WIDGET_VERTICAL_SPACING),
        },
        size: taffy::Size {
            width: taffy::Dimension::percent(1.0),
            height: taffy::Dimension::auto(),
        },
        align_items: taffy::AlignItems::STRETCH,
        justify_items: taffy::AlignItems::STRETCH,
        ..Default::default()
    }
}

/// Shows `add_contents` with the input border, and a margin inside it, when
/// the field is `filled` in, and without a border otherwise.
fn filled_frame<R>(
    ui: &mut egui::Ui,
    filled: bool,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let frame = if filled {
        egui::Frame::new()
            .stroke(INPUT_FILLED_STROKE.get().copied().unwrap_or(Stroke::NONE))
            .inner_margin(egui::Margin::symmetric(5, 5))
    } else {
        egui::Frame::new()
    };
    frame
        .corner_radius(APP_CORNER_RADIUS)
        .show(ui, add_contents)
}
