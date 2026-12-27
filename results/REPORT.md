# Rust GUI 4者 実験データ統合レポート

同じ小さい画面（800×600、見出し、クリックカウンター、100行スクロールリスト）を
GPUI / Tauri / egui / Slint で作り、Linux と Windows クラウドで測った全データの比較。
生データは同フォルダの `results-linux.json` / `results-windows.json` / `summary.csv`。

共通条件: release ビルド、`opt-level = "z"`、LTO、`codegen-units = 1`、`panic = "abort"`、`strip = true`。
起動時間はプロセス開始から ready 信号まで。メモリは子プロセス込みのプロセスツリー全体。
各アプリ warmup 2回 + 測定10回、中央値。

## 統合比較表

| 環境 | アプリ | exe | 起動中央値 | メモリ中央値 | プロセス数 |
|---|---|---:|---:|---:|---:|
| Linux | GPUI | 13.22 MiB | 450.0ms | PSS 145.6MB / RSS 167.5MB | 1 |
| Linux | Tauri | 3.11 MiB | 973.7ms | PSS 186.7MB / RSS 327.1MB | 3 |
| Linux | egui (wgpu) | 10.35 MiB | 181.2ms | PSS 106.8MB / RSS 128.6MB | 1 |
| Linux | egui (glow) | 7.53 MiB | 114.6ms | PSS 100.2MB / RSS 123.2MB | 1 |
| Linux | egui (glow最小) | 5.54 MiB | 113.6ms | PSS 99.1MB / RSS 121.7MB | 1 |
| Linux | Slint | 12.24 MiB | 308.8ms | PSS 114.3MB / RSS 136.4MB | 1 |
| Windowsクラウド | GPUI | 5.73 MiB | 55.4ms | Working Set 38.7MB / Private 21.7MB | 1 |
| Windowsクラウド | Tauri | 2.57 MiB | 356.2ms | Working Set 288.2MB / Private 93.4MB | 7 |
| Windowsクラウド | egui (wgpu) | 6.75 MiB | 126.8ms | Working Set 50.9MB / Private 275.2MB | 1 |
| Windowsクラウド | Slint | 8.14 MiB | 21.2ms | Working Set 23.5MB / Private 5.5MB | 1 |

## 環境

- Linux（2026-12-26）: Ubuntu 24.04、Xvfb、ソフトウェア描画（Mesa llvmpipe）。
  Tauri は WebKitGTK、GPUI/egui は wgpu、egui glow は OpenGL、Slint は FemtoVG/OpenGL。
- Windowsクラウド（2026-12-27）: GitHub Actions `windows-latest`（Windows Server 仮想マシン・仮想GPU）。
  Tauri は WebView2、GPUI は Direct3D 経路、egui は wgpu、Slint はソフトウェア描画。
  実行: https://github.com/sobu-lab/rust-gui-bench/actions/runs/52035770505

## 読み取り

- 起動: Linux は egui glow が最速、次いで egui wgpu、Slint、GPUI、Tauri。
  Windows では全アプリ速くなり、GPUI が egui より前に出た。Tauri は両環境とも最遅。
- メモリ: Linux は egui 系が最小、Tauri 最大。Windows でも Tauri（WebView2 の6プロセス込み）が突出して大きい。
  ただし Linux の PSS と Windows の Working Set は測り方が違うので、環境間の単純比較はできない。
- exe: 両環境とも Tauri が最小。WebView を OS から借りるためで、実行時の部品全体が小さいわけではない。
  単一プロセスでは egui glow 最小構成（Linux 5.54MiB）が一番小さい。
- 依存数（Cargo.lock、ルート除く）: Tauri 377 / egui 421 / Slint 542 / GPUI 642。

## 留保

- どちらも実機・実GPUではない。実機 Windows の絶対値、入力遅延、スクロール性能、日本語入力は未検証。
- Slint の Windows 起動 21.2ms はソフトウェア描画で ready 信号がタイマー代替のため、
  他アプリと同条件の「描画完了まで」とは限らない。
- egui の Windows Private Bytes 275.2MB は確保済みメモリ込みと見られ、実RAM使用量そのままではない。
- Windows の生データは workflow の Annotations サマリーによる中央値のみ。
  個別測定のばらつき（artifact 内 results-windows.json）は未取得。
- ready 信号の位置はアプリごとに少し違う（GPUI: 初回 render、Tauri: DOM構築+描画後、
  egui: 初回 ui、Slint: 描画後通知またはタイマー）。
- Slint は GPL-3.0-only / Royalty-free / 有償のトリプルライセンス。会社利用では条件確認が必要。

作成: sobu-lab
