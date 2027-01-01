<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Licencia"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Versión"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Estrellas"></a>
</p>

<p align="center">
<a href="#instalación"><strong>Instalación</strong></a> ·
<a href="#inicio-rápido">Inicio rápido</a> ·
<a href="#comprobaciones-y-benchmarks">Comprobaciones</a> ·
<a href="#comparativa">Comparativa</a> ·
<a href="#sdk-y-ecosistema">SDK y documentación</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Idiomas:</strong>
<a href="../../README.md">English</a> ·
<a href="../ru/README.md">Русский</a> ·
<a href="../de/README.md">Deutsch</a> ·
<a href="README.md"><strong>Español</strong></a> ·
<a href="../fr/README.md">Français</a> ·
<a href="../it/README.md">Italiano</a> ·
<a href="../nl/README.md">Nederlands</a> ·
<a href="../pl/README.md">Polski</a> ·
<a href="../pt/README.md">Português</a> ·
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

<h3 align="center">Chromium sigiloso totalmente de código abierto con control de huella digital a nivel de código fuente C++ y entrada humanizada nativa.</h3>

<table><tr><td>
No es un conjunto de flags de lanzamiento ni una inyección de JavaScript sobre la página. Es un navegador Chromium real y totalmente de código abierto (<code>AGPL-3.0-only</code>) con parches de huella digital compilados en el código fuente C++ y entrada humanizada ejecutándose dentro del proceso del navegador. Reemplazo directo de lanzamiento para los clientes oficiales de Playwright y Puppeteer por CDP local: sin claves de licencia, sin cuentas y sin límites de sesiones.
</td></tr></table>

- **Totalmente de código abierto (`AGPL-3.0-only`)** — el código fuente del motor, la simulación nativa de entrada y los SDK son completamente abiertos, sin registro, claves de licencia ni límites de sesiones (hay una [licencia comercial](../../COMMERCIAL-LICENSE.md) opcional para productos de código cerrado).
- **Parches de Chromium a nivel de código fuente** — canvas, WebGL, WebGPU, audio, fuentes, GPU, pantalla, media queries de CSS, WebRTC sin fugas STUN, TLS ClientHello, zona horaria, configuración regional y eliminación de señales de automatización (`navigator.webdriver`, `Runtime.enable`, marcadores de modo headless).
- **Entrada humanizada nativa (`humanize=True`)** — trayectorias del puntero, clics dirigidos, cadencia de escritura con autocorrección y física de desplazamiento ejecutándose dentro de Chromium. El SDK devuelve un `Browser` nativo estándar sin envoltorios proxy.
- **Instalación y verificación automáticas** — en el primer lanzamiento, el SDK descarga una compilación compatible desde [GitHub Releases](https://github.com/ombralabs/ombra/releases) y verifica su firma Ed25519 y su suma de verificación SHA-256.
- **Perfiles persistentes y retransmisor de proxy seguro** — los perfiles con nombre conservan cookies, almacenamiento y `seed` con bloqueo entre procesos; los proxies HTTP/HTTPS/SOCKS5 con autenticación pasan por un retransmisor local en loopback para que las credenciales nunca aparezcan en los argumentos de la CLI.

## Instalación

**Python (3.10+):**

```bash
python -m pip install ombrabrowser
# Opcional: autodetección de zona horaria y configuración regional desde la salida del proxy (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+):**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# O con Puppeteer (Puppeteer 25+ requiere Node.js 22.12+):
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+):**

```bash
# Publicado en GitHub Packages (NuGet) — consulta sdks/dotnet/README.md para configurar el origen
dotnet add package Ombra --version 0.3.0
```

No es necesario ejecutar `playwright install chromium`. Migrar desde Playwright solo requiere dos líneas:

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Inicio rápido

**Python (Playwright):**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright o Puppeteer):**

```ts
import { launch } from "@ombralabs/sdk"; // o "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Para sitios con protección antibot** (perfil persistente + proxy residencial + `humanize` nativo):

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

Consulta [Configuración y Humanize](../../docs/configuration.md) para opciones de huella digital, preajustes, Docker e integraciones con agentes de IA, o [Solución de problemas](../../docs/troubleshooting.md) para consejos en Linux y contenedores.

## Comprobaciones y benchmarks

Ombra incluye un conjunto de verificación reproducible que cubre transporte (`L0`), identidad (`L1`), detectores de huella digital (`L2`: CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), fugas de CDP/automatización (`L3`: rebrowser, deviceandbrowserinfo), comportamiento (`L4`) y estabilidad entre lanzamientos y contextos (`L5`):

| Modo | Alcance | Puntuación | Nota | `L0` | `L1` | `L2` | `L3` | `L5` | Cobertura | Veredicto | Informe |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Ejecución local: `node checks/benchmark/run.mjs --headless --runs 5` (añade `--external fast` para objetivos externos). Los resultados reales siempre dependen de la reputación de la IP de salida, la región, el historial del perfil y los ajustes de lanzamiento.

→ **[Documentación completa de comprobaciones: superficies cubiertas, verificación de 6 capas, ejecución y puntuación (`CHECKS.md`)](CHECKS.md)** · [Referencia del benchmark (`checks/README.md`, EN)](../../checks/README.md)

## Comparativa

| Característica | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Motor del navegador | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Código abierto (motor + SDK) | Sí (`Apache-2.0`) | Sí (`MIT`) | Sí (`Apache-2.0`) | Sí (`MPL-2.0`) | SDK MIT, binario cerrado | **Sí (`AGPL-3.0-only` + Commercial)** |
| Cuentas / claves / límites de sesiones | Ninguno | Ninguno | Ninguno | Ninguno | Validación de licencia / límites por plan | **Ninguno** |
| Nivel de modificación | Ninguno | Inyección JS en la página | Parche CDP / cliente | Código fuente C++ (Firefox) | Código fuente C++ (Chromium) | **Código fuente C++ (Chromium)** |
| API de automatización | Playwright | Playwright | Playwright parcheado | Playwright (Firefox) | Playwright / Puppeteer | **Playwright y Puppeteer oficiales** |
| `seed` de huella digital coherente | No | No | No | Sí | Sí | **Sí, por perfil y eTLD+1** |
| `humanize` nativo en el navegador | No | No | No | Auxiliar de cursor | Envoltorio de cliente | **Integrado en el proceso del navegador** |
| Supresión de `Runtime.enable` / fugas CDP | No | No | Sí | N/A (Firefox) | Sí | **Parche del motor + invariantes del SDK** |
| Proxies autenticados sin fugas en CLI | No | No | No | No | Parcial | **Retransmisor local en loopback** |
| Gestor de perfiles sin conexión (GUI) | No | No | No | No | No | **Ombra Desktop (macOS, Linux, Windows)** |
| Migración desde Playwright | — | Cambio de import | Cambio de cliente | Cambio de motor | Cambio de import | **Cambio de import y `launch()`** |

## Cómo funciona

```mermaid
flowchart LR
    Script["Tu script<br/>Playwright · Puppeteer"]
    SDK["Ombra SDK<br/>launch() + puente CDP"]
    Relay["Retransmisor local de proxy<br/>cuando requiere autenticación"]
    Engine["Ombra Chromium<br/>motor parcheado en C++"]
    Client["Cliente nativo<br/>Playwright · Puppeteer"]
    Profile[("Perfil<br/>seed · cookies · almacenamiento")]

    Script -->|"launch()"| SDK
    SDK -->|"verificar + iniciar"| Engine
    SDK -.->|"autenticación de proxy"| Relay
    Relay -.-> Engine
    SDK -->|"conectar por CDP"| Client
    Script -->|"API de página"| Client
    Client -->|"CDP en loopback"| Engine
    Engine --> Profile
```

Al invocar `launch()`, el SDK verifica el motor (Ed25519 + SHA-256), bloquea el directorio del perfil, inicia un retransmisor en memoria sobre loopback si el proxy usa credenciales, lanza Ombra Chromium vinculado estrictamente a `127.0.0.1` y conecta el cliente oficial de Playwright o Puppeteer sin scripts de inicio, sin llamadas a `Runtime.enable` y sin sobrescrituras `Emulation.*`. Tras el lanzamiento, tu script se comunica directamente con Chromium.

Consulta [Arquitectura](../../docs/architecture.md) y el [contrato del SDK (`v0.2`)](../../docs/sdk-contract.md) para los detalles de invariantes y ciclo de vida.

## SDK y ecosistema

| Componente | Estado | Documentación y paquetes |
|---|---|---|
| **SDK de Python** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **SDK de Node.js / TypeScript** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **SDK de C# / .NET** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Motor Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | Descarga automática mediante SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Gestor de perfiles sin conexión (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Instaladores](https://github.com/ombralabs/manager/releases) |

### Documentación

- **[Comprobaciones y benchmarks (`CHECKS.md`)](CHECKS.md)** — superficies de huella digital cubiertas, verificación de 6 capas, resultados y ejecutor CLI ([versión completa EN](../../checks/README.md))
- **[Configuración y Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — preajustes de entrada humanizada, campos de huella digital, flags del motor, fuentes de Linux, Docker y agentes de IA
- **[Solución de problemas (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — bloqueos de Xvfb/headless, perfiles, fijación de canales, macOS Gatekeeper y esperas en Python síncrono
- **[Toda la documentación (`docs/README.md`)](../../docs/README.md)** — arquitectura, contrato del SDK, [comprobación de sigilo](../../docs/stealth-checkup.md), versionado e [índice de SDK (`sdks/README.md`)](../../sdks/README.md)

## Preguntas frecuentes

- **¿Es esto un fork de Playwright?** No — el SDK conecta Playwright o Puppeteer oficiales a Ombra Chromium por CDP local; todos los localizadores, esperas y tipos permanecen estándar.
- **¿Ombra es gratuito y necesito una clave de licencia?** Sí — Ombra es totalmente de código abierto bajo [`AGPL-3.0-only`](../../LICENSE) sin cuentas, claves de licencia ni límites de sesiones. Hay una [licencia comercial](../../COMMERCIAL-LICENSE.md) disponible para productos de código cerrado (`admin@ombrabrowser.dev`).
- **¿Necesito Ombra Desktop?** No — el SDK lanza el motor directamente (ideal para scripts, contenedores y CI); [Ombra Desktop](https://github.com/ombralabs/manager) es un gestor gráfico local y opcional.
- **¿Garantiza Ombra superar todas las comprobaciones antibot?** No — la detección depende de la reputación de la IP, la región, el historial del perfil y la configuración del objetivo. Usa [CHECKS.md](CHECKS.md) para medir objetivamente tu configuración exacta.
- **¿Para qué está diseñado Ombra?** Para automatización autorizada, pruebas de QA, monitorización, investigación y gestión de perfiles aislados. No se admite el acceso no autorizado ni el abuso.

## Seguridad, contribuciones y licencia

- **Seguridad:** verificación de binarios con Ed25519 + SHA-256, CDP únicamente en loopback (`127.0.0.1`), aislamiento en memoria de secretos de proxy y cero telemetría. Informa de vulnerabilidades en privado a través de [SECURITY.md](../../SECURITY.md).
- **Contribuciones:** consulta [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) y [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Valida los cambios localmente con `python3 tools/check_repo.py`.
- **Licencia:** doble licencia bajo [`AGPL-3.0-only`](../../LICENSE) y una [licencia comercial](../../COMMERCIAL-LICENSE.md) opcional. Consulta [NOTICE](../../NOTICE) para atribuciones de terceros.

## Enlaces

[Sitio web](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Lanzamientos](https://github.com/ombralabs/ombra/releases) · [Registro de cambios](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
