# Notas de Lançamento / Release Notes — v2026.12.10.0 — Eolo Platform

<p align="center">
  <b>Selecione o idioma / Select language:</b><br>
  <a href="#ptbr">🇧🇷 Português (BR)</a> | <a href="#enus">🇺🇸 English (US)</a>
</p>

---

## <a id="ptbr"></a>🇧🇷 Português (BR)

<details>
<summary><b>Clique para expandir / recolher as notas de lançamento em português</b></summary><br>

# Eolo Platform — Notas Oficiais de Lançamento da Versão `2026.12.10.0`

**Tag de Versão:** `v2026.12.10.0`  
**Data de Publicação:** 10 de dezembro de 2026
**Autor e Detentor dos Direitos:** Fernando Nillsson Cidade (`linceu_lighthouse@outlook.com`)  
**Repositório Oficial:** `https://github.com/fernandoncidade/EoloPlatform_rs`  

---

### 1. Destaques da Versão

A versão **`2026.12.10.0`** consolida o **Eolo Platform** como ferramenta gratuita para estudos acadêmicos e verificações preliminares sobre ações do vento em edificações, desenvolvida integralmente em **Rust (Edição 2024 / Cargo 1.100.0)** tendo como referência bibliográfica a **ABNT NBR 6123:2023**, com termo técnico obrigatório de primeira execução (`DisclaimerDialog`), interface de linha de comando (`eolo-cli`) e plena conformidade com a Microsoft Store.

---

### 2. Principais Novidades e Recursos Implementados

#### 2.1. Implementação Completa da ABNT NBR 6123:2023
- **Base de Isopletas de Vento Básico ($V_0$):** Inclusão de base de dados geográfica com coordenadas e velocidades normativas de todas as capitais e estações meteorológicas da Força Aérea Brasileira (FAB);
- **Cálculo Analítico de $S_1, S_2, S_3$:** Avaliação contínua dos fatores topográfico ($S_1$), rugosidade/altura ($S_2$) e estatístico ($S_3$), com suporte às 5 categorias e 3 classes de edificação;
- **Coeficientes de Pressão ($C_{pe}$ e $C_{pi}$):** Tabelas normativas completas para paredes retangulares sob ventos a 0° e 90°, coberturas de uma água, duas águas com inclinação contínua $\alpha$, sheds, coberturas curvas e permeabilidade de aberturas dominantes;
- **Forças Globais e Esforços Basais:** Cálculo de força de arrasto ($C_a$), cortante de base ($F_x, F_y$) e momentos de tombamento ($M_{x}, M_{y}$).

#### 2.2. Integração Visual Completa com Windows 11 & AppUserModelID
- **Ícone Nativo Multi-Resolução:** Inclusão do ícone oficial `eolo.ico` (de 16x16 a 256x256 pixels) embutido no binário executável através do `winres` e no script Inno Setup (`EoloPlatform.iss`);
- **AppUserModelID Dedicado:** Registro explícito de `fernandoncidade.EoloPlatform` via API Win32 no `main.rs`, garantindo fixação correta na barra de tarefas do Windows 11, agrupamento limpo de janelas e exibição de ícone;
- **Carregador de Ícone Opcional:** Implementação de `carregar_icone_janela()` com carregamento em disco e fallback em memória condicionado à feature `official-branding`.

#### 2.3. Licenciamento Híbrido Gratuito & Governança de Contribuição
- **Código Aberto sob GNU AGPLv3:** Repositório público no GitHub mantido sob a licença `AGPL-3.0-only` para fomento ao estudo, pesquisa e reutilização compatível;
- **Edição Gratuita na Microsoft Store (MSIX):** Pacote oficial gratuito regido pelo EULA e CLC específicos da Store, sem cobrança ou taxas e sem restringir a AGPLv3;
- **Documentação Original e Marca (`"Eolo Platform"™`):** Direitos reservados (§§ 7(c)/(e)); *forks* devem elaborar documentação, EULA, Política de Privacidade e marca próprios;
- **Acordo de Contribuição (CLA) e DCO:** Estabelecimento do documento formal `docs/CLA.md` e exigência de assinatura de Developer Certificate of Origin (`Signed-off-by`) em todos os Pull Requests.

#### 2.4. Conformidade Regulatória Plena no Brasil
- **Lei do Software (Lei nº 9.609/1998):** Declaração explícita de prazo de validade técnica de 12 meses (Art. 7º) e suporte gratuito por e-mail no Brasil (Art. 8º);
- **Código de Defesa do Consumidor (Lei nº 8.078/1990):** Preservação irrestrita dos direitos indisponíveis (Arts. 24, 25, 46, 51 I, 54 §4º e 101 I), sem transações pagas;
- **Privacidade Soberana (LGPD / GDPR):** Arquitetura 100% Local-First, sem telemetria, sem cookies e sem tráfego de dados para a nuvem;
- **Estudo Acadêmico & ART (Leis 5.194/1966 e 6.496/1977; Código Civil arts. 186, 393 e 927):** Aplicação voltada exclusivamente para fins de estudo acadêmico (sujeita a possíveis erros e não definitiva para decisões em produção), exigindo conferência manual ou via softwares consolidados e ART por Engenheiro habilitado em caso de aplicação prática; referências bibliográficas das normas ABNT exibidas na aba `Avisos` sem reprodução de conteúdo protegido.

#### 2.5. Nova Interface de Linha de Comando (`eolo-cli.exe`)
- Subcomandos nativos `calc`, `report`, `isopleth`, `scenarios`, `verify`, `test` e `help` para execução headless, batch processing e integração em pipelines de projeto.

#### 2.6. Gerador Modernizado de Memoriais Técnicos
- Exportação em HTML profissional com CSS responsivo para impressão direta ou geração de PDF no navegador, além de formatos abertos em Markdown e JSON estruturado.

---

### 3. Registro de Mudanças (Changelog)

#### Adicionado (Added)
- Módulo `src/build.rs` com suporte ao `winres` para compilação de metadados PE e ícone oficial no Windows;
- Módulo `src/utils/icons.rs` com conversão de ícone ICO/PNG em runtime para `egui::IconData`;
- Chamada Win32 `SetCurrentProcessExplicitAppUserModelID` no ponto de entrada `src/main.rs`;
- 12 textos de licenças de terceiros e fontes em `src/assets/LICENSES/`;
- Textos institucionais bilíngues em `src/assets/` (`ABOUT`, `CLC`, `AVISO DE COPYRIGHT E MARCAS_pt_BR.txt`, `EULA`, `NOTICES`, `PRIVACY_POLICY`, `RELEASE`) e diálogo inicial obrigatório `DisclaimerDialog`;
- Documentos de governança técnica em `docs/` (`compliance.md`, `privacy-policy.md`, `security-model.md`, `architecture.md`, `user-guide.md`, `cli-reference.md`, `licensing.md`, `CLA.md`).

#### Modificado (Changed)
- `Cargo.toml`: Rust Edition 2024 (`rust-version = "1.100.0"`), licença `AGPL-3.0-only`, feature `official-branding` e repositório oficial;
- `memorial_generator.rs`: Versão atualizada para `v2026.12.10.0` e seção ampliada com as 6 advertências obrigatórias de estudo preliminar e ART/RRT;
- `library/EoloPlatform.iss` e `library/AppxManifest.xml`: Configuração de atalhos e manifesto MSIX no diretório `library/` com `fernandoncidade.EoloPlatform`;
- `scripts/gerar_distribuicao_limpa.ps1` e `README.md`: Distribuição local e externa enxuta (somente binários, `eolo.ico`, textos institucionais e 12 licenças ativas) e atualização da galeria em `images/interfaces/`;
- `.vscode/tasks.json`: Inclusão da tarefa `Compilar e Executar Suite` para compilação e execução unificada dos testes de `tests/` em `builds/suite` sem distribuição externa.

#### Corrigido (Fixed)
- Resolução de referências de versão estáticas que apontavam para revisões anteriores;
- Eliminação de advertências de compilação em variáveis não utilizadas nos testes analíticos.

#### Removido (Removed)
- Diretório `version/` (utilitário interno de sincronização de versões), descontinuado em favor de ferramenta externa dedicada fora deste repositório.

---

### 4. Validade Técnica e Suporte

Nos termos do Art. 7º da Lei nº 9.609/1998, a versão `2026.12.10.0` possui validade técnica de **12 (doze) meses** a contar de 10 de dezembro de 2026, com suporte gratuito por e-mail via `linceu_lighthouse@outlook.com`.

</details>

---

## <a id="enus"></a>🇺🇸 English (US)

<details>
<summary><b>Click to expand / collapse the release notes in English</b></summary><br>

# Eolo Platform — Official Release Notes for Version `2026.12.10.0`

**Version Tag:** `v2026.12.10.0`  
**Publication Date:** December 10, 2026
**Author & Copyright Holder:** Fernando Nillsson Cidade (`linceu_lighthouse@outlook.com`)  
**Official Repository:** `https://github.com/fernandoncidade/EoloPlatform_rs`  

---

### 1. Release Highlights

Release **`2026.12.10.0`** consolidates **Eolo Platform** as a free educational and preliminary wind-action study tool built natively in **Rust (Edition 2024 / Cargo 1.100.0)** referencing **ABNT NBR 6123:2023**, adding a mandatory first-run technical disclaimer dialog (`DisclaimerDialog`), a headless CLI (`eolo-cli`), and full alignment with free Microsoft Store policies.

---

### 2. Major Features & Technical Capabilities

#### 2.1. Comprehensive Implementation of ABNT NBR 6123:2023
- **Basic Wind Velocity Isopleths ($V_0$):** Integrated geographic database covering official coordinates and design velocities for all Brazilian state capitals and Air Force (FAB) weather stations;
- **Continuous Analytical $S_1, S_2, S_3$ Pipeline:** Evaluates topographic factor ($S_1$), terrain roughness/height factor ($S_2$), and statistical factor ($S_3$) across all 5 roughness categories and 3 building classes;
- **Aerodynamic Pressure Coefficients ($C_{pe}$ and $C_{pi}$):** Complete normative matrices for rectangular walls at 0° and 90°, monopitch roofs, gable roofs with continuous roof pitch angles $\alpha$, sawtooth sheds, curved roofs, and dominant fenestration permeability;
- **Global Wind Reactions:** Automated computation of aerodynamic drag coefficients ($C_a$), base shear ($F_x, F_y$), and overturning moments ($M_x, M_y$).

#### 2.2. Seamless Windows 11 Shell Integration & AppUserModelID
- **Multi-Resolution Native Icon:** High-resolution `eolo.ico` asset (16x16 to 256x256 pixels) compiled directly into the binary resource table via `winres` and configured in the Inno Setup installer (`EoloPlatform.iss`);
- **Dedicated AppUserModelID:** Explicit registration of `fernandoncidade.EoloPlatform` via Win32 API in `main.rs`, ensuring pristine taskbar grouping on Windows 11 and reliable shortcut pinning;
- **Optional Icon Feature Gating:** Disk-first `carregar_icone_janela()` loader with `include_bytes!` fallback gated behind `official-branding`.

#### 2.3. Transparent Hybrid Licensing & Contribution Governance
- **Open-Source Codebase under GNU AGPLv3:** Public GitHub repository under `AGPL-3.0-only` ensuring study, modification, redistribution, and AGPLv3-compliant commercial reuse rights;
- **Free Microsoft Store Edition (MSIX):** Official 100% zero-cost Microsoft Store builds governed by the Store EULA and Liability Limitation Clauses (CLC), never restricting AGPLv3;
- **Reserved Original Docs & Brand (`"Eolo Platform"™`):** All Rights Reserved (§§ 7(c)/(e)); forks must author their own docs, EULA, Privacy Policy, and branding;
- **Contributor License Agreement (CLA) & DCO:** Implementation of `docs/CLA.md` requiring Developer Certificate of Origin (`Signed-off-by`) sign-offs on all pull requests.

#### 2.4. Brazilian Statutory & Store Safeguards
- **Software Law (Law No. 9,609/1998):** Formal declaration of a 12-month technical validity term (Article 7) and complimentary e-mail support in Brazil (Article 8);
- **Consumer Defense Code (Law No. 8,078/1990):** Full saving clause for non-waivable statutory rights (Articles 24, 25, 46, 51 I, 54 §4, and 101 I), with 100% free distribution and zero paid purchases;
- **Sovereign Privacy (LGPD / GDPR):** 100% Local-First architecture, zero telemetry, zero cookies, and zero cloud data transit;
- **Academic Study Notice & ART (Laws 5,194/1966 & 6,496/1977; Civil Code Arts. 186, 393 & 927):** Software strictly intended for academic study only (subject to potential errors and unsuitable for definitive production decisions), requiring manual checking or verification with consolidated market tools and ART registration by a licensed engineer before any real-world use; ABNT bibliographic references are displayed in the `Notices` tab without reproducing protected standard text.

#### 2.5. Dedicated Command-Line Interface (`eolo-cli.exe`)
- Native subcommands `calc`, `report`, `isopleth`, `scenarios`, `verify`, `test`, and `help` for headless server execution, batch calculations, and CI/CD pipelines.

#### 2.6. Modernized Calculation Memorial Engine
- Professional HTML export with styled print-ready CSS for direct PDF generation, accompanied by open Markdown and structured JSON export formats.

---

### 3. Detailed Changelog

#### Added
- `src/build.rs` module with `winres` support for Windows PE manifest, icon, and metadata compilation;
- `src/utils/icons.rs` providing runtime ICO/PNG conversion into `egui::IconData`;
- Native Win32 `SetCurrentProcessExplicitAppUserModelID` invocation inside `src/main.rs`;
- 12 active third-party open-source license texts in `src/assets/LICENSES/`;
- Institutional bilingual assets in `src/assets/` (`ABOUT`, `CLC`, `AVISO DE COPYRIGHT E MARCAS_pt_BR.txt`, `EULA`, `NOTICES`, `PRIVACY_POLICY`, `RELEASE`) plus mandatory first-run `DisclaimerDialog`;
- Technical governance documentation in `docs/` (`compliance.md`, `privacy-policy.md`, `security-model.md`, `architecture.md`, `user-guide.md`, `cli-reference.md`, `licensing.md`, `CLA.md`).

#### Changed
- `Cargo.toml`: Rust Edition 2024 (`rust-version = "1.100.0"`), package license `AGPL-3.0-only`, `official-branding` feature gating, and repository URL;
- `memorial_generator.rs`: Updated engine version stamp to `v2026.12.10.0` with all 6 mandatory engineering disclaimer points and ART/RRT notice;
- `library/EoloPlatform.iss` and `library/AppxManifest.xml`: Upgraded configuration with `fernandoncidade.EoloPlatform` AUMID inside `library/`;
- `scripts/gerar_distribuicao_limpa.ps1` and `README.md`: Minimal clean distribution (binaries, `eolo.ico`, institutional texts, and 12 active licenses) and screenshot gallery paths in `images/interfaces/`;
- `.vscode/tasks.json`: Added the `Compilar e Executar Suite` task to compile and execute all tests in `tests/` in a single build at `builds/suite` without an external distribution.

#### Fixed
- Replaced legacy version strings across reports and UI dialogs;
- Resolved compilation warnings on unused variables in test suites.

#### Removed
- Embedded `version/` directory (internal version-synchronization utility), retired in favor of a standalone external tool outside this repository.

---

### 4. Technical Validity & Support

Pursuant to Article 7 of Brazilian Federal Law No. 9,609/1998, release `2026.12.10.0` carries a 12-month technical validity period starting December 10, 2026, with free email support via `linceu_lighthouse@outlook.com`.

</details>
