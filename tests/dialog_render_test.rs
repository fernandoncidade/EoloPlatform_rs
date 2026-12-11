// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2025-2026 Fernando Nillsson Cidade
use eolo_rs::core::project::EoloProject;
use eolo_rs::locale::{Language, Localizer};
use eolo_rs::ui::dialogs::{
    AbaSobre, AboutDialog, AuditDialog, ManualDialog, QuickCalcDialog, SettingsDialog, UnitsDialog,
};

#[test]
fn test_render_all_active_dialogs_bilingual() {
    let ctx = egui::Context::default();
    let mut project = EoloProject::default();

    let langs = [Language::PtBr, Language::EnUs];
    let abas = [
        AbaSobre::Sobre,
        AbaSobre::Historico,
        AbaSobre::Clc,
        AbaSobre::Copyright,
        AbaSobre::Eula,
        AbaSobre::Licencas,
        AbaSobre::Avisos,
        AbaSobre::Privacidade,
        AbaSobre::Release,
    ];

    let mut about = AboutDialog::default();
    about.open();
    let mut manual = ManualDialog::default();
    manual.open();
    let mut audit = AuditDialog::default();
    audit.open();
    let mut quick = QuickCalcDialog::default();
    quick.open();
    let mut units = UnitsDialog::default();
    units.open();
    let mut settings = SettingsDialog::default();
    settings.open();

    for lang in langs {
        let loc = Localizer::new(lang);
        for &dark in &[true, false] {
            for &aba in &abas {
                about.aba_ativa = aba;
                let mut out = ctx.run_ui(egui::RawInput::default(), |ctx| {
                    about.show(ctx, &loc, dark);
                });
                out.textures_delta.clear();
            }

            let mut out_m = ctx.run_ui(egui::RawInput::default(), |ctx| {
                manual.show(ctx, &loc, dark);
            });
            out_m.textures_delta.clear();

            let mut out_a = ctx.run_ui(egui::RawInput::default(), |ctx| {
                audit.show(ctx, &loc, dark);
            });
            out_a.textures_delta.clear();

            let mut out_q = ctx.run_ui(egui::RawInput::default(), |ctx| {
                quick.show(ctx, &loc, dark);
            });
            out_q.textures_delta.clear();

            let mut out_u = ctx.run_ui(egui::RawInput::default(), |ctx| {
                units.show(ctx, &loc, dark);
            });
            out_u.textures_delta.clear();

            let mut dark_mut = dark;
            let mut lang_mut = lang;
            let mut out_s = ctx.run_ui(egui::RawInput::default(), |ctx| {
                settings.show(ctx, &mut project, &mut dark_mut, &mut lang_mut);
            });
            out_s.textures_delta.clear();
        }
    }
}

#[test]
fn test_notices_contain_bibliographic_references_and_academic_disclaimers() {
    let assets_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
    let notice_pt = std::fs::read_to_string(assets_dir.join("NOTICES/NOTICE_pt_BR.txt"))
        .expect("read NOTICE_pt_BR.txt");
    let notice_en = std::fs::read_to_string(assets_dir.join("NOTICES/NOTICE_en_US.txt"))
        .expect("read NOTICE_en_US.txt");

    for norm in ["ABNT NBR 6123:2023", "ABNT NBR 8800:2024", "ABNT NBR 6118:2023"] {
        assert!(
            notice_pt.contains(norm),
            "NOTICE_pt_BR.txt deve conter a referência bibliográfica {}",
            norm
        );
        assert!(
            notice_en.contains(norm),
            "NOTICE_en_US.txt must contain bibliographic reference {}",
            norm
        );
    }

    assert!(notice_pt.contains("ESTUDOS ACADÊMICOS"));
    assert!(notice_pt.contains("conferir manualmente"));
    assert!(notice_en.contains("ACADEMIC STUDY"));
    assert!(notice_en.contains("verify all inputs and outputs manually"));
}

#[test]
fn test_all_seven_asset_directories_contain_academic_non_production_disclaimers() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let assets_dir = root.join("src/assets");
    let pt_rel = [
        "ABOUT/ABOUT_pt_BR.txt",
        "ABOUT/History_APP_pt_BR.txt",
        "CLC/CLC_pt_BR - Eolo.txt",
        "COPYRIGHT/AVISO DE COPYRIGHT E MARCAS_pt_BR.txt",
        "EULA/EULA_pt_BR - Eolo.txt",
        "NOTICES/NOTICE_pt_BR.txt",
        "PRIVACY_POLICY/Privacy_Policy_pt_BR.txt",
        "RELEASE/RELEASE NOTES_pt_BR.txt",
    ];

    let en_rel = [
        "ABOUT/ABOUT_en_US.txt",
        "ABOUT/History_APP_en_US.txt",
        "CLC/CLC_en_US - Eolo.txt",
        "COPYRIGHT/COPYRIGHT AND TRADEMARK NOTICE_en_US.txt",
        "EULA/EULA_en_US - Eolo.txt",
        "NOTICES/NOTICE_en_US.txt",
        "PRIVACY_POLICY/Privacy_Policy_en_US.txt",
        "RELEASE/RELEASE NOTES_en_US.txt",
    ];

    let mut pt_assets = Vec::new();
    for rel in pt_rel {
        let txt = std::fs::read_to_string(assets_dir.join(rel))
            .unwrap_or_else(|e| panic!("failed to read {}: {}", rel, e));
        pt_assets.push((rel, txt));
    }
    let mut en_assets = Vec::new();
    for rel in en_rel {
        let txt = std::fs::read_to_string(assets_dir.join(rel))
            .unwrap_or_else(|e| panic!("failed to read {}: {}", rel, e));
        en_assets.push((rel, txt));
    }

    for (name, txt) in &pt_assets {
        let lower = txt.to_lowercase();
        assert!(
            lower.contains("acadêmic"),
            "{} must state academic study purpose",
            name
        );
        assert!(
            lower.contains("erro"),
            "{} must warn about possible errors",
            name
        );
        assert!(
            lower.contains("produção"),
            "{} must state non-production restriction",
            name
        );
        assert!(
            lower.contains("manual") && lower.contains("consolidad"),
            "{} must require manual and consolidated-tool verification",
            name
        );
    }

    for (name, txt) in &en_assets {
        let lower = txt.to_lowercase();
        assert!(
            lower.contains("academic"),
            "{} must state academic study purpose",
            name
        );
        assert!(
            lower.contains("error"),
            "{} must warn about possible errors",
            name
        );
        assert!(
            lower.contains("production"),
            "{} must state non-production restriction",
            name
        );
        assert!(
            lower.contains("manual") && lower.contains("consolidat"),
            "{} must require manual and consolidated-tool verification",
            name
        );
    }

    for eula_rel in ["EULA/EULA_pt_BR - Eolo.txt", "EULA/EULA_en_US - Eolo.txt"] {
        let eula = std::fs::read_to_string(assets_dir.join(eula_rel)).unwrap();
        let char_count = eula.chars().count();
        assert!(char_count < 10_000, "{} exceeds 10,000 chars ({})", eula_rel, char_count);
        let url_count = eula.matches("http://").count() + eula.matches("https://").count();
        assert!(url_count <= 1, "{} exceeds 1 URL limit ({})", eula_rel, url_count);
        let lower = eula.to_lowercase();
        for banned in ["reembolso", "valor pago", "amount paid", "2026.11.8", "marca registra"] {
            assert!(!lower.contains(banned), "{} contains banned term '{}'", eula_rel, banned);
        }
    }

    assert!(root.join("docs/CLA.md").exists(), "docs/CLA.md must exist");
    assert!(root.join("docs/privacy-policy.md").exists(), "docs/privacy-policy.md must exist");
    assert!(!assets_dir.join("COPYRIGHT/AVISO DE COPYRIGHT E MARCA REGISTRA_pt_BR.txt").exists());
    let license_files: Vec<_> = std::fs::read_dir(assets_dir.join("LICENSES"))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("txt"))
        .collect();
    assert_eq!(license_files.len(), 12, "Expected 12 active license files");
}
