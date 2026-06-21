[**日本語**](./README.md) ・ [English](./README.en.md)

# 文章リズム解析エンジン(proserhythm)

<!-- tech-stack:start (auto-generated) -->
<p align="center">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/WebAssembly-654FF0?style=for-the-badge&logo=webassembly&logoColor=white" alt="WebAssembly">
</p>
<!-- tech-stack:end -->

書き手のための文章解析エンジン。**文長のリズム**・**反復**・**可読性**を、**日本語と英語**の両方で分析する。
1 つの Rust コアを WebAssembly にコンパイルし、**ブラウザ内で完結**（サーバに何も送らない）。
語彙ツール `wording-stock` の「語彙 → 創作支援」への横展開。

## ブラウザデモ
```sh
cd crate && wasm-pack build --target web --out-dir ../www/pkg   # pkg/ を生成
cd ../www && python3 -m http.server 8000                        # → http://localhost:8000/
```
テキストを貼り、言語（自動判定 / EN / JA）を選んで解析。結果はすべてページ内で計算される。

## 解析する指標
- **文長リズム**: 文数・平均・分散/標準偏差・最小最大、低分散から「単調さ」を示す指標。
- **反復**: 多用される内容語と、隣接する重複語を検出。
- **可読性**: EN は **Flesch Reading Ease**。JA は文字数・漢字率ベースの**ヒューリスティック**（`ja_heuristic` と明記、検証済み指標ではない）。
- **日英対応**: EN は `. ! ?`（略語に配慮）、JA は `。！？`・改行で文分割。JA は MeCab を使わず文字クラスのヒューリスティック。

## スタック
- **コア**: Rust（依存最小・形態素解析器なし）
- **WASM**: wasm-bindgen ＋ wasm-pack（`analyze(text, language)` / `version()` を公開）
- **フロント**: 素の HTML（CDN なし・ネットワークなし）

## 開発セットアップ

### 1. ツールチェーン
```sh
rustup target add wasm32-unknown-unknown
brew install wasm-pack    # もしくは cargo install wasm-pack
```

### 2. テストとビルド
```sh
cd crate && cargo test --no-default-features     # 全テスト（39 件・EN/JA）
wasm-pack build --target web --out-dir ../www/pkg
```

> 対象外：本格的な形態素解析、文法チェック、publish。JA 可読性は目安であり検証済み指標ではない。
