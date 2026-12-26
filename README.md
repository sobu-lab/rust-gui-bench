# Rust GUI Windows cloud benchmark

GPUI / Tauri / egui / Slint の同じ小さい画面を、GitHub Actions の
Windows 仮想マシンでビルドして測るためのキットです。

- 800x600 のウィンドウ
- 見出し
- クリックカウンター
- 100行のスクロールリスト
- `BENCH_READY_FILE` で最初の表示完了を通知

## 使い方

1. GitHub に新しいリポジトリを作ります。公開リポジトリなら、標準の
   GitHub-hosted runner は無料です。
2. このフォルダの中身をリポジトリの直下へ置きます。
   `.github/workflows/windows-gui-bench.yml` が直下から見える形にします。
3. GitHub の **Actions** タブで **Windows GUI benchmark** を選び、
   **Run workflow** を押します。
4. 終わったら実行結果の **Artifacts** から
   `windows-gui-bench-results` をダウンロードします。

成果物には次が入ります。

- `results-windows.json`: exe容量、起動時間、メモリ、プロセス数、内訳
- `environment-windows.json`: Windows、CPU、GPU、WebView2 の版
- `screenshots/*.png`: 各アプリの最初の測定時の画面

## 測定方法

- 各アプリをウォームアップ2回、測定10回起動します。
- 測定順はラウンドごとに回し、クラウド側の遅さの偏りを減らします。
- 起動時間はプロセス開始から `BENCH_READY_FILE` が作られるまでです。
- メモリは表示後0.5秒待ってから、子プロセスを含むプロセスツリー全体を測ります。
- `working_set_mb` は共有ページを重複して数えることがあります。
  `private_mb` も併記するので、両方を見てください。

## 注意

GitHub Actions の Windows は Windows Server 系の仮想マシンで、GPUも実機の
内蔵GPUやグラフィックカードとは違います。したがって、これは
「Windowsでビルドできるか」「WebView2やDirect3D/OpenGL経路で相対的にどうか」
を見るための測定です。実機の絶対値そのものではありません。

それでも、手元の実機へ余計なものを入れず、毎回きれいなWindows環境で
同じ手順を繰り返せる点が利点です。
