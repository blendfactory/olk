# 論点カタログ

## 目的

仕様書の言葉と条文をつなぐ論点層。検索や照合で根拠条文を見落とすことを減らす。

## 材料

材料は省庁のガイドライン・Q&Aのみ。処分事例や評価データの `scenario` は材料にしない。

## 各項目の意味

| 項目 | 意味 |
| --- | --- |
| `id` | 接頭辞 `appi-` / `keihyo-` / `tokusho-` に続く英語スラッグ |
| `title` | 論点の短い名前 |
| `summary` | 論点の要約 |
| `triggers` | 仕様書側の日常語。評価データの `scenario` をコピーしない |
| `provisions` | 関連条文。各要素は `law_id`、`path`、`role`（`primary` / `related` / `exception`） |
| `sources` | 出典。各要素は `kind`（`guideline` / `qa`）、`title`、`url`、および `page` または `section` |
| `parent` | 親論点の `id`。親論点自身には付けない |

## pathの書き方

`eval/README.md` と同じ。

- 形式は `artN/paraN/itemN`。
- 枝番は `artN_M`（例: `art12_6`）。
- 項のない条も `para1` を付ける（e-Gov法令XMLの構造に合わせる）。
- 人向け表示では第1項を省略してよい。

## 件数

| 法律 | 親 | 子 |
| --- | --- | --- |
| 個人情報保護法 | 6 | 26 |
| 景品表示法 | 3 | 17 |
| 特定商取引法 | 8 | 99 |

## 検証方法

```text
pip install -r tools/requirements.txt
python tools/validate.py
```

法令本文の確認を省略する場合は `python tools/validate.py --offline`。

## 出典

- 個人情報保護委員会・消費者庁の公表資料
- 公共データ利用規約（第1.0版）（PDL1.0, https://www.digital.go.jp/resources/open_data/public_data_license_v1.0）
- 条文はe-Gov法令検索（https://laws.e-gov.go.jp/）
- OLKプロジェクトが要約・加工して作成

## 利用条件

このディレクトリのデータは Creative Commons Attribution 4.0 International（CC BY 4.0）で提供する。全文は [LICENSE](LICENSE) を見る。

出典: 消費者庁・個人情報保護委員会等の公表資料（公共データ利用規約 PDL1.0）をもとに作成・加工。各ファイルの sources/source.url が出典。要約・言い換え・論点への整理を含む。公式発表ではない。

## 注意

- 法的助言ではない。
- 正本は官報・各公表資料。
