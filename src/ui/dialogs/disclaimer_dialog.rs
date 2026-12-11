// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2025-2026 Fernando Nillsson Cidade
use crate::locale::Localizer;
use crate::ui::dialogs::modeless::screen_rect as get_screen_rect;
use crate::ui::theme::EoloTheme;
use crate::utils::paths::{has_accepted_disclaimer, save_disclaimer_accepted};
use egui::{Align2, Area, Color32, Context, CornerRadius, Frame, Margin, Order, RichText, ScrollArea, Stroke, Window};

#[derive(Debug, Default)]
pub struct DisclaimerDialog {
    pub is_open: bool,
    pub accepted_checkbox: bool,
}

impl DisclaimerDialog {
    pub fn new_for_startup() -> Self {
        Self {
            is_open: !has_accepted_disclaimer(),
            accepted_checkbox: false,
        }
    }

    pub fn show(&mut self, ctx: &Context, loc: &Localizer, dark: bool) {
        if !self.is_open {
            return;
        }

        let screen_rect = get_screen_rect(ctx);
        Area::new(egui::Id::unique("eolo_disclaimer_backdrop"))
            .order(Order::Middle)
            .fixed_pos(screen_rect.min)
            .show(ctx, |ui| {
                let painter = ui.painter();
                painter.rect_filled(screen_rect, 0.0, Color32::from_black_alpha(175));
                ui.allocate_rect(screen_rect, egui::Sense::click_and_drag());
            });

        let title = loc.tr(
            "⚠️ Aviso Técnico Obrigatório e Termos de Uso — Eolo Platform",
            "⚠️ Mandatory Technical Disclaimer & Terms of Use — Eolo Platform",
        );

        Window::new(title)
            .id(egui::Id::unique("eolo_disclaimer_modal"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(false)
            .default_width(680.0)
            .max_width(720.0)
            .frame(
                Frame::window(&ctx.global_style())
                    .fill(EoloTheme::card_bg(dark))
                    .stroke(Stroke::new(1.5, EoloTheme::overpressure_red(dark)))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(16)),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(loc.tr(
                        "FERRAMENTA AUXILIAR E DE ESTUDO — NÃO SUBSTITUI ENGENHEIRO HABILITADO",
                        "AUXILIARY & STUDY TOOL — DOES NOT REPLACE A LICENSED ENGINEER",
                    ))
                    .size(14.0)
                    .strong()
                    .color(EoloTheme::overpressure_red(dark)),
                );
                ui.add_space(6.0);

                ui.label(
                    RichText::new(loc.tr(
                        "Leia atentamente antes de utilizar o Eolo Platform (Referência bibliográfica: ABNT NBR 6123:2023):",
                        "Please read carefully before using Eolo Platform (Bibliographic reference: ABNT NBR 6123:2023):",
                    ))
                    .size(12.5)
                    .color(EoloTheme::text_secondary(dark)),
                );
                ui.add_space(8.0);

                Frame::NONE
                    .fill(if dark { Color32::from_rgb(20, 24, 32) } else { Color32::from_rgb(248, 250, 252) })
                    .stroke(Stroke::new(1.0, EoloTheme::card_stroke(dark)))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ScrollArea::vertical().max_height(270.0).show(ui, |ui| {
                            let items = [
                                (
                                    "1. Não substitui profissional habilitado: este aplicativo não substitui engenheiros civis/estruturais ou outros profissionais legalmente habilitados (CONFEA/CREA/CAU — Leis nº 5.194/1966, nº 6.496/1977 [ART], nº 12.378/2010 [RRT], CP art. 256 e CDC art. 39, VIII).",
                                    "1. Does not replace a licensed professional: this software does not replace legally qualified civil/structural engineers or accredited specialists (CONFEA/CREA/CAU — Brazilian Laws No. 5,194/1966, No. 6,496/1977 [ART], No. 12,378/2010 [RRT]).",
                                ),
                                (
                                    "2. Sem validação profissional abrangente: não é ferramenta profissional plenamente validada, infalível nem adequada, por si só, para fundamentar decisões técnicas definitivas.",
                                    "2. Not a fully validated professional tool: this software is not an infallible or comprehensively validated professional tool adequate on its own to support definitive engineering decisions.",
                                ),
                                (
                                    "3. Finalidade prioritária de estudo e pré-análise: destina-se a estudos acadêmicos, experimentações, testes, verificações preliminares e comparação de resultados (sem reprodução de normas ABNT protegidas).",
                                    "3. Primary study and preliminary purpose: intended primarily for academic study, experimentation, testing, preliminary checks, and result comparison (without reproducing copyrighted ABNT standards).",
                                ),
                                (
                                    "4. Vedação ao uso como ferramenta única em produção: não deve ser utilizado como único instrumento de cálculo, dimensionamento, análise ou validação em obras ou projetos executivos.",
                                    "4. No standalone production reliance: must not be used as the sole calculation, sizing, analysis, or validation tool in projects intended for construction or professional execution.",
                                ),
                                (
                                    "5. Possibilidade de erros e instabilidades: devido ao estágio de desenvolvimento, pode conter erros de codificação, inconsistências matemáticas, limitações de modelagem, instabilidades numéricas e resultados incorretos.",
                                    "5. Potential coding and modeling errors: due to its stage of development, the software may contain coding bugs, mathematical inconsistencies, modeling limitations, instabilities, and incorrect results.",
                                ),
                                (
                                    "6. Conferência independente obrigatória: exige auditoria manual de entradas e saídas, validação de hipóteses normativas e uso complementar de softwares e metodologias consolidadas na Engenharia Civil.",
                                    "6. Mandatory independent verification: requires independent manual verification of inputs and outputs, norm compliance checking, and complementary use of consolidated civil engineering tools.",
                                ),
                            ];

                            for (pt, en) in items {
                                ui.label(
                                    RichText::new(loc.tr(pt, en))
                                        .size(12.0)
                                        .color(EoloTheme::text_primary(dark)),
                                );
                                ui.add_space(6.0);
                            }

                            ui.separator();
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(loc.tr(
                                    "Licenciamento Híbrido: Código-fonte sob GNU AGPLv3 (GitHub) | Binários gratuitos na Microsoft Store sob EULA/CLC próprios (sem interferência sobre liberdades da AGPLv3) | Documentação original e marcas com todos os direitos reservados.",
                                    "Hybrid Licensing: Source code under GNU AGPLv3 (GitHub) | Free Microsoft Store binaries under Store EULA/CLC (without restricting AGPLv3 source freedoms) | Original docs & branding All Rights Reserved.",
                                ))
                                .size(11.5)
                                .color(EoloTheme::accent_blue(dark)),
                            );
                        });
                    });

                ui.add_space(10.0);

                ui.checkbox(
                    &mut self.accepted_checkbox,
                    RichText::new(loc.tr(
                        "Li, compreendi e aceito que esta é uma ferramenta auxiliar sujeita a erros e que resultados exigem conferência independente por profissional habilitado.",
                        "I have read and understand that this is an error-prone auxiliary tool and that all outputs require independent verification by a licensed professional.",
                    ))
                    .size(12.0)
                    .strong(),
                );

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let agree_btn = egui::Button::new(
                        RichText::new(loc.tr("Concordar e Continuar", "Agree and Continue"))
                            .strong(),
                    );
                    if ui.add_enabled(self.accepted_checkbox, agree_btn).clicked() {
                        let _ = save_disclaimer_accepted();
                        self.is_open = false;
                    }

                    ui.add_space(8.0);
                    if ui
                        .button(loc.tr("Recusar e Sair", "Decline and Exit"))
                        .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
    }
}
