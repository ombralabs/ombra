# Ombra のチェックと検証

[← README に戻る (日本語)](README.md) · [ベンチマーク詳細リファレンス (`checks/README.md`, EN)](../../checks/README.md) · [ステルスチェックアップ手法 (`docs/stealth-checkup.md`)](../../docs/stealth-checkup.md)

---

<p align="center">
<sub>
<strong>言語:</strong>
<a href="../../checks/README.md">English</a> ·
<a href="../ru/CHECKS.md">Русский</a> ·
<a href="../de/CHECKS.md">Deutsch</a> ·
<a href="../es/CHECKS.md">Español</a> ·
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
<a href="CHECKS.md"><strong>日本語</strong></a> ·
<a href="../ko/CHECKS.md">한국어</a> ·
<a href="../th/CHECKS.md">ไทย</a> ·
<a href="../hi/CHECKS.md">हिंदी</a> ·
<a href="../fil/CHECKS.md">Filipino</a> ·
<a href="../km/CHECKS.md">ខ្មែរ</a>
</sub>
</p>

---

Ombra は「100% 検出不能」といった根拠のない約束をする代わりに、記録された条件下で再現可能な検証手順に依拠しています。[`checks/`](../../checks/README.md) ディレクトリは [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) の手法を自動化し、検証可能なリリースの JSON レポートを保存します。

> 実際のサイトでの結果は常に、出口 IP のレピュテーション、地域、プロファイル履歴、検出器のバージョン、および起動構成に左右されます。

## 現在のベンチマーク結果

| モード | スコープ | スコア | グレード | `L0` | `L1` | `L2` | `L3` | `L5` | カバレッジ | 判定 | レポート |
|---|---|---:|:---:|---:|---:|---:|---:|---:|---:|---|---|
| `headless` | フル（`fast` 外部チェック） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T15-55-16Z-159.0.8154.58-2-headless-full.json) |
| `headed` | フル（`fast` 外部チェック） | **100** | **A+** | 100 | 100 | 100 | 100 | 100 | 10/10 | **PASS** | [JSON](../../checks/results/2026-12-12T16-11-11Z-159.0.8154.58-2-headed-full.json) |

## エンジンと SDK が処理するサーフェス

| サーフェス / シグナル | 標準 Playwright | Ombra | 実装方式 |
|---|---|---|---|
| `navigator.webdriver` | `true` | `false` | C++ エンジンパッチ |
| `window.chrome` | ヘッドレスで欠落 | 完全なオブジェクト | 通常の Chrome と一致 |
| `navigator.plugins` | ヘッドレスで `0` | 整合性の取れたプラグイン構成 | エンジンレベル |
| User-Agent と Client Hints | `HeadlessChrome`、ブランド不一致 | `Google Chrome` + 整合した `Sec-CH-UA*` | C++ UA・UA-CH パッチ |
| CDP アーティファクト (`Runtime.enable`、`UtilityScript`) | 検出器によりフラグ付け | エンジンで抑制、SDK は `Runtime.enable` を呼ばない | エンジンパッチ + 不変条件 `SI-01` |
| WebRTC IP リーク | ローカル／ホスト IP を露出 | 実際の STUN を送信せず出口 IP を報告 | エンジン WebRTC パッチ (`--webrtc-ip`) |
| TLS と HTTP/2 | 環境設定に依存 | Chromium ネットワークスタック + `chrome-<major>` ClientHello プロファイル | エンジン TLS ペルソナパッチ |
| WebGL と WebGPU | ソフトウェアレンダラー／GPU 不一致 | 統一された WebGL/WebGPU 制限値と拡張テーブル | エンジン GPU パッチ |
| フォント、ロケール、タイムゾーン | ホスト値、`Intl` のずれ | 整合したフォントテーブル、ICU ロケール、タイムゾーン | エンジンフォント・ICU パッチ |
| 入力シミュレーション | カーソルの瞬間移動、即時の `fill()` | ネイティブ曲線、タイピングリズム、スクロール物理挙動 | ブラウザプロセス内ネイティブ `humanize` |
| フィンガープリントの安定性 | 変化する、またはホスト情報をリーク | 再起動やフレームをまたいで `seed` ごとに決定論的 | `seed` エンジン + 永続プロファイル |

## チェックアップの 6 層 (`L0`–`L5`)

構成をリリースまたはデプロイする前に、実際に使用するエンジンビルド、自動化クライアント、プロキシの組み合わせで 6 層すべてのチェックアップを実行してください。

| 層 | テスト対象の例 | 合格基準 |
|---|---|---|
| **L0 トランスポート** | TrackMe、IP/WebRTC リーク検証ページ、ヘッダーエコー | プロキシの出口 IP のみが見えること。JA4 と HTTP/2 が Chromium ビルドと一致すること。argv にプロキシ認証情報がないこと |
| **L1 アイデンティティ** | ローカルプローブ、Sannysoft、Intoli、UA-CH チェック | UA、Client Hints、プラットフォーム、GPU、フォント、画面、ロケール間に矛盾がないこと |
| **L2 フィンガープリント** | CreepJS、FingerprintJS、BrowserScan、Pixelscan、IPhey | ヘッドレスマーカーや `lie` マーカーが出ないこと。リロードをまたいでフィンガープリントが安定していること |
| **L3 自動化** | rebrowser、deviceandbrowserinfo、botd、CDP コマンド監査 | `Runtime.enable`、init スクリプト、バインディング、`navigator.webdriver` のリークがないこと |
| **L4 挙動** | 入力忠実度プローブ、humanize トレース、実チャレンジのスモークテスト | `isTrusted: true` イベント、自然な順序とタイミング、現実的なポインター曲線とスクロール |
| **L5 安定性** | 反復起動、Worker、同一／クロスオリジン iframe、SDK 間の同等性 | 同一の `seed` がすべてのコンテキストで完全に同じフィンガープリントを再現すること |

## ローカルでの再現手順

```bash
# ローカルベンチマーク（65 項目のハードプローブ + seed 感度チェック）
node checks/benchmark/run.mjs --headless --runs 5

# フルチェック：ローカルプローブ + 高速外部チェッカースイート (L0/L1/L2/L3/L5)
node checks/benchmark/run.mjs --headed --runs 5 --external fast

# 保存済みレポート全体のスコアカード要約を表示
node checks/benchmark/score.mjs checks/results/
```

- **`--external` プリセット:** `fast`（`tls`、`ipleak`、`intoli`、`creepjs`、`fingerprintjs`、`browserscan`、`rebrowser`）、`core`（さらに `sannysoft`、`pixelscan`、`iphey` を追加）、`all`（外部チェッカー全 11 種）。
- **スコア評価システム (0–100):** 致命的な失敗（`L0-02`、`L1-01`、`L3-01`、`L5-01`、`L5-02`、または直接的なリーク）が 1 件でもあると、総合スコアの上限は `49 (F)` に固定されます。デフォルトのリリース基準は `85` で、安定性やターゲットステータスの低下はリグレッションとしてリリースをブロックします。

CLI フラグ一覧、JSON レポート形式、手動プローブ（`serve.py`）、オフライン比較（`compare.py`）、および自動テストの詳細は [`checks/README.md`](../../checks/README.md)、全プローブカタログは [`checks/fingerprint-stability.md`](../../checks/fingerprint-stability.md)、チェックアップ手法は [`docs/stealth-checkup.md`](../../docs/stealth-checkup.md) を参照してください。
