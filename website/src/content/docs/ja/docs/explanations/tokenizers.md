---
title: Code2Promptにおけるトークン化
description: Code2PromptがLLM用にテキストを処理する方法について、トークン化の概要を学びます。
---

言語モデルを扱う場合、テキストをモデルが理解できる形式—**トークン**（数列）に変換する必要があります。この変換は、**トークナイザー**によって処理されます。

---

**CLI** — 表示されるトークン数は**推定値**です。Code2Promptは処理と任意の行番号追加を
行った後、各ファイルのトークンを並列に数え、テンプレートの推定コストを加算します。
完成したプロンプト全体を再度トークン化することはありません。断片の境界や
テンプレートによる変換で実際の数は変わるため、推定値が上限になる保証はありません。
数値フィールド名`token_count`は変わらず、JSONの外側の構造とシリアライズ時の
エスケープは計算に含まれません。

v5 の TUI では、**Analysis** が選択したトークナイザーで JSON の外枠を含む出力全体を計測します。各コンポーネントの値は推定値です。

## トークナイザーとは？

トークナイザーは、生のテキストをトークンに変換します。これは、言語モデルが入力を処理するための基本的な構成要素です。これらのトークンは、トークナイザーの設計に応じて、単語、サブワード、または個々の文字を表すことができます。

`code2prompt`では、**tiktoken**トークナイザーを使用します。これは、効率的で堅牢であり、OpenAIモデルに最適化されています。
その機能は、公式リポジトリで確認できます。

👉 [tiktoken GitHub リポジトリ](https://github.com/openai/tiktoken)

トークナイザー全般について詳しく知りたい場合は、以下を参照してください。

👉 [Mistral トークン化ガイド](https://docs.mistral.ai/guides/tokenization/).

## `code2prompt`での実装

トークン化は、[`tiktoken-rs`](https://github.com/zurawiki/tiktoken-rs)を使用して実装されます。`tiktoken`は、OpenAIモデルで使用される以下のエンコーディングをサポートしています。

| CLI引数 | エンコーディング名 | OpenAIモデル |
| --- | --- | --- |
| `cl100k` | `cl100k_base` | ChatGPTモデル、`text-embedding-ada-002` |
| `p50k` | `p50k_base` | コードモデル、`text-davinci-002`、`text-davinci-003` |
| `p50k_edit` | `p50k_edit` | `text-davinci-edit-001`、`code-davinci-edit-001`などの編集モデル |
| `r50k` | `r50k_base`（または`gpt2`） | `davinci`などのGPT-3モデル |
| `o200k` | `o200k_base` | GPT-4oモデル |

トークナイザーの詳細については、[OpenAI Cookbook](https://github.com/openai/openai-cookbook/blob/66b988407d8d13cad5060a881dc8c892141f2d5c/examples/How_to_count_tokens_with_tiktoken.ipynb)を参照してください。

> このページは便宜上、自動的に翻訳されています。元のコンテンツについては英語版を参照してください。
