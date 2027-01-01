<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Licença"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Lançamento"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Estrelas"></a>
</p>

<p align="center">
<a href="#instalação"><strong>Instalação</strong></a> ·
<a href="#início-rápido">Início rápido</a> ·
<a href="#verificações-e-benchmarks">Verificações</a> ·
<a href="#comparação">Comparação</a> ·
<a href="#sdks-e-ecossistema">SDKs e documentação</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Idiomas:</strong>
<a href="../../README.md">English</a> ·
<a href="../ru/README.md">Русский</a> ·
<a href="../de/README.md">Deutsch</a> ·
<a href="../es/README.md">Español</a> ·
<a href="../fr/README.md">Français</a> ·
<a href="../it/README.md">Italiano</a> ·
<a href="../nl/README.md">Nederlands</a> ·
<a href="../pl/README.md">Polski</a> ·
<a href="README.md"><strong>Português</strong></a> ·
<a href="../ro/README.md">Română</a> ·
<a href="../tr/README.md">Türkçe</a> ·
<a href="../uk/README.md">Українська</a> ·
<a href="../vi/README.md">Tiếng Việt</a> ·
<a href="../id/README.md">Bahasa Indonesia</a> ·
<a href="../zh-Hans/README.md">简体中文</a> ·
<a href="../zh-Hant/README.md">繁體中文</a> ·
<a href="../ja/README.md">日本語</a> ·
<a href="../ko/README.md">한국어</a> ·
<a href="../th/README.md">ไทย</a> ·
<a href="../hi/README.md">हिंदी</a> ·
<a href="../fil/README.md">Filipino</a> ·
<a href="../km/README.md">ខ្មែរ</a>
</sub>
</p>

---

<h3 align="center">Chromium stealth totalmente open source com controles de fingerprint no nível do código-fonte C++ e entrada humanizada nativa.</h3>

<table><tr><td>
Não é um conjunto de flags de inicialização nem injeção de JavaScript sobre a página. É um navegador Chromium real e totalmente open source (<code>AGPL-3.0-only</code>) com patches de fingerprint compilados no código-fonte C++ e entrada humanizada executada dentro do processo do navegador. Substituto direto de inicialização para o Playwright e Puppeteer oficiais via CDP local — sem chaves de licença, sem contas e sem limites de sessão.
</td></tr></table>

- **Totalmente open source (`AGPL-3.0-only`)** — código-fonte do motor, simulação nativa de entrada e SDKs são completamente abertos, sem cadastro, chaves de licença ou limites de sessão ([Licença Comercial](../../COMMERCIAL-LICENSE.md) opcional para produtos de código fechado).
- **Patches de Chromium no nível do código-fonte** — canvas, WebGL, WebGPU, áudio, fontes, GPU, tela, media queries CSS, WebRTC sem vazamentos STUN, TLS ClientHello, fuso horário, locale e remoção de sinais de automação (`navigator.webdriver`, `Runtime.enable`, marcadores headless).
- **Entrada humanizada nativa (`humanize=True`)** — trajetórias de ponteiro, cliques mirados, cadência de digitação com autocorreção e física de rolagem executados dentro do Chromium. O SDK retorna um `Browser` nativo comum, sem wrappers de proxy.
- **Instalação e verificação automáticas** — na primeira inicialização, o SDK baixa um build compatível do [GitHub Releases](https://github.com/ombralabs/ombra/releases) e verifica sua assinatura Ed25519 e o checksum SHA-256.
- **Perfis persistentes e relay de proxy seguro** — perfis nomeados preservam cookies, armazenamento e `seed` com bloqueio entre processos; proxies HTTP/HTTPS/SOCKS5 autenticados passam por um relay de loopback local para que credenciais nunca apareçam nos argumentos da CLI.

## Instalação

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Opcional: detectar automaticamente fuso horário e locale pela saída do proxy (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Ou com Puppeteer (Puppeteer 25+ requer Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Hospedado no GitHub Packages (NuGet) — veja sdks/dotnet/README.md para configurar a origem
dotnet add package Ombra --version 0.3.0
```

Não é necessário executar `playwright install chromium`. Migrar do Playwright leva duas linhas:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Início rápido

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright ou Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // ou "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Para sites com proteção anti-bot** (perfil persistente + proxy residencial + `humanize` nativo):

```python
from ombrabrowser import launch_persistent_context

context = launch_persistent_context(
    profile="pricing-eu",
    proxy="socks5://user:pass@residential-proxy:1080",
    fingerprint={"timezone": "auto", "locale": "auto"},
    headless=False,
    humanize=True,
)
page = context.new_page()
page.goto("https://example.com")
context.close()
```

Consulte [Configuração e Humanize](../../docs/configuration.md) para opções de fingerprint, presets, Docker e integrações com agentes de IA, ou [Solução de problemas](../../docs/troubleshooting.md) para dicas em Linux e contêineres.

## Verificações e benchmarks

O Ombra traz uma suíte reproduzível de verificação cobrindo transporte (`L0`), identidade (`L1`), detectores de fingerprint (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), vazamentos de CDP/automação (`L3`: rebrowser, deviceandbrowserinfo), comportamento (`L4`) e estabilidade entre inicializações e contextos (`L5`):

| Modo | Escopo | Pontuação | Nota | `L0` | `L1` | `L2` | `L3` | `L5` | Cobertura | Veredito | Relatório |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Executar localmente: `node checks/benchmark/run.mjs --headless --runs 5` (adicione `--external fast` para alvos externos). Os resultados reais sempre dependem da reputação do IP de saída, da região, do histórico do perfil e das configurações de inicialização.

→ **[Documentação completa de verificações: superfícies cobertas, checkup em 6 camadas, execução e pontuação (`CHECKS.md`)](CHECKS.md)** · [Referência do benchmark (`checks/README.md`, EN)](../../checks/README.md)

## Comparação

| Recurso | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Motor do navegador | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Open source (motor + SDK) | Sim (`Apache-2.0`) | Sim (`MIT`) | Sim (`Apache-2.0`) | Sim (`MPL-2.0`) | SDK MIT, binário fechado | **Sim (`AGPL-3.0-only` + Commercial)** |
| Contas / chaves / limites de sessão | Nenhum | Nenhum | Nenhum | Nenhum | Checagem de licença / limites de plano | **Nenhum** |
| Nível de modificação | Nenhum | Injeção de JS na página | Patch CDP / cliente | Código-fonte C++ (Firefox) | Código-fonte C++ (Chromium) | **Código-fonte C++ (Chromium)** |
| API de automação | Playwright | Playwright | Playwright modificado | Playwright (Firefox) | Playwright / Puppeteer | **Playwright e Puppeteer oficiais** |
| `seed` de fingerprint coerente | Não | Não | Não | Sim | Sim | **Sim, por perfil e eTLD+1** |
| `humanize` nativo no navegador | Não | Não | Não | Auxiliar de cursor | Wrapper de cliente | **Integrado ao processo do navegador** |
| Supressão de `Runtime.enable` / vazamentos CDP | Não | Não | Sim | N/A (Firefox) | Sim | **Patch no motor + invariantes do SDK** |
| Proxies autenticados sem vazamentos na CLI | Não | Não | Não | Não | Parcial | **Relay de loopback local** |
| Gerenciador de perfis offline (GUI) | Não | Não | Não | Não | Não | **Ombra Desktop (macOS, Linux, Windows)** |
| Migração do Playwright | — | Troca de import | Troca de cliente | Troca de motor | Troca de import | **Troca de import e `launch()`** |

## Como funciona

```mermaid
flowchart LR
    Script["Seu script<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + ponte CDP"]
    Relay["Relay de proxy local<br/>quando há autenticação"]
    Engine["Ombra Chromium<br/>motor com patches em C++"]
    Client["Cliente nativo<br/>Playwright · Puppeteer"]
    Profile[("Perfil<br/>seed · cookies · armazenamento")]

    Script -->|"launch()"| SDK
    SDK -->|"verificar + iniciar"| Engine
    SDK -.->|"autenticação do proxy"| Relay
    Relay -.-> Engine
    SDK -->|"conectar via CDP"| Client
    Script -->|"API da página"| Client
    Client -->|"CDP loopback"| Engine
    Engine --> Profile
```

Ao chamar `launch()`, o SDK verifica o motor (Ed25519 + SHA-256), bloqueia o diretório do perfil, inicia um relay de loopback em memória se o proxy usar credenciais, inicia o Ombra Chromium vinculado estritamente a `127.0.0.1` e conecta o cliente oficial do Playwright ou Puppeteer sem scripts de inicialização, sem chamadas `Runtime.enable` e sem sobrescritas `Emulation.*`. Após a inicialização, seu script fala diretamente com o Chromium.

Consulte [Arquitetura](../../docs/architecture.md) e o [contrato do SDK (`v0.2`)](../../docs/sdk-contract.md) para detalhes de invariantes e ciclo de vida.

## SDKs e ecossistema

| Componente | Status | Documentação e pacotes |
|---|---|---|
| **SDK Python** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **SDK Node.js / TypeScript** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **SDK C# / .NET** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Motor Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | Download automático via SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Gerenciador de perfis offline (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Instaladores](https://github.com/ombralabs/manager/releases) |

### Documentação

- **[Verificações e benchmarks (`CHECKS.md`)](CHECKS.md)** — superfícies de fingerprint cobertas, verificação em 6 camadas, resultados e executor CLI ([versão completa EN](../../checks/README.md))
- **[Configuração e Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — presets de entrada humanizada, campos de fingerprint, flags do motor, fontes Linux, Docker e agentes de IA
- **[Solução de problemas (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — bloqueios Xvfb/headless, perfis, fixação de canais, macOS Gatekeeper e esperas em Python síncrono
- **[Toda a documentação (`docs/README.md`)](../../docs/README.md)** — arquitetura, contrato do SDK, [checkup de stealth](../../docs/stealth-checkup.md), versionamento e [índice de SDKs (`sdks/README.md`)](../../sdks/README.md)

## FAQ

- **Isto é um fork do Playwright?** Não — o SDK conecta o Playwright ou Puppeteer oficiais ao Ombra Chromium via CDP local; todos os locators, esperas e tipos continuam padrão.
- **O Ombra é gratuito e preciso de uma chave de licença?** Sim — o Ombra é totalmente open source sob [`AGPL-3.0-only`](../../LICENSE), sem contas, chaves de licença ou limites de sessão. Uma [Licença Comercial](../../COMMERCIAL-LICENSE.md) está disponível para produtos de código fechado (`admin@ombrabrowser.dev`).
- **Preciso do Ombra Desktop?** Não — o SDK inicia o motor diretamente (ideal para scripts, contêineres e CI); o [Ombra Desktop](https://github.com/ombralabs/manager) é um gerenciador gráfico offline opcional.
- **O Ombra garante passar por todas as verificações de bots?** Não — a detecção depende da reputação do IP, região, histórico do perfil e configuração do alvo. Use [CHECKS.md](CHECKS.md) para medir objetivamente sua configuração exata.
- **Para que o Ombra foi criado?** Automação autorizada, testes de QA, monitoramento, pesquisa e gerenciamento de perfis isolados. Acesso não autorizado e abuso não são suportados.

## Segurança, contribuição e licença

- **Segurança:** verificação de binários com Ed25519 + SHA-256, CDP apenas em loopback (`127.0.0.1`), isolamento em memória dos segredos de proxy, zero telemetria. Relate vulnerabilidades de forma privada via [SECURITY.md](../../SECURITY.md).
- **Contribuição:** consulte [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) e [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Valide alterações localmente com `python3 tools/check_repo.py`.
- **Licença:** licenciamento duplo sob [`AGPL-3.0-only`](../../LICENSE) e uma [Licença Comercial](../../COMMERCIAL-LICENSE.md) opcional. Consulte [NOTICE](../../NOTICE) para atribuições de terceiros.

## Links

[Site](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Lançamentos](https://github.com/ombralabs/ombra/releases) · [Changelog](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
