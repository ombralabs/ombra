# Vérifications et validation d'Ombra

[← Retour au README (Français)](README.md) · [Référence complète du benchmark (`checks/README.md`, EN)](../../checks/README.md) · [Méthode d'audit de furtivité (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Langues :</strong>
<a href="../../checks/README.md">English</a> ·
<a href="../ru/CHECKS.md">Русский</a> ·
<a href="../de/CHECKS.md">Deutsch</a> ·
<a href="../es/CHECKS.md">Español</a> ·
<a href="CHECKS.md"><strong>Français</strong></a> ·
<a href="../it/CHECKS.md">Italiano</a> ·
<a href="../nl/CHECKS.md">Nederlands</a> ·
<a href="../pl/CHECKS.md">Polski</a> ·
<a href="../pt/CHECKS.md">Português</a> ·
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

Plutôt que des promesses génériques d'« indétectabilité à 100 % », Ombra s'appuie sur une procédure de vérification reproductible dans des conditions consignées. Le répertoire [`checks/`](../../checks/README.md) automatise la méthodologie décrite dans [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) et conserve des rapports JSON vérifiables pour chaque version.

> Les résultats réels sur un site donné dépendent toujours de la réputation de l'IP de sortie, de la région, de l'historique du profil, de la version du détecteur et de la configuration de lancement.

## Résultats actuels des benchmarks

| Mode | Portée | Score | Note | `L0` | `L1` | `L2` | `L3` | `L5` | Couverture | Verdict | Rapport |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | complet (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | complet (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Surfaces gérées par le moteur et le SDK

| Surface / signal | Playwright standard | Ombra | Implémentation |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | Correctif moteur C++ |
| `window.chrome` | absent en headless | objet complet | Identique à Chrome standard |
| `navigator.plugins` | `0` en headless | jeu de plugins cohérent | Niveau moteur |
| User-Agent et Client Hints | `HeadlessChrome`, incohérence de marque | `Google Chrome` + en-têtes `Sec-CH-UA*` alignés | Correctif C++ UA et UA-CH |
| Artefacts CDP (`Runtime.enable`, `UtilityScript`) | signalés par les détecteurs | supprimés par le moteur ; le SDK n'appelle jamais `Runtime.enable` | Correctif moteur + invariant `SI-01` |
| Fuite IP WebRTC | expose l'IP locale/hôte | annonce l'IP de sortie sans envoyer de vrai trafic STUN | Correctif WebRTC du moteur (`--webrtc-ip`) |
| TLS et HTTP/2 | dépend de la configuration | pile réseau Chromium + profil ClientHello `chrome-<major>` | Correctif de profil TLS du moteur |
| WebGL et WebGPU | moteur de rendu logiciel / incohérence GPU | limites et tables d'extensions WebGL/WebGPU unifiées | Correctifs GPU du moteur |
| Polices, locale et fuseau horaire | valeurs de l'hôte, dérive `Intl` | tables de polices cohérentes, locale ICU et fuseau horaire | Correctifs polices et ICU du moteur |
| Simulation de saisie | téléportation du curseur, `fill()` instantané | courbes natives, rythme de frappe, physique de défilement | `humanize` natif dans le processus navigateur |
| Stabilité de l'empreinte | change ou laisse fuiter l'hôte | déterministe selon le `seed` entre redémarrages et frames | Moteur `seed` + profil persistant |

## Les six couches de l'audit (`L0`–`L5`)

Avant de publier ou de déployer une configuration, exécutez les six couches d'audit avec le build exact du moteur, le client d'automatisation et le proxy que vous comptez utiliser :

| Couche | Exemples de cibles | Critères de réussite |
|---|---|---|
| **L0 Transport** | TrackMe, pages de fuite IP/WebRTC, écho d'en-têtes | Seule l'IP de sortie du proxy est visible ; JA4 et HTTP/2 correspondent au build Chromium ; aucun identifiant proxy dans argv |
| **L1 Identité** | Sonde locale, Sannysoft, Intoli, contrôle UA-CH | Aucune contradiction entre UA, Client Hints, plateforme, GPU, polices, écran et locale |
| **L2 Empreinte** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Aucun marqueur headless ni `lie` ; l'empreinte reste stable entre rechargements |
| **L3 Automatisation** | rebrowser, deviceandbrowserinfo, botd, audit des commandes CDP | Aucune fuite `Runtime.enable`, init-script, binding ni `navigator.webdriver` |
| **L4 Comportement** | Sonde de fidélité de saisie, traces humanize, test de fumée sur défi réel | Événements `isTrusted: true`, ordre et temporisations naturels, courbes de pointeur et défilement réalistes |
| **L5 Stabilité** | Lancements répétés, workers, iframes même origine / cross-origin, parité inter-SDK | Un même `seed` reproduit une empreinte identique dans tous les contextes |

## Comment reproduire localement

```bash
# Benchmark local (65 sondes strictes + contrôle de sensibilité au seed)
node checks/benchmark/run.mjs --headless --runs 5

# Audit complet : sondes locales + suite rapide de détecteurs externes (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Afficher le tableau récapitulatif des scores de tous les rapports enregistrés
node checks/benchmark/score.mjs checks/results/
```

- **Préréglages `--external` :** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (les 11 vérificateurs externes).
- **Système de notation (0–100) :** tout échec critique (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` ou fuite directe) plafonne strictement le score à `49 (F)`. Le seuil minimal par défaut avant publication est `85`, et toute baisse de stabilité ou de statut d'une cible bloque la sortie comme régression.

La référence complète des options CLI, du format des rapports JSON, de la sonde manuelle (`serve.py`), de la comparaison hors ligne (`compare.py`) et des tests automatisés figure dans [`checks/README.md`](../../checks/README.md), le catalogue complet des sondes dans [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md) et la méthodologie dans [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
