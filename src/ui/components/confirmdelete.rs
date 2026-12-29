//! The modal asking the user to confirm deleting an item.

use egui_phosphor::regular as icons;
use elegance::{Accent, Button, Modal};
use rust_i18n::t;

use crate::utils::first_char;

/// Asks the user to confirm deleting the item `pending`, an id with its name,
/// in a modal titled `title` showing `message`.
///
/// `pending` is cleared when the modal is closed. Returns the id of the item
/// once the user confirmed deleting it.
pub fn confirm_delete(
    ui: &egui::Ui,
    id_salt: &str,
    pending: &mut Option<(u64, String)>,
    title: &str,
    message: &str,
) -> Option<u64> {
    let (id, _) = pending.as_ref()?;
    let id = *id;

    let mut open = true;
    let mut confirmed = false;
    let mut cancelled = false;
    Modal::new(id_salt, &mut open)
        .heading(title)
        .header_icon(icons::TRASH)
        .header_accent(Accent::Red)
        .alert(true)
        .show(ui.ctx(), |ui| {
            ui.label(message);
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                confirmed = ui
                    .add(
                        Button::icon_text(
                            first_char(icons::TRASH),
                            t!("delete_action_delete").to_string(),
                        )
                        .accent(Accent::Red),
                    )
                    .clicked();
                cancelled = ui
                    .add(
                        Button::icon_text(
                            first_char(icons::X),
                            t!("delete_action_cancel").to_string(),
                        )
                        .outline(),
                    )
                    .clicked();
            });
        });

    if confirmed || cancelled || !open {
        *pending = None;
    }
    confirmed.then_some(id)
}
