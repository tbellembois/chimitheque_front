use egui_phosphor::regular as icons;
use egui_taffy::TuiBuilderLogic;
use elegance::{Button, ButtonSize, Modal};
use rust_i18n::t;

use crate::{
    types::ProductsOrderBy,
    ui::{
        app::App,
        components::{
            card::card_list,
            confirmdelete::confirm_delete,
            orderbar::{group_spacer, order_bar},
            productlabel::render_product_label,
        },
        state::{Action, Page},
    },
    utils::first_char,
};

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    if let Ok(maybe_products_and_count) = app.get_products_and_count()
        && let Some((products, count)) = maybe_products_and_count
    {
        let showing = t!(
            "search_results_showing",
            showing = products.len(),
            total = count,
        );
        // Copied, as the buttons of the bar need the whole app.
        let mut order_by = app.product_state.products_order_by.clone();
        let mut order = app.product_state.products_order.clone();
        if order_bar(
            ui,
            "products_order_bar",
            &showing,
            &mut order_by,
            &[
                (ProductsOrderBy::Name, t!("product_card_name")),
                (ProductsOrderBy::CasNumber, t!("product_card_cas_number")),
                (
                    ProductsOrderBy::EmpiricalFormula,
                    t!("product_card_empirical_formula"),
                ),
            ],
            &mut order,
            |tui| {
                if tui.ui(|ui| {
                    ui.add(
                        Button::icon_text(first_char(icons::EXPORT), t!("export").to_string())
                            .outline()
                            .accent(elegance::Accent::Blue)
                            .size(ButtonSize::Medium),
                    )
                    .clicked()
                }) {
                    app.state.action.push_back(Action::ExportProducts);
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

                // The search form buttons, apart from the list buttons.
                if !app.search_form.is_expanded {
                    group_spacer(tui);
                }

                if !app.search_form.is_expanded
                    && tui.ui(|ui| {
                        ui.add(
                            Button::icon(
                                first_char(icons::ARROWS_OUT),
                                t!("search_form_expand").to_string(),
                            )
                            .outline()
                            .accent(elegance::Accent::Blue)
                            .size(ButtonSize::Medium),
                        )
                        .clicked()
                    })
                {
                    app.search_form.is_expanded = true;
                }

                if !app.search_form.is_expanded
                    && tui.ui(|ui| {
                        ui.add(
                            Button::icon(
                                first_char(icons::ERASER),
                                t!("search_form_action_reset_filter").to_string(),
                            )
                            .outline()
                            .accent(elegance::Accent::Blue)
                            .size(ButtonSize::Medium),
                        )
                        .clicked()
                    })
                {
                    app.search_form.reset_filters();
                    app.state.action.push_back(Action::GetProducts(false));
                }
            },
        ) {
            app.product_state.products_order_by = order_by;
            app.product_state.products_order = order;
            app.state.action.push_back(Action::GetProducts(false));
        }

        ui.add_space(20.0);

        // The filters of the search, as badges that remove them.
        let product_name = products
            .iter()
            .find(|product| {
                product.product_id.is_some()
                    && product.product_id == app.search_form.search_product_id
            })
            .map(|product| product.name.name_label.as_str());
        if app.search_form.render_filter_badges(ui, product_name) {
            app.state.action.push_back(Action::GetProducts(false));
        }

        let loaded = products.len();
        let near_bottom = card_list(ui, "products", products, |ui, product| {
            render_product_label(app, ui, product);
        });

        if near_bottom && !app.state.scrollarea_was_near_bottom && count > 0 {
            // After the loaded ones, some of which may have left the list.
            app.search_form.search_offset = loaded;

            app.state.action.push_back(Action::GetProducts(true));
        }

        app.state.scrollarea_was_near_bottom = near_bottom;
    }

    // The product to delete, once the user confirms it.
    let message = app
        .product_state
        .delete_product
        .as_ref()
        .map(|(_, name)| t!("product_delete_confirm", product = name).to_string())
        .unwrap_or_default();
    if let Some(product_id) = confirm_delete(
        ui,
        "delete_product",
        &mut app.product_state.delete_product,
        &t!("product_delete_title"),
        &message,
    ) {
        app.state
            .action
            .push_back(Action::DeleteProduct(product_id));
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
