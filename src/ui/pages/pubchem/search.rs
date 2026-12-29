use crate::elog;
use crate::ui::app::App;
use crate::ui::components::card::{field, grid_field};
use crate::ui::state::Action;
use crate::utils::{base64_to_egui_texture, first_char};
use egui::RichText;
use egui_phosphor::regular as icons;
use elegance::{Button, ButtonSize, Card};
use rust_i18n::t;

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    ui.vertical_centered(|ui| {
        ui.set_width(300.0);

        ui.horizontal(|ui| {
            let response = ui.add(
                egui::TextEdit::singleline(&mut app.pubchem_state.pubchem_search)
                    .hint_text(t!("pubchem_input_search")),
            );

            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                app.pubchem_state.pubchem_results_expanded = true;
                app.state.action.push_back(Action::GetPubchemAutocomplete);
            }

            ui.add_space(20.0);

            if ui
                .add(
                    Button::icon_text(
                        first_char(icons::MAGNIFYING_GLASS),
                        t!("pubchem_action_search").to_string(),
                    )
                    .accent(elegance::Accent::Green)
                    .size(ButtonSize::Medium),
                )
                .clicked()
            {
                app.pubchem_state.pubchem_results_expanded = true;
                app.state.action.push_back(Action::GetPubchemAutocomplete);
            }
        });

        ui.add_space(20.0);

        if app.pubchem_state.pubchem_results_expanded {
            if let Ok(may_be_pubchem_autocomplete) = app.get_pubchem_autocomplete()
                && let Some(pubchem_autocomplete) = may_be_pubchem_autocomplete
                && let Some(dictionary_terms) = pubchem_autocomplete.dictionary_terms
            {
                ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                    for compound in dictionary_terms.compound {
                        if ui.link(compound.clone()).clicked() {
                            app.pubchem_state.pubchem_search_name_clicked = compound;
                            app.pubchem_state.pubchem_results_expanded = false;
                            app.state.action.push_back(Action::GetPubchemProduct);
                        }
                    }
                });
            }
        } else if let Ok(may_be_pubchem_autocomplete) = app.get_pubchem_autocomplete()
            && may_be_pubchem_autocomplete.is_some()
            && ui
                .add(
                    Button::icon_text(
                        first_char(icons::MAGNIFYING_GLASS),
                        t!("search_pubchem_results_expand").to_string(),
                    )
                    .outline()
                    .accent(elegance::Accent::Blue)
                    .size(ButtonSize::Small),
                )
                .clicked()
        {
            app.pubchem_state.pubchem_results_expanded = true;
        }

        ui.add_space(20.0);

        if let Ok(may_be_pubchem_product) = app.get_pubchem_product()
            && let Some(pubchem_product) = may_be_pubchem_product
        {
            egui::ScrollArea::vertical()
                .id_salt("pubchem_product_scrollarea")
                .show(ui, |ui| {
                    Card::new().show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.style_mut().spacing.item_spacing.y = 15.0;

                            if let Some(twodpicture) = pubchem_product.twodpicture {
                                let ctx = ui.ctx();
                                let mayerr_texture = base64_to_egui_texture(
                                    ctx,
                                    twodpicture.as_str(),
                                    "twodpicture",
                                );

                                if let Ok(texture) = mayerr_texture {
                                    ui.image(&texture);
                                } else {
                                    elog!(error, "texture error");
                                }
                            }

                            if let Some(name) = pubchem_product.name {
                                grid_field(ui, &t!("product_card_name"), name);
                            }

                            if let Some(iupac_name) = pubchem_product.iupac_name {
                                field(ui, &t!("product_card_iupac_name"), iupac_name);
                            }

                            if let Some(molecular_formula) = pubchem_product.molecular_formula {
                                grid_field(
                                    ui,
                                    &t!("product_card_empirical_formula"),
                                    molecular_formula,
                                );
                            }

                            if let Some(cas) = pubchem_product.cas {
                                grid_field(ui, &t!("product_card_cas_number"), cas);
                            }

                            if let Some(ec) = pubchem_product.ec {
                                grid_field(ui, &t!("product_card_ce_number"), ec);
                            }

                            if let Some(synonyms) = pubchem_product.synonyms {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(t!("product_card_synonyms")).italics());
                                    ui.vertical(|ui| {
                                        for synonym in synonyms {
                                            ui.label(synonym);
                                        }
                                    });
                                });
                            }
                        });
                    });
                });
        }
    });
}
