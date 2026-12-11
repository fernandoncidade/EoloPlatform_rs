# Observações Técnicas / Technical Notes — Eolo Platform

<p align="center">
  <b>Selecione o idioma / Select language:</b><br>
  <a href="#ptbr">🇧🇷 Português (BR)</a> | <a href="#enus">🇺🇸 English (US)</a>
</p>

---

## <a id="ptbr"></a>🇧🇷 Português (BR)

<details>
<summary><b>Clique para expandir / recolher as observações técnicas em português</b></summary><br>

# Eolo Platform — Notas de Engenharia de Software, Compilação e Empacotamento

Versão documentada: `2026.12.10.0`  
**Data:** `10 de dezembro de 2026`  
**Autor:** Fernando Nillsson Cidade (`linceu_lighthouse@outlook.com`)  

---

### 1. Isolamento dos Diretórios de Compilação (`.cargo/config.toml`)
Para preservar a raiz do repositório limpa e evitar dispersão de artefatos intermediários do compilador `rustc` (Rust Edição 2024 / Cargo 1.100.0):
- A configuração do Cargo (`.cargo/config.toml`) redireciona o diretório de destino (`target-dir`) da aplicação principal para a pasta `builds/eolo/`;
- O utilitário auxiliar `version/` compila de forma isolada em `builds/version/`;
- A suíte completa de testes em `tests/` é compilada e executada em build única isolada em `builds/suite/` (via tarefa **Compilar e Executar Suite** em `.vscode/tasks.json`, sem geração de distribuição externa).
- Os binários executáveis otimizados em modo release são gerados em:
  - `builds/eolo/release/eolo.exe` (Aplicativo desktop principal com GUI)
  - `builds/eolo/release/eolo-cli.exe` (Utilitário autônomo de linha de comando)

---

### 2. Recursos Win32, Metadados PE e Ícones (`src/build.rs`)
- O arquivo `src/build.rs` utiliza a biblioteca `winres` para compilar o ícone oficial multi-resolução (`src/assets/icons/eolo.ico`) diretamente na tabela de recursos PE (*Portable Executable*) do Windows;
- O `build.rs` também estampa metadados formais no cabeçalho binário (Versão `2026.12.10.0`, Copyright de Fernando Nillsson Cidade, Descrição do Produto e Nome da Empresa);
- Em tempo de execução, a função `carregar_icone_janela()` (`src/utils/icons.rs`) carrega o ícone oficial a partir do disco e condiciona o fallback em memória (`include_bytes!`) à feature opcional `official-branding`, permitindo que *forks* sob GNU AGPLv3 compilem sem ativos de marca reservados.

---

### 3. Registro do AppUserModelID no Windows 11
- Para garantir que o Eolo Platform seja reconhecido de forma única pelo Windows Shell e pela Barra de Tarefas do Windows 11, o ponto de entrada `src/main.rs` executa a chamada Win32:
  ```rust
  SetCurrentProcessExplicitAppUserModelID("fernandoncidade.EoloPlatform")
  ```
- Essa configuração assegura o agrupamento correto de janelas, a exibição do ícone de alta densidade e a fixação estável de atalhos.

---

### 4. Empacotamento Inno Setup 7 (`library/EoloPlatform.iss`), `AppxManifest.xml` e Distribuição Limpa
- O instalador oficial para Windows é gerado através do script `library/EoloPlatform.iss` compilado com o Inno Setup 7 (`ISCC.exe`), enquanto o manifesto MSIX reside em `library/AppxManifest.xml` e os textos institucionais de listagem em `library/EoloPlatform_rs.txt`;
- O instalador embute o ícone oficial (`src/assets/icons/eolo.ico`), associa a extensão de arquivos de projeto `.eolo`, cadastra o `AppUserModelID` nos atalhos da Área de Trabalho e do Menu Iniciar, e empacota exclusivamente os recursos necessários;
- O script `scripts/gerar_distribuicao_limpa.ps1` gera distribuições local (`builds/eolo/distribuicao`) e externa (`D:\MISCELANEAS\VSCode\Eolo\EoloPlatform`) enxutas contendo somente os binários (`eolo.exe`, `eolo-cli.exe`), `src/assets/icons/eolo.ico`, os textos bilíngues em `src/assets/` e as 12 licenças ativas de `src/assets/LICENSES/`.

---

### 5. Sincronização de Versão (`version/`)
- A pasta `version/` contém um utilitário dedicado em Rust (Edição 2024 / Cargo 1.100.0, compilado em `builds/version/`) para validação e auditoria da numeração de versão em todos os arquivos de configuração, código, documentação e nos artefatos de `library/` (`library/EoloPlatform_rs.txt`, `library/AppxManifest.xml` e `library/EoloPlatform.iss`):
  ```powershell
  cargo run --manifest-path version/Cargo.toml --target-dir builds/version -- --check .
  ```

</details>

---

## <a id="enus"></a>🇺🇸 English (US)

<details>
<summary><b>Click to expand / collapse the technical notes in English</b></summary><br>

# Eolo Platform — Software Engineering, Build, and Packaging Notes

Documented version: `2026.12.10.0`  
**Date:** `December 10, 2026`  
**Author:** Fernando Nillsson Cidade (`linceu_lighthouse@outlook.com`)  

---

### 1. Isolated Build Target Directory (`.cargo/config.toml`)
To keep the source tree clean and avoid cluttering intermediate compiler artifacts (`rustc` Edition 2024 / Cargo 1.100.0):
- Cargo configuration (`.cargo/config.toml`) redirects the main application `target-dir` to `builds/eolo/`;
- The auxiliary `version/` utility builds separately into `builds/version/`;
- The full test suite in `tests/` compiles and runs in a single isolated build at `builds/suite/` (via the **Compilar e Executar Suite** VS Code task, with no external distribution).
- Optimized production release binaries are produced at:
  - `builds/eolo/release/eolo.exe` (Main desktop GUI application)
  - `builds/eolo/release/eolo-cli.exe` (Headless command-line utility)

---

### 2. Win32 Resources, PE Metadata, and Icons (`src/build.rs`)
- The `src/build.rs` build script uses `winres` to compile the official multi-resolution icon (`src/assets/icons/eolo.ico`) directly into the Windows Portable Executable (PE) resource table;
- `build.rs` embeds formal metadata into the binary header (Version `2026.12.10.0`, Copyright by Fernando Nillsson Cidade, Product Description, and Company Name);
- At runtime, `carregar_icone_janela()` (`src/utils/icons.rs`) loads the icon from disk and gates the in-memory `include_bytes!` fallback behind the optional `official-branding` feature so AGPLv3 forks build cleanly without reserved brand icons.

---

### 3. Windows Shell AppUserModelID Registration
- To ensure unique identification by the Windows 11 Taskbar and Explorer Shell, the entry point in `src/main.rs` invokes the native Win32 API:
  ```rust
  SetCurrentProcessExplicitAppUserModelID("fernandoncidade.EoloPlatform")
  ```
- This guarantees proper window grouping, crisp titlebar and taskbar icon rendering, and reliable shortcut pinning behavior.

---

### 4. Inno Setup 7 Packaging (`library/EoloPlatform.iss`), `AppxManifest.xml` & Clean Distribution
- The traditional Windows installer is produced from `library/EoloPlatform.iss` using Inno Setup 7 (`ISCC.exe`), while the MSIX manifest resides in `library/AppxManifest.xml` and store listing metadata in `library/EoloPlatform_rs.txt`;
- The installer bundles the high-resolution icon (`src/assets/icons/eolo.ico`), associates `.eolo` project files, registers the `AppUserModelID` on Desktop and Start Menu shortcuts, and packages strictly required resources;
- `scripts/gerar_distribuicao_limpa.ps1` produces minimal local (`builds/eolo/distribuicao`) and external (`D:\MISCELANEAS\VSCode\Eolo\EoloPlatform`) distributions containing only the binaries (`eolo.exe`, `eolo-cli.exe`), `src/assets/icons/eolo.ico`, the bilingual texts in `src/assets/`, and the 12 active licenses in `src/assets/LICENSES/`.

---

### 5. Version Synchronization (`version/`)
- The `version/` directory contains a dedicated Rust CLI tool (Edition 2024 / Cargo 1.100.0, built in `builds/version/`) that audits and synchronizes version numbers across all configuration files, source code, documentation, and `library/` artifacts (`library/EoloPlatform_rs.txt`, `library/AppxManifest.xml`, and `library/EoloPlatform.iss`):
  ```powershell
  cargo run --manifest-path version/Cargo.toml --target-dir builds/version -- --check .
  ```

</details>

**Root Path:** `EoloPlatform_rs`

```
SECURITY.md
README.md
OBSERVACAO.md
MANUAL.md
LICENSE
CONTRIBUTING.md
CODE_OF_CONDUCT.md
.gitignore
.gitattributes
Cargo.lock
```

**Root Path:** `EoloPlatform_rs\src`

```
├── 📁 assets
│   ├── 📁 ABOUT
│   │   ├── 📄 ABOUT_en_US.txt
│   │   ├── 📄 ABOUT_pt_BR.txt
│   │   ├── 📄 History_APP_en_US.txt
│   │   └── 📄 History_APP_pt_BR.txt
│   ├── 📁 CLC
│   │   ├── 📄 CLC_en_US - Eolo.txt
│   │   └── 📄 CLC_pt_BR - Eolo.txt
│   ├── 📁 COPYRIGHT
│   │   ├── 📄 AVISO DE COPYRIGHT E MARCAS_pt_BR.txt
│   │   └── 📄 COPYRIGHT AND TRADEMARK NOTICE_en_US.txt
│   ├── 📁 EULA
│   │   ├── 📄 EULA_en_US - Eolo.txt
│   │   └── 📄 EULA_pt_BR - Eolo.txt
│   ├── 📁 LICENSES
│   │   ├── 📄 Apache License Version 2.0.txt
│   │   ├── 📄 BSD License Clause-2.txt
│   │   ├── 📄 BSD License Clause-3.txt
│   │   ├── 📄 Boost Software License 1.0.txt
│   │   ├── 📄 GNU AFFERO GENERAL PUBLIC LICENSE Version3.txt
│   │   ├── 📄 ISC LICENSE.txt
│   │   ├── 📄 MIT License.txt
│   │   ├── 📄 SIL Open Font License 1.1.txt
│   │   ├── 📄 SQLite Is Public Domain.txt
│   │   ├── 📄 Ubuntu Font Licence 1.0.txt
│   │   ├── 📄 Unicode License v3.txt
│   │   └── 📄 Zlib License.txt
│   ├── 📁 NOTICES
│   │   ├── 📄 NOTICE_en_US.txt
│   │   └── 📄 NOTICE_pt_BR.txt
│   ├── 📁 PRIVACY_POLICY
│   │   ├── 📄 Privacy_Policy_en_US.txt
│   │   └── 📄 Privacy_Policy_pt_BR.txt
│   ├── 📁 RELEASE
│   │   ├── 📄 RELEASE NOTES_en_US.txt
│   │   └── 📄 RELEASE NOTES_pt_BR.txt
│   └── 📁 icons
│       ├── 📄 eolo.ico
│       ├── 🖼️ eolo.png
│       ├── 🖼️ eolo_1080-1080.png
│       ├── 🖼️ eolo_1440-2160.png
│       ├── 🖼️ eolo_150-150.png
│       ├── 🖼️ eolo_1919-1079.png
│       ├── 🖼️ eolo_1920-1080.png
│       ├── 🖼️ eolo_2160-2160.png
│       ├── 🖼️ eolo_300-300.png
│       ├── 🖼️ eolo_3840-2160.png
│       ├── 🖼️ eolo_584-800.png
│       └── 🖼️ eolo_71-71.png
├── 📁 core
│   ├── 🦀 mod.rs
│   ├── 🦀 project.rs
│   ├── 🦀 scenarios.rs
│   └── 🦀 types.rs
├── 📁 data
│   ├── 🦀 database.rs
│   └── 🦀 mod.rs
├── 📁 engine
│   ├── 🦀 cpe_cpi_tables.rs
│   ├── 🦀 envelopes.rs
│   ├── 🦀 factors_s1_s2_s3.rs
│   ├── 🦀 isopleth_map.rs
│   ├── 🦀 math3d.rs
│   ├── 🦀 mod.rs
│   └── 🦀 wind_core.rs
├── 📁 locale
│   ├── 🦀 manual.rs
│   ├── 🦀 mod.rs
│   └── 🦀 translations.rs
├── 📁 reports
│   ├── 🦀 memorial_generator.rs
│   └── 🦀 mod.rs
├── 📁 ui
│   ├── 📁 dialogs
│   │   ├── 🦀 about_dialog.rs
│   │   ├── 🦀 audit_dialog.rs
│   │   ├── 🦀 disclaimer_dialog.rs
│   │   ├── 🦀 manual_dialog.rs
│   │   ├── 🦀 mod.rs
│   │   ├── 🦀 modeless.rs
│   │   ├── 🦀 quick_calc_dialog.rs
│   │   ├── 🦀 settings_dialog.rs
│   │   └── 🦀 units_dialog.rs
│   ├── 📁 tabs
│   │   ├── 🦀 mod.rs
│   │   ├── 🦀 tab1_location.rs
│   │   ├── 🦀 tab2_geometry.rs
│   │   ├── 🦀 tab3_openings.rs
│   │   ├── 🦀 tab4_canvas.rs
│   │   └── 🦀 tab5_memorial.rs
│   ├── 🦀 app.rs
│   ├── 🦀 menu_bar.rs
│   ├── 🦀 mod.rs
│   ├── 🦀 theme.rs
│   └── 🦀 toolbar.rs
├── 📁 utils
│   ├── 🦀 icons.rs
│   ├── 🦀 mod.rs
│   └── 🦀 paths.rs
├── 🦀 build.rs
├── 🦀 lib.rs
└── 🦀 main.rs
```

**Root Path:** `EoloPlatform_rs\tests`

```
├── 🦀 dialog_render_test.rs
└── 🦀 normative_tests.rs
```

**Root Path:** `EoloPlatform_rs\docs`

```
├── 📝 CLA.md
├── 📝 MIGRATION_REPORT.md
├── 📝 architecture.md
├── 📝 cli-reference.md
├── 📝 compliance.md
├── 📝 licensing.md
├── 📝 privacy-policy.md
├── 📝 release-v2026.12.10.0.md
├── 📝 security-model.md
├── 📝 suggested-issues.md
└── 📝 user-guide.md
```

**Root Path:** `EoloPlatform_rs\images`

```
└── 📁 interfaces
    ├── 📁 en_US
    │   ├── 🖼️ Captura de tela 2026-11-08 021719.png
    │   ├── 🖼️ Captura de tela 2026-11-08 021729.png
    │   ├── 🖼️ Captura de tela 2026-11-08 021741.png
    │   ├── 🖼️ Captura de tela 2026-11-08 021753.png
    │   ├── 🖼️ Captura de tela 2026-11-08 021804.png
    │   └── 🖼️ eolo_visual_identity_1919-1079.png
    └── 📁 pt_BR
        ├── 🖼️ Captura de tela 2026-11-08 021625.png
        ├── 🖼️ Captura de tela 2026-11-08 021635.png
        ├── 🖼️ Captura de tela 2026-11-08 021645.png
        ├── 🖼️ Captura de tela 2026-11-08 021654.png
        ├── 🖼️ Captura de tela 2026-11-08 021705.png
        └── 🖼️ eolo_identidade_visual_1919-1079.png
```

**Root Path:** `EoloPlatform_rs\.github`

```
├── 📁 ISSUE_TEMPLATE
│   ├── 📝 bug_report.md
│   ├── ⚙️ config.yml
│   ├── 📝 feature_request.md
│   └── 📝 question.md
├── 📁 workflows
│   └── ⚙️ update-readme-version.yml
└── 📝 PULL_REQUEST_TEMPLATE.md
```

**Root Path:** `EoloPlatform_rs\.cargo`

```
└── ⚙️ config.toml
```
