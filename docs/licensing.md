# Licenciamento e Esclarecimento Comercial / Licensing & Commercial Model — Eolo Platform

<p align="center">
  <b>Selecione o idioma / Select language:</b><br>
  <a href="#ptbr">🇧🇷 Português (BR)</a> | <a href="#enus">🇺🇸 English (US)</a>
</p>

---

## <a id="ptbr"></a>🇧🇷 Português (BR)

<details>
<summary><b>Clique para expandir / recolher o documento de licenciamento em Português</b></summary><br>

# Eolo Platform — Licenciamento Híbrido, Código Aberto e Termos da Microsoft Store

**Produto:** Eolo Platform ("Eolo")  
**Versão:** `2026.12.10.0`  
**Data:** `10 de dezembro de 2026`  
**Licença do Código-Fonte:** GNU Affero General Public License v3.0 (`AGPL-3.0-only`)  
**Termos dos Binários Oficiais Gratuitos:** EULA Microsoft Store (`src/assets/EULA/`) + CLC (`src/assets/CLC/`)  
**Documentação Original e Marca:** Todos os Direitos Reservados (`"Eolo Platform"™` / `AGPLv3 §§ 7(c)/(e)`)  
**Autor e Único Detentor dos Direitos Autorais:** Fernando Nillsson Cidade (Pessoa Física, Brasil)  
**Canal Oficial de Suporte:** `linceu_lighthouse@outlook.com`  
**Repositório GitHub Oficial:** <https://github.com/fernandoncidade/EoloPlatform_rs>

---

## 1. Visão Geral da Matriz de Licenciamento Híbrido por Componente

O **Eolo Platform** (binários `eolo.exe` e `eolo-cli.exe`) é distribuído gratuitamente sob um modelo **Híbrido de Licenciamento**, juridicamente possível porque **Fernando Nillsson Cidade** é o criador original e único detentor dos direitos autorais (amparado pelo CLA de contribuições):

| Componente | Regime / Licença Aplicável | Direitos, Escopo e Condições |
|---|---|---|
| **Código-Fonte (GitHub)** | **GNU AGPLv3** (`AGPL-3.0-only`, [`LICENSE`](../LICENSE)) | Liberdade ampla para estudar, auditar, modificar, compilar, redistribuir e comercializar nos termos da GNU AGPLv3 (incluindo Seção 13 para uso em rede) e §§ 7(c)/(e). |
| **Documentação Original, Ativos Institucionais e Marca** | **Todos os Direitos Reservados** (`"Eolo Platform"™`, [`AVISO DE COPYRIGHT E MARCAS_pt_BR.txt`](../src/assets/COPYRIGHT/AVISO%20DE%20COPYRIGHT%20E%20MARCAS_pt_BR.txt)) | Manuais, `README.md`, guias em `docs/`, ativos de `src/assets/` e ícones pertencem ao autor original; *forks* devem elaborar documentação, EULA, Política de Privacidade e marca próprios. |
| **Binários Oficiais Gratuitos da Microsoft Store** | **EULA Gratuito** (`src/assets/EULA/`) + **CLC** (`src/assets/CLC/`) | Aplicável apenas aos pacotes gratuitos na Microsoft Store (respeitados os SALT da loja); não restringe as liberdades da GNU AGPLv3 sobre o código-fonte. |
| **Contribuições Externas** | **GNU AGPLv3** + **[`docs/CLA.md`](CLA.md)** + **DCO (`Signed-off-by`)** | O contribuidor mantém seu *copyright* e concede licença ampla compatível com a AGPLv3 e a distribuição gratuita na Microsoft Store. |
| **Crates Rust Upstream, Fontes e SQLite** | **Licenças Permissivas e Domínio Público** | Exatamente 12 textos ativos (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `BSL-1.0`, `Unicode-3.0`, `SIL OFL-1.1`, `Ubuntu Font Licence 1.0`, `SQLite` Público, `AGPLv3`). |

---

## 2. Direitos e Obrigações da Edição de Código Aberto (GNU AGPLv3)

Todo o código-fonte público do **Eolo Platform** — abrangendo o motor analítico determinístico da **ABNT NBR 6123:2023** ($S_1$, $S_2$, $S_3$, $V_k = V_0 \cdot S_1 \cdot S_2 \cdot S_3$, $q = 0,613 \cdot V_k^2$, coeficientes aerodinâmicos $C_{pe}/C_e$, pressão interna $C_{pi}$ e envoltórias), a visualização 2D/3D de cargas em GPU (`egui`/`eframe` 0.37 e `wgpu`), a exportação de Memoriais de Cálculo em HTML, Markdown e JSON, os 5 cenários pré-configurados e o utilitário de linha de comando `eolo-cli.exe` — é licenciado exclusivamente sob a **GNU Affero General Public License v3.0 (`AGPL-3.0-only`)**.

### 2.1. Reciprocidade (*Copyleft* Forte) e Interação em Rede (Seção 13 da AGPLv3)
- Qualquer pessoa ou organização que distribua cópias ou versões modificadas a partir do código-fonte público, ou que disponibilize o software (modificado ou não, quando obtido sob a AGPLv3) a usuários remotamente através de uma rede de computadores (como serviço web, SaaS ou API), deve disponibilizar o código-fonte completo correspondente sob a **GNU AGPLv3**.
- Usuários e mantenedores de *forks* que utilizam exclusivamente o código-fonte público sob a GNU AGPLv3 **não** estão vinculados ao EULA da Microsoft Store; de igual modo, o EULA jamais restringe, limita ou revoga quaisquer direitos concedidos pela GNU AGPLv3 sobre o código-fonte público.

### 2.2. Proteção de Documentação e Marca sob as Seções 7(c) e 7(e) da GNU AGPLv3
Nos termos das **Seções 7(c) e 7(e)** da GNU Affero General Public License v3.0, esta licença pública **não concede quaisquer direitos sobre a marca**, nome comercial, identidade visual, documentação original ou logotipo **"Eolo Platform"™** (marca utilizada pelo autor, sem afirmação de registro perante o INPI / sem uso do símbolo ®). Versões modificadas ou *forks* distribuídos por terceiros devem elaborar sua própria documentação e marca sem sugerir endosso oficial.

---

## 3. Mecânica Híbrida, Microsoft Store (MSIX) e Legislação Brasileira

### 3.1. Licenciamento do Binário Gratuito da Microsoft Store e Ausência de Conflito com a AGPLv3
O binário oficial gratuito distribuído na **Microsoft Store** é regido pelo **EULA** (`src/assets/EULA/`) e pelo **CLC** (`src/assets/CLC/`), e **não** impõe obrigações ou restrições sobre os direitos do usuário que obtiver o código-fonte público sob a GNU AGPLv3.

### 3.2. Submissão MSIX no Microsoft Partner Center (EULA vs. SALT)
- A distribuição 100% gratuita na Microsoft Store utiliza pacote **MSIX** (`AppUserModelID`: `fernandoncidade.EoloPlatform`), enquanto o script `library/EoloPlatform.iss` destina-se apenas à distribuição direta fora da loja.
- No **Microsoft Partner Center**, na ausência de termos adicionais específicos ou em matérias padrão da plataforma, aplicam-se os *Standard Application License Terms (SALT)* da Microsoft. A Microsoft Corporation não presta suporte nem assume responsabilidade pelo aplicativo ou por sua privacidade (regida pela **Declaração de Privacidade da Microsoft**: <https://www.microsoft.com/pt-br/privacy/privacystatement>).

### 3.3. Conformidade com a Lei do Software (Lei nº 9.609/1998 — Artigos 7º e 8º)
Em estrito cumprimento aos **artigos 7º e 8º da Lei nº 9.609/1998**:
- **Prazo de Validade Técnica da Versão (Art. 7º):** O prazo de validade técnica da versão `2026.12.10.0` é de **12 (doze) meses a contar de `10 de dezembro de 2026`, ou até versão subsequente**.
- **Serviços Técnicos Complementares (Art. 8º):** Atendimento técnico gratuito não emergencial via **`linceu_lighthouse@outlook.com`** e manutenção corretiva eventual.

### 3.4. Gratuidade (CC Art. 392) e Direitos Irrenunciáveis (CDC — Lei nº 8.078/1990)
- **Gratuidade e Ressalva do CDC:** Tratando-se de distribuição 100% gratuita (CC art. 392), não há cobrança nem devolução pecuniária. Nenhuma cláusula do EULA ou CLC exclui ou atenua direitos indisponíveis garantidos pelo **CDC (arts. 24, 25, 46, 51 I, 54 §4º e 101 I)** ou por leis imperativas da UE (**Diretiva 2024/2853** e **Cyber Resilience Act**) e Reino Unido.
- **Foro Competente:** Garante-se o **foro do domicílio do consumidor** (**CDC art. 101, I**); fora de relação de consumo, aplica-se o foro do domicílio do autor no Brasil.

---

## 4. Declaração Expressa do Titular dos Direitos Autorais

> **Declaração Expressa de Fernando Nillsson Cidade:**  
> Eu, **Fernando Nillsson Cidade** (pessoa física, desenvolvedor independente no Brasil), na qualidade de criador original e único detentor dos direitos autorais do projeto **Eolo Platform**, declaro e concedo expressamente a qualquer indivíduo, profissional de engenharia, instituição acadêmica ou organização todas as permissões previstas na licença **GNU Affero General Public License v3.0 (`AGPL-3.0-only`)** sobre o código-fonte público deste repositório, incluindo:
> - O direito de estudar, auditar, compilar e executar o código-fonte para qualquer finalidade profissional, acadêmica ou pessoal;
> - O direito de modificar o código-fonte e criar obras derivadas, respeitando a proteção da marca **"Eolo Platform"™** sob a Seção 7(e);
> - O direito de redistribuir o código-fonte e versões modificadas, desde que o código-fonte completo correspondente seja disponibilizado sob os mesmos termos da **GNU AGPLv3**.

---

## 5. Auditoria de Licenças de Terceiros e Propriedade Intelectual da ABNT

### 5.1. Tabela de Dependências de Terceiros, Eleição de Opções Permissivas e Fontes
O **Eolo Platform** utiliza exclusivamente bibliotecas de terceiros com licenças permissivas ou em domínio público. Nos casos em que um crate a montante (*upstream*) é disponibilizado sob licenciamento duplo ou múltiplo que inclua uma opção *copyleft* (por exemplo, `self_cell` sob `Apache-2.0 OR GPL-2.0-only`), **o projeto elege expressamente a opção permissiva (`Apache-2.0` ou `MIT`)**. Nenhuma dependência de terceiros impõe obrigações de *copyleft* sobre o binário comercial.

| Componente / Crate | Licença Original / Eleita | Papel no Eolo Platform |
|---|---|---|
| **`rustc` / Biblioteca Padrão Rust (`std`)** | `MIT OR Apache-2.0` | Compilador e biblioteca padrão da Edição 2024 do Rust (Cargo 1.100.0) (<https://www.rust-lang.org>). |
| **`egui` (`0.37.0`) / `eframe` (`0.37.0`) / `epaint` / `emath` / `ecolor`** | `MIT OR Apache-2.0` | Motor de interface gráfica em modo imediato e integração de janelas/GPU (<https://github.com/emilk/egui>). |
| **`wgpu` / `winit` / `glutin`** (via `eframe`) | `MIT OR Apache-2.0` | Renderização gráfica acelerada por hardware e gerenciamento de janelas nativas. |
| **`epaint_default_fonts`** (Fontes Embutidas) | `OFL-1.1` (SIL Open Font License 1.1) e `Ubuntu Font Licence 1.0` | Fontes tipográficas padrão embutidas pelo `egui`/`epaint` (Hack, Ubuntu-Light, NotoEmoji). |
| **`SQLite3` (Motor C Embarcado)** | **Domínio Público** (*Public Domain*) | Motor relacional embarcado via feature `bundled` (<https://www.sqlite.org>). |
| **`rusqlite` (`0.41.0`) / `libsqlite3-sys`** | `MIT` | Bindings seguros de SQLite para Rust (<https://github.com/rusqlite/rusqlite>). |
| **`serde` (`1.0.229`) / `serde_json` (`1.0.154`)** | `MIT OR Apache-2.0` | Serialização e desserialização tipada de projetos `.json` e relatórios (<https://serde.rs>). |
| **`chrono` (`0.4.45`)** | `MIT OR Apache-2.0` | Formatação de datas e carimbos de tempo locais. |
| **`image` (`0.25.10`)** | `MIT OR Apache-2.0` | Decodificação de ícones `.ico` e recursos `.png`. |
| **`rfd` (`0.17.2`)** | `MIT` (opção permissiva eleita) | Diálogos nativos de abertura e salvamento de arquivos (<https://github.com/PolyMeilex/rfd>). |
| **`windows-sys` (`0.61.2`)** | `MIT OR Apache-2.0` | Bindings Win32 para `FreeConsole`, `SetCurrentProcessExplicitAppUserModelID` e `GetSystemMetrics`. |
| **`winres` (`0.1`)** (Build Dependency) | `MIT` | Incorporação de ícone e metadados PE no executável Windows em tempo de compilação (`src/build.rs`). |
| **`self_cell` e Crates Transitivos da Árvore Cargo** | `Apache-2.0` / `MIT` / `BSD-2-Clause` / `BSD-3-Clause` / `ISC` / `Zlib` / `BSL-1.0` / `Unicode-3.0` / `Unlicense` / `0BSD` (opção permissiva `Apache-2.0`/`MIT` eleita onde houver alternativa GPL) | Utilitários internos de memória, texto Unicode, compressão PNG (`Zlib`) e estruturas auxiliares. |

Os textos integrais das licenças estão incluídos no diretório `src/assets/LICENSES/` e acessíveis na janela **Sobre → Licenças**: `GNU AGPLv3`, `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `BSL-1.0`, `Unicode-3.0`, `SIL OFL-1.1`, `Ubuntu Font Licence 1.0` e a dedicação ao Domínio Público do `SQLite`.

### 5.2. Direitos Autorais da ABNT, Referências Bibliográficas e Uso Exclusivamente Acadêmico
- As normas técnicas **ABNT NBR 6123:2023**, **ABNT NBR 8800:2024** e **ABNT NBR 6118:2023** são publicações protegidas por direitos autorais de titularidade exclusiva da **Associação Brasileira de Normas Técnicas (ABNT)** (<https://www.abnt.org.br> | Todos os direitos reservados; vedada qualquer reprodução sem permissão por escrito da ABNT).
- O **Eolo Platform** **não é afiliado, patrocinado, certificado nem endossado pela ABNT** e **não reproduz** o texto das normas, disponibilizando exclusivamente suas referências bibliográficas na aba **Avisos** (`src/assets/NOTICES/`), nos termos do art. 46, III e VIII da Lei nº 9.610/1998.
- O software destina-se prioritariamente a **estudos acadêmicos, experimentações e verificações preliminares**, pode conter erros de codificação ou inconsistências matemáticas e **não substitui engenheiro habilitado nem deve ser usado como ferramenta única em produção**, exigindo conferência manual e ferramentas consolidadas (Código Civil arts. 186, 392, 393 e 927; CDC arts. 6º III, 14 §3º II e 39 VIII, preservados os arts. 24, 25, 46, 51 I, 54 §4º e 101 I; Diretiva UE 2024/2853; UCC § 2-316 `"AS IS"`).
- O conteúdo normativo de titularidade da ABNT **não** é licenciado sob a GNU AGPLv3 nem sob os termos gratuitos EULA/CLC da Microsoft Store, pois pertence exclusivamente à ABNT.

</details>

---

## <a id="enus"></a>🇺🇸 English (US)

<details>
<summary><b>Click to expand / collapse the licensing document in English</b></summary><br>

# Eolo Platform — Hybrid Licensing, Open-Source Terms & Microsoft Store Clarification

**Product:** Eolo Platform ("Eolo")  
**Version:** `2026.12.10.0`  
**Date:** `December 10, 2026`  
**Source Code License:** GNU Affero General Public License v3.0 (`AGPL-3.0-only`)  
**Official Free Binaries Terms:** Microsoft Store EULA (`src/assets/EULA/`) + CLC (`src/assets/CLC/`)  
**Original Docs & Branding:** All Rights Reserved (`"Eolo Platform"™` / `AGPLv3 §§ 7(c)/(e)`)  
**Author & Sole Copyright Holder:** Fernando Nillsson Cidade (Natural Person, Brazil)  
**Official Support Channel:** `linceu_lighthouse@outlook.com`  
**Official GitHub Repository:** <https://github.com/fernandoncidade/EoloPlatform_rs>

---

## 1. Component-by-Component Hybrid Licensing Matrix

**Eolo Platform** (`eolo.exe` and `eolo-cli.exe`) is distributed 100% free of charge under a **Hybrid Licensing** model, made possible because **Fernando Nillsson Cidade** (natural person, independent developer in Brazil) is the original creator and sole copyright holder (supported by contributor terms under [`docs/CLA.md`](CLA.md)):

| Component | Applicable Regime / License | Rights, Scope, and Conditions |
|---|---|---|
| **Source Code (GitHub)** | **GNU AGPLv3** (`AGPL-3.0-only`, [`LICENSE`](../LICENSE)) | Full freedom to inspect, modify, compile, redistribute, and commercially use source derivatives under AGPLv3 (including Section 13 network interaction) and §§ 7(c)/(e). |
| **Original Docs, Institutional Assets & Brand** | **All Rights Reserved** (`"Eolo Platform"™`) | Manuals, `README.md`, `docs/`, `src/assets/`, and icons remain copyright-reserved; forks must write independent docs, EULA, Privacy Policy, and branding. |
| **Free Official Microsoft Store Binaries** | **Free Store EULA** (`src/assets/EULA/`) + **CLC** (`src/assets/CLC/`) | Governs free Store packages only (alongside Microsoft SALT defaults where applicable); never restricts AGPLv3 freedoms on source code. |
| **External Contributions** | **GNU AGPLv3** + **[`docs/CLA.md`](CLA.md)** + **DCO (`Signed-off-by`)** | Contributor retains copyright ownership while granting Fernando Nillsson Cidade a broad non-exclusive license compatible with AGPLv3 and free Microsoft Store binaries under Arts. 49–50 of Brazilian Law No. 9,610/1998. |
| **Self-Compiled Third-Party Binaries** | **GNU AGPLv3** (`AGPL-3.0-only`) | Anyone may compile and distribute source-based binaries without reserved branding (`--no-default-features`), provided they comply with **GNU AGPLv3**. |
| **Upstream Rust Crates, Fonts & SQLite** | **Permissive Licenses & Public Domain** | Exactly 12 active license files (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `BSL-1.0`, `Unicode-3.0`, `SIL OFL-1.1`, `Ubuntu Font Licence 1.0`, `SQLite` Public Domain, `AGPLv3`). |

---

## 2. Open-Source Rights and Obligations (GNU AGPLv3)

All public source code of **Eolo Platform** — covering the **ABNT NBR 6123:2023** study calculation engine ($S_1$, $S_2$, $S_3$, $V_k$, $q$, $C_{pe}/C_e$, $C_{pi}$, envelopes), GPU visualization (`egui`/`eframe` 0.37 & `wgpu`), HTML/Markdown/JSON reports, presets, and `eolo-cli.exe` — is licensed strictly under **`AGPL-3.0-only`**.

### 2.1. Reciprocity (Strong *Copyleft*) and Network Interaction (AGPLv3 Section 13)
- Any person or entity distributing copies/modifications or offering network interaction (SaaS/API) under AGPLv3 must provide complete corresponding source code under **GNU AGPLv3**.
- Recipients of source code are never bound by the Store binary EULA; likewise, the Store EULA never restricts rights granted by GNU AGPLv3.

### 2.2. Documentation Authorship & Trademark Protection (AGPLv3 §§ 7(c)/(e))
Pursuant to **Sections 7(c) and 7(e)** of GNU AGPLv3, the source license grants no rights over the unregistered marks **"Eolo Platform"™** / **"Eolo"™**, visual assets, or original documentation. Forks must remove reserved brand assets and provide independent docs, EULA, and Privacy Policy.

---

## 3. Hybrid Mechanics, Microsoft Store (MSIX), and Statutory Safeguards

### 3.1. Free Official Microsoft Store Binary Licensing
Official zero-cost binaries published on the **Microsoft Store** are governed by the Store **EULA** (`src/assets/EULA/`) and **CLC** (`src/assets/CLC/`), and never limit or override rights granted to source recipients under GNU AGPLv3.

### 3.2. MSIX Submission in Microsoft Partner Center (EULA vs. SALT)
- 100% free distribution on the Microsoft Store uses **MSIX** packaging (`AppUserModelID`: `fernandoncidade.EoloPlatform`), while `library/EoloPlatform.iss` serves offline installers only.
- In Microsoft Partner Center, where platform matters are unspecified, Microsoft's *Standard Application License Terms (SALT)* apply alongside Store terms. Microsoft provides zero support or privacy obligation for the app (platform telemetry follows <https://www.microsoft.com/en-us/privacy/privacystatement>).

### 3.3. Compliance with Brazilian Software Law (Law No. 9,609/1998 — Articles 7 & 8)
- **Technical Validity (Article 7):** Technical validity period of version `2026.12.10.0` is **12 (twelve) months from `December 10, 2026`**, or until superseded.
- **Complementary Technical Support (Article 8):** Free, non-urgent e-mail support is available via **`linceu_lighthouse@outlook.com`**.

### 3.4. Free Distribution (Civil Code Art. 392) and Non-Waivable Rights (CDC — Law No. 8,078/1990)
- **Gratuitous Regime & Mandatory Carve-Outs:** Because distribution is 100% free of charge (Brazilian Civil Code Art. 392), no monetary fee or paid-purchase refund mechanism applies. Nothing in the EULA or CLC excludes non-waivable rights under **Brazilian CDC (Arts. 24, 25, 46, 51 I, 54 §4, 101 I)**, **EU Directive 2024/2853**, the **EU Cyber Resilience Act**, or mandatory UK consumer law. Conspicuous ALL-CAPS disclaimers apply under **UCC § 2-316** to the maximum lawful extent.
- **Venue:** Consumer domicile venue governs where CDC applies (**CDC Art. 101 I**); otherwise, the author's domicile in Brazil.

---

## 4. Express Rights Holder Statement

> **Express Statement by Fernando Nillsson Cidade:**  
> I, **Fernando Nillsson Cidade** (natural person, independent developer in Brazil), as the original creator and sole copyright holder of the **Eolo Platform** project, hereby expressly declare and grant to any individual, engineering professional, academic institution, or organization all permissions established in the **GNU Affero General Public License v3.0 (`AGPL-3.0-only`)** over the public source code in this repository, including:
> - The right to study, audit, compile, and run the source code for any professional, academic, or personal purpose;
> - The right to modify the source code and create derivative works, while respecting the **"Eolo Platform"™** trademark protection under Section 7(e);
> - The right to redistribute the source code and modified versions, provided that the complete corresponding source code is made available under the same **GNU AGPLv3** terms.

---

## 5. Third-Party License Audit and ABNT Intellectual Property Notice

### 5.1. Third-Party Dependency Table, Election of Permissive Options, and Fonts
**Eolo Platform** relies exclusively on third-party libraries under permissive licenses or in the public domain. Wherever an upstream crate is offered under dual or multiple licenses that include a copyleft option (for example, `self_cell` under `Apache-2.0 OR GPL-2.0-only`), **the project expressly elects the permissive option (`Apache-2.0` or `MIT`)**. No third-party dependency imposes copyleft obligations on the commercial binary.

| Component / Crate | Original / Elected License | Role in Eolo Platform |
|---|---|---|
| **`rustc` / Rust Standard Library (`std`)** | `MIT OR Apache-2.0` | Rust 2024 Edition (Cargo 1.100.0) compiler and standard library (<https://www.rust-lang.org>). |
| **`egui` (`0.37.0`) / `eframe` (`0.37.0`) / `epaint` / `emath` / `ecolor`** | `MIT OR Apache-2.0` | Immediate-mode GUI engine and windowing/GPU integration (<https://github.com/emilk/egui>). |
| **`wgpu` / `winit` / `glutin`** (via `eframe`) | `MIT OR Apache-2.0` | Hardware-accelerated graphics rendering and native window management. |
| **`epaint_default_fonts`** (Bundled Fonts) | `OFL-1.1` (SIL Open Font License 1.1) and `Ubuntu Font Licence 1.0` | Default typographic fonts bundled by `egui`/`epaint` (Hack, Ubuntu-Light, NotoEmoji). |
| **`SQLite3` (Embedded C Engine)** | **Public Domain** | Embedded relational database engine via the `bundled` feature (<https://www.sqlite.org>). |
| **`rusqlite` (`0.41.0`) / `libsqlite3-sys`** | `MIT` | Safe SQLite bindings for Rust (<https://github.com/rusqlite/rusqlite>). |
| **`serde` (`1.0.229`) / `serde_json` (`1.0.154`)** | `MIT OR Apache-2.0` | Typed serialization and deserialization of `.json` projects and reports (<https://serde.rs>). |
| **`chrono` (`0.4.45`)** | `MIT OR Apache-2.0` | Local date formatting and timestamps. |
| **`image` (`0.25.10`)** | `MIT OR Apache-2.0` | Decoding of `.ico` icons and `.png` assets. |
| **`rfd` (`0.17.2`)** | `MIT` (permissive option elected) | Native file open and save dialogs (<https://github.com/PolyMeilex/rfd>). |
| **`windows-sys` (`0.61.2`)** | `MIT OR Apache-2.0` | Win32 bindings for `FreeConsole`, `SetCurrentProcessExplicitAppUserModelID`, and `GetSystemMetrics`. |
| **`winres` (`0.1`)** (Build Dependency) | `MIT` | Compile-time embedding of Windows icon and PE version resources (`src/build.rs`). |
| **`self_cell` and Transitive Cargo Crates** | `Apache-2.0` / `MIT` / `BSD-2-Clause` / `BSD-3-Clause` / `ISC` / `Zlib` / `BSL-1.0` / `Unicode-3.0` / `Unlicense` / `0BSD` (permissive `Apache-2.0`/`MIT` option elected wherever a GPL alternative exists) | Internal memory utilities, Unicode text processing, PNG compression (`Zlib`), and helper structures. |

Full license texts are shipped in `src/assets/LICENSES/` and accessible in the **About → Licenses** tab: `GNU AGPLv3`, `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `BSL-1.0`, `Unicode-3.0`, `SIL OFL-1.1`, `Ubuntu Font Licence 1.0`, and the `SQLite` Public Domain dedication notice.

### 5.2. ABNT Copyrights, Bibliographic References & Exclusively Academic Study Scope
- The technical standards **ABNT NBR 6123:2023**, **ABNT NBR 8800:2024**, and **ABNT NBR 6118:2023** are copyrighted publications owned exclusively by the **Associação Brasileira de Normas Técnicas (ABNT)** (<https://www.abnt.org.br> | All rights reserved; no part may be reproduced without written permission from ABNT).
- **Eolo Platform** is **not affiliated with, sponsored by, certified by, or endorsed by ABNT**, does **not** reproduce copyrighted standard texts, and provides solely bibliographic references in the **Notices** tab (`src/assets/NOTICES/`), pursuant to Art. 46, III & VIII of Brazilian Law No. 9,610/1998 and Berne Convention Art. 10.
- The software is intended **exclusively for academic study purposes**, may contain errors, and **does NOT serve as definitive software for decision-making in production or workplace environments**; manual checking (against an official standard copy) or verification via consolidated market tools is mandatory (Brazilian Civil Code Arts. 186, 393 & 927; CDC Arts. 6(III), 14(§3)(II) & 31, preserving non-waivable consumer rights; international `"AS IS"` conventions).
- Normative content owned by ABNT is **not** licensed under the GNU AGPLv3 or under the free Microsoft Store EULA/CLC, as it belongs exclusively to ABNT.

</details>
