#!/usr/bin/env python3
"""OLK 論点カタログの検証。

使い方: python tools/validate.py [--issues DIR] [--cases DIR] [--holdout DIR]
                               [--law-dir DIR] [--cache-dir DIR]
                               [--asof YYYY-MM-DD] [--offline]

確認すること:
  - 全 YAML（論点・評価データ）がパースできる
  - 論点ファイルのキーがスキーマどおり（id, title, summary, triggers, provisions, sources[, parent]）
  - id が重複していない、ファイル名が <id>.yaml、id の接頭辞がフォルダと一致
  - parent が実在する id で、同じ法律のフォルダにあり、循環していない
  - triggers が 3〜8 個（親論点は 0 個以上）
  - provisions の role が primary / related / exception、sources の kind が guideline / qa
  - law_id/path が e-Gov 法令 API v2 の本文に存在する
    （--law-dir 未指定時は現行本文を取得してキャッシュする。--offline でこの確認を省略）
  - 評価データの expected.issues が論点 id になっている（空でもよい）
  - 評価データの余分な split 項目は無視する
"""
import argparse
import json
import os
import sys
import urllib.parse
import urllib.request

try:
    import yaml
except ImportError:
    sys.exit("PyYAML が必要です（例: pip install -r tools/requirements.txt）")

REPO_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
PREFIX = {"appi": "appi-", "keihyo": "keihyo-", "tokusho": "tokusho-"}
KEYS = ["id", "title", "summary", "triggers", "provisions", "sources"]
ROLES = {"primary", "related", "exception"}
KINDS = {"guideline", "qa"}
EGOV_LAW_DATA = "https://laws.e-gov.go.jp/api/2/law_data/{law_id}"
USER_AGENT = "olk-validate/0.1 (+https://github.com/blendfactory/olk)"


def resolve_path(path):
    if os.path.isabs(path):
        return path
    return os.path.join(REPO_ROOT, path)


def text_of(n):
    if isinstance(n, str):
        return n
    if isinstance(n, dict):
        return "".join(text_of(c) for c in n.get("children", []))
    if isinstance(n, list):
        return "".join(text_of(c) for c in n)
    return ""


def index_law(data):
    """e-Gov JSON から artN/paraN/itemN 形式のパス集合を作る。"""
    keys = set()

    def walk(n, art=None):
        if isinstance(n, list):
            for c in n:
                walk(c, art)
            return
        if not isinstance(n, dict):
            return
        tag = n.get("tag")
        if tag == "Article":
            art = "art" + str(n.get("attr", {}).get("Num", "")).replace("_", "_")
            keys.add(art)
            paras = [c for c in n.get("children", []) if isinstance(c, dict) and c.get("tag") == "Paragraph"]
            for p in paras:
                num = str(p.get("attr", {}).get("Num", "1")) or "1"
                pk = f"{art}/para{num}"
                keys.add(pk)
                for it in p.get("children", []):
                    if isinstance(it, dict) and it.get("tag") == "Item":
                        keys.add(f"{pk}/item{it.get('attr', {}).get('Num', '')}")
            return
        for c in n.get("children", []):
            walk(c, art)

    walk(data["law_full_text"])
    return keys


def cache_filename(law_id, asof):
    if asof:
        return f"law_{law_id}_{asof}.json"
    return f"law_{law_id}.json"


def fetch_law_bytes(law_id, asof):
    query = {"law_full_text_format": "json"}
    if asof:
        query["asof"] = asof
    url = EGOV_LAW_DATA.format(law_id=urllib.parse.quote(law_id, safe=""))
    url = f"{url}?{urllib.parse.urlencode(query)}"
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read()


def load_law(law_id, store_dir, asof, fetch):
    path = os.path.join(store_dir, cache_filename(law_id, asof))
    if not os.path.exists(path):
        if not fetch:
            raise FileNotFoundError(path)
        raw = fetch_law_bytes(law_id, asof)
        os.makedirs(store_dir, exist_ok=True)
        with open(path, "wb") as f:
            f.write(raw)
    with open(path, encoding="utf-8") as f:
        return index_law(json.load(f))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--issues", default="issues")
    ap.add_argument("--cases", default="eval/cases")
    ap.add_argument("--holdout", default="eval/holdout")
    ap.add_argument("--holdout-v2", default="eval/holdout-v2")
    ap.add_argument("--holdout-v3", default="eval/holdout-v3")
    ap.add_argument("--law-dir", default=None, help="法令 JSON のディレクトリ。未指定なら e-Gov から取得する")
    ap.add_argument("--cache-dir", default=".cache/egov")
    ap.add_argument("--asof", default=None, help="省略時は現行本文を取得する")
    ap.add_argument("--offline", action="store_true", help="法令本文の存在確認を省略する")
    a = ap.parse_args()
    a.issues = resolve_path(a.issues)
    a.cases = resolve_path(a.cases)
    a.holdout = resolve_path(a.holdout)
    a.holdout_v2 = resolve_path(a.holdout_v2)
    a.holdout_v3 = resolve_path(a.holdout_v3)
    if a.law_dir:
        a.law_dir = resolve_path(a.law_dir)
    a.cache_dir = resolve_path(a.cache_dir)
    errors = []

    issues = {}
    folder_of = {}
    for folder in sorted(os.listdir(a.issues)):
        d = os.path.join(a.issues, folder)
        if not os.path.isdir(d):
            continue
        for fn in sorted(os.listdir(d)):
            if not fn.endswith(".yaml"):
                continue
            p = os.path.join(d, fn)
            try:
                with open(p, encoding="utf-8") as fh:
                    doc = yaml.safe_load(fh)
            except yaml.YAMLError as e:
                errors.append(f"{p}: YAML パースエラー: {e}")
                continue
            if not isinstance(doc, dict):
                errors.append(f"{p}: マッピングではない")
                continue
            iid = doc.get("id")
            if iid in issues:
                errors.append(f"{p}: id 重複 {iid}")
            issues[iid] = doc
            folder_of[iid] = folder
            if fn != f"{iid}.yaml":
                errors.append(f"{p}: ファイル名が id と一致しない")
            if folder in PREFIX and not str(iid).startswith(PREFIX[folder]):
                errors.append(f"{p}: 接頭辞がフォルダと一致しない")
            ks = list(doc.keys())
            if ks[:6] != KEYS or any(k not in KEYS + ["parent"] for k in ks):
                errors.append(f"{p}: キーがスキーマと異なる {ks}")
            for k in ("triggers", "provisions", "sources"):
                if not isinstance(doc.get(k), list):
                    errors.append(f"{p}: {k} がリストではない")
            tr = doc.get("triggers") or []
            if "parent" in doc and not 3 <= len(tr) <= 8:
                errors.append(f"{p}: triggers が {len(tr)} 個（3〜8 個にする）")
            for pv in doc.get("provisions") or []:
                if set(pv) != {"law_id", "path", "role"}:
                    errors.append(f"{p}: provisions のキーが不正 {pv}")
                elif pv["role"] not in ROLES:
                    errors.append(f"{p}: role が不正 {pv['role']}")
            for s in doc.get("sources") or []:
                if s.get("kind") not in KINDS:
                    errors.append(f"{p}: sources.kind が不正 {s.get('kind')}")
                if not str(s.get("url", "")).startswith("https://"):
                    errors.append(f"{p}: sources.url が不正")
                if set(s) - {"kind", "title", "url", "page", "section"}:
                    errors.append(f"{p}: sources のキーが不正 {sorted(s)}")
            if not doc.get("sources"):
                errors.append(f"{p}: sources が空")

    for iid, doc in issues.items():
        par = doc.get("parent")
        if par is None:
            continue
        if par not in issues:
            errors.append(f"{iid}: parent {par} が存在しない")
        elif folder_of[par] != folder_of[iid]:
            errors.append(f"{iid}: parent {par} が別の法律のフォルダにある")
        seen, cur = {iid}, par
        while cur in issues:
            if cur in seen:
                errors.append(f"{iid}: parent が循環している")
                break
            seen.add(cur)
            cur = issues[cur].get("parent")

    laws = {}

    def check_path(where, law_id, path):
        if a.offline:
            return
        if law_id not in laws:
            try:
                if a.law_dir:
                    laws[law_id] = load_law(law_id, a.law_dir, a.asof, fetch=False)
                else:
                    laws[law_id] = load_law(law_id, a.cache_dir, a.asof, fetch=True)
            except Exception as e:
                errors.append(f"{where}: 法令 {law_id} を取得できない: {e}")
                laws[law_id] = set()
        if path not in laws[law_id]:
            when = f"{a.asof} 時点の" if a.asof else "現行の"
            errors.append(f"{where}: {law_id} {path} が {when}本文にない")

    nprov = 0
    for iid, doc in issues.items():
        for pv in doc.get("provisions") or []:
            nprov += 1
            check_path(iid, str(pv.get("law_id")), str(pv.get("path")))

    ncases = 0
    for cases_dir in (a.cases, a.holdout, a.holdout_v2, a.holdout_v3):
        if not os.path.isdir(cases_dir):
            continue
        for fn in sorted(os.listdir(cases_dir)):
            if not fn.endswith(".yaml"):
                continue
            p = os.path.join(cases_dir, fn)
            try:
                with open(p, encoding="utf-8") as fh:
                    c = yaml.safe_load(fh)
            except yaml.YAMLError as e:
                errors.append(f"{p}: YAML パースエラー: {e}")
                continue
            ncases += 1
            expected = c.get("expected") or {}
            for pv in expected.get("provisions") or []:
                check_path(fn, str(pv.get("law_id")), str(pv.get("path")))
            for x in expected.get("issues") or []:
                if x not in issues:
                    errors.append(f"{fn}: expected.issues の {x!r} が論点 id ではない")

    counts = {}
    for iid, doc in issues.items():
        f = folder_of[iid]
        c = counts.setdefault(f, [0, 0])
        c[1 if "parent" in doc else 0] += 1
    for f, (top, child) in sorted(counts.items()):
        print(f"{f}: 親 {top} / 子 {child}")
    print(f"論点 {len(issues)} 件、provisions {nprov} 件、評価データ {ncases} 件を確認")
    if errors:
        print(f"エラー {len(errors)} 件")
        for e in errors:
            print("  -", e)
        sys.exit(1)
    print("OK")


if __name__ == "__main__":
    main()
