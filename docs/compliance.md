# Conformidade Legal e Normativa / Legal & Normative Compliance — Eolo Platform

<p align="center">
  <b>Selecione o idioma / Select language:</b><br>
  <a href="#ptbr">🇧🇷 Português (BR)</a> | <a href="#enus">🇺🇸 English (US)</a>
</p>

---

## <a id="ptbr"></a>🇧🇷 Português (BR)

<details>
<summary><b>Clique para expandir / recolher o documento de conformidade em português</b></summary><br>

# Eolo Platform — Mapeamento de Conformidade Legal, Normativa e Regulatória

**Versão:** `2026.12.10.0`  
**Data:** `10 de dezembro de 2026`  
**Produto:** Eolo Platform (`eolo.exe`, `eolo-cli.exe`)  
**Autor e Detentor dos Direitos:** Fernando Nillsson Cidade (Engenheiro Civil / Desenvolvedor)  
**Contato Institucional:** `linceu_lighthouse@outlook.com`  
**Repositório Oficial:** `https://github.com/fernandoncidade`  

---

### 1. Visão Geral de Conformidade

O **Eolo Platform** é uma ferramenta auxiliar gratuita de estudo em engenharia civil desenvolvida em Rust (Edição 2024 / Cargo 1.100.0) com interface gráfica imediata acelerada por hardware em `egui`/`eframe`/`wgpu` e interface de linha de comando (`eolo-cli`). A ferramenta destina-se prioritariamente a estudos acadêmicos, experimentações e verificações preliminares de ações do vento em edificações.

Este documento formaliza o enquadramento de conformidade do software perante:
1. As referências bibliográficas das normas técnicas da ABNT, em especial a **ABNT NBR 6123:2023** (sem reprodução de conteúdo normativo protegido);
2. A legislação brasileira de proteção ao software (**Lei nº 9.609/1998**);
3. O Código de Proteção e Defesa do Consumidor (**Lei nº 8.078/1990 — CDC**);
4. A Lei Geral de Proteção de Dados Pessoais (**Lei nº 13.709/2018 — LGPD**) e o Marco Civil da Internet (**Lei nº 12.965/2014**);
5. O arcabouço profissional da Engenharia e Arquitetura (**Leis nº 5.194/1966, nº 6.496/1977 [ART], nº 12.378/2010 [RRT]** e Código Penal art. 256);
6. As políticas aplicáveis à distribuição gratuita na **Microsoft Store** (incluindo SALT, Política 10.5.1 de Privacidade e diretrizes MSIX).

---

### 2. Conformidade com Normas Técnicas Brasileiras (ABNT)

#### 2.1. ABNT NBR 6123:2023 — Forças Devidas ao Vento em Edificações
O núcleo de cálculo (`src/engine/`) do Eolo Platform implementa com fidelidade matemática e rastreabilidade algorítmica integral as formulações prescritas na edição vigente da **ABNT NBR 6123:2023**:

- **Velocidade Básica do Vento ($V_0$ — Item 5.1 e Anexo A):**
  - Mapeamento das velocidades básicas a partir do mapa oficial de isopletas do território nacional para rajadas de 3 segundos com período de recorrência de 50 anos a 10 metros de altura em terreno plano aberto.
  - Base de dados estruturada com as coordenadas geográficas, altitudes e velocidades normativas de todas as estações meteorológicas e capitais brasileiras (`src/engine/isopleth_map.rs`).
- **Fator Topográfico ($S_1$ — Item 5.2):**
  - Implementação exata das condições de terreno plano ou fracamente ondulado ($S_1 = 1,00$);
  - Taludes e encostas íngremes com cálculo analítico em função da cota local e do ângulo de inclinação $\theta$ ($S_1$ variável até $1,0 + (S_1' - 1) \cdot (1 - z/d)$);
  - Morros e cômoros com perfil bidimensional simétrico e assimétrico.
- **Fator de Rugosidade, Dimensões da Edificação e Altura ($S_2$ — Item 5.3):**
  - Categorias de rugosidade de terreno de I a V (de superfícies lisas com água limpa até centros de grandes metrópoles com obstáculos densos e altos);
  - Classes de edificação A, B e C segundo a maior dimensão horizontal ou vertical da superfície exposta;
  - Cálculo analítico de $S_2(z) = b \cdot F_r \cdot (z / 10)^p$ com limitação inferior de altura mínima ($z_{min}$) e parâmetros normativos tabelados de $b$, $F_r$ e $p$ conforme a Tabela 2 da norma.
- **Fator Estatístico ($S_3$ — Item 5.4):**
  - Fator estatístico de segurança e probabilidade de superação em função do tipo de edificação e do nível de ocupação humana (Grupos 1 a 5, cobrindo de instalações agrícolas provisórias $S_3 = 0,83$ a hospitais, centrais de comunicação e centrais de socorro $S_3 = 1,10$).
- **Velocidade Característica do Vento ($V_k$ — Item 5.5):**
  - $V_k = V_0 \cdot S_1 \cdot S_2 \cdot S_3$ em metros por segundo ($m/s$).
- **Pressão Dinâmica ($q$ — Item 5.6):**
  - $q = 0,613 \cdot V_k^2$ em Newtons por metro quadrado ($N/m^2$ ou $Pa$), convertível para $kN/m^2$ ou $kgf/m^2$.
- **Coeficientes de Pressão Externa ($C_{pe}$) e Coeficientes de Forma ($C_e$ — Itens 6 e 7):**
  - Paredes de edificações paralelepipédicas retangulares para vento a 0° e 90° (superfícies de barlavento, sotavento e paredes laterais segundo a relação $h/b$ e $a/b$ da Tabela 4);
  - Coberturas de uma, duas ou múltiplas águas com determinação contínua de sucção e sobrepressão em função da inclinação $\alpha$ do telhado (Tabelas 5 e 6);
  - Coberturas curvas, sheds e coberturas isoladas (marquises, hangares abertos);
  - Forças de arrasto global ($C_a$), força resultante de tombamento e excentricidade da carga horizontal.
- **Coeficientes de Pressão Interna ($C_{pi}$ — Item 6.2.5):**
  - Edificações com permeabilidade distribuída nas quatro paredes;
  - Edificações com aberturas dominantes em uma ou duas faces opostas (relação de área de abertura dominante sobre a área total de permeabilidade residual de 1 a 6 vezes);
  - Edificações hermeticamente estanques com avaliação de abertura acidental por quebra de esquadrias durante vendavais.

#### 2.2. Interligação com ABNT NBR 8800:2024 e ABNT NBR 6118:2023
Os valores de cargas e esforços característicos calculados pelo Eolo Platform são exportados em formato estruturado (JSON, Markdown e HTML) para compor as ações variáveis diretas das combinações de ações no Estado Limite Último (ELU) e Estado Limite de Serviço (ELS) estipuladas na **ABNT NBR 8800:2024** (*Projeto de estruturas de aço e mistas*) e na **ABNT NBR 6118:2023** (*Projeto de estruturas de concreto*).

---

### 3. Conformidade com a Legislação Brasileira de Software (Lei nº 9.609/1998)

O regime jurídico aplicável à distribuição gratuita oficial e suporte técnico do Eolo Platform observa estritamente a Lei nº 9.609/1998:

- **Art. 2º (Regime de Proteção dos Direitos do Autor):**
  - O código-fonte, documentação, diagramas, textos institucionais e identidade visual são obras intelectuais protegidas pelo direito autoral. O código-fonte público no GitHub é licenciado sob `AGPL-3.0-only`, enquanto documentação original e marca permanecem reservadas ao autor Fernando Nillsson Cidade.
- **Art. 7º (Prazo de Validade Técnica da Versão):**
  - Nos termos do Art. 7º da Lei nº 9.609/1998, a versão **`2026.12.10.0`** possui **prazo de validade técnica de 12 (doze) meses**, contados de 10 de dezembro de 2026, ou até a publicação de versão subsequente.
- **Art. 8º (Prestação de Serviços Técnicos Complementares no Brasil):**
  - Durante o prazo de validade técnica, disponibiliza-se atendimento técnico gratuito e não emergencial via e-mail (`linceu_lighthouse@outlook.com`) e correções corretivas de falhas confirmadas.

---

### 4. Conformidade com o Código de Defesa do Consumidor (Lei nº 8.078/1990 — CDC)

Embora a distribuição na Microsoft Store ocorra de forma 100% gratuita (sem cobrança, taxa ou assinatura — aplicando-se o art. 392 do Código Civil quanto à benesse e o art. 39, VIII quanto às normas técnicas), eventual incidência protetiva do CDC preserva integralmente as normas de ordem pública:

- **Arts. 24, 25, 46, 51 I e 54 §4º (Garantias Irrenunciáveis e Transparência):**
  - Nenhuma cláusula do EULA ou CLC exclui, atenua ou renuncia a direitos indisponíveis garantidos pelo CDC ou por legislação imperativa estrangeira (Diretiva UE 2024/2853 e Cyber Resilience Act). As limitações técnicas são destacadas ostensivamente em diálogo inicial (`DisclaimerDialog`).
- **Art. 101, Inciso I (Competência do Foro do Consumidor):**
  - Em ações propostas por consumidores residentes no Brasil, prevalece o foro do domicílio do consumidor.

---

### 5. Conformidade com Privacidade e Proteção de Dados (LGPD, Marco Civil e GDPR)

O Eolo Platform adota a filosofia **Sovereign Privacy e Local-First**, observando a **Lei nº 13.709/2018 (LGPD)**, o **Marco Civil (Lei nº 12.965/2014)** e o **GDPR**:

- **100% Offline e Sem Telemetria Própria:**
  - O aplicativo não efetua requisições de rede externa nem coleta telemetria própria. Grava em `%APPDATA%\EoloPlatform\disclaimer_ack.json` apenas a confirmação local de leitura do termo inicial.
- **Atendimento Voluntário por E-mail (LGPD Arts. 7º, 14 e 18; GDPR Arts. 6 e 15–22):**
  - E-mails enviados voluntariamente a `linceu_lighthouse@outlook.com` são tratados exclusivamente para suporte técnico gratuito; titulares podem exercer os direitos de acesso/eliminação pelo mesmo canal. Aplicativo e suporte não se destinam a menores de 13 anos (COPPA / LGPD art. 14).

---

### 6. Responsabilidade Profissional da Engenharia (Leis nº 5.194/1966, nº 6.496/1977 e nº 12.378/2010)

A prática profissional de Engenharia e Arquitetura é regida por CONFEA/CREA e CAU:

- **Caráter Auxiliar e Não Substituição do Profissional Habilitado:**
  - O **Eolo Platform** destina-se prioritariamente a estudos acadêmicos, testes e verificações preliminares; **não substitui engenheiro civil/estrutural ou arquiteto legalmente habilitado**, não é ferramenta infalível ou validada para decisões isoladas e pode conter erros de codificação ou inconsistências matemáticas.
  - Todo projeto executivo ou obra real exige conferência manual independente, validação em softwares consolidados na Engenharia Civil e recolhimento de **ART** (Lei nº 6.496/1977) ou **RRT** (Lei nº 12.378/2010; Código Penal art. 256).

---

### 7. Conformidade com as Diretrizes da Microsoft Store e Formato MSIX

Para publicação oficial gratuita na Microsoft Store:

- **Política de Privacidade 10.5.1:**
  - A política de privacidade oficial e permanente encontra-se em `https://github.com/fernandoncidade/EoloPlatform_rs/blob/main/docs/privacy-policy.md`, espelhada em `src/assets/PRIVACY_POLICY/Privacy_Policy_pt_BR.txt` e na aba `Privacidade` da janela `Sobre`.
- **SALT e Relação com a Microsoft:** A Microsoft Corporation não presta suporte nem responde pela privacidade do aplicativo; na ausência de termo específico ou em conflito quanto à plataforma, aplicam-se os SALT da Microsoft Store.
- **AppUserModelID e Integração Windows Shell:**
  - O executável registra `fernandoncidade.EoloPlatform`, mantendo agrupamento consistente na barra de tarefas do Windows 11.

---

### 8. Direitos Autorais da ABNT, Referências Bibliográficas e Estudo Acadêmico

- **Associação Brasileira de Normas Técnicas (ABNT):**
  - As normas técnicas **ABNT NBR 6123:2023**, **ABNT NBR 8800:2024** e **ABNT NBR 6118:2023** são obras intelectuais protegidas por direitos autorais de titularidade exclusiva da Associação Brasileira de Normas Técnicas (*Todos os direitos reservados. Nenhuma parte destas publicações pode ser reproduzida ou utilizada por qualquer meio sem permissão por escrito da ABNT*).
  - Nenhuma norma técnica da ABNT é reproduzida no software; disponibilizam-se exclusivamente suas referências bibliográficas oficiais no menu `Ajuda > Sobre o Eolo Platform... > Aba Avisos` (`src/assets/NOTICES/`), nos termos do art. 46, III e VIII da Lei nº 9.610/1998 e art. 10 da Convenção de Berna.
  - O **Eolo Platform** e seu autor não possuem nenhuma espécie de afiliação, patrocínio, chancela, homologação ou parceria formal com a ABNT.
- **Componentes e Bibliotecas de Terceiros (Open-Source):**
  - Todos os crates e bibliotecas de código aberto incorporados na compilação do software (como `egui`, `eframe`, `wgpu`, `rusqlite`, `serde`, fontes `Ubuntu` e `Noto Sans`) são devidamente atribuídos em `src/assets/NOTICES/NOTICE_pt_BR.txt` e acompanhados de seus respectivos textos de licença em `src/assets/LICENSES/`.

---

### 9. Natureza Auxiliar, Risco de Erros e Limitação de Responsabilidade em Produção

Nos termos do Código Civil Brasileiro (arts. 186, 392, 393, 421, 421-A, 422, 927 e 945), do CDC (arts. 6º III, 14 §3º II e 39 VIII, preservados os direitos legais irrenunciáveis dos arts. 24, 25, 46, 51 I, 54 §4º e 101 I e da Lei nº 9.609/1998 arts. 7º e 8º) e das normas internacionais aplicáveis ("AS IS" / "WITH ALL FAULTS", UCC § 2-316, Diretiva UE 2024/2853 e Cyber Resilience Act):
1. O software destina-se prioritariamente a **estudos acadêmicos, experimentações e verificações preliminares**, podendo conter erros de codificação, inconsistências matemáticas e instabilidades;
2. O aplicativo **não substitui engenheiro habilitado nem serve como ferramenta única ou definitiva para projetos executivos e produção**;
3. É obrigação exclusiva do usuário conferir manualmente todos os resultados (em exemplar oficial da norma) e validá-los por meio de ferramentas consolidadas na Engenharia Civil sob supervisão e ART/RRT de profissional legalmente habilitado (Leis nº 5.194/1966, nº 6.496/1977 e nº 12.378/2010).

</details>

---

## <a id="enus"></a>🇺🇸 English (US)

<details>
<summary><b>Click to expand / collapse the compliance document in English</b></summary><br>

# Eolo Platform — Legal, Normative, and Regulatory Compliance Mapping

**Version:** `2026.12.10.0`  
**Date:** `December 10, 2026`  
**Product:** Eolo Platform (`eolo.exe`, `eolo-cli.exe`)  
**Author & Copyright Holder:** Fernando Nillsson Cidade (Civil Engineer / Software Developer)  
**Institutional Contact:** `linceu_lighthouse@outlook.com`  
**Official Repository:** `https://github.com/fernandoncidade`  

---

### 1. Compliance Overview

**Eolo Platform** is a free auxiliary civil engineering study application written in pure Rust (Edition 2024 / Cargo 1.100.0) featuring an immediate-mode GUI powered by `egui`/`eframe`/`wgpu` and a headless CLI (`eolo-cli`). The software is intended primarily for academic study, experimentation, and preliminary checks of wind actions on buildings.

This document outlines the compliance framework of the software regarding:
1. Civil engineering bibliographic references from ABNT standards, primarily **ABNT NBR 6123:2023** (without reproducing copyrighted standard text);
2. Brazilian Software Law (**Federal Law No. 9,609/1998**);
3. Brazilian Consumer Defense Code (**Federal Law No. 8,078/1990 — CDC**);
4. Brazilian General Data Protection Law (**Federal Law No. 13,709/2018 — LGPD**) and Internet Civil Rights Framework (**Federal Law No. 12,965/2014**);
5. Legal rules governing professional engineering and architecture practice (**Federal Laws No. 5,194/1966, No. 6,496/1977 [ART], No. 12,378/2010 [RRT]**, Criminal Code Art. 256);
6. Applicable free distribution policies of the **Microsoft Store** (including SALT defaults, Privacy Policy 10.5.1, and MSIX guidelines).

---

### 2. Brazilian Technical Standards Compliance (ABNT)

#### 2.1. ABNT NBR 6123:2023 — Wind Forces on Buildings
The core computation engine (`src/engine/`) of Eolo Platform strictly complies with the mathematical formulations and tables established by the current revision of **ABNT NBR 6123:2023**:

- **Basic Wind Velocity ($V_0$ — Clause 5.1 & Annex A):**
  - Continuous mapping of basic wind velocity from the official Brazilian isopleth map for 3-second gusts with a 50-year recurrence interval at 10 meters above flat open terrain.
  - Structured geographic lookup incorporating coordinates, elevations, and normative velocities for all official FAB meteorological stations and Brazilian state capitals (`src/engine/isopleth_map.rs`).
- **Topographic Factor ($S_1$ — Clause 5.2):**
  - Precise implementation for flat or gently undulating terrain ($S_1 = 1.00$);
  - Slopes and escarpments with analytical calculation based on local elevation and slope angle $\theta$ ($S_1$ varying up to $1.0 + (S_1' - 1) \cdot (1 - z/d)$);
  - Symmetric and asymmetric ridges and hills.
- **Roughness, Dimensions, and Height Factor ($S_2$ — Clause 5.3):**
  - Five terrain roughness categories (I to V, spanning open water surfaces to dense metropolises with tall buildings);
  - Three building size classes (A, B, C based on the maximum horizontal or vertical dimension of the exposed surface);
  - Analytical computation of $S_2(z) = b \cdot F_r \cdot (z / 10)^p$ with normative lower-height thresholding ($z_{min}$) and official parameters $b$, $F_r$, and $p$ from Table 2.
- **Statistical Factor ($S_3$ — Clause 5.4):**
  - Probability-based statistical factor categorized by building occupancy, criticality, and design lifespan (Groups 1 to 5, ranging from temporary agricultural shelters $S_3 = 0.83$ to vital hospitals, communication facilities, and emergency shelters $S_3 = 1.10$).
- **Characteristic Wind Speed ($V_k$ — Clause 5.5):**
  - $V_k = V_0 \cdot S_1 \cdot S_2 \cdot S_3$ in meters per second ($m/s$).
- **Dynamic Wind Pressure ($q$ — Clause 5.6):**
  - $q = 0.613 \cdot V_k^2$ in Newtons per square meter ($N/m^2$ or $Pa$), convertible to $kN/m^2$ or $kgf/m^2$.
- **External Pressure Coefficients ($C_{pe}$) and Shape Factors ($C_e$ — Clauses 6 & 7):**
  - Rectangular parallelepiped walls subjected to wind at 0° and 90° (windward, leeward, and sidewall surfaces based on aspect ratios $h/b$ and $a/b$ from Table 4);
  - Single-pitch, gable (double-pitch), and multi-pitch roofs with continuous pressure and suction determination across varying roof pitches $\alpha$ (Tables 5 and 6);
  - Curved roofs, sawtooth (shed) industrial roofs, and isolated open canopies;
  - Global aerodynamic drag forces ($C_a$), base shear, overturning moment, and load eccentricity.
- **Internal Pressure Coefficients ($C_{pi}$ — Clause 6.2.5):**
  - Permeable buildings with distributed envelope porosity across four walls;
  - Envelopes with dominant openings on one or two opposite facades (dominant opening ratio relative to total residual area between 1 and 6);
  - Impermeable enclosures evaluating accidental fenestration breakage during severe storm events.

#### 2.2. Interoperability with ABNT NBR 8800:2024 and ABNT NBR 6118:2023
Calculated characteristic wind forces are structured and exported in standardized formats (JSON, Markdown, and HTML) ready to be integrated into Ultimate Limit State (ULS) and Serviceability Limit State (SLS) load combination models as prescribed by **ABNT NBR 8800:2024** (*Design of steel and composite structures*) and **ABNT NBR 6118:2023** (*Design of concrete structures*).

---

### 3. Compliance with Brazilian Software Law (Federal Law No. 9,609/1998)

Free official distribution and technical support for Eolo Platform observe Federal Law No. 9,609/1998:

- **Article 2 (Copyright Protection Regime):**
  - Source code, original documentation, institutional assets, and branding remain protected intellectual property. Public source code on GitHub is licensed under `AGPL-3.0-only`, while original documentation and brand elements remain copyright-reserved by Fernando Nillsson Cidade.
- **Article 7 (Technical Validity Period):**
  - Pursuant to Article 7 of Federal Law No. 9,609/1998, release **`2026.12.10.0`** carries a **12-month technical validity period**, commencing December 10, 2026, or until superseded by a subsequent release.
- **Article 8 (Complementary Technical Support in Brazil):**
  - During the technical validity period, free non-urgent email support (`linceu_lighthouse@outlook.com`) and corrective updates for confirmed bugs are maintained.

---

### 4. Compliance with Brazilian Consumer Defense Code (Federal Law No. 8,078/1990 — CDC)

Although official Microsoft Store distribution is 100% free of charge (with zero fees, subscriptions, or paid purchases — invoking Civil Code Art. 392 for gratuitous acts alongside CDC Art. 39(VIII)), any applicable statutory consumer provisions are fully preserved:

- **Articles 24, 25, 46, 51(I), and 54(§4) (Non-Waivable Protections & Conspicuous Notice):**
  - No EULA or CLC term waives or restricts non-waivable protections under CDC or mandatory international law (EU Directive 2024/2853 and Cyber Resilience Act). Limitations are highlighted upfront in `DisclaimerDialog`.
- **Article 101, Subsection I (Consumer Domicile Jurisdiction):**
  - In consumer-initiated claims in Brazil, jurisdiction lies in the forum of the consumer's domicile.

---

### 5. Compliance with Privacy and Data Protection Laws (LGPD, Marco Civil, and GDPR)

Eolo Platform implements a **Sovereign Privacy & Local-First** design consistent with **Law No. 13,709/2018 (LGPD)**, **Law No. 12,965/2014**, and **EU GDPR**:

- **100% Offline Execution & Zero Proprietary Telemetry:**
  - The software makes zero outbound network requests and embeds no analytics SDKs, writing only a local first-run disclaimer acceptance flag (`%APPDATA%\EoloPlatform\disclaimer_ack.json`).
- **Voluntary Support E-mails (LGPD Arts. 7, 14 & 18; GDPR Arts. 6 & 15–22):**
  - Emails sent voluntarily to `linceu_lighthouse@outlook.com` are processed solely for free support; data subjects may exercise access/deletion rights via email. The app and support channels do not target children under 13 (COPPA / LGPD Art. 14).

---

### 6. Professional Engineering Responsibility (Laws No. 5,194/1966, No. 6,496/1977 & No. 12,378/2010)

Engineering and architecture practice is regulated by CONFEA/CREA and CAU:

- **Auxiliary Tool — Does Not Replace a Licensed Professional:**
  - **Eolo Platform** is intended primarily for academic study, experimentation, and preliminary verification; it **does not replace legally qualified civil/structural engineers or architects**, is not a validated standalone production tool, and may contain coding or mathematical errors.
  - Real construction or production projects require manual verification, consolidated market software validation, and **ART** (Law No. 6,496/1977) or **RRT** (Law No. 12,378/2010; Criminal Code Art. 256).

---

### 7. Microsoft Store Policy Compliance & MSIX Standards

For free official distribution through the Microsoft Store:

- **Store Policy 10.5.1 (Privacy Policy):**
  - The public privacy policy is permanently published over HTTPS at `https://github.com/fernandoncidade/EoloPlatform_rs/blob/main/docs/privacy-policy.md`, mirrored locally in `src/assets/PRIVACY_POLICY/Privacy_Policy_en_US.txt` and accessible inside `Help > About Eolo Platform... > Privacy`.
- **SALT & Microsoft Non-Party Notice:** Microsoft Corporation provides no application support or privacy responsibility; Microsoft SALT terms apply where applicable alongside Store defaults.
- **AppUserModelID & Windows Shell Integration:**
  - The executable registers `fernandoncidade.EoloPlatform` for clean taskbar grouping and Windows 11 shell integration.

---

### 8. ABNT Copyrights, Bibliographic References & Academic Purpose

- **Brazilian Association of Technical Standards (ABNT):**
  - Technical standards **ABNT NBR 6123:2023**, **ABNT NBR 8800:2024**, and **ABNT NBR 6118:2023** are protected intellectual property exclusively owned by Associação Brasileira de Normas Técnicas (*All rights reserved. No part of these publications may be reproduced or utilized by any means without written permission from ABNT*).
  - No ABNT standard text is reproduced in the software; only official bibliographic references are provided under `Help > About Eolo Platform... > Notices` (`src/assets/NOTICES/`), pursuant to Art. 46, III & VIII of Brazilian Law No. 9,610/1998 and Berne Convention Art. 10.
  - **Eolo Platform** and its author have no affiliation, sponsorship, endorsement, certification, or partnership with ABNT.
- **Open-Source Third-Party Dependencies:**
  - All open-source crates and libraries incorporated into the binary (e.g., `egui`, `eframe`, `wgpu`, `rusqlite`, `serde`, `Ubuntu` and `Noto Sans` fonts) are credited in `src/assets/NOTICES/NOTICE_en_US.txt` and accompanied by their license texts in `src/assets/LICENSES/`.

---

### 9. Auxiliary Purpose, Error Risk & Production Liability Limitation

Pursuant to the Brazilian Civil Code (Arts. 186, 392, 393, 421, 421-A, 422, 927, and 945), the Brazilian CDC (Arts. 6(III), 14(§3)(II), and 39(VIII), preserving non-waivable statutory protections under Arts. 24, 25, 46, 51(I), 54(§4), and 101(I) and Law No. 9,609/1998 Arts. 7 & 8), and international standards ("AS IS" / "WITH ALL FAULTS", UCC § 2-316, EU Directive 2024/2853, and the EU Cyber Resilience Act):
1. The software is provided "as is" **primarily for academic study, experimentation, and preliminary checks**, and may contain coding bugs, mathematical inconsistencies, or instabilities;
2. The application **does not replace a licensed engineer and MUST NOT be relied upon as a standalone tool in production, structural construction, or execution design**;
3. It is the user's sole obligation to verify all inputs and outputs manually (against officially acquired standards) and validate with consolidated Civil Engineering software under a licensed professional's supervision and ART/RRT (Brazilian Laws No. 5,194/1966, No. 6,496/1977, and No. 12,378/2010).

</details>
