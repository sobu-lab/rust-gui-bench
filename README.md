# Rust GUI フレームワーク比較ベンチマーク

同じ小さい画面を複数の Rust GUI フレームワークで作り、Linux と
Windows クラウドで exe容量・起動時間・メモリ・プロセス数を測って比較する実験です。

**結果はまずこちら:** [results/REPORT.md](results/REPORT.md)
（冒頭にライブラリの概要とライセンス、その下に実験結果の統合表）

**技術同人誌:** この実験を本にしました。
[Rust GUIフレームワーク8種を同じ画面で測ってみた（BOOTH、300円）](https://sobu-lab.booth.pm/items/9577173)
グラフ、実際の画面写真8枚、コード例、測定の裏側まで入っています。

## 比較対象

| アプリ | フォルダ | 描画方式 |
|---|---|---|
| GPUI | `gpui-app/` | 自前GPU描画 |
| Tauri | `tauri-app/` | OSのWebView |
| egui | `egui-app/` | wgpu（Linuxではglow構成も測定） |
| Slint | `slint-app/` | FemtoVG/OpenGL、ソフトウェア描画 |
| Dioxus | `dioxus-app/` | OSのWebView |
| Iced | `iced-app/` | wgpu、tiny-skia |
| Win32 | `win32-app/` | OS標準部品（windowsクレート、Windows専用） |
| Winsafe | `winsafe-app/` | OS標準部品（winsafeクレート、Windows専用） |

画面は全アプリ共通: 800×600ウィンドウ、見出し、クリックカウンター、
100行スクロールリスト。`BENCH_READY_FILE` 環境変数のパスへ、
最初の表示ができたらファイルを作って知らせます。

共通のビルド設定: release、`opt-level = "z"`、LTO、`codegen-units = 1`、
`panic = "abort"`、`strip = true`。

## ドキュメントとデータ

- [results/REPORT.md](results/REPORT.md) — 統合レポート。
  ライブラリ概要・ライセンス、統合比較表、環境、読み取り、留保
- [results/results-linux.json](results/results-linux.json) — Linux個別測定の生データ
- [results/results-windows.json](results/results-windows.json) — Windows中央値サマリー
- [results/summary.csv](results/summary.csv) — 表計算で並べ替えできる一覧

## 測定方法

- 各アプリ、ウォームアップ2回 + 測定10回。中央値で比較します。
- 起動時間はプロセス開始から `BENCH_READY_FILE` が作られるまでです。
  ready信号の位置はアプリごとに少し違うため、レポートの留保も見てください。
- メモリは表示後0.5秒待ってから、子プロセスを含むプロセスツリー全体を測ります。
  LinuxはPSS/RSS、WindowsはWorking Set/Private Bytesで、環境間の単純比較はできません。
- Windows測定は測定順をラウンドごとに回し、クラウド側の遅さの偏りを減らします。

## Windows測定の実行

GitHub の **Actions** タブで **Windows GUI benchmark** を選び、
**Run workflow** を押します（runs=10、warmups=2 が既定）。
終わったら実行ページの Annotations にアプリ別サマリーが出て、
Artifacts の `windows-gui-bench-results` に
`results-windows.json`、`environment-windows.json`、`screenshots/*.png` が入ります。

注意: GitHub Actions の Windows は Windows Server 系の仮想マシンで、
GPUも実機とは違います。実機の絶対値ではなく、相対比較のための測定です。

## Linux測定の実行

各アプリを `cargo build --release` でビルドし、Xvfb 上で
測定スクリプトから起動します。Dioxus/Tauri（WebView系）には
GTK3 と WebKitGTK の開発ライブラリが必要です。

作成: sobu-lab
