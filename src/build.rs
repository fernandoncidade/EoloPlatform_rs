// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2025-2026 Fernando Nillsson Cidade
fn main() {
    println!("cargo:rerun-if-changed=src/assets/icons/eolo.ico");
    println!("cargo:rerun-if-changed=src/build.rs");

    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        if std::path::Path::new("src/assets/icons/eolo.ico").exists() {
            res.set_icon("src/assets/icons/eolo.ico");
        }
        res.set(
            "FileDescription",
            "Eolo Platform — Estudo Acadêmico de Ações de Vento (Ref. ABNT NBR 6123:2023)",
        );
        res.set("ProductName", "Eolo Platform");
        res.set(
            "LegalCopyright",
            "Copyright (C) 2025-2026 Fernando Nillsson Cidade",
        );
        if let Err(e) = res.compile() {
            println!(
                "cargo:warning=Aviso ao compilar recurso Windows (PE metadata/icon): {}",
                e
            );
        }
    }
}
