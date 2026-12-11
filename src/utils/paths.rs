// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2025-2026 Fernando Nillsson Cidade
use std::path::PathBuf;

/// Resolve um caminho relativo dentro de `src/assets` (em desenvolvimento)
/// ou `assets` (em distribuição instalada).
pub fn resolver_caminho_asset(relativo: &str) -> Option<PathBuf> {
    let mut candidatos = Vec::new();

    if let Ok(cwd) = std::env::current_dir() {
        candidatos.push(cwd.join("src").join("assets").join(relativo));
        candidatos.push(cwd.join("assets").join(relativo));
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            candidatos.push(exe_dir.join("assets").join(relativo));
            candidatos.push(exe_dir.join("src").join("assets").join(relativo));
            if let Some(p1) = exe_dir.parent() {
                candidatos.push(p1.join("src").join("assets").join(relativo));
                candidatos.push(p1.join("assets").join(relativo));
                if let Some(p2) = p1.parent() {
                    candidatos.push(p2.join("src").join("assets").join(relativo));
                    candidatos.push(p2.join("assets").join(relativo));
                    if let Some(p3) = p2.parent() {
                        candidatos.push(p3.join("src").join("assets").join(relativo));
                        candidatos.push(p3.join("assets").join(relativo));
                    }
                }
            }
        }
    }

    if let Some(manifest_dir) = option_env!("CARGO_MANIFEST_DIR") {
        let base = PathBuf::from(manifest_dir);
        candidatos.push(base.join("src").join("assets").join(relativo));
        candidatos.push(base.join("assets").join(relativo));
    }

    candidatos.into_iter().find(|p| p.exists())
}

/// Caminho local do arquivo de ciência do termo de uso acadêmico/auxiliar (`%APPDATA%\EoloPlatform\disclaimer_ack.json`).
pub fn get_disclaimer_ack_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .or_else(|| std::env::var_os("HOME"))?;
    Some(
        PathBuf::from(base)
            .join("EoloPlatform")
            .join("disclaimer_ack.json"),
    )
}

/// Indica se o usuário já confirmou ciência das limitações técnicas e do aviso acadêmico/auxiliar.
/// Em suítes de testes (`cfg!(test)`) ou quando `EOLO_SKIP_DISCLAIMER=1`, retorna `true`.
pub fn has_accepted_disclaimer() -> bool {
    if cfg!(test) {
        return true;
    }
    if let Ok(skip) = std::env::var("EOLO_SKIP_DISCLAIMER") {
        let trimmed = skip.trim();
        if trimmed == "1" || trimmed.eq_ignore_ascii_case("true") {
            return true;
        }
    }
    let Some(path) = get_disclaimer_ack_path() else {
        return false;
    };
    let Ok(content) = std::fs::read_to_string(path) else {
        return false;
    };
    content.contains("\"accepted\":true") || content.contains("\"accepted\": true")
}

/// Persiste localmente a confirmação de ciência do termo técnico no primeiro uso.
pub fn save_disclaimer_accepted() -> std::io::Result<()> {
    let Some(path) = get_disclaimer_ack_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let payload = format!(
        "{{\"accepted\": true, \"version\": \"{}\"}}",
        env!("CARGO_PKG_VERSION")
    );
    std::fs::write(path, payload)
}
