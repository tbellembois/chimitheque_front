use base64::{Engine, engine::general_purpose::STANDARD};
use chimitheque_types::{product::Product, producttype::ProductType, unit::Unit};
use egui::{RichText, Vec2, WidgetText};
use egui_phosphor_icons::icons;
use elegance::{Badge, BadgeTone, Button, Card, Theme};
use rust_i18n::t;

use crate::ui::app::App;
use crate::ui::state::Page;
use crate::utils::first_char;

pub fn render_product_label(
    app: &mut App,
    ui: &mut egui::Ui,
    _frame: &mut eframe::Frame,
    product: Product,
) {
    let product_card_shown = app
        .product_state
        .product_cards_shown
        .contains(&product.product_id.unwrap_or_default());

    Card::new().show(ui, |ui| {
        ui.vertical(|ui| {
            ui.add_sized(
                [ui.available_width(), 0.0],
                egui::Label::new(
                    Theme::current(ui.ctx()).heading_text(product.name.clone().name_label),
                )
                .wrap_mode(egui::TextWrapMode::Truncate),
            );

            egui::Grid::new(format!(
                "product_label_grid_{}",
                product.product_id.unwrap_or_default()
            ))
            .num_columns(3)
            .striped(false)
            .spacing(Vec2 { x: 40.0, y: 0.0 })
            .show(ui, |ui| {
                // Button to toggle the product card shown state.
                if product_card_shown {
                    if ui
                        .add(Button::icon(first_char(&icons::MINUS), String::new()))
                        .clicked()
                    {
                        app.product_state
                            .product_cards_shown
                            .retain(|id| *id != product.product_id.unwrap_or_default());
                    }
                } else if ui
                    .add(Button::icon(first_char(&icons::PLUS), String::new()))
                    .clicked()
                {
                    app.product_state
                        .product_cards_shown
                        .push(product.product_id.unwrap_or_default());
                }

                // Product empirical formula label.
                if let Some(empirical_formula) = &product.empirical_formula {
                    grid_field(
                        ui,
                        &t!("product_card_empirical_formula"),
                        empirical_formula.empirical_formula_label.clone(),
                    );
                } else {
                    ui.label("");
                }

                // Product cas number label.
                if let Some(cas_number) = &product.cas_number {
                    grid_field(
                        ui,
                        &t!("product_card_cas_number"),
                        cas_number.cas_number_label.clone(),
                    );
                } else {
                    ui.label("");
                }

                ui.end_row();

                ui.label("");

                if let Some(product_sc) = product.product_sc {
                    if product_sc > 0 {
                        grid_field(ui, &t!("product_label_storages"), product_sc.to_string());
                    } else {
                        ui.label("");
                    }
                } else {
                    ui.label("");
                }

                if let Some(product_sl) = &product.product_sl
                    && !product_sl.is_empty()
                {
                    ui.add(Badge::new(product_sl.as_str(), BadgeTone::Neutral));
                } else {
                    ui.label("");
                }

                ui.end_row();
            });

            if product_card_shown {
                ui.separator();

                // Top aligned: centered, the row would take the height of the
                // grid row, set by the label next to this one, and show the
                // buttons in the middle of it.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if app.has_permission(
                        &chimitheque_types::permission::ProtectedItem::Storages,
                        None,
                        &ehttp::Method::GET,
                        &app.permissions.clone(),
                    ) && ui
                        .add(Button::icon_text(
                            icons::PACKAGE
                                .fill()
                                .text()
                                .chars()
                                .next()
                                .unwrap_or_default(),
                            t!("product_label_action_storages").to_string(),
                        ))
                        .clicked()
                    {
                        todo!()
                    }

                    if app.has_permission(
                        &chimitheque_types::permission::ProtectedItem::Storages,
                        None,
                        &ehttp::Method::POST,
                        &app.permissions.clone(),
                    ) && ui
                        .add(Button::icon_text(
                            icons::BOX_ARROW_DOWN
                                .fill()
                                .text()
                                .chars()
                                .next()
                                .unwrap_or_default(),
                            t!("product_label_action_store").to_string(),
                        ))
                        .clicked()
                    {
                        todo!()
                    }

                    if app.has_permission(
                        &chimitheque_types::permission::ProtectedItem::Products,
                        // Checked on the backend with `PUT /f/products/{id}`.
                        product.product_id,
                        &ehttp::Method::PUT,
                        &app.permissions.clone(),
                    ) && ui
                        .add(Button::icon_text(
                            icons::PENCIL
                                .fill()
                                .text()
                                .chars()
                                .next()
                                .unwrap_or_default(),
                            t!("product_label_action_edit").to_string(),
                        ))
                        .clicked()
                    {
                        app.create_product_form.fill_from_product(&product);
                        app.state.active_page = Page::ProductUpdate;
                    }

                    // Anyone who reads the products may bookmark one.
                    if app.has_permission(
                        &chimitheque_types::permission::ProtectedItem::Bookmarks,
                        None,
                        &ehttp::Method::PUT,
                        &app.permissions.clone(),
                    ) && ui
                        .add(Button::icon_text(
                            icons::BOOKMARK
                                .fill()
                                .text()
                                .chars()
                                .next()
                                .unwrap_or_default(),
                            t!("product_label_action_bookmark").to_string(),
                        ))
                        .clicked()
                    {
                        todo!()
                    }

                    if app.has_permission(
                        &chimitheque_types::permission::ProtectedItem::Storages,
                        None,
                        &ehttp::Method::GET,
                        &app.permissions.clone(),
                    ) && ui
                        .add(Button::icon_text(
                            icons::STACK
                                .fill()
                                .text()
                                .chars()
                                .next()
                                .unwrap_or_default(),
                            t!("product_label_action_stock").to_string(),
                        ))
                        .clicked()
                    {
                        todo!()
                    }
                });

                ui.separator();

                // egui gives each horizontal row (a field) the height of a
                // button: fit the rows to their text instead, as the lines of
                // the list fields, so that all the fields are evenly spaced.
                ui.spacing_mut().interact_size.y = 0.0;

                field(
                    ui,
                    &t!("product_card_product_id"),
                    product.product_id.unwrap_or_default().to_string(),
                );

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
                if let Some(symbols) = product.symbols
                    && !symbols.is_empty()
                {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t!("product_card_symbols")).italics());
                        for symbol in symbols {
                            // The GHS pictograms are loaded as `ghs01` to `ghs09` textures.
                            if let Some(texture) =
                                app.textures.get(&symbol.symbol_label.to_lowercase())
                            {
                                ui.add(
                                    egui::Image::new(texture).fit_to_exact_size(Vec2::splat(40.0)),
                                )
                                .on_hover_text(symbol.symbol_label);
                            } else {
                                ui.label(symbol.symbol_label);
                            }
                        }
                    });
                }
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
                                format!(
                                    "bytes://product_twod_formula_{}",
                                    product.product_id.unwrap_or_default()
                                ),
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

/// Shows a product field: its name in italics, followed by its value.
fn field(ui: &mut egui::Ui, name: &str, value: impl Into<WidgetText>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(name).italics());
        ui.label(value);
    });
}

/// Shows a product field on a single line, sized to its content: a wrapped
/// field takes the width the grid gives it, and squeezes its value there.
fn grid_field(ui: &mut egui::Ui, name: &str, value: impl Into<WidgetText>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(name).italics());
        ui.label(value);
    });
}

/// Shows an optional text field of a product, when it is set and not empty.
fn optional_field(ui: &mut egui::Ui, name: &str, value: Option<String>) {
    if let Some(value) = value
        && !value.is_empty()
    {
        field(ui, name, value);
    }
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
