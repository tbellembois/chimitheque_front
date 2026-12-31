use crate::api::product::product_select_label;
use base64::{Engine, engine::general_purpose::STANDARD};
use chimitheque_types::{product::Product, producttype::ProductType, unit::Unit};
use egui::{RichText, Vec2};
use egui_phosphor::regular as icons;
use egui_select2::select2::SelectItem;
use egui_taffy::{TuiBuilderLogic, tui};
use elegance::{Accent, Badge, BadgeTone, Button, Theme};
use rust_i18n::t;

use crate::ui::app::App;
use crate::ui::components::card::{
    card_summary_grid_cell, card_summary_grid_style, card_title, card_toggle, field, grid_field,
    list_card, optional_field,
};
use crate::ui::state::{Action, Page};
use crate::utils::{first_char, hint_color};

/// The side of the symbol pictograms in the product card summary.
const SYMBOL_PICTOGRAM_SIZE: f32 = 28.0;

pub fn render_product_label(app: &mut App, ui: &mut egui::Ui, product: Product) {
    let product_id = product.product_id.unwrap_or_default();
    let product_card_shown = app.product_state.product_cards_shown.contains(&product_id);

    list_card(ui).show(ui, |ui| {
        ui.vertical(|ui| {
            // The button to toggle the product card shown state, then the
            // product name, after a star for a bookmarked product, in the
            // amber of the unbookmark button, and its number of storages; its
            // symbol pictograms on the right.
            ui.horizontal(|ui| {
                card_toggle(ui, &mut app.product_state.product_cards_shown, product_id);
                let theme = Theme::current(ui.ctx());
                if product.product_has_bookmark {
                    ui.label(
                        RichText::new(icons::STAR)
                            .color(theme.palette.amber)
                            .size(theme.typography.heading),
                    )
                    .on_hover_text(t!("product_label_bookmarked"));
                }
                // The number of storages, after the name, as in the entity
                // list.
                let storages =
                    product
                        .product_sc
                        .filter(|product_sc| *product_sc > 0)
                        .map(|product_sc| {
                            RichText::new(format!(
                                "[ {}: {product_sc} ]",
                                t!("product_label_storages")
                            ))
                            .color(hint_color(ui))
                        });
                let symbols = product.symbols.as_deref().unwrap_or_default();
                let pictograms_width: f32 = symbols
                    .iter()
                    .map(|_| SYMBOL_PICTOGRAM_SIZE + ui.spacing().item_spacing.x)
                    .sum();
                ui.scope(|ui| {
                    ui.set_max_width((ui.available_width() - pictograms_width).max(0.0));
                    card_title(ui, &product.name.name_label, storages.into_iter().collect());
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for symbol in symbols.iter().rev() {
                        // The GHS pictograms are loaded as `ghs01` to `ghs09`
                        // textures.
                        if let Some(texture) = app.textures.get(&symbol.symbol_label.to_lowercase())
                        {
                            ui.add(
                                egui::Image::new(texture)
                                    .fit_to_exact_size(Vec2::splat(SYMBOL_PICTOGRAM_SIZE)),
                            )
                            .on_hover_text(&symbol.symbol_label);
                        } else {
                            ui.label(&symbol.symbol_label);
                        }
                    }
                });
            });

            // The formula and the CAS number, on one row, in a grid with the
            // same columns in every card, so that the cards of the list line
            // up. Its first column, under the toggle button, is left empty.
            tui(ui, ui.scope_id().with(("product_label_grid", product_id)))
                .reserve_available_width()
                .style(card_summary_grid_style(&[1.0, 1.0]))
                .show(|tui| {
                    // Product empirical formula label.
                    if let Some(empirical_formula) = &product.empirical_formula {
                        tui.style(card_summary_grid_cell(1, 2)).ui(|ui| {
                            grid_field(
                                ui,
                                &t!("product_card_empirical_formula"),
                                empirical_formula.empirical_formula_label.clone(),
                            );
                        });
                    }

                    // Product cas number label.
                    if let Some(cas_number) = &product.cas_number {
                        tui.style(card_summary_grid_cell(1, 3)).ui(|ui| {
                            grid_field(
                                ui,
                                &t!("product_card_cas_number"),
                                cas_number.cas_number_label.clone(),
                            );
                        });
                    }
                });

            // The store locations of its storages, in the bottom right corner
            // of the summary, over the row of the formula and the CAS number,
            // and shown whole on hover.
            if let Some(product_sl) = &product.product_sl
                && !product_sl.is_empty()
            {
                let summary_rect = ui.min_rect();
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(summary_rect)
                        .layout(egui::Layout::right_to_left(egui::Align::Max)),
                    |ui| {
                        ui.add(Badge::new(product_sl.as_str(), BadgeTone::Neutral))
                            .on_hover_text(product_sl.as_str());
                    },
                );
            }

            if product_card_shown {
                ui.separator();

                // Top aligned: centered, the row would take the height of the
                // grid row, set by the label next to this one, and show the
                // buttons in the middle of it. On more lines when they do not
                // fit, for the card to keep the width of its column.
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Min).with_main_wrap(true),
                    |ui| {
                        // Deleting asks for a confirmation, in the product list
                        // page. The backend refuses to delete a product with
                        // storages, archived and history ones included.
                        if app.has_permission(
                            &chimitheque_types::permission::ProtectedItem::Products,
                            product.product_id,
                            &ehttp::Method::DELETE,
                            &app.permissions.clone(),
                        ) && ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::TRASH),
                                    t!("product_label_action_delete").to_string(),
                                )
                                .outline()
                                .accent(Accent::Red),
                            )
                            .clicked()
                        {
                            app.product_state.delete_product =
                                Some((product_id, product.name.name_label.clone()));
                        }

                        if app.has_permission(
                            &chimitheque_types::permission::ProtectedItem::Storages,
                            None,
                            &ehttp::Method::GET,
                            &app.permissions.clone(),
                        ) && ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::PACKAGE),
                                    t!("product_label_action_storages").to_string(),
                                )
                                .outline()
                                .accent(Accent::Blue),
                            )
                            .clicked()
                        {
                            // Show the storages of the product.
                            app.search_form.search_offset = 0;
                            app.search_form.search_product_id = product.product_id;
                            app.search_form.search_storage_id = None;
                            app.storage_state.history_storage_id = None;
                            app.state.action.push_back(Action::GetStorages(false));
                            app.state.active_page = Page::StorageList;
                        }

                        if app.has_permission(
                            &chimitheque_types::permission::ProtectedItem::Storages,
                            None,
                            &ehttp::Method::POST,
                            &app.permissions.clone(),
                        ) && ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::BOX_ARROW_DOWN),
                                    t!("product_label_action_store").to_string(),
                                )
                                .outline()
                                .accent(Accent::Blue),
                            )
                            .clicked()
                        {
                            app.create_storage_form.reset_form();
                            app.create_storage_form.create_storage_product = Some(product.clone());
                            app.state.active_page = Page::StorageCreate;
                        }

                        if app.has_permission(
                            &chimitheque_types::permission::ProtectedItem::Products,
                            // Checked on the backend with `PUT /f/products/{id}`.
                            product.product_id,
                            &ehttp::Method::PUT,
                            &app.permissions.clone(),
                        ) && ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::PENCIL),
                                    t!("product_label_action_edit").to_string(),
                                )
                                .outline()
                                .accent(Accent::Blue),
                            )
                            .clicked()
                        {
                            app.create_product_form.fill_from_product(&product);
                            app.state.active_page = Page::ProductUpdate;
                        }

                        // Replace its data with the one of a PubChem compound:
                        // the PubChem page is opened with this product to
                        // replace, and its name searched.
                        if app.has_permission(
                            &chimitheque_types::permission::ProtectedItem::Products,
                            product.product_id,
                            &ehttp::Method::PUT,
                            &app.permissions.clone(),
                        ) && ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::SWAP),
                                    t!("product_label_action_replace_pubchem").to_string(),
                                )
                                .outline()
                                .accent(Accent::Blue),
                            )
                            .clicked()
                        {
                            app.pubchem_state.replaced_product_widget.selected = vec![SelectItem {
                                id: product.product_id,
                                label: product_select_label(&product),
                            }];
                            app.pubchem_state
                                .pubchem_search
                                .clone_from(&product.name.name_label);
                            app.pubchem_state.pubchem_results_expanded = true;
                            app.state.action.push_back(Action::GetPubchemAutocomplete);
                            app.state.active_page = Page::Pubchem;
                        }

                        // Anyone who reads the products may bookmark one. The
                        // button of a bookmarked product removes its bookmark.
                        let bookmark_button = if product.product_has_bookmark {
                            Button::icon_text(
                                first_char(icons::BOOKMARK),
                                t!("product_label_action_unbookmark").to_string(),
                            )
                            .accent(Accent::Amber)
                        } else {
                            Button::icon_text(
                                first_char(icons::BOOKMARK),
                                t!("product_label_action_bookmark").to_string(),
                            )
                            .outline()
                            .accent(Accent::Blue)
                        };
                        if app.has_permission(
                            &chimitheque_types::permission::ProtectedItem::Bookmarks,
                            None,
                            &ehttp::Method::PUT,
                            &app.permissions.clone(),
                        ) && ui.add(bookmark_button).clicked()
                        {
                            app.state
                                .action
                                .push_back(Action::ToggleBookmark(product_id));
                        }

                        if app.has_permission(
                            &chimitheque_types::permission::ProtectedItem::Storages,
                            None,
                            &ehttp::Method::GET,
                            &app.permissions.clone(),
                        ) && ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::STACK),
                                    t!("product_label_action_stock").to_string(),
                                )
                                .outline()
                                .accent(Accent::Blue),
                            )
                            .clicked()
                        {
                            app.product_state
                                .stock_product_name
                                .clone_from(&product.name.name_label);
                            app.state.action.push_back(Action::GetStock(product_id));
                        }
                    },
                );

                ui.separator();

                // egui gives each horizontal row (a field) the height of a
                // button: fit the rows to their text instead, as the lines of
                // the list fields, so that all the fields are evenly spaced.
                ui.spacing_mut().interact_size.y = 0.0;

                field(ui, &t!("product_card_product_id"), product_id.to_string());

                optional_field(
                    ui,
                    &t!("product_card_synonyms"),
                    product.synonyms.map(|synonyms| {
                        synonyms
                            .into_iter()
                            .map(|synonym| synonym.name_label)
                            .collect::<Vec<_>>()
                            .join(", ")
                    }),
                );
                optional_field(
                    ui,
                    &t!("product_card_product_specificity"),
                    product.product_specificity,
                );

                optional_field(
                    ui,
                    &t!("product_card_linear_formula"),
                    product
                        .linear_formula
                        .map(|linear_formula| linear_formula.linear_formula_label),
                );

                optional_field(
                    ui,
                    &t!("product_card_ce_number"),
                    product.ce_number.map(|ce_number| ce_number.ce_number_label),
                );

                // Identification.
                field(
                    ui,
                    &t!("product_card_product_type"),
                    match product.product_type {
                        ProductType::Chem => t!("create_product_form_product_type_chemical"),
                        ProductType::Bio => t!("create_product_form_product_type_biological"),
                        ProductType::Cons => t!("create_product_form_product_type_consumable"),
                    }
                    .to_string(),
                );
                optional_field(
                    ui,
                    &t!("product_card_category"),
                    product.category.map(|category| category.category_label),
                );
                optional_field(
                    ui,
                    &t!("product_card_tags"),
                    product.tags.map(|tags| {
                        tags.into_iter()
                            .map(|tag| tag.tag_label)
                            .collect::<Vec<_>>()
                            .join(", ")
                    }),
                );

                // Chemical identifiers.
                optional_field(ui, &t!("product_card_product_inchi"), product.product_inchi);
                optional_field(
                    ui,
                    &t!("product_card_product_inchikey"),
                    product.product_inchikey,
                );
                optional_field(
                    ui,
                    &t!("product_card_product_canonical_smiles"),
                    product.product_canonical_smiles,
                );

                // Measures, with their units.
                optional_field(
                    ui,
                    &t!("product_card_product_molecular_weight"),
                    product
                        .product_molecular_weight
                        .map(|value| with_unit(value, product.unit_molecular_weight.as_ref())),
                );
                optional_field(
                    ui,
                    &t!("product_card_product_concentration"),
                    product
                        .product_concentration
                        .map(|value| with_unit(value, product.unit_concentration.as_ref())),
                );
                optional_field(
                    ui,
                    &t!("product_card_product_temperature"),
                    product
                        .product_temperature
                        .map(|value| with_unit(value, product.unit_temperature.as_ref())),
                );
                optional_field(
                    ui,
                    &t!("product_card_physical_state"),
                    product
                        .physical_state
                        .map(|physical_state| physical_state.physical_state_label),
                );
                optional_field(
                    ui,
                    &t!("product_card_classes_of_compound"),
                    product.classes_of_compound.map(|classes| {
                        classes
                            .into_iter()
                            .map(|class| class.class_of_compound_label)
                            .collect::<Vec<_>>()
                            .join(", ")
                    }),
                );

                // Hazards.
                optional_field(
                    ui,
                    &t!("product_card_signal_word"),
                    product
                        .signal_word
                        .map(|signal_word| signal_word.signal_word_label),
                );
                list_field(
                    ui,
                    &t!("product_card_hazard_statements"),
                    product
                        .hazard_statements
                        .unwrap_or_default()
                        .into_iter()
                        .map(|hazard_statement| {
                            format!(
                                "{} {}",
                                hazard_statement.hazard_statement_reference,
                                hazard_statement.hazard_statement_label
                            )
                        }),
                );
                list_field(
                    ui,
                    &t!("product_card_precautionary_statements"),
                    product
                        .precautionary_statements
                        .unwrap_or_default()
                        .into_iter()
                        .map(|precautionary_statement| {
                            format!(
                                "{} {}",
                                precautionary_statement.precautionary_statement_reference,
                                precautionary_statement.precautionary_statement_label
                            )
                        }),
                );
                optional_field(
                    ui,
                    &t!("product_card_product_hs_cmr"),
                    product.product_hs_cmr,
                );
                if product.product_restricted || product.product_radioactive {
                    ui.horizontal(|ui| {
                        if product.product_restricted {
                            ui.add(Badge::new(
                                t!("product_card_product_restricted").to_string(),
                                BadgeTone::Warning,
                            ));
                        }
                        if product.product_radioactive {
                            ui.add(Badge::new(
                                t!("product_card_product_radioactive").to_string(),
                                BadgeTone::Danger,
                            ));
                        }
                    });
                }

                // Formula pictures and documents.
                if let Some(twod_formula) = product.product_twod_formula
                    && !twod_formula.is_empty()
                {
                    // The picture is stored in base64, possibly as a data URL. A
                    // picture that can not be decoded is not shown.
                    let base64 = twod_formula
                        .split_once("base64,")
                        .map_or(twod_formula.as_str(), |(_, data)| data);
                    if let Ok(bytes) = STANDARD.decode(base64) {
                        ui.label(
                            RichText::new(t!("product_card_product_twod_formula_picture"))
                                .italics(),
                        );
                        ui.add(
                            egui::Image::from_bytes(
                                format!("bytes://product_twod_formula_{product_id}"),
                                bytes,
                            )
                            .fit_to_exact_size(Vec2::splat(150.0)),
                        );
                    }
                }
                link_field(
                    ui,
                    &t!("product_card_product_threed_formula_link"),
                    product.product_threed_formula,
                );
                link_field(ui, &t!("product_card_product_msds"), product.product_msds);
                link_field(ui, &t!("product_card_product_sheet"), product.product_sheet);

                // Producer and suppliers.
                optional_field(
                    ui,
                    &t!("product_card_producer_ref"),
                    product.producer_ref.map(|producer_ref| {
                        format!(
                            "{} ({})",
                            producer_ref.producer_ref_label, producer_ref.producer.producer_label
                        )
                    }),
                );
                list_field(
                    ui,
                    &t!("product_card_supplier_refs"),
                    product
                        .supplier_refs
                        .unwrap_or_default()
                        .into_iter()
                        .map(|supplier_ref| {
                            format!(
                                "{} ({})",
                                supplier_ref.supplier_ref_label,
                                supplier_ref.supplier.supplier_label
                            )
                        }),
                );

                // Packaging.
                optional_field(
                    ui,
                    &t!("product_card_product_number_per_carton"),
                    product
                        .product_number_per_carton
                        .map(|number| number.to_string()),
                );
                optional_field(
                    ui,
                    &t!("product_card_product_number_per_bag"),
                    product
                        .product_number_per_bag
                        .map(|number| number.to_string()),
                );

                // Comments.
                optional_field(
                    ui,
                    &t!("product_card_product_disposal_comment"),
                    product.product_disposal_comment,
                );
                optional_field(
                    ui,
                    &t!("product_card_product_remark"),
                    product.product_remark,
                );

                // Creator and availability.
                optional_field(
                    ui,
                    &t!("product_card_person"),
                    Some(product.person.person_email),
                );
                list_field(
                    ui,
                    &t!("product_card_product_availability"),
                    product
                        .product_availability
                        .unwrap_or_default()
                        .into_iter()
                        .map(|entity| entity.entity_name),
                );
            }
        });
    });
}

/// Shows an optional link of a product, when it is set and not empty.
fn link_field(ui: &mut egui::Ui, name: &str, url: Option<String>) {
    if let Some(url) = url
        && !url.is_empty()
    {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(name).italics());
            ui.hyperlink(url);
        });
    }
}

/// Shows a list field of a product, one item per line, when it has items.
fn list_field(ui: &mut egui::Ui, name: &str, items: impl IntoIterator<Item = String>) {
    let mut items = items.into_iter().peekable();
    if items.peek().is_some() {
        ui.label(RichText::new(name).italics());
        for item in items {
            ui.label(format!("  - {item}"));
        }
    }
}

/// Formats a measure with its unit, if any.
fn with_unit(value: f64, unit: Option<&Unit>) -> String {
    match unit {
        Some(unit) => format!("{value} {}", unit.unit_label),
        None => value.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::with_unit;
    use chimitheque_types::unit::Unit;

    #[test]
    fn test_with_unit() {
        let unit = Unit {
            unit_label: "g/mol".to_string(),
            ..Default::default()
        };
        assert_eq!(with_unit(18.015, Some(&unit)), "18.015 g/mol");
        assert_eq!(with_unit(-20.0, None), "-20");
    }
}
