# Voyager spec — 実装規約と記録

Tauri v2 + SolidJS ファイルエクスプローラー Voyager の設計ドキュメント。機能拡張
ロードマップ(spec 01–19)は **2026-07 に全実装が完了**し、個別の spec ファイルは
この 1 ファイルに統合した(過去の spec 本文は git 履歴を参照)。

本ファイルの本文は日本語で書く(AGENTS.md の英語規約に対する合意済み例外。コード
識別子・型名・パス・エラーメッセージは英語のまま)。

## 実装規約

`src/` / `src-tauri/` を変更する前に必ず読むこと。完了条件は AGENTS.md の
Completion gate を参照。

### エラー方針

- Rust コマンドは `Result<T, String>` を維持。エラーは人間可読な英語メッセージで、
  フロントは `String(e)` をバナー表示するだけ。
- フロントがエラー種別で分岐する必要が生じたら、その時点で serde タグ付き enum に
  移行する。それまでは enum 化しない。
- 書式はパスや名前をダブルクォートで含める: `Cannot read "{path}": {e}`、
  `"{name}" already exists in the destination`、`Failed to {verb}: {e}`。

### IPC

- ワイヤ上のフィールド名は snake_case(例: `is_dir`)。Rust 構造体に rename 属性を
  付けず、TS interface 側も snake_case で揃える。
- コマンド引数は TS 側 camelCase → Tauri が自動で Rust snake_case に変換する
  (例: `targetDir` → `target_dir`)。
- 新コマンドは必ず `src/lib/ipc.ts` に型付きラッパーを 1 つ追加する。
- `Entry`(`name` / `path` / `is_dir` / `is_symlink` / `size` / `mtime`)は
  Rust (`src-tauri/src/commands.rs`) と TS (`src/lib/ipc.ts`) でミラーされている。
  フィールド追加時は両方を同時に更新する。

### Rust バックエンド

- コマンドはすべて `src-tauri/src/commands.rs` に置き、`src-tauri/src/lib.rs` の
  `tauri::generate_handler![...]` に登録する。アプリ定義コマンドは capability
  (ACL) 登録不要。
- `src-tauri/capabilities/default.json` の `opener:allow-open-path` は `$HOME/**`
  スコープのまま**広げない**。capability・`tauri.conf.json` は明確な必要がない限り
  触らない。
- テストは `commands.rs` 内の `#[cfg(test)] mod tests` に追記。`tempfile::tempdir()`
  で実 FS を使い、戻り値パスとエラー文字列の部分一致 (`err.contains(...)`) を
  アサートする既存スタイルに従う。

### ストア

- リアクティブストアは `createStore` によるシングルトン facade(`src/store/explorer.ts`
  方式): モジュールレベルで `state` を作り、`state` + アクションメソッドを持つ
  plain object を export する。
- **純粋ロジックは別モジュールに抽出**して単体テストする(`src/store/history.ts` が
  先例: イミュータブルな純関数群 + 併置 `history.test.ts`)。リアクティブストア自体は
  テストしない。
- 非同期ロードは単調増加シーケンストークンでガードする(`explorer.ts` の `loadSeq`
  パターン): 最新のロードだけが state をコミットする。
- ロード失敗時は直前の一覧とパスを保持する(ユーザーがその場に留まる)。

### コンポーネント

- コンポーネントは dumb に保つ: データとコールバックは props でのみ受け取る。
  ストアへの参照は `src/App.tsx` だけが持ち、そこで配線する。
- 選択判定は `createSelector` を使う(選択変更時に全行再評価しないため)。
- ファイルリストは仮想化済み(`src/lib/virtual.ts`)。行の描画は行高 28px 固定と
  ウィンドウイングを前提に書く。
- ファイル名はコンポーネントが PascalCase(`FileItem.tsx`)+ 併置の `*.module.css`、
  lib/store は camelCase(`ipc.ts`)。1 ファイル 1 関心、~300 行を超えたら分割。

### CSS

- コンポーネントごとに CSS Modules(`Foo.module.css` を `styles` として import)。
- **色は `src/App.css` の `:root` カスタムプロパティのみ使用**。既存トークン:
  `--border-color` / `--hover-bg` / `--selected-bg` / `--drop-bg` / `--muted-color` /
  `--menu-bg` / `--error-bg` / `--error-color`。**色のハードコード禁止**。
- ダークモードは `@media (prefers-color-scheme: dark)` で同トークンを上書きして
  自動対応。新トークンはライト・ダーク両方に同時追加する。
- **行高は 28px 固定**(仮想化の前提条件)。行が出現するすべての UI(ファイルリスト、
  ツリー、インライン編集行)で守る。
- Kobalte のメニュー類は `[data-highlighted]` 属性でスタイルする。

### UI ライブラリ

- ヘッドレス UI(メニュー・ダイアログ等)は `@kobalte/core` のみ。**新しい UI
  ライブラリを追加しない**。
- アイコンは `lucide-solid/icons/<name>` の per-icon import のみ(バレル import
  禁止)。拡張子→アイコンのマッピングは `src/lib/icons.ts` に集約。

### テスト方針

- **Vitest**: 純粋ロジックモジュールのみ対象。併置 `*.test.ts`、environment は node。
- **DOM/E2E テストは導入しない**。UI 挙動は手動検証で担保する。テストフレームワークの
  追加・変更は禁止。

### ポータブル性(OS 痕跡ゼロ)

不変条件の正確な意味は「設定機能を持たない」ではなく「ポータブルアプリのように
OS に痕跡を残さない」。具体的には次の 3 点(2026-07-18 に定式化):

1. **OS 状態を変えない** — インストール・起動によってレジストリ、OS 設定、
   デフォルトアプリ、ファイル関連付け等を一切変更しない。
2. **コンテンツをキャッシュしない** — アプリ自身がファイル内容を読まないため、
   キャッシュを作ることも OS 側のキャッシュ生成を誘発することもない
   (プレビュー・サムネイル非搭載はこのため)。USB ストレージ上のファイルを
   扱っても、抜いた後に痕跡が残らないこと。ただし「開く」操作は
   `tauri-plugin-opener` で OS デフォルトアプリに委譲するため、**渡した後に
   外部アプリや OS が作るキャッシュ(最近使った項目等)は保証範囲外**。
3. **OS 領域に書かない** — キャッシュ・履歴・設定ファイル・webview データを
   OS 領域(`~/Library`、AppData、XDG)に書かないこと。

- WebView はデフォルトで `~/Library/WebKit` と `~/Library/Caches` に WebsiteData /
  NetworkCache を書き込むため、`tauri.conf.json` のウィンドウ設定で
  `incognito: true` を必須とする(macOS: 非永続 WKWebsiteDataStore / Windows:
  WebView2 InPrivate / Linux: webkitgtk ephemeral context)。2026-07-18 に macOS で
  実測し、起動後に WebKit / Caches / HTTPStorages への書き込みが無いことを確認済み。
- ウィンドウサイズ・位置の永続化は検討の上で却下(どこかに書けば痕跡になる)。
  代わりに初期値 1100×700 + `center: true` を快適なデフォルトとして固定する。

#### 設定の永続化方針(opt-in サイドカー方式、2026-07-18 決定・実装済み (20))

- デフォルトは設定ファイルなし(セッションのみ、現状どおり)。ユーザーが明示的に
  保存操作をしたときだけ、実行ファイルの隣に設定ファイル(`voyager.json`)を
  1 つ作る。起動時に存在すれば読み、無ければ純粋セッションモード。
- 「隣」の定義: Windows / Linux は実行ファイルと同じディレクトリ。macOS は
  コード署名が `.app` バンドル全体を封印しているため**バンドル内には書けず**、
  `Voyager.app` と同じ階層に置く(実行ファイル
  `Voyager.app/Contents/MacOS/voyager` から 3 階層上)。
- 書き込めない場合(macOS の App Translocation による読み取り専用パス起動、
  権限不足等)は、黙ってセッションモードにフォールバックする。
- **自己書き換え方式(バイナリ自身に設定を埋め込む)は不採用**。理由: macOS は
  署名破壊で起動不能になる、Windows は実行中 exe への書き込みが OS にロック
  される上に AV / SmartScreen の誤検知パターンである、Linux の AppImage は
  読み取り専用 squashfs で書けない。再検討しないこと。
- macOS の配布形態は DMG ではなく zip(展開すると `Voyager.app` が出る)を
  推奨。「Applications へドラッグ」の導線より「好きな場所に置いて使う」
  ポータブル運用と噛み合うため。

実装(spec 20)の要点:

- 永続化対象は `showHidden` のみ。スキーマの知識は `src/lib/settingsFile.ts`
  の 1 箇所に集約(Rust はファイル内容を不透明な文字列として read/write する
  だけ)。パースは未知キーを無視し、既知キーの欠落・型違いはデフォルトに
  フォールバックするため、将来のキー追加に耐える。
- UI はツールバーの歯車ドロップダウンメニュー(@kobalte/core、コンテキスト
  メニューとメニュースタイルを共有)。「Show hidden files」と
  「Remember settings」の 2 つのチェック項目(各項目にアイコン付き)を持ち、
  隠しファイル表示の切替もここに統合した(単独の目アイコンボタンは廃止)。
- 永続化は「Remember settings」のチェックで ON/OFF する。ON で
  `voyager.json` を作成し、以後の設定変更を自動保存。OFF でファイルを削除
  してセッションモードに戻る。`Mod+S` は ON にするショートカット(フィルタ
  入力中も有効)。ON/OFF 操作の失敗はエラーバナーに表示し、自動保存の失敗は
  無視する。経緯: 当初はフロッピーアイコンの即時保存ボタンだったが
  「選択中のファイルを保存」と誤読されるため、状態が見えるチェック式に
  変更した。
- 壊れた・空のファイルは無視してセッションモードで起動し、自動保存も有効化
  しない(ユーザーが調べたいかもしれないファイルを勝手に上書きしないため)。
  「Remember settings」を ON にし直せば正しい内容で修復される。
- macOS バンドル判定は `#[cfg(target_os)]` でなくパス形状
  (`<Name>.app/Contents/MacOS/`)の検出で行う。全 OS でユニットテスト可能で、
  dev モード(`target/debug/voyager`)は自然に exe と同じディレクトリに
  フォールバックする。

## 新機能を追加する場合

実装前に Goal / Non-goals / 変更ファイル / 受け入れ基準を簡潔に書き出して合意する
(Non-goals は禁止事項として扱い、変更は挙げたファイルに収める)。実装後は完了
ゲートを通し、GUI 挙動は手動検証で締める。

## ファイルシステムルート(spec 21、2026-07-21 実装)

- **Goal**: サイドバーツリーのルートをホームディレクトリ固定から OS のルート一覧に
  変更する。Windows は存在するドライブレター(`C:\` 等)、macOS は `/` +
  `/Volumes` 配下の実ディレクトリ、Linux は `/` + `/proc/mounts` から抽出した
  `/media/`・`/run/media/` 配下のマウントポイント。初期状態は全ルート折りたたみで、
  メインペインは従来どおりホームを開く。USB の抜き差しは `tree.refreshExpanded()`
  (リフレッシュショートカットと隠しファイルトグルから呼ばれる)による手動
  リフレッシュでのみ反映する。あわせてフロントのパスユーティリティ
  (`splitPathSegments` / `parentPath` / `basename`)をドライブレターパス
  (`C:\Users\foo`、`\` と `/` 両区切り)に対応させた。
- **Non-goals(禁止事項)**: UNC パス(`\\server\share`)対応 / OS ボリューム
  イベント監視による自動反映 / 新規依存の追加(winapi の `GetLogicalDrives` 等を
  含む) / メディア未挿入ドライブの表示 / Windows ボリュームラベル取得(表示は
  `C:\` 固定) / ホームへの自動展開。
- **変更ファイル**: `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`,
  `src/lib/ipc.ts`, `src/store/tree.ts`, `src/lib/pathSegments.ts`(+test),
  `src/store/tabs.ts`(+test), `src/components/Sidebar.tsx`, `src/App.tsx`。
- **受け入れ基準**: 起動直後にルート一覧が折りたたみで表示され自動展開しない /
  メインペインは従来どおりホーム / 展開・ナビゲート・DnD が各ルート配下で動作 /
  `refreshExpanded` でルート一覧が再取得される / `/Volumes` 等が読めない場合は
  `/` のみに黙ってフォールバック / macOS の `Macintosh HD` シンボリックリンクを
  重複表示しない / POSIX パスの既存挙動は不変(既存テスト全緑) / 完了ゲート通過。
  (検証済み: DMG マウントで `TESTUSB` がルートに現れることを実機確認。)
- 設計メモ:
  - `list_roots` はワイヤ型を増やさず既存 `Entry` を再利用(`is_dir: true`、
    `size`/`mtime` は `None`)。常に `Ok` を返し、読めない場所は黙って除外する
    (ユーザーが対処できるエラーではないため。`load_settings` と同じ方針)。
  - Linux は `/proc/mounts` の純粋パーサ(8 進エスケープ `\040` 等をデコード)、
    macOS は `base: &Path` を取る `volume_roots_from_dir` として切り出し、
    `settings_file_path` と同じく全 OS でユニットテスト可能にしている。
    `#[cfg]` は薄い不純ラッパーにのみ付ける。
  - Windows のドライブ列挙は `A:`〜`Z:` の `fs::metadata` プローブ(std のみ)。
    切断されたネットワークドライブで 1 プローブが遅くなり得るが、コマンドは
    UI スレッド外で走るためサイドバーの表示が遅れるだけ。
  - macOS では `/Volumes/USB` が `/ → Volumes → USB` とトップレベルの両方に
    見える。`expanded`/`children` はパスキーなので両者は同期し、Finder 同様の
    挙動として許容する。

## 実装履歴

| # | 機能 | 概要 |
| --- | --- | --- |
| 01–08, 11 | 基本 UX | 開く挙動 / タブ / キーボードナビ / ツリー / ファイル操作 / パスバー / フィルタ / アプリ内 DnD / タブホバー切替 |
| 12 | Entry metadata | サイズ・更新日時カラム + symlink 表示(sort → filter の正規導出パイプラインを確立) |
| 13 | Sort columns | カラムヘッダでソート切替 |
| 14 | Hidden files | 隠しファイル表示トグル(セッション内のみ保持) |
| 15 | Multi-select | 複数選択(Ctrl/Shift クリック) |
| 16 | Clipboard | アプリ内コピー / カット / ペースト(OS クリップボード非依存) |
| 17 | Shortcuts & refresh | ショートカット拡充 + 手動リフレッシュ |
| 19 | Rubber-band select | マウス範囲ドラッグ選択 |
| 18 | Virtualized list | ファイルリストの仮想化(全 spec の最後に実装) |
| 20 | Settings persistence | opt-in サイドカー `voyager.json`(showHidden のみ、歯車メニューの Remember settings チェックで ON/OFF、ON 中は自動保存) |
| 21 | Filesystem roots | サイドバーを複数ルート(ドライブ / ボリューム)化、初期は全折りたたみ。パスユーティリティの Windows ドライブパス対応 |

## 保留作業(調査記録)

どちらも未着手。OS drop-in は取り下げ、drag-out は 2026-08 の再調査で見送りを再確認
した(理由は当時と異なる。下記参照)。再挑戦する場合は git 履歴の旧 spec
(`spec/09-dnd-os-drop.md` / `spec/10-dnd-drag-out.md`)に詳細な設計・検証手順がある。

### OS drop-in(旧 spec 09)— 取り下げ

Finder 等からのドロップで現在ディレクトリへコピーする機能。`tauri.conf.json` の
`dragDropEnabled: true` が **macOS でアプリ内 HTML5 D&D を壊す回帰**を確認し、
フォールバック(a)「`false` に戻して取り下げ」を選択した。要点:

- セマンティクスは copy 固定(ネイティブドラッグ中は修飾キーが読めない / 非破壊 /
  クロスボリュームでも機能する)
- 受け口は `getCurrentWebview().onDragDropEvent`(enter/over/leave/drop)
- 再挑戦するなら、アプリ内 D&D を pointer events ベースの自前実装に置き換える
  大改修(旧フォールバック(b))とセットで検討すること

### Drag-out(旧 spec 10)— 見送り(2026-08 再調査)

アプリの行を OS へドラッグして実ファイルとして渡す機能。2026-08 に再検討し見送りを
再確認したが、**見送りの理由は当時の記述から入れ替わっている**。

**旧記述の誤り**: 「旧 spec 09 の問題が未解決のため前提が崩れている」としていたが、
これは誤った依存関係だった。`dragDropEnabled` は OS からのドロップインを Tauri が
横取りするフラグで、drag-out はネイティブのドラッグセッションを Rust 側から開始する
別経路。現行の `dragDropEnabled: false` のまま共存できる見込みで、spec 09 の回帰は
drag-out のブロッカーではない(実機 PoC は未実施)。

**実際の障害は上流 `crabnebula-dev/drag-rs` の保守状況**(v2.1.1 / v2 ブランチの最終
コミット 2026-05-01):

| Issue | 内容 | 影響 |
| --- | --- | --- |
| #94 | Windows: `DoDragDrop` が返らずメインスレッドごとアプリがハング、復帰不能 | 致命的 |
| #76 | Windows: 260 文字超のパスでクラッシュ | 重大 |
| #72 | Windows: ネットワークパス(SMB/NAS)からのドラッグでクラッシュ | 重大 |
| #84 | GTK3/X11: `result: "Dropped"` を返すが実際にはファイルが渡らない | Linux 機能せず |

macOS のみ健全(macOS 固有の open issue なし)。Voyager は 3 プラットフォームを配布
しているため、macOS 限定機能として入れる価値があるかは要判断。**Windows を主目的と
するならこの crate は選べない** — #94 の原因は Win32 の `DoDragDrop`(ブロッキング
呼び出し)をメインスレッドで回している点にある。専用 STA スレッドへ分離すればハングを
そのスレッドに封じ込められるが、上流フォークか `windows-rs` での自前実装が必要になり
「Lightweight」の不変条件と衝突する。Windows のドラッグアウトが要件の中心なら、
OLE を素直に扱える別スタックを選ぶほうが筋が良い。

**着手する場合の設計メモ**(旧 spec からの更新分):

- `tauri-plugin-drag` ではなく `drag` crate を直接使う。プラグインは
  `run_on_main_thread` + `drag::start_drag` の薄いラッパーにすぎない。自前の
  `#[tauri::command]` にすれば npm パッケージが不要になり、**`capabilities/` の変更も
  不要**(アプリ定義コマンドに ACL は要らない)。プレビューアイコンは
  `icons/32x32.png` を `include_bytes!` で埋め込めば実行時アセットが増えない
- 旧 spec の非目標「複数選択のドラッグアウト(複数選択自体が未実装)」は陳腐化。
  #15 で複数選択は実装済みなので、選択範囲全体を渡す設計にする
- UI は旧案 A(Alt+ドラッグでネイティブドラッグアウトに opt-in、通常ドラッグは従来の
  アプリ内 D&D)を踏襲する
- PoC で潰すべき項目: アプリ内 D&D の全パターンが無傷か / Alt+ドラッグを自ウィンドウ
  へ戻したとき webview が `file://` へ遷移しないか / 複数ファイル / `dragstart` 起点の
  `startDrag` が効かない場合の mousedown + 移動しきい値による代替
