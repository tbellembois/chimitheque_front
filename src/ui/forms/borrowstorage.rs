//! Borrow storage form, shown in a modal dialog.
use egui::TextBuffer;
use egui_phosphor::regular as icons;
use egui_select2::select2::{Configuration, EguiSelect2};
use elegance::{Accent, Button, Modal};
use rust_i18n::t;
use std::sync::Arc;

use crate::{
    ui::{
        forms::createproduct::{error_badge, select2_selected_layout},
        state::{Action, ApplicationState},
        validators,
    },
    utils::first_char,
};

pub struct BorrowStorageForm {
    /// Storage to lend, with its description, while the form is shown.
    pub borrow_storage: Option<(u64, String)>,
    pub borrow_storage_borrower_widget: EguiSelect2,
    pub borrow_storage_comment: String,

    /// Validation error of the borrower, shown when the user clicks Borrow.
    pub borrower_error: Option<String>,
}

impl BorrowStorageForm {
    #[must_use]
    pub fn new() -> Self {
        BorrowStorageForm {
            borrow_storage: None,
            // Its loader lists the people of the entity of the storage, set
            // by `open`.
            borrow_storage_borrower_widget: EguiSelect2::new(
                Arc::new(|_, _, _, _| ()),
                t!("select2_hint_borrower").as_str(),
                Some(egui_select2::select2::Translations {
                    loading: t!("select2_loading").to_string(),
                    no_results: t!("select2_no_results").to_string(),
                    add: t!("select2_add").to_string(),
                    new: t!("select2_new").to_string(),
                    remove: t!("select2_remove").to_string(),
                    load_more: t!("select2_load_more").to_string(),
                    multi_valued: t!("select2_multi_valued").to_string(),
                    ..Default::default()
                }),
                None,
                None,
                None,
                Some(Configuration {
                    multiple: false,
                    read_only: true,
                    ..Default::default()
                }),
                None,
            ),
            borrow_storage_comment: String::new(),
            borrower_error: None,
        }
    }

    /// Shows the form, cleared, to lend the storage `storage_id`, described by
    /// `description`, to a person of the entity `entity_id`.
    pub fn open(&mut self, storage_id: u64, description: String, entity_id: Option<u64>) {
        *self = Self::new();
        self.borrow_storage_borrower_widget.selected_layout = select2_selected_layout();
        self.borrow_storage_borrower_widget.load_suggestions =
            Arc::new(move |shared_suggestions, limit, offset, query| {
                crate::api::people::load_suggestions(
                    entity_id,
                    shared_suggestions,
                    limit,
                    offset,
                    query,
                );
            });
        self.borrow_storage = Some((storage_id, description));
    }

    /// Renders the form in a modal dialog while a storage is to lend: the
    /// borrower, required, a comment, and the Cancel and Borrow buttons.
    pub fn render(&mut self, ctx: &egui::Context, application_state: &mut ApplicationState) {
        let Some((storage_id, description)) = self.borrow_storage.clone() else {
            return;
        };

        let mut open = true;
        Modal::new("borrow_storage", &mut open)
            .heading(t!("borrow_storage_form_title").to_string())
            .subtitle(description)
            .header_icon(icons::HAND_ARROW_DOWN)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(icons::ASTERISK);
                    self.borrow_storage_borrower_widget.configuration.min_size =
                        egui::vec2(ui.available_width(), 0.0);
                    self.borrow_storage_borrower_widget.ui(ui);
                });

                ui.add(
                    egui::TextEdit::multiline(&mut self.borrow_storage_comment)
                        .hint_text(t!("borrow_storage_form_comment"))
                        .desired_width(f32::INFINITY),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    if ui
                        .add(
                            Button::icon_text(
                                first_char(icons::HAND_ARROW_DOWN),
                                t!("borrow_storage_form_action_borrow").to_string(),
                            )
                            .accent(Accent::Green),
                        )
                        .clicked()
                    {
                        let borrower = self.borrow_storage_borrower_widget.selected.first();
                        match validators::borrower::validate(borrower.and_then(|item| item.id)) {
                            Ok(borrower_id) => {
                                application_state.action.push_back(Action::ToggleBorrowing {
                                    storage_id,
                                    borrower_id,
                                    borrower_email: borrower
                                        .map(|item| item.label.clone())
                                        .unwrap_or_default(),
                                    comment: self.borrow_storage_comment.trim().to_string(),
                                });
                                self.borrow_storage = None;
                            }
                            Err(error) => self.borrower_error = Some(error),
                        }
                    }

                    if ui
                        .add(
                            Button::icon_text(
                                first_char(icons::X),
                                t!("borrow_storage_form_action_cancel").to_string(),
                            )
                            .outline(),
                        )
                        .clicked()
                    {
                        self.borrow_storage = None;
                    }

                    if let Some(error) = &self.borrower_error {
                        error_badge(ui, error);
                    }
                });
            });

        if !open {
            self.borrow_storage = None;
        }
    }
}
