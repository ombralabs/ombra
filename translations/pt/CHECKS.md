# Verificações e validação do Ombra

[← Voltar ao README (Português)](README.md) · [Referência completa do benchmark (`checks/README.md`, EN)](../../checks/README.md) · [Metodologia de checkup de stealth (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Idiomas:</strong>
<a href="../../checks/README.md">English</a> ·
<a href="../ru/CHECKS.md">Русский</a> ·
<a href="../de/CHECKS.md">Deutsch</a> ·
<a href="../es/CHECKS.md">Español</a> ·
<a href="../fr/CHECKS.md">Français</a> ·
<a href="../it/CHECKS.md">Italiano</a> ·
<a href="../nl/CHECKS.md">Nederlands</a> ·
<a href="../pl/CHECKS.md">Polski</a> ·
<a href="CHECKS.md"><strong>Português</strong></a> ·
<a href="../ro/CHECKS.md">Română</a> ·
<a href="../tr/CHECKS.md">Türkçe</a> ·
<a href="../uk/CHECKS.md">Українська</a> ·
<a href="../vi/CHECKS.md">Tiếng Việt</a> ·
<a href="../id/CHECKS.md">Bahasa Indonesia</a> ·
<a href="../zh-Hans/CHECKS.md">简体中文</a> ·
<a href="../zh-Hant/CHECKS.md">繁體中文</a> ·
<a href="../ja/CHECKS.md">日本語</a> ·
<a href="../ko/CHECKS.md">한국어</a> ·
<a href="../th/CHECKS.md">ไทย</a> ·
<a href="../hi/CHECKS.md">हिंदी</a> ·
<a href="../fil/CHECKS.md">Filipino</a> ·
<a href="../km/CHECKS.md">ខ្មែរ</a>
</sub>
</p>

---

Em vez de fazer promessas genéricas de "100% indetectável", o Ombra adota um procedimento de verificação reproduzível sob condições registradas. O diretório [`checks/`](../../checks/README.md) automatiza a metodologia de [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) e armazena relatórios JSON verificáveis de lançamentos.

> Os resultados reais em qualquer site sempre dependem da reputação do IP de saída, região, histórico do perfil, versão do detector e configuração de inicialização.

## Resultados atuais dos benchmarks

| Modo | Escopo | Pontuação | Nota | `L0` | `L1` | `L2` | `L3` | `L5` | Cobertura | Veredito | Relatório |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Superfícies tratadas pelo motor e pelo SDK

| Superfície / sinal | Playwright padrão | Ombra | Implementação |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | Patch C++ no motor |
| `window.chrome` | ausente no headless | objeto completo | Corresponde ao Chrome regular |
| `navigator.plugins` | `0` no headless | conjunto coerente de plugins | Nível do motor |
| User-Agent e Client Hints | `HeadlessChrome`, divergência de marca | `Google Chrome` + `Sec-CH-UA*` alinhados | Patch C++ de UA e UA-CH |
| Artefatos CDP (`Runtime.enable`, `UtilityScript`) | sinalizados por detectores | suprimidos pelo motor; o SDK nunca chama `Runtime.enable` | Patch no motor + invariante `SI-01` |
| Vazamento de IP via WebRTC | expõe o IP local/do host | informa o IP de saída sem enviar STUN real | Patch WebRTC do motor (`--webrtc-ip`) |
| TLS e HTTP/2 | depende da configuração | pilha de rede do Chromium + perfil ClientHello `chrome-<major>` | Patch de perfil TLS do motor |
| WebGL e WebGPU | renderizador por software / divergência de GPU | limites e tabelas de extensões WebGL/WebGPU unificados | Patches de GPU do motor |
| Fontes, locale e fuso horário | valores do host, desvio de `Intl` | tabelas coerentes de fontes, locale ICU e fuso horário | Patches de fontes e ICU do motor |
| Simulação de entrada | teletransporte do cursor, `fill()` instantâneo | curvas nativas, ritmo de digitação, física de rolagem | `humanize` nativo no processo do navegador |
| Estabilidade do fingerprint | muda ou vaza dados do host | determinístico por `seed` entre reinicializações e frames | Motor `seed` + perfil persistente |

## Seis camadas do checkup (`L0`–`L5`)

Antes de lançar ou colocar uma configuração em produção, execute todas as seis camadas do checkup exatamente com o build do motor, o cliente de automação e o proxy que você pretende usar:

| Camada | Exemplos de alvos | Critérios de aprovação |
|---|---|---|
| **L0 Transporte** | TrackMe, páginas de vazamento IP/WebRTC, eco de cabeçalhos | Apenas o IP de saída do proxy é visível; JA4 e HTTP/2 correspondem ao build do Chromium; nenhuma credencial de proxy em argv |
| **L1 Identidade** | Sonda local, Sannysoft, Intoli, verificação de UA-CH | Sem contradições entre UA, Client Hints, plataforma, GPU, fontes, tela e locale |
| **L2 Fingerprint** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Sem marcadores headless ou `lie`; o fingerprint permanece estável entre recarregamentos |
| **L3 Automação** | rebrowser, deviceandbrowserinfo, botd, auditoria de comandos CDP | Sem vazamentos de `Runtime.enable`, init-script, binding ou `navigator.webdriver` |
| **L4 Comportamento** | Sonda de fidelidade de entrada, rastros de humanize, teste rápido de desafios ao vivo | Eventos com `isTrusted: true`, ordenação e temporização naturais, curvas de ponteiro e rolagem realistas |
| **L5 Estabilidade** | Inicializações repetidas, workers, iframes de mesma origem/origem cruzada, paridade entre SDKs | O mesmo `seed` reproduz um fingerprint idêntico em todos os contextos |

## Como reproduzir localmente

```bash
# Benchmark local (65 sondas rígidas + verificação de sensibilidade do seed)
node checks/benchmark/run.mjs --headless --runs 5

# Verificação completa: sondas locais + conjunto rápido de detectores externos (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Exibir o resumo de pontuações de todos os relatórios salvos
node checks/benchmark/score.mjs checks/results/
```

- **Presets de `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (todos os 11 verificadores externos).
- **Sistema de pontuação (0–100):** qualquer falha crítica (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` ou vazamento direto) limita rigidamente a pontuação a `49 (F)`. O limite mínimo padrão de lançamento é `85`, e qualquer queda de estabilidade ou no status de um alvo bloqueia a publicação como regressão.

A referência completa de flags da CLI, formato dos relatórios JSON, sonda manual (`serve.py`), comparação offline (`compare.py`) e testes automatizados está em [`checks/README.md`](../../checks/README.md), o catálogo completo de sondas em [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md) e a metodologia completa em [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
