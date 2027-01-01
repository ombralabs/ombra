# Comprobaciones y verificación de Ombra

[← Volver al README (Español)](README.md) · [Referencia completa del benchmark (`checks/README.md`, EN)](../../checks/README.md) · [Metodología de comprobación de sigilo (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>Idiomas:</strong>
<a href="../../checks/README.md">English</a> ·
<a href="../ru/CHECKS.md">Русский</a> ·
<a href="../de/CHECKS.md">Deutsch</a> ·
<a href="CHECKS.md"><strong>Español</strong></a> ·
<a href="../fr/CHECKS.md">Français</a> ·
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

En lugar de hacer promesas genéricas de «100 % indetectable», Ombra se apoya en un procedimiento de verificación repetible bajo condiciones registradas. El directorio [`checks/`](../../checks/README.md) automatiza la metodología descrita en [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) y conserva informes JSON verificables de cada lanzamiento.

> Los resultados reales en cualquier sitio siempre dependen de la reputación de la IP de salida, la región, el historial del perfil, la versión del detector y la configuración de lanzamiento.

## Resultados actuales de benchmarks

| Modo | Alcance | Puntuación | Nota | `L0` | `L1` | `L2` | `L3` | `L5` | Cobertura | Veredicto | Informe |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | completo (`fast` external) | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## Superficies gestionadas por el motor y el SDK

| Superficie / señal | Playwright estándar | Ombra | Implementación |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | Parche del motor en C++ |
| `window.chrome` | ausente en headless | objeto completo | Coincide con Chrome normal |
| `navigator.plugins` | `0` en headless | conjunto coherente de plugins | A nivel de motor |
| User-Agent y Client Hints | `HeadlessChrome`, marca inconsistente | `Google Chrome` + `Sec-CH-UA*` alineados | Parche C++ de UA y UA-CH |
| Artefactos CDP (`Runtime.enable`, `UtilityScript`) | marcados por detectores | suprimidos por el motor; el SDK nunca llama a `Runtime.enable` | Parche del motor + invariante `SI-01` |
| Fuga de IP en WebRTC | expone la IP local/del host | informa la IP de salida sin enviar STUN reales | Parche WebRTC del motor (`--webrtc-ip`) |
| TLS y HTTP/2 | depende de la configuración | pila de red de Chromium + perfil ClientHello `chrome-<major>` | Parche de perfil TLS del motor |
| WebGL y WebGPU | renderizador por software / GPU incoherente | límites y tablas de extensiones WebGL/WebGPU unificados | Parches de GPU del motor |
| Fuentes, configuración regional y zona horaria | valores del host, divergencias en `Intl` | tablas de fuentes, configuración regional ICU y zona horaria coherentes | Parches de fuentes e ICU del motor |
| Simulación de entrada | teletransporte del cursor, `fill()` instantáneo | curvas nativas, ritmo de escritura, física de desplazamiento | `humanize` nativo en el proceso del navegador |
| Estabilidad de la huella digital | cambia o filtra datos del host | determinista por `seed` entre reinicios y frames | Motor de `seed` + perfil persistente |

## Seis capas de la comprobación (`L0`–`L5`)

Antes de publicar o desplegar una configuración, ejecuta las seis capas de comprobación con la compilación exacta del motor, el cliente de automatización y el proxy que vayas a utilizar:

| Capa | Objetivos de ejemplo | Criterios de aprobación |
|---|---|---|
| **L0 Transporte** | TrackMe, páginas de fuga de IP/WebRTC, eco de cabeceras | Solo es visible la IP de salida del proxy; JA4 y HTTP/2 coinciden con la compilación de Chromium; sin credenciales de proxy en argv |
| **L1 Identidad** | Sonda local, Sannysoft, Intoli, comprobación UA-CH | Sin contradicciones entre UA, Client Hints, plataforma, GPU, fuentes, pantalla y configuración regional |
| **L2 Huella digital** | CreepJS, FingerprintJS, BrowserScan, Pixelscan, IPhey | Sin marcadores de headless ni de `lie`; la huella digital permanece estable entre recargas |
| **L3 Automatización** | rebrowser, deviceandbrowserinfo, botd, auditoría de comandos CDP | Sin fugas de `Runtime.enable`, scripts de inicio, bindings ni `navigator.webdriver` |
| **L4 Comportamiento** | Sonda de fidelidad de entrada, trazas de humanize, prueba rápida de desafíos en vivo | Eventos con `isTrusted: true`, orden y tiempos naturales, curvas del puntero y desplazamiento realistas |
| **L5 Estabilidad** | Lanzamientos repetidos, workers, iframes de mismo origen y origen cruzado, paridad entre SDKs | La misma `seed` reproduce una huella digital idéntica en todos los contextos |

## Cómo reproducirlo localmente

```bash
# Benchmark local (65 sondas duras + comprobación de sensibilidad de seed)
node checks/benchmark/run.mjs --headless --runs 5

# Verificación completa: sondas locales + conjunto rápido de detectores externos (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# Ver resumen de puntuaciones de todos los informes guardados
node checks/benchmark/score.mjs checks/results/
```

- **Preajustes de `--external`:** `fast` (`tls`, `ipleak`, `intoli`, `creepjs`, `fingerprintjs`, `browserscan`, `rebrowser`), `core` (+ `sannysoft`, `pixelscan`, `iphey`), `all` (los 11 verificadores externos).
- **Sistema de puntuación (0–100):** cualquier fallo crítico (`L0-02`, `L1-01`, `L3-01`, `L5-01`, `L5-02` o cualquier fuga directa) limita estrictamente la puntuación a `49 (F)`. El umbral mínimo de lanzamiento por defecto es `85`, y cualquier caída en estabilidad o en el estado de un objetivo bloquea la publicación como regresión.

La referencia completa de opciones de CLI, formato de informes JSON, sonda manual (`serve.py`), comparación sin conexión (`compare.py`) y pruebas automatizadas está en [`checks/README.md`](../../checks/README.md), el catálogo completo de sondas en [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md) y la metodología completa en [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md).
