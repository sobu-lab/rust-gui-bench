# Rust GUI フレームワーク比較 実験レポート

## 結論

- **無難さ・安定性なら Tauri。** 利用者が圧倒的に多く、版も2.xでAPI互換の約束がある。
  クロスプラットフォーム勢ではexe最小。ただし実行時は起動・メモリ・プロセス数とも最重クラス。
- **Windows専用で軽さだけなら Win32（windowsクレート）と Winsafe。** Win32はexe 0.11MiB・
  メモリ最小・起動62.5ms、Winsafeはexe 0.13MiB・起動20.1ms（全アプリ最速）・メモリもほぼ同等で、
  どちらも桁違いに軽い。WinsafeはWin32 APIを包んだ薄いラッパーで、同じ画面のコードは83行
  （Win32直接は159行）と約半分。ただしどちらもWindows専用で、Winsafeは個人開発・版0.0.29と若い。
- **軽い単体exeなら egui（glow構成）か Iced。** 単一プロセスで起動もメモリも軽い。
  eguiは利用者も多く情報が見つかりやすい。どちらも0.x系でAPI変更の可能性はある。
- **Windows起動の速さなら Winsafe（20.1ms）、次いで Win32（62.5ms）、GPUI（85.4ms）。**
  （Slintの26.9msはタイマー代替信号で同条件でない）
  ただしGPUIは利用者が少なく、Zedの開発ペースに依存する。
- **クロスプラットフォーム勢のメモリ最小は Slint。** 版も1.xで安定側。ただしライセンスが選択制で、
  会社利用は条件確認が先。exeは最大。
- **Dioxus は Tauri の代替候補。** 画面もRustで書け、Linux起動はTauriより速い。
  Windowsでは重さがTauriとほぼ同じ。
- どれも実機・実GPU・日本語入力は未検証。採用前に実機確認が必要。

## 作成者の感想

今回のベンチだけを見ると、Slintが一番いいと感じた。UIは作るアプリによるが、
よっぽど複雑な画面でなければSlintで十分だと思う。
次点はTauri。使える資産が多く、比較的軽いため。

## 比較したライブラリの概要・ライセンス・人気

| ライブラリ | 概要（描画方式） | ライセンス | 人気・安定性（2026-12-27） |
|---|---|---|---|
| GPUI 0.3.0 | ZedエディタのUI基盤。自前GPU描画で複雑な画面に強い | Apache-2.0 | DL約119万。StarはZed本体の97,676で単体人気ではない。0.x系 |
| Tauri 2.13.1 | HTML/CSS/JSの画面 + Rustの裏側。OSのWebViewで描画 | MIT OR Apache-2.0 | ★114,263 / DL約5,947万。2.xで安定側 |
| egui 0.38.1（eframe） | 即時モードGUI。wgpuまたはglow（OpenGL）描画。道具系アプリ向き | MIT OR Apache-2.0 | ★33,073 / DL約3,915万。利用者は多いが0.x系 |
| Slint 1.19.1 | 専用DSLで画面を書く。FemtoVG/OpenGL・ソフトウェア描画。組み込みにも強い | GPL-3.0-only OR Royalty-free OR 有償 | ★25,145 / DL約370万。1.xで安定側。**会社利用はライセンス条件の確認が必須** |
| Dioxus 0.7.10（desktop） | React風の画面をRustで書く。OSのWebViewで描画（Tauriと同じ基盤） | MIT OR Apache-2.0 | ★40,275 / DL約470万。0.x系 |
| Iced 0.14.0 | Elm方式（状態・メッセージ・更新を分ける）。wgpu描画 | MIT | ★32,391 / DL約411万。0.x系、公式に実験的と明記 |
| Win32（windows 0.101.0） | Microsoft公式のWindows APIバインディング。OS標準部品で描画。Windows専用（Linux測定なし） | MIT OR Apache-2.0 | ★約13,138 / DL約4億8,938万。基盤クレートのためDLは桁違いで、GUI人気の比較にはならない |
| Winsafe 0.0.29 | Win32 APIを安全に包んだ薄いラッパー。OS標準部品で描画。Windows専用（Linux測定なし） | MIT | ★約715 / DL約5,243万（基盤としての取り込みを含む）。個人開発で0.0.x系と若い |

ライセンスは各クレートの表記による（2026-12-27確認）。依存クレート全体のライセンスは別途確認が必要。
DLはcrates.io累計ダウンロード数。Starは人気の目安で、安定性そのものではない。
詳細は下の「人気・利用度・安定性の目安」。

## 実験結果

同じ小さい画面（800×600、見出し、クリックカウンター、100行スクロールリスト）を各フレームワークで作り、
Linux と Windows クラウドで測った全データの比較。
生データは同フォルダの `results-linux.json` / `results-windows.json` / `summary.csv`。

共通条件: release ビルド、`opt-level = "z"`、LTO、`codegen-units = 1`、`panic = "abort"`、`strip = true`。
起動時間はプロセス開始から ready 信号まで。メモリは子プロセス込みのプロセスツリー全体。
各アプリ warmup 2回 + 測定10回、中央値。

## 統合比較表

| 環境 | アプリ | exe | 起動中央値 | PSS | RSS | Working Set | Private Bytes | プロセス数 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Linux | GPUI | 13.22 MiB | 450.0ms | 145.6MB | 167.5MB | - | - | **1** |
| Linux | Tauri | **3.11 MiB** | 973.7ms | 186.7MB | 327.1MB | - | - | 3 |
| Linux | egui (wgpu) | 10.35 MiB | 181.2ms | 106.8MB | 128.6MB | - | - | **1** |
| Linux | egui (glow) | 7.53 MiB | 114.6ms | 100.2MB | 123.2MB | - | - | **1** |
| Linux | egui (glow最小) | 5.54 MiB | **113.6ms** | **99.1MB** | **121.7MB** | - | - | **1** |
| Linux | Slint | 12.24 MiB | 308.8ms | 114.3MB | 136.4MB | - | - | **1** |
| Linux | Dioxus | 3.26 MiB | 382.9ms | 193.6MB | 344.6MB | - | - | 3 |
| Linux | Iced | 7.38 MiB | 178.5ms | 102.8MB | 125.4MB | - | - | **1** |
| Windowsクラウド | GPUI | 5.73 MiB | 85.4ms | - | - | 37.8MB | 21.4MB | **1** |
| Windowsクラウド | Tauri | 2.57 MiB | 536.4ms | - | - | 287.4MB | 93.2MB | 7 |
| Windowsクラウド | egui (wgpu) | 6.75 MiB | 196.1ms | - | - | 51.1MB | 275.3MB | **1** |
| Windowsクラウド | Slint | 8.14 MiB | 26.9ms | - | - | 23.5MB | 5.5MB | **1** |
| Windowsクラウド | Dioxus | 2.59 MiB | 529.3ms | - | - | 291.4MB | 93.0MB | 7 |
| Windowsクラウド | Iced | 4.64 MiB | 256.1ms | - | - | 42.1MB | 31.8MB | **1** |
| Windowsクラウド | Win32 | **0.11 MiB** | 62.5ms | - | - | **13.9MB** | **1.8MB** | **1** |
| Windowsクラウド | Winsafe | 0.13 MiB | **20.1ms** | - | - | 14.3MB | 1.9MB | **1** |

太字は環境ごとに各項目で一番よい値（同値はすべて太字）。SlintのWindows起動値はソフトウェア描画のタイマー代替信号で同条件でない。
メモリは環境で測り方が違うため、LinuxはPSS/RSS、WindowsはWorking Set/Private Bytesに分けている。
環境間の単純比較はできない。


## 環境

- Linux（2026-12-26）: Ubuntu 24.04、Xvfb、ソフトウェア描画（Mesa llvmpipe）。
  Tauri は WebKitGTK、GPUI/egui は wgpu、egui glow は OpenGL、Slint は FemtoVG/OpenGL。
- Windowsクラウド（2026-12-27）: GitHub Actions `windows-latest`（Windows Server 仮想マシン・仮想GPU）。
  Tauri は WebView2、GPUI は Direct3D 経路、egui は wgpu、Slint はソフトウェア描画。
  実行: https://github.com/sobu-lab/rust-gui-bench/actions/runs/52062641442（Winsafe含む8アプリ版）

## 読み取り

- 起動: Linux は egui glow が最速、次いで Iced、egui wgpu、Slint、Dioxus、GPUI、Tauri。
  Dioxus は Tauri と同じ WebView 基盤だが、起動は Tauri の約4割、exe はほぼ同じ大きさだった。
  Iced は egui wgpu とほぼ同じ起動・メモリで、exe は小さい。
  Windows では Winsafe（20.1ms）が最速で、Win32（62.5ms）と GPUI（85.4ms）が続いた（Slint 26.9msはタイマー代替）。Tauri と Dioxus は起動約530〜540msで並んで最遅側
  （Linux では Dioxus が Tauri より速かったが、Windows ではほぼ同じ）。
- メモリ: Linux は egui 系が最小、Tauri 最大。Windows でも Tauri（WebView2 の6プロセス込み）が突出して大きい。
  ただし Linux の PSS と Windows の Working Set は測り方が違うので、環境間の単純比較はできない。

メモリ指標の読み方:

- **PSS（Linux）**: 共有ライブラリなど他プロセスと分け合う分を、分け合う人数で割って数えた値。
  プロセスツリー全体で足しても二重計上にならない。**Linuxではこれを主に見る。**
- **RSS（Linux）**: 物理メモリに載っている分をそのまま数えた値。共有分を丸ごと数えるので、
  プロセスが多いほど大きく出る。参考値。
- **Working Set（Windows）**: いま物理メモリに載っている分。共有分を丸ごと数えるので
  プロセスが多いと大きく出るが、「今どれだけRAMを占めているか」の目安になる。
  **Windowsではこれを主に見る。**
- **Private Bytes（Windows）**: そのプロセスだけが確保したメモリ（物理メモリに載っていない分も含む）。
  eguiのように確保だけ大きくて実際は載っていない場合がある。参考値。

- exe: Linuxは Tauri、Windowsは Win32（0.11MiB）が最小で、クロスプラットフォーム勢では Tauri が最小。WebView を OS から借りるためで、実行時の部品全体が小さいわけではない。
  単一プロセスでは egui glow 最小構成（Linux 5.54MiB）が一番小さい。
- 依存数（Cargo.lock、ルート除く）: Tauri 377 / egui 421 / Slint 542 / GPUI 642。

## 各フレームワークの特徴（今回の結果から）

### GPUI
- 良い点: Windowsで単一プロセス組の起動は上位（85.4ms、Winsafe・Win32の次）・メモリも軽い（Working Set 37.8MB）。複雑な画面をGPUで描く設計で、Zedのような大きいアプリの実績がある。ライセンスはApache-2.0で緩い。
- 悪い点: Linuxでは起動450ms・PSS 145.6MBと重めで、exeも大きめ（Linux 13.22MiB）。依存が642と最多。Zedの開発ペースに依存する。

### Tauri
- 良い点: クロスプラットフォーム勢でexeが最小（約2.6〜3.1MiB）。HTML/CSS/JSの資産と知識がそのまま使える。ライセンスはMIT OR Apache-2.0。
- 悪い点: 起動は最遅側（Linux 973.7ms / Windows 536.4ms）、メモリ最大級（Windows Working Set 287.4MB）、7プロセス。exeが小さいのはWebViewをOSから借りるためで、実行時は重い。

### egui
- 良い点: Linux起動最速級（glow構成114.6ms、最小構成でexe 5.54MiB）。単一プロセス、コードが短く道具系アプリ向き。ライセンスはMIT OR Apache-2.0。
- 悪い点: WindowsのPrivate Bytesが275.3MBと突出（確保済みメモリ込みと見られる）。即時モードのため、大きい画面の設計は工夫が要る。

### Slint
- 良い点: メモリがクロスプラットフォーム勢で最小（Windows Working Set 23.5MB / Private 5.5MB）。専用DSLで画面を書き、組み込みにも強い。
- 悪い点: exeが最大級（8.14〜12.24MiB）。ライセンスがGPL-3.0-only OR Royalty-free OR 有償の選択制で、会社利用は条件確認が必須。Windows起動値はソフトウェア描画のタイマー代替信号で同条件でない。

### Dioxus
- 良い点: exeはTauri並みに小さい（2.59〜3.26MiB）。画面もRustで書け、Web/デスクトップ/モバイル共通。Linux起動382.9msはTauriの約4割。ライセンスはMIT OR Apache-2.0。
- 悪い点: Windowsでは起動529.3ms・Working Set 291.4MB・7プロセスと、Tauriとほぼ同じ重さ。WebView依存はTauriと同じ。

### Iced
- 良い点: バランスが良い。exe小さめ（Windows 4.64MiB）、単一プロセス、メモリも中くらい（Working Set 42.1MB）。Elm方式で状態管理が整理しやすい。ライセンスはMIT。
- 悪い点: 起動は中位（Linux 178.5ms / Windows 256.1ms）で最速ではない。公式に実験的と明記され、API変更の可能性がある。

### Win32（windowsクレート）
- 良い点: exe 0.11MiB・Working Set 13.9MB・Private 1.8MBと全項目で桁違いに軽い。起動62.5msも上位。Microsoft公式、ライセンスはMIT OR Apache-2.0。
- 悪い点: Windows専用（Linux測定なし）。画面はWin32 APIを直接書くため、複雑な画面ほど開発・保守の手間が大きい（同じ画面で159行）。DL約4億8,938万は基盤クレートとしての数字で、GUI人気の比較にはならない。

### Winsafe
- 良い点: 起動20.1msは全アプリ最速（タイマー代替のSlint 26.9msより速い）。exe 0.13MiB・Working Set 14.3MB・Private 1.9MBとWin32直接とほぼ同じ軽さで、同じ画面のコードは83行とWin32直接（159行）の約半分。ライセンスはMIT。
- 悪い点: Windows専用（Linux測定なし）。個人開発で版0.0.29と若く、Star約715と利用者は少ない。DL約5,243万は基盤としての取り込みを含む数字で、GUI人気の比較にはならない。

### まとめ
- Windows専用で軽さ最優先: Win32かWinsafe。Winsafeはコード量が約半分で起動最速だが、個人開発で若い。
- 軽さ重視の単体exe: egui（glow）かIced。Windows起動まで見るならGPUIも候補。
- Webの知識・資産を活かす: TauriかDioxus。ただし実行時の重さは覚悟する。
- メモリ最小: Windows専用ならWin32（Winsafeもほぼ同等）、クロスプラットフォームならSlint（ライセンス確認が先）。
- どれも実機・実GPU・日本語入力は未検証。採用前に実機確認が必要。

## 人気・利用度・安定性の目安（2026-12-27確認）

GitHubのStarは「知られている・使われている」の目安にはなりますが、
安定性そのものではありません。crates.ioのダウンロード数（実際に
依存として取り込まれた回数）と、版番号が1.0を超えているか、
最終更新が最近かも合わせて見ます。

| ライブラリ | GitHub Star | crates.io累計DL | 直近90日DL | 最新安定版 | リポジトリ最終更新 |
|---|---:|---:|---:|---|---|
| Tauri | 114,263 | 約5,947万 | 約2,648万 | 2.13.1 | 2026-12-27 |
| Dioxus | 40,275 | 約470万 | 約186万 | 0.7.10 | 2026-12-26 |
| egui | 33,073 | 約3,915万 | 約1,453万 | 0.38.1 | 2026-12-27 |
| Iced | 32,391 | 約411万 | 約127万 | 0.14.0 | 2026-12-27 |
| Slint | 25,145 | 約370万 | 約193万 | 1.19.1 | 2026-12-27 |
| GPUI | （Zed本体が97,676） | 約119万 | 約88万 | 0.3.0 | 2026-12-26 |
| Win32（windows） | 約13,138 | 約4億8,938万 | - | 0.101.0 | - |
| Winsafe | 約715 | 約5,243万 | - | 0.0.29 | - |

読み取り:

- Win32（windowsクレート）は基盤クレートのためDLが桁違いで、GUIライブラリの人気比較にはならない。
  WinsafeのDL約5,243万も基盤としての取り込みを含む。Star約715・個人開発・0.0.29と、利用者規模は小さい。

- 利用度で突出しているのはTauriとegui。ダウンロード数は他を大きく引き離し、
  困ったときに情報が見つかりやすい。
- 版番号で1.0を超えているのはTauriとSlintのみ。APIの互換性を
  約束する段階に入っているのはこの2つ。
- egui・Dioxus・Iced・GPUIは0.x系で、版が上がるとAPIが変わることがある。
  eguiは利用者が多い分、変更の情報も出回りやすい。
- GPUIのStarはZedエディタ本体のもので、GPUI単体の人気ではない。
  GPUI自体のダウンロード数はクロスプラットフォーム6者で最も少ない。
- クロスプラットフォーム6者とも最終更新が直近で、開発が止まっているものはない。

## 留保

- どちらも実機・実GPUではない。実機 Windows の絶対値、入力遅延、スクロール性能、日本語入力は未検証。
- Slint の Windows 起動 26.9ms はソフトウェア描画で ready 信号がタイマー代替のため、
  他アプリと同条件の「描画完了まで」とは限らない。
- egui の Windows Private Bytes 275.3MB は確保済みメモリ込みと見られ、実RAM使用量そのままではない。
- Windows の生データは workflow の Annotations サマリーによる中央値のみ。
  個別測定のばらつき（artifact 内 results-windows.json）は未取得。
- ready 信号の位置はアプリごとに少し違う（GPUI: 初回 render、Tauri: DOM構築+描画後、
  egui: 初回 ui、Slint: 描画後通知またはタイマー）。
- Slint は GPL-3.0-only / Royalty-free / 有償のトリプルライセンス。会社利用では条件確認が必要。

作成: sobu-lab
