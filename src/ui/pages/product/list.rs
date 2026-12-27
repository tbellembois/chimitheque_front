use egui_phosphor::regular as icons;
use egui_taffy::TuiBuilderLogic;
use elegance::{Accent, Button, ButtonSize, Modal};
use rust_i18n::t;

use crate::{
    types::ProductsOrderBy,
    ui::{
        app::App,
        components::{
            card::card_list,
            orderbar::order_bar,
            productlabel::render_product_label,
            toolbar::{toolbar, toolbar_spacer},
        },
        state::{Action, Page},
    },
    utils::first_char,
};

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    if let Ok(maybe_products_and_count) = app.get_products_and_count()
        && let Some((products, count)) = maybe_products_and_count
    {
        toolbar(ui, "products_toolbar", |tui| {
            if !app.search_form.is_expanded
                && tui.ui(|ui| {
                    ui.add(
                        Button::icon_text(
                            first_char(icons::ARROWS_OUT),
                            t!("search_form_expand").to_string(),
                        )
                        .accent(Accent::Green)
                        .size(ButtonSize::Large),
                    )
                    .clicked()
                })
            {
                app.search_form.is_expanded = true;
            }

            toolbar_spacer(tui);

            if tui.ui(|ui| {
                ui.add(
                    Button::icon_text(first_char(icons::EXPORT), t!("export").to_string())
                        .size(ButtonSize::Medium),
                )
                .clicked()
            }) {
                app.state.action.push_back(Action::ExportProducts);
            }

            if app.has_permission(
                &chimitheque_types::permission::ProtectedItem::Storages,
                None,
                &ehttp::Method::GET,
                &app.permissions.clone(),
            ) && tui.ui(|ui| {
                ui.add(
                    Button::icon_text(
                        first_char(icons::PACKAGE),
                        t!("switch_to_storage_view").to_string(),
                    )
                    .size(ButtonSize::Medium),
                )
                .clicked()
            }) {
                app.storage_state.history_storage_id = None;
                app.state.action.push_back(Action::GetStorages(false));
                app.state.active_page = Page::StorageList;
            }

            if app.has_permission(
                &chimitheque_types::permission::ProtectedItem::Products,
                None,
                &ehttp::Method::POST,
                &app.permissions.clone(),
            ) && tui.ui(|ui| {
                ui.add(
                    Button::icon_text(
                        first_char(icons::MAGIC_WAND),
                        t!("product_create").to_string(),
                    )
                    .size(ButtonSize::Medium),
                )
                .clicked()
            }) {
                // The form holds a product to update: start a new one.
                if app.create_product_form.update_product_id.is_some() {
                    app.create_product_form.reset_form();
                    app.create_product_form.update_product_id = None;
                }
                app.state.active_page = Page::ProductCreate;
            }
        });

        ui.add_space(20.0);

        let showing = t!(
            "search_results_showing",
            showing = app.search_form.search_limit + app.search_form.search_offset,
            total = count,
        );
        if order_bar(
            ui,
            "products_order_bar",
            &showing,
            &mut app.product_state.products_order_by,
            &[
                (ProductsOrderBy::Name, t!("product_card_name")),
                (ProductsOrderBy::CasNumber, t!("product_card_cas_number")),
                (
                    ProductsOrderBy::EmpiricalFormula,
                    t!("product_card_empirical_formula"),
                ),
            ],
            &mut app.product_state.products_order,
        ) {
            app.state.action.push_back(Action::GetProducts(false));
        }

        ui.add_space(20.0);

        let near_bottom = card_list(ui, "products", products, |ui, product| {
            render_product_label(app, ui, product);
        });

        if near_bottom && !app.state.scrollarea_was_near_bottom && count > 0 {
            app.search_form.search_offset += app.search_form.search_limit;

            app.state.action.push_back(Action::GetProducts(true));
        }

        app.state.scrollarea_was_near_bottom = near_bottom;
    }

    // The stock of the product whose compute stock button was clicked, in a
    // popup shown once the backend computed it, until it is closed.
    let mut stock_lock = app
        .product_state
        .stock
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(stock) = stock_lock.as_ref() {
        let mut open = true;
        Modal::new("product_stock", &mut open)
            .heading(format!(
                "{} {}",
                t!("product_stock_title"),
                app.product_state.stock_product_name
            ))
            .header_icon(icons::STACK)
            .show(ui.ctx(), |ui| {
                if stock.is_empty() {
                    ui.label(t!("product_stock_empty"));
                } else {
                    egui::Grid::new("product_stock_grid")
                        .striped(true)
                        .num_columns(2)
                        .show(ui, |ui| {
                            ui.strong(t!("product_stock_store_location"));
                            ui.strong(t!("product_stock_quantity"));
                            ui.end_row();

                            for line in stock {
                                ui.label(
                                    line.store_location
                                        .store_location_full_path
                                        .as_deref()
                                        .unwrap_or(&line.store_location.store_location_name),
                                );
                                // At most 3 decimals: the sums of converted
                                // quantities, e.g. 0.1 + 0.2, are not exact.
                                let quantity = format!("{:.3}", line.quantity);
                                let quantity = quantity.trim_end_matches('0').trim_end_matches('.');
                                ui.label(format!(
                                    "{quantity} {}",
                                    line.unit
                                        .as_ref()
                                        .map_or("", |unit| unit.unit_label.as_str())
                                ));
                                ui.end_row();
                            }
                        });
                }
            });
        if !open {
            *stock_lock = None;
        }
    }
}
