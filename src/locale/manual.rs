// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2025-2026 Fernando Nillsson Cidade
// Versão: 2026.12.10.0 | Data: 10 de dezembro de 2026
// Version: 2026.12.10.0 | Date: December 10, 2026

#[derive(Debug, Clone)]
pub struct ManualDetails {
    pub title: &'static str,
    pub items: &'static [&'static str],
}

#[derive(Debug, Clone)]
pub struct ManualSection {
    pub id: &'static str,
    pub title: &'static str,
    pub paragraphs: &'static [&'static str],
    pub bullets: &'static [&'static str],
    pub details: Option<ManualDetails>,
}

pub fn obter_secoes_manual(lang: &str) -> &'static [ManualSection] {
    match lang {
        "en_US" => SECOES_EN_US,
        _ => SECOES_PT_BR,
    }
}

const SECOES_PT_BR: &[ManualSection] = &[
    ManualSection {
        id: "visao_geral",
        title: "1. Visão Geral, Natureza Acadêmica & Filosofia Local-First",
        paragraphs: &[
            "O Eolo Platform é uma aplicação desktop desenvolvida nativamente em Rust (Edição 2024 / Cargo 1.100.0) com interface gráfica imediata acelerada na GPU via egui/eframe e banco de dados local SQLite, destinada EXCLUSIVAMENTE a fins de estudo acadêmico, pesquisa educacional e experimentação didática.",
            "Utilizando como referência bibliográfica a norma ABNT NBR 6123:2023 (Forças devidas ao vento em edificações), o software implementa rotinas computacionais experimentais para estudo das velocidades características (Vk), pressões dinâmicas (q), coeficientes de pressão externa (Cpe/Ce), coeficientes de pressão interna (Cpi), efeitos em beirais e envoltórias estimadas.",
            "A versão 2026.12.10.0 consolida a adaptação dinâmica em tempo real aos temas Claro e Escuro do Windows 11, a tradução instantânea entre Português (BR) e Inglês (US), a barra de ferramentas responsiva em moldura retangular fina e o modelo de licenciamento híbrido (GNU AGPLv3 para o código-fonte + EULA/CLC gratuitos na Microsoft Store + direitos reservados sobre documentação e marca originais). ATENÇÃO: esta ferramenta pode conter erros de codificação, inconsistências matemáticas, limitações de modelagem e instabilidades, NÃO servindo como ferramenta única ou definitiva para projetos reais/produção — confira sempre todos os resultados manualmente e em softwares consolidados.",
        ],
        bullets: &[
            "Finalidade Exclusivamente Acadêmica e Didática: Destinada ao aprendizado e simulação educacional; não possui homologação oficial nem substitui software comercial consolidado ou cálculo manual.",
            "Privacidade Soberana (100% Local-First e Offline): Todos os dados simulados permanecem exclusivamente na sua estação de trabalho, sem nuvem, sem telemetria e sem dependências externas.",
            "Referências Bibliográficas sem Reprodução de Normas: As normas técnicas da ABNT são protegidas por direitos autorais (todos os direitos reservados); as referências bibliográficas oficiais estão listadas em 'Ajuda > Sobre o Eolo Platform... > Avisos'.",
            "Dupla Distribuição Nativa: Aplicativo gráfico desktop (eolo.exe) e utilitário autônomo de linha de comando (eolo-cli.exe) para simulações acadêmicas.",
            "Primeiro Acesso — Termo Técnico Obrigatório: Na primeira abertura do aplicativo gráfico (eolo.exe), uma janela modal exibe as seis advertências técnicas e o resumo do licenciamento híbrido; marque a caixa de ciência para habilitar 'Concordar e Continuar' (ou clique em 'Recusar e Sair' para encerrar). O aceite fica gravado localmente em %APPDATA%\\EoloPlatform\\disclaimer_ack.json (em rotinas automatizadas, defina EOLO_SKIP_DISCLAIMER=1).",
        ],
        details: Some(ManualDetails {
            title: "Fluxo de Dimensionamento em 5 Abas",
            items: &[
                "Aba 1 — Localização & V0: Seleção de UF/Estação Meteorológica FAB, velocidade básica V0 e fatores S1, S2 e S3.",
                "Aba 2 — Geometria da Edificação: Vão livre (b), comprimento (a), pé-direito (h), inclinação (θ), beirais e espaçamentos.",
                "Aba 3 — Aberturas & Cpi: Simulação de edificação estanque, permeabilidade uniforme ou abertura dominante (portões/docas).",
                "Aba 4 — Diagrama de Cargas & 3D GPU: Pórtico transversal 2D e wireframe 3D orbital com vetores de sobrepressão e sucção.",
                "Aba 5 — Memorial de Cálculo ABNT: Geração e exportação do laudo completo em HTML5/PDF (A4), Markdown (.md) e JSON.",
            ],
        }),
    },
    ManualSection {
        id: "localizacao_v0_fatores",
        title: "2. Velocidade Básica V0 e Fatores S1, S2 e S3 (Aba 1)",
        paragraphs: &[
            "Na Aba 1, o engenheiro define a implantação geográfica da obra e os parâmetros meteorológicos, topográficos e estatísticos que transformam a velocidade básica V0 (rajada de 3s a 10m de altura em terreno aberto, recorrência de 50 anos) na velocidade característica Vk.",
            "O banco de dados interno contempla as 27 Unidades Federativas brasileiras e as 49 estações meteorológicas oficiais da Força Aérea Brasileira (FAB) constantes na Tabela C.1 e Figura 1 da ABNT NBR 6123:2023.",
        ],
        bullets: &[
            "Equação Fundamental da Velocidade Característica (Item 4.2): Vk = V0 · S1 · S2 · S3 (em m/s).",
            "Equação Fundamental da Pressão Dinâmica (Item 4.2): q = 0,613 · Vk² (em Pa, com Vk em m/s).",
            "Fator Topográfico S1 (Item 5.2): Terreno plano (S1 = 1,00), vales profundos protegidos (S1 = 0,90) ou interpolação analítica contínua para taludes e morros em função da inclinação θt, altura d e cota z.",
            "Fator de Rugosidade e Dimensões S2 (Item 5.3): Calculado por S2 = bm · Fr · (z/10)^p para as Categorias I a V e Classes A (≤ 20m), B (20m a 50m) e C (> 50m), respeitando o patamar constante até 10m na Categoria V e 5m nas demais.",
            "Fator Estatístico S3 (Item 5.4 e Tabela 4): Grupos 1 (S3 = 1,11) a 5 (S3 = 0,83), incluindo a redução normativa de 0,92 · S3 para elementos de vedação (telhas, terças e painéis de fachada).",
        ],
        details: Some(ManualDetails {
            title: "Dica de Engenharia — Seleção de V0",
            items: &[
                "Utilize o filtro de busca na tabela de estações da FAB para localizar rapidamente a cidade ou digite manualmente o valor interpolado das curvas isopléticas (30 m/s a 50 m/s).",
                "O painel lateral direito exibe em tempo real a memória dos parâmetros bm, Fr, expoente p, altura da camada limite zg e rugosidade z0.",
            ],
        }),
    },
    ManualSection {
        id: "geometria_cpe",
        title: "3. Geometria da Edificação e Coeficientes Externos Cpe/Ce (Aba 2)",
        paragraphs: &[
            "Na Aba 2, definem-se as dimensões globais em planta e elevação, a tipologia da cobertura e os espaçamentos estruturais dos pórticos e terças/longarinas.",
            "O motor analítico avalia automaticamente as relações adimensionais h/b (altura/vão) e a/b (comprimento/vão) para interpolar os coeficientes aerodinâmicos das Tabelas 6, 7, 8, 10, 13 e 14 da ABNT NBR 6123:2023.",
        ],
        bullets: &[
            "Tipologias Suportadas: Galpão a Duas Águas Simétrico (Tabela 7), Uma Água (Tabela 8), Arco Curvo / Abóbada (Figuras 7/8), Cobertura Isolada / Marquise / Posto (Tabela 14) e Shed Industrial (Tabela 10).",
            "Paredes Retangulares (Tabela 6): Determinação automática dos coeficientes de barlavento (+0,70 / +0,80), sotavento (-0,30 a -0,50), paredes laterais (-0,80 a -0,90) e zona de alta sucção cpe_médio na faixa min(0,2·b, h).",
            "Coberturas a Duas Águas (Tabela 7): Interpolação contínua para qualquer ângulo θ entre 0° e 60°, contemplando a inversão crítica entre sucção e sobrepressão na água de barlavento para inclinações entre 15° e 30°.",
            "Arrancamento Crítico em Beirais (Nota 1 da Tabela 7): Combina a sobrepressão da parede inferior (+0,70 ou +0,80) na face inferior do beiral com a forte sucção no topo (-0,80 a -1,20), resultando em ΔCp de até -2,00.",
        ],
        details: Some(ManualDetails {
            title: "Sincronização Automática de Classe Dimensional",
            items: &[
                "Quando a opção 'Determinar Classe (A, B ou C) automaticamente' está ativa, o Eolo Platform compara max(a, b, h_cumeeira) contra os limites de 20 m e 50 m e atualiza instantaneamente o fator S2.",
            ],
        }),
    },
    ManualSection {
        id: "aberturas_cpi_envoltorias",
        title: "4. Aberturas Dominantes, Pressão Interna Cpi e Envoltórias (Aba 3)",
        paragraphs: &[
            "Grandes aberturas em galpões industriais e hangares (como portões de doca rompidos ou abertos durante tempestades) alteram drasticamente o campo de pressão interna Cpi, sendo a principal causa de colapso de coberturas metálicas por arrancamento.",
            "A Aba 3 implementa integralmente o Item 6.3 e a Tabela 6.3.2 da ABNT NBR 6123:2023, combinando os casos extremos de Cpi positivo e negativo com as pressões externas para obter a envoltória crítica Δp = (Cpe - Cpi) · q.",
        ],
        bullets: &[
            "Edificação Estanque: Cpi entre -0,20 e 0,00.",
            "Quatro Faces Igualmente Permeáveis: Cpi = -0,30 ou 0,00 (adotando-se o mais nocivo para cada verificação).",
            "Abertura Dominante em Barlavento: Quando um portão frontal fica aberto para o vento, o ar infla o galpão com Cpi até +0,80, somando-se à sucção externa do telhado e amplificando o arrancamento.",
            "Abertura Dominante em Sotavento ou Face Paralela: Gera sucção interna severa (Cpi até -0,90), puxando as paredes e o telhado para dentro.",
            "Cargas Lineares Prontas para Pórtico e Terças: Conversão direta das pressões superficiais (kN/m²) em cargas distribuídas lineares (kN/m) multiplicadas pela largura de influência dos pórticos e das terças.",
        ],
        details: None,
    },
    ManualSection {
        id: "canvas_3d_memorial_cli",
        title: "5. Visualização 2D/3D na GPU, Memorial ABNT e Linha de Comando",
        paragraphs: &[
            "A Aba 4 apresenta o visualizador interativo acelerado por GPU em modo Pórtico Transversal 2D cotado ou Wireframe Tridimensional 3D orbital com vetores de pressão e sucção em escala real.",
            "A Aba 5 consolida o Memorial de Cálculo de estudo com referências às cláusulas da NBR 6123:2023 e Seção 11 ampliada de avisos técnicos, permitindo filtragem instantânea e exportação em HTML5/PDF (página A4 pronta para estudo e conferência independente), Markdown (.md) e arquivo de projeto (.json).",
        ],
        bullets: &[
            "Controles da Câmera 3D (Aba 4): Arraste com o botão esquerdo para orbitar (Yaw/Pitch), arraste com o botão direito para transladar (Pan) e use a roda do mouse para Zoom.",
            "Adaptação Dinâmica de Tema: O fundo do canvas, a grade do piso, os perfis metálicos e as cotas ajustam seu contraste automaticamente entre o Modo Escuro e o Modo Claro.",
            "Cenários Pré-Configurados (#1 a #5): Carregue com um clique galpões industriais, hangares portuários, postos de combustíveis, ginásios em arco e armazéns graneleiros.",
            "Utilitário Headless (eolo-cli.exe): Execute cálculos rápidos (`eolo-cli calc`, exibindo aviso de estudo e conferência independente ao final), gere memoriais (`eolo-cli report`), consulte isopletas (`eolo-cli isopleth`), liste cenários (`eolo-cli scenarios`), audite referências (`eolo-cli verify`), execute testes (`eolo-cli test`) e consulte versão, licença e limitações técnicas via `eolo-cli version` (ou `--version`, `-v`, `-V`).",
        ],
        details: Some(ManualDetails {
            title: "Suporte Oficial e Contato",
            items: &[
                "Para suporte técnico, dúvidas normativas ou relato de incidentes, contate o canal oficial: linceu_lighthouse@outlook.com.",
            ],
        }),
    },
    ManualSection {
        id: "licenciamento_lgpd_responsabilidade",
        title: "6. Licenciamento Híbrido, Privacidade (LGPD), Estudo Acadêmico & Isenção de Responsabilidade",
        paragraphs: &[
            "O Eolo Platform é uma obra intelectual de titularidade exclusiva de Fernando Nillsson Cidade (pessoa física), distribuída de forma inteiramente gratuita sob modelo híbrido: GNU AGPLv3 (AGPL-3.0-only) para o código-fonte público no GitHub; Termos Gratuitos de Licença de Usuário Final (EULA/CLC) para os binários oficiais distribuídos gratuitamente na Microsoft Store (sem restringir a AGPLv3); e reserva de direitos autorais e de marca ('Eolo Platform'™) sobre a documentação original, recursos visuais e materiais institucionais.",
            "AVISO DE NATUREZA AUXILIAR/ACADÊMICA, RISCO DE ERROS E VEDAÇÃO AO USO ISOLADO EM PRODUÇÃO: (1) Não substitui engenheiros ou profissionais legalmente habilitados e credenciados; (2) Não deve ser considerado ferramenta profissional plenamente validada, infalível ou suficiente por si só para fundamentar decisões técnicas; (3) Destina-se prioritariamente a estudos, experimentações, testes, verificações preliminares e comparação de resultados; (4) Não deve ser usado como única ferramenta de cálculo ou validação em projetos de execução profissional; (5) Pode apresentar erros de codificação, inconsistências matemáticas, limitações de modelagem e instabilidades; (6) Exige conferência independente e uso complementar de ferramentas consolidadas na Engenharia Civil.",
            "Nos termos do Código Civil Brasileiro (arts. 186, 392, 393, 421, 422, 927 e 945), do CDC (arts. 6º III, 14 §3º II e 39 VIII, resguardados os direitos inafastáveis dos arts. 24, 25, 46, 51 I, 54 §4º e 101 I), da Lei nº 9.609/1998 (arts. 7º e 8º) e do CP art. 256, bem como das ressalvas internacionais aplicáveis (UCC § 2-316 'AS IS', Diretiva UE 2024/2853 e CRA), o autor não responde por uso produtivo sem validação técnica e emissão de ART/RRT. Em conformidade com a LGPD (Lei nº 13.709/2018), GDPR e Política 10.5.1 da Microsoft Store, o app opera 100% offline e sem telemetria própria.",
        ],
        bullets: &[
            "Não Substitui Profissional Habilitado: Todo projeto real exige Engenheiro ou Arquiteto habilitado (CONFEA/CREA/CAU — Leis nº 5.194/1966, nº 6.496/1977 [ART] e nº 12.378/2010 [RRT]).",
            "Uso Preliminar e Conferência Independente Obrigatória: Audite manualmente todas as equações e valide em softwares consagrados e exemplares oficiais das normas técnicas.",
            "Direitos Autorais das Normas ABNT (Lei nº 9.610/1998 e Convenção de Berna): Nenhuma norma ABNT é reproduzida no aplicativo; as referências bibliográficas oficiais constam em 'Ajuda > Sobre o Eolo Platform... > Avisos'.",
            "Distribuição Gratuita e Suporte (Lei nº 9.609/1998, arts. 7º e 8º; CDC): Validade técnica de 12 meses a contar de 1 de dezembro de 2026 com suporte gratuito por e-mail (linceu_lighthouse@outlook.com), sem cobrança ou pagamento na Microsoft Store.",
        ],
        details: Some(ManualDetails {
            title: "Documentação Legal e Referências Bibliográficas Integradas",
            items: &[
                "Consulte as referências bibliográficas das normas ABNT na aba 'Avisos' e os textos integrais de 'EULA (Microsoft Store)', CLC, Privacidade, Copyright/Marca ('Eolo Platform'™) e as 12 licenças de terceiros ativas na janela 'Ajuda > Sobre o Eolo Platform...' (atalho Ctrl+I).",
                "O aceite do termo técnico inicial é salvo apenas localmente em %APPDATA%\\EoloPlatform\\disclaimer_ack.json (basta excluir esse arquivo para exibir o aviso novamente). Compilações comunitárias sem os ativos institucionais oficiais exibem avisos neutros compatíveis com a GNU AGPLv3.",
            ],
        }),
    },
];

const SECOES_EN_US: &[ManualSection] = &[
    ManualSection {
        id: "overview",
        title: "1. Overview, Academic Purpose & Local-First Philosophy",
        paragraphs: &[
            "Eolo Platform is a desktop application built natively in Rust (2024 Edition / Cargo 1.100.0) with a GPU-accelerated immediate-mode graphical interface powered by egui/eframe and local SQLite persistence, intended EXCLUSIVELY for academic study, educational learning, and didactic simulation.",
            "Using the Brazilian wind standard ABNT NBR 6123:2023 (Wind forces on buildings) as a bibliographic reference, the software implements experimental computational routines to study characteristic wind speeds (Vk), dynamic pressures (q), external pressure coefficients (Cpe/Ce), internal pressure coefficients (Cpi), eave uplift effects, and estimated load envelopes.",
            "Version 2026.12.10.0 consolidates live runtime adaptation to Windows 11 Light and Dark themes, instant runtime translation between Portuguese (BR) and English (US), a responsive toolbar housed inside a thin rectangular frame, and the hybrid licensing model (GNU AGPLv3 for source code + Free Official Microsoft Store EULA/CLC + All Rights Reserved on original docs & branding). WARNING: this software may contain coding bugs, mathematical inconsistencies, modeling limitations, or instabilities, and is NOT suitable as a standalone or definitive tool for workplace projects — always verify all results manually and with consolidated tools.",
        ],
        bullets: &[
            "Strictly Academic & Educational Purpose: Designed for study and educational exploration; it holds no regulatory certification and does not replace established commercial engineering software or manual calculations.",
            "Sovereign Privacy (100% Local-First & Offline): All study data stays strictly on your workstation, with zero cloud dependency and zero telemetry.",
            "Bibliographic References Without Standard Reproduction: ABNT standards are protected by copyright (all rights reserved); official bibliographic references are provided in 'Help > About Eolo Platform... > Notices'.",
            "Dual Native Distribution: Desktop GUI executable (eolo.exe) and standalone headless CLI utility (eolo-cli.exe) for academic study simulations.",
            "First Launch — Mandatory Technical Disclaimer: On first startup of the desktop GUI (eolo.exe), a blocking modal displays the six technical warnings and hybrid licensing summary; check the confirmation box to enable 'Agree and Continue' (or click 'Decline and Exit' to close). Acceptance is stored locally at %APPDATA%\\EoloPlatform\\disclaimer_ack.json (automated runs may set EOLO_SKIP_DISCLAIMER=1).",
        ],
        details: Some(ManualDetails {
            title: "5-Tab Structural Engineering Workflow",
            items: &[
                "Tab 1 — Location & V0: Select State/FAB Meteorological Station, basic wind speed V0, and factors S1, S2, and S3.",
                "Tab 2 — Building Geometry: Clear span (b), length (a), eave height (h), roof pitch (θ), overhangs, and structural spacings.",
                "Tab 3 — Openings & Cpi: Simulate impermeable enclosures, uniform permeability, or dominant openings (dock doors/hangars).",
                "Tab 4 — Load Diagrams & 3D GPU: Dimensioned 2D portal cross-section and interactive 3D orbital wireframe with pressure/suction vectors.",
                "Tab 5 — ABNT Calculation Report: Generate and export the formal calculation report in HTML5/PDF (A4), Markdown (.md), and JSON.",
            ],
        }),
    },
    ManualSection {
        id: "location_v0_factors",
        title: "2. Basic Wind Speed V0 and Factors S1, S2, S3 (Tab 1)",
        paragraphs: &[
            "In Tab 1, the engineer specifies the geographic site of the structure along with the meteorological, topographic, and statistical factors that transform the basic wind speed V0 (3-second gust at 10m height over open terrain, 50-year return period) into the characteristic wind speed Vk.",
            "The built-in database covers all 27 Brazilian states and the 49 official Brazilian Air Force (FAB) meteorological stations listed in Table C.1 and Figure 1 of ABNT NBR 6123:2023.",
        ],
        bullets: &[
            "Characteristic Wind Speed Equation (Clause 4.2): Vk = V0 · S1 · S2 · S3 (in m/s).",
            "Dynamic Wind Pressure Equation (Clause 4.2): q = 0.613 · Vk² (in Pa, with Vk in m/s).",
            "Topographic Factor S1 (Clause 5.2): Flat terrain (S1 = 1.00), sheltered deep valleys (S1 = 0.90), or continuous analytical interpolation for slopes and hills as a function of slope angle θt, height d, and elevation z.",
            "Roughness & Building Size Factor S2 (Clause 5.3): Computed via S2 = bm · Fr · (z/10)^p across Categories I to V and Classes A (≤ 20m), B (20m to 50m), and C (> 50m), enforcing constant S2 up to 10m in Category V and 5m in others.",
            "Statistical Factor S3 (Clause 5.4 & Table 4): Occupancy Groups 1 (S3 = 1.11) through 5 (S3 = 0.83), including the 0.92 · S3 code reduction for cladding and secondary elements.",
        ],
        details: Some(ManualDetails {
            title: "Engineering Tip — Selecting V0",
            items: &[
                "Use the search box in the FAB station table to quickly find a city or manually enter an interpolated isopleth value (30 m/s to 50 m/s).",
                "The right-hand summary panel displays live intermediate parameters bm, Fr, exponent p, gradient height zg, and roughness length z0.",
            ],
        }),
    },
    ManualSection {
        id: "geometry_cpe",
        title: "3. Building Geometry & External Coefficients Cpe/Ce (Tab 2)",
        paragraphs: &[
            "In Tab 2, you define the plan and elevation dimensions, roof typology, and structural spacings for portal frames and purlins/girts.",
            "The analytical engine automatically evaluates the dimensionless ratios h/b (height/span) and a/b (length/span) to interpolate aerodynamic coefficients from Tables 6, 7, 8, 10, 13, and 14 of ABNT NBR 6123:2023.",
        ],
        bullets: &[
            "Supported Typologies: Symmetric Duo-Pitch Warehouse (Table 7), Mono-Pitch Roof (Table 8), Curved Arch / Vault (Figures 7/8), Isolated Canopy / Gas Station (Table 14), and Industrial Shed Roof (Table 10).",
            "Rectangular Walls (Table 6): Automatic calculation of windward (+0.70 / +0.80), leeward (-0.30 to -0.50), side wall (-0.80 to -0.90), and high corner suction zone cpe_mean over min(0.2·b, h).",
            "Duo-Pitch Roofs (Table 7): Continuous interpolation for any pitch angle θ from 0° to 60°, capturing the dual suction/overpressure cases on the windward slope between 15° and 30°.",
            "Critical Eave Overhang Uplift (Table 7 Note 1): Combines windward wall overpressure (+0.70 or +0.80) on the underside of the overhang with upper roof suction (-0.80 to -1.20), producing net ΔCp up to -2.00.",
        ],
        details: Some(ManualDetails {
            title: "Automatic Dimensional Class Synchronization",
            items: &[
                "When 'Automatically determine Class (A, B, or C)' is enabled, Eolo Platform compares max(a, b, h_ridge) against the 20 m and 50 m thresholds and updates factor S2 in real time.",
            ],
        }),
    },
    ManualSection {
        id: "openings_cpi_envelopes",
        title: "4. Dominant Openings, Internal Pressure Cpi & Envelopes (Tab 3)",
        paragraphs: &[
            "Large openings in industrial warehouses and hangars (such as loading dock doors left open or breached during windstorms) dramatically alter internal pressure Cpi and are the leading cause of steel roof uplift failures.",
            "Tab 3 implements Clause 6.3 and Table 6.3.2 of ABNT NBR 6123:2023, combining extreme positive and negative Cpi states with external pressures to compute the governing net pressure envelope Δp = (Cpe - Cpi) · q.",
        ],
        bullets: &[
            "Impermeable Building: Cpi between -0.20 and 0.00.",
            "Four Equally Permeable Walls: Cpi = -0.30 or 0.00 (taking the most unfavorable value for each zone).",
            "Dominant Windward Opening: When a windward gate is open, wind pressurizes the interior up to Cpi = +0.80, adding directly to external roof suction and maximizing roof uplift.",
            "Dominant Leeward or Side Opening: Produces severe internal suction (Cpi down to -0.90), pulling walls and roof slopes inward.",
            "Ready-to-Use Linear Frame & Purlin Loads: Directly converts surface pressures (kN/m²) into distributed linear loads (kN/m) using frame and purlin tributary spacings.",
        ],
        details: None,
    },
    ManualSection {
        id: "canvas_3d_report_cli",
        title: "5. 2D/3D GPU Visualization, ABNT Report & Command Line",
        paragraphs: &[
            "Tab 4 features the GPU-accelerated interactive viewer with both a dimensioned 2D Portal Cross-Section mode and an orbital 3D Wireframe mode displaying real-time overpressure and suction vectors.",
            "Tab 5 generates the comprehensive study Calculation Report referencing applicable NBR 6123:2023 clauses with an expanded Section 11 technical disclaimer, supporting instant section filtering and export to HTML5/PDF (A4 layout for study and independent review), Markdown (.md), and JSON project files.",
        ],
        bullets: &[
            "3D Camera Controls (Tab 4): Left-click and drag to orbit (Yaw/Pitch), right-click and drag to pan, and scroll the mouse wheel to zoom.",
            "Dynamic Theme Adaptation: Canvas background, ground grid, steel members, and dimension labels automatically adjust contrast between Dark and Light themes.",
            "Preset Engineering Scenarios (#1 to #5): One-click loading for industrial warehouses, port hangars, gas station canopies, arched sports arenas, and agricultural grain silos.",
            "Headless CLI Utility (eolo-cli.exe): Run instant calculations (`eolo-cli calc`, including a study and independent-verification warning footer), export reports (`eolo-cli report`), query isopleths (`eolo-cli isopleth`), list presets (`eolo-cli scenarios`), verify traceability (`eolo-cli verify`), run tests (`eolo-cli test`), and inspect version, license, and technical limitations via `eolo-cli version` (or `--version`, `-v`, `-V`).",
        ],
        details: Some(ManualDetails {
            title: "Official Technical Support",
            items: &[
                "For technical support, normative inquiries, or bug reports, contact our official support channel: linceu_lighthouse@outlook.com.",
            ],
        }),
    },
    ManualSection {
        id: "licensing_privacy_responsibility",
        title: "6. Hybrid Licensing, Privacy (LGPD/GDPR), Academic Study & Liability Limitation",
        paragraphs: &[
            "Eolo Platform is an intellectual work wholly owned by Fernando Nillsson Cidade (natural person), distributed free of charge under a hybrid model: GNU AGPLv3 (AGPL-3.0-only) for the public source code on GitHub; Free Official Binary End-User Terms (EULA/CLC) for official packages distributed free on the Microsoft Store (never restricting AGPLv3 rights); and copyright/brand reservation ('Eolo Platform'™) over original institutional texts, documentation, and visual assets.",
            "AUXILIARY PURPOSE, ERROR RISK & MANDATORY VERIFICATION NOTICE: (1) Does not replace legally qualified Engineers or accredited specialists; (2) Must not be relied upon as a fully validated, infallible, or standalone decision tool; (3) Intended primarily for study, experimentation, testing, preliminary checks, and result comparison; (4) Must not be used as the sole calculation, sizing, or validation tool in projects intended for construction; (5) May contain coding bugs, mathematical inconsistencies, modeling limitations, instabilities, and incorrect results; (6) Requires independent manual verification and complementary use of consolidated Civil Engineering tools.",
            "Pursuant to the Brazilian Civil Code (Arts. 186, 392, 393, 421, 422, 927, and 945), the Brazilian CDC (Arts. 6(III), 14(§3)(II), and 39(VIII), preserving non-waivable rights under Arts. 24, 25, 46, 51(I), 54(§4), and 101(I)), Law No. 9,609/1998 (Arts. 7 & 8), Criminal Code Art. 256, UCC § 2-316 ('AS IS'), EU Directive 2024/2853, and Cyber Resilience Act carve-outs, responsibility for real-world execution remains exclusively with the licensed engineer (ART/RRT). In compliance with LGPD, GDPR, and Microsoft Store Policy 10.5.1, the app runs 100% offline with zero telemetry.",
        ],
        bullets: &[
            "Does Not Replace a Licensed Professional: Real construction projects require a legally registered Civil/Structural Engineer or Architect (CONFEA/CREA/CAU — Brazilian Laws No. 5,194/1966, No. 6,496/1977 [ART], and No. 12,378/2010 [RRT]).",
            "Mandatory Independent Verification: Check every formula, input, and boundary condition manually and validate with established commercial software.",
            "ABNT Standards Copyright (Law No. 9,610/1998 & Berne Convention): No ABNT standard text is reproduced in the software; official bibliographic references are provided in 'Help > About Eolo Platform... > Notices'.",
            "Free Distribution & Support (Law No. 9,609/1998, Arts. 7 & 8; CDC): 12-month technical validity from December 1, 2026 with free e-mail support (linceu_lighthouse@outlook.com), with no paid fees on the Microsoft Store.",
        ],
        details: Some(ManualDetails {
            title: "Built-In Legal Documentation & Bibliographic References",
            items: &[
                "Review the bibliographic references of ABNT standards in the 'Notices' tab and the full texts of 'EULA (Microsoft Store)', CLC, Privacy Policy, Copyright/Trademark Notice ('Eolo Platform'™), and the 12 active third-party licenses inside 'Help > About Eolo Platform...' (shortcut Ctrl+I).",
                "First-launch technical disclaimer acceptance is saved strictly locally at %APPDATA%\\EoloPlatform\\disclaimer_ack.json (delete this file to display the prompt again). Community builds compiled without official institutional assets display clean neutral GNU AGPLv3 fallback notices.",
            ],
        }),
    },
];
