use egui::RichText;
use egui_phosphor::regular as icons;
use egui_taffy::{TuiBuilderLogic, tui};
use elegance::{Accent, Button, ButtonSize};
use rust_i18n::t;

use crate::{
    types::ProductsOrderBy,
    ui::{
        app::App,
        components::{card::card_list_grid_style, productlabel::render_product_label},
        state::{Action, Page},
    },
    utils::first_char,
};

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    if let Ok(maybe_products_and_count) = app.get_products_and_count()
        && let Some((products, count)) = maybe_products_and_count
    {
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 32.0),
            egui::Layout::right_to_left(egui::Align::TOP),
            |ui| {
                if app.has_permission(
                    &chimitheque_types::permission::ProtectedItem::Products,
                    None,
                    &ehttp::Method::POST,
                    &app.permissions.clone(),
                ) && ui
                    .add(
                        Button::icon_text(
                            first_char(icons::MAGIC_WAND),
                            t!("product_create").to_string(),
                        )
                        .size(ButtonSize::Medium),
                    )
                    .clicked()
                {
                    // The form holds a product to update: start a new one.
                    if app.create_product_form.update_product_id.is_some() {
                        app.create_product_form.reset_form();
                        app.create_product_form.update_product_id = None;
                    }
                    app.state.active_page = Page::ProductCreate;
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
                            t!("switch_to_storage_view").to_string(),
                        )
                        .size(ButtonSize::Medium),
                    )
                    .clicked()
                {
                    app.state.action.push_back(Action::GetStorages(false));
                    app.state.active_page = Page::StorageList;
                }

                if ui
                    .add(
                        Button::icon_text(first_char(icons::EXPORT), t!("export").to_string())
                            .size(ButtonSize::Medium),
                    )
                    .clicked()
                {
                    app.state.action.push_back(Action::ExportProducts);
                }

                ui.add_space(20.0);

                if !app.search_form.is_expanded
                    && ui
                        .add(
                            Button::icon_text(
                                first_char(icons::ARROWS_OUT),
                                t!("search_form_expand").to_string(),
                            )
                            .accent(Accent::Green)
                            .size(ButtonSize::Large),
                        )
                        .clicked()
                {
                    app.search_form.is_expanded = true;
                }
            },
        );

        ui.add_space(20.0);

        ui.horizontal(|ui| {
            let showing_products = app.search_form.search_limit + app.search_form.search_offset;
            let total_products = count;

            ui.label(t!(
                "search_results_showing",
                showing = showing_products,
                total = total_products,
            ));

            ui.add_space(20.0);

            ui.label(RichText::new(t!("order_by")).underline());

            ui.add_space(20.0);

            if ui
                .selectable_value(
                    &mut app.product_state.products_order_by,
                    ProductsOrderBy::Name,
                    t!("product_card_name"),
                )
                .clicked()
            {
                app.state.action.push_back(Action::GetProducts(false));
            }

            if ui
                .selectable_value(
                    &mut app.product_state.products_order_by,
                    ProductsOrderBy::CasNumber,
                    t!("product_card_cas_number"),
                )
                .clicked()
            {
                app.state.action.push_back(Action::GetProducts(false));
            }

            if ui
                .selectable_value(
                    &mut app.product_state.products_order_by,
                    ProductsOrderBy::EmpiricalFormula,
                    t!("product_card_empirical_formula"),
                )
                .clicked()
            {
                app.state.action.push_back(Action::GetProducts(false));
            }

            ui.add_space(20.0);

            if ui
                .selectable_value(
                    &mut app.product_state.products_order,
                    crate::types::GenericOrder::Asc,
                    t!("order_asc"),
                )
                .clicked()
            {
                app.state.action.push_back(Action::GetProducts(false));
            }

            if ui
                .selectable_value(
                    &mut app.product_state.products_order,
                    crate::types::GenericOrder::Desc,
                    t!("order_desc"),
                )
                .clicked()
            {
                app.state.action.push_back(Action::GetProducts(false));
            }
        });

        ui.add_space(20.0);

        let output = egui::ScrollArea::vertical()
            .id_salt("products_scrollarea")
            .show(ui, |ui| {
                // The cards, in columns of the same width.
                tui(ui, ui.scope_id().with("products_grid"))
                    .reserve_available_width()
                    .style(card_list_grid_style())
                    .show(|tui| {
                        for product in products {
                            tui.ui(|ui| render_product_label(app, ui, product.clone()));
                        }
                    });
            });
        let offset = output.state.clamped_offset().y;
        let max_offset = output.content_size.y - output.inner_rect.height();
        let near_bottom = offset >= max_offset - 50.0;

        if near_bottom && !app.state.scrollarea_was_near_bottom && count > 0 {
            app.search_form.search_offset += app.search_form.search_limit;

            app.state.action.push_back(Action::GetProducts(true));
        }

        app.state.scrollarea_was_near_bottom = near_bottom;
    }
}
