pub(crate) mod borrowstorage;
pub(crate) mod createentity;
pub(crate) mod createproduct;
pub(crate) mod createstorage;
pub(crate) mod createstorelocation;
pub(crate) mod search;
pub(crate) mod updateperson;

use egui_select2::select2::{Translations, TranslationsFn};
use rust_i18n::t;

/// The texts of a select in the current locale, with the hint of locale key
/// `hint_key`: the select asks for them each time it is shown, so that they
/// follow a change of the locale.
pub(crate) fn select2_translations(hint_key: &'static str) -> TranslationsFn {
    Box::new(move || Translations {
        loading: t!("select2_loading").to_string(),
        no_results: t!("select2_no_results").to_string(),
        add: t!("select2_add").to_string(),
        new: t!("select2_new").to_string(),
        remove: t!("select2_remove").to_string(),
        load_more: t!("select2_load_more").to_string(),
        multi_valued: t!("select2_multi_valued").to_string(),
        hint: t!(hint_key).to_string(),
    })
}
