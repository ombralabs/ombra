<p align="center">
<img src="../../assets/logo.svg" width="72" height="72" alt="Ombra">
</p>

<h1 align="center">Ombra</h1>

<p align="center">
<a href="https://pypi.org/project/ombrabrowser/"><img src="https://img.shields.io/pypi/v/ombrabrowser?label=PyPI" alt="PyPI"></a>
<a href="https://www.npmjs.com/package/@ombralabs/sdk"><img src="https://img.shields.io/npm/v/@ombralabs/sdk?label=npm" alt="npm"></a>
<a href="../../LICENSE"><img src="https://img.shields.io/github/license/ombralabs/ombra?style=flat" alt="Licence"></a>
<a href="https://github.com/ombralabs/ombra/releases"><img src="https://img.shields.io/github/v/release/ombralabs/ombra?label=release" alt="Version"></a>
<a href="https://github.com/ombralabs/ombra/stargazers"><img src="https://img.shields.io/github/stars/ombralabs/ombra?style=flat" alt="Étoiles"></a>
</p>

<p align="center">
<a href="#installation"><strong>Installation</strong></a> ·
<a href="#démarrage-rapide">Démarrage rapide</a> ·
<a href="#vérifications-et-benchmarks">Vérifications</a> ·
<a href="#comparaison">Comparaison</a> ·
<a href="#sdk-et-écosystème">SDK et docs</a> ·
<a href="https://github.com/ombralabs/ombra/discussions">Discussions</a>
</p>

---

<p align="center">
<sub>
<strong>Langues :</strong>
<a href="../../README.md">English</a> ·
<a href="../ru/README.md">Русский</a> ·
<a href="../de/README.md">Deutsch</a> ·
<a href="../es/README.md">Español</a> ·
<a href="README.md"><strong>Français</strong></a> ·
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

<h3 align="center">Chromium furtif entièrement open source avec contrôle d'empreinte au niveau du code source C++ et saisie humanisée native.</h3>

<table><tr><td>
Ni un assemblage d'options de lancement, ni une injection JavaScript par-dessus la page. Un véritable navigateur Chromium entièrement open source (<code>AGPL-3.0-only</code>) dont les correctifs d'empreinte sont compilés dans le code source C++ et dont la saisie humanisée s'exécute dans le processus navigateur. Remplacement direct du lancement pour Playwright et Puppeteer officiels via CDP local — sans clé de licence, sans compte et sans limite de sessions.
</td></tr></table>

- **Entièrement open source (`AGPL-3.0-only`)** — le code source du moteur, la simulation native de saisie et les SDK sont totalement ouverts, sans inscription, clé de licence ni limite de sessions ([licence commerciale](../../COMMERCIAL-LICENSE.md) optionnelle pour les produits à code fermé).
- **Correctifs Chromium au niveau du code source** — canvas, WebGL, WebGPU, audio, polices, GPU, écran, media queries CSS, WebRTC sans fuite STUN, TLS ClientHello, fuseau horaire, locale et suppression des signaux d'automatisation (`navigator.webdriver`, `Runtime.enable`, marqueurs headless).
- **Saisie humanisée native (`humanize=True`)** — trajectoires de pointeur, clics ciblés, cadence de frappe avec autocorrection et physique de défilement s'exécutent dans Chromium. Le SDK retourne un `Browser` natif standard sans surcouche proxy.
- **Installation et vérification automatiques** — au premier lancement, le SDK télécharge un build compatible depuis [GitHub Releases](https://github.com/ombralabs/ombra/releases) et vérifie sa signature Ed25519 ainsi que sa somme de contrôle SHA-256.
- **Profils persistants et relais proxy sécurisé** — les profils nommés conservent cookies, stockage et `seed` avec verrouillage inter-processus ; les proxys HTTP/HTTPS/SOCKS5 authentifiés passent par un relais local de bouclage (loopback) afin que les identifiants n'apparaissent jamais dans les arguments CLI.

## Installation

**Python (3.10+) :**

```bash
python -m pip install ombrabrowser
# Optionnel : détection automatique du fuseau horaire et de la locale depuis l'IP de sortie du proxy (timezone="auto", locale="auto")
python -m pip install "ombrabrowser[geoip]"
```

**Node.js / TypeScript (20+) :**

```bash
npm install @ombralabs/sdk "playwright-core@^1.60.0"
# Ou avec Puppeteer (Puppeteer 25+ nécessite Node.js 22.12+) :
npm install @ombralabs/sdk puppeteer-core
```

**C# / .NET (8+) :**

```bash
# Hébergé sur GitHub Packages (NuGet) — voir sdks/dotnet/README.md pour la configuration de la source
dotnet add package Ombra --version 0.3.0
```

Il n'est pas nécessaire d'exécuter `playwright install chromium`. La migration depuis Playwright tient en deux lignes :

```diff
- from playwright.sync_api import sync_playwright
- pw = sync_playwright().start()
- browser = pw.chromium.launch()
+ from ombrabrowser import launch
+ browser = launch()
```

## Démarrage rapide

**Python (Playwright) :**

```python
from ombrabrowser import launch

browser = launch()
page = browser.new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

**Node.js / TypeScript (Playwright ou Puppeteer) :**

```ts
import { launch } from "@ombralabs/sdk"; // ou "@ombralabs/sdk/puppeteer"

const browser = await launch();
const page = await browser.newPage();
await page.goto("https://example.com");
console.log(await page.title());
await browser.close();
```

**Pour les sites dotés d'une protection anti-bot** (profil persistant + proxy résidentiel + `humanize` natif) :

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

Consultez [Configuration et Humanize](../../docs/configuration.md) pour les options d'empreinte, les préréglages, Docker et les intégrations d'agents IA, ou [Dépannage](../../docs/troubleshooting.md) pour les conseils sous Linux et en conteneur.

## Vérifications et benchmarks

Ombra inclut une suite de vérification reproductible couvrant le transport (`L0`), l'identité (`L1`), les détecteurs d'empreinte (`L2` : CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey), les fuites CDP/automatisation (`L3` : rebrowser, deviceandbrowserinfo), le comportement (`L4`) et la stabilité entre lancements et contextes (`L5`) :

| Mode | Portée | Score | Note | `L0` | `L1` | `L2` | `L3` | `L5` | Couverture | Verdict | Rapport |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | complet (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | complet (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

Exécution locale : `node checks/benchmark/run.mjs --headless --runs 5` (ajoutez `--external fast` pour les cibles externes). Les résultats réels dépendent toujours de la réputation de l'IP de sortie, de la région, de l'historique du profil et des paramètres de lancement.

→ **[Documentation complète des vérifications : surfaces couvertes, audit en 6 couches, exécution et notation (`CHECKS.md`)](CHECKS.md)** · [Référence du benchmark (`checks/README.md`, EN)](../../checks/README.md)

## Comparaison

| Fonctionnalité | Playwright | playwright-stealth | Patchright | Camoufox | CloakBrowser | **Ombra** |
|---|---|---|---|---|---|---|
| Moteur de navigateur | Chromium | Chromium | Chromium | Firefox | Chromium | **Chromium** |
| Open source (moteur + SDK) | Oui (`Apache-2.0`) | Oui (`MIT`) | Oui (`Apache-2.0`) | Oui (`MPL-2.0`) | SDK MIT, binaire fermé | **Oui (`AGPL-3.0-only` + Commercial)** |
| Comptes / clés / limites de sessions | Aucun | Aucun | Aucun | Aucun | Contrôle de licence / limites de palier | **Aucun** |
| Niveau de modification | Aucun | Injection JS dans la page | Correctif CDP / client | Code source C++ (Firefox) | Code source C++ (Chromium) | **Code source C++ (Chromium)** |
| API d'automatisation | Playwright | Playwright | Playwright patché | Playwright (Firefox) | Playwright / Puppeteer | **Playwright et Puppeteer officiels** |
| `seed` d'empreinte cohérent | Non | Non | Non | Oui | Oui | **Oui, par profil et eTLD+1** |
| `humanize` natif dans le navigateur | Non | Non | Non | Assistant curseur | Surcouche client | **Intégré au processus navigateur** |
| Suppression des fuites `Runtime.enable` / CDP | Non | Non | Oui | N/A (Firefox) | Oui | **Correctif moteur + invariants SDK** |
| Proxys authentifiés sans fuite CLI | Non | Non | Non | Non | Partiel | **Relais local de bouclage (loopback)** |
| Gestionnaire de profils hors ligne (GUI) | Non | Non | Non | Non | Non | **Ombra Desktop (macOS, Linux, Windows)** |
| Migration depuis Playwright | — | Changement d'import | Changement de client | Changement de moteur | Changement d'import | **Remplacement de l'import et de `launch()`** |

## Fonctionnement

```mermaid
flowchart LR
    Script["Votre script<br/>Playwright · Puppeteer"]
    SDK["SDK Ombra<br/>launch() + pont CDP"]
    Relay["Relais proxy local<br/>si authentification requise"]
    Engine["Ombra Chromium<br/>moteur patché en C++"]
    Client["Client natif<br/>Playwright · Puppeteer"]
    Profile[("Profil<br/>seed · cookies · stockage")]

    Script -->|"launch()"| SDK
    SDK -->|"vérifier + lancer"| Engine
    SDK -.->|"auth proxy"| Relay
    Relay -.-> Engine
    SDK -->|"connexion via CDP"| Client
    Script -->|"API page"| Client
    Client -->|"CDP loopback"| Engine
    Engine --> Profile
```

Lors de `launch()`, le SDK vérifie le moteur (Ed25519 + SHA-256), verrouille le répertoire du profil, démarre un relais local de bouclage en mémoire si le proxy requiert des identifiants, lance Ombra Chromium strictement lié à `127.0.0.1` et rattache le client officiel Playwright ou Puppeteer sans script d'initialisation, sans appel à `Runtime.enable` et sans surcharge `Emulation.*`. Une fois lancé, votre script communique directement avec Chromium.

Consultez [Architecture](../../docs/architecture.md) et le [contrat SDK (`v0.2`)](../../docs/sdk-contract.md) pour le détail des invariants et du cycle de vie.

## SDK et écosystème

| Composant | Statut | Documentation et paquets |
|---|---|---|
| **SDK Python** | Alpha `0.3.0` | [`sdks/python/README.md`](../../sdks/python/README.md) · [PyPI (`ombrabrowser`)](https://pypi.org/project/ombrabrowser/) |
| **SDK Node.js / TypeScript** | Alpha `0.3.0` | [`sdks/node/README.md`](../../sdks/node/README.md) · [npm (`@ombralabs/sdk`)](https://www.npmjs.com/package/@ombralabs/sdk) |
| **SDK C# / .NET** | Alpha `0.3.0` | [`sdks/dotnet/README.md`](../../sdks/dotnet/README.md) · [NuGet (GitHub Packages)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) |
| **Moteur Ombra Chromium** | macOS ARM64 / Linux x64 / Windows x64 | Téléchargement automatique par le SDK · [GitHub Releases](https://github.com/ombralabs/ombra/releases) |
| **Ombra Desktop** | Gestionnaire de profils hors ligne (`GPL-3.0-only`) | [`ombralabs/manager`](https://github.com/ombralabs/manager) · [Installateurs](https://github.com/ombralabs/manager/releases) |

### Documentation

- **[Vérifications et benchmarks (`CHECKS.md`)](CHECKS.md)** — surfaces d'empreinte couvertes, vérification en 6 couches, résultats et exécuteur CLI ([version complète EN](../../checks/README.md))
- **[Configuration et Humanize (`docs/configuration.md`)](../../docs/configuration.md)** — préréglages de saisie humanisée, champs d'empreinte, drapeaux du moteur, polices Linux, Docker et agents IA
- **[Dépannage (`docs/troubleshooting.md`)](../../docs/troubleshooting.md)** — blocages Xvfb/headless, profils, épinglage de canaux, macOS Gatekeeper et attentes en Python synchrone
- **[Toute la documentation (`docs/README.md`)](../../docs/README.md)** — architecture, contrat SDK, [audit de furtivité](../../docs/stealth-checkup.md), gestion des versions et [index des SDK (`sdks/README.md`)](../../sdks/README.md)

## FAQ

- **Est-ce un fork de Playwright ?** Non — le SDK connecte Playwright ou Puppeteer officiel à Ombra Chromium via CDP local ; tous les localisateurs, attentes et types restent standards.
- **Ombra est-il gratuit et ai-je besoin d'une clé de licence ?** Oui — Ombra est entièrement open source sous [`AGPL-3.0-only`](../../LICENSE), sans compte, clé de licence ni limite de sessions. Une [licence commerciale](../../COMMERCIAL-LICENSE.md) est disponible pour les produits à code fermé (`admin@ombrabrowser.dev`).
- **Ai-je besoin d'Ombra Desktop ?** Non — le SDK lance directement le moteur (idéal pour les scripts, conteneurs et pipelines CI) ; [Ombra Desktop](https://github.com/ombralabs/manager) est un gestionnaire graphique hors ligne optionnel.
- **Ombra garantit-il de passer tous les contrôles anti-bot ?** Non — la détection dépend de la réputation de l'IP, de la région, de l'historique du profil et de la configuration cible. Utilisez [CHECKS.md](CHECKS.md) pour mesurer objectivement votre configuration exacte.
- **Pour quels usages Ombra est-il conçu ?** Automatisation autorisée, tests QA, supervision, recherche et gestion de profils isolés. Les accès non autorisés et les usages abusifs ne sont pas pris en charge.

## Sécurité, contribution et licence

- **Sécurité :** vérification des binaires par Ed25519 + SHA-256, CDP strictement loopback (`127.0.0.1`), isolation en mémoire des secrets proxy, zéro télémétrie. Signalez les vulnérabilités en privé via [SECURITY.md](../../SECURITY.md).
- **Contribution :** consultez [CONTRIBUTING.md](../../CONTRIBUTING.md), [CLA.md](../../CLA.md) et [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Validez vos modifications localement avec `python3 tools/check_repo.py`.
- **Licence :** double licence [`AGPL-3.0-only`](../../LICENSE) et [licence commerciale](../../COMMERCIAL-LICENSE.md) optionnelle. Voir [NOTICE](../../NOTICE) pour les mentions de composants tiers.

## Liens

[Site web](https://ombrabrowser.dev) · [GitHub Discussions](https://github.com/ombralabs/ombra/discussions) · [PyPI](https://pypi.org/project/ombrabrowser/) · [npm](https://www.npmjs.com/package/@ombralabs/sdk) · [NuGet (.NET)](https://github.com/orgs/ombralabs/packages?repo_name=ombra) · [Ombra Desktop](https://github.com/ombralabs/manager) · [Versions](https://github.com/ombralabs/ombra/releases) · [Journal des modifications](../../CHANGELOG.md) · [Issues](https://github.com/ombralabs/ombra/issues)
