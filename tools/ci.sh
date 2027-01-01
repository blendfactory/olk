#!/usr/bin/env bash
# Local CI for Open Legal Knowledge.
#
# Usage:
#   tools/ci.sh
#   tools/ci.sh --skip-eval
#
# Runs formatting, clippy, tests, and catalogue validation. Unless --skip-eval
# is set, it also syncs the reference laws and prints aggregate recall for the
# development set, holdout v1, and holdout v2. Holdout v2 prints aggregates
# only. Evaluation numbers are reported and do not fail the script.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

SKIP_EVAL=0
for arg in "$@"; do
  case "$arg" in
    --skip-eval) SKIP_EVAL=1 ;;
    -h|--help)
      echo "usage: tools/ci.sh [--skip-eval]"
      exit 0
      ;;
    *)
      echo "unknown argument: $arg" >&2
      echo "usage: tools/ci.sh [--skip-eval]" >&2
      exit 2
      ;;
  esac
done

LAWS="${OLK_LAWS:-415AC0000000057,337AC0000000134,351AC0000000057}"
MODEL="${OLK_MODEL:-cl-nagoya/ruri-v3-310m}"

run_step() {
  local name="$1"
  shift
  local start end status
  echo "==> ${name}"
  start="$(date +%s.%N)"
  set +e
  "$@"
  status=$?
  set -e
  end="$(date +%s.%N)"
  python3 - "$name" "$status" "$start" "$end" <<'PY'
import sys
name, status, start, end = sys.argv[1], int(sys.argv[2]), float(sys.argv[3]), float(sys.argv[4])
result = "ok" if status == 0 else "fail"
print(f"<== {name}: {result} ({end - start:.1f}s)")
PY
  if [ "$status" -ne 0 ]; then
    exit "$status"
  fi
}

run_step "cargo fmt --check" cargo fmt --check
run_step "cargo clippy -D warnings" cargo clippy --workspace --all-targets -- -D warnings
run_step "cargo test" cargo test --workspace
run_step "tools/validate.py" python3 tools/validate.py

if [ "$SKIP_EVAL" -eq 1 ]; then
  echo "==> sync and eval: skipped"
  exit 0
fi

run_step "cargo build --release" cargo build --release
run_step "olk sync" ./target/release/olk sync --laws "$LAWS" --model "$MODEL"

echo "==> olk eval aggregates"
eval_start="$(date +%s.%N)"
python3 - <<'PY'
import json
import subprocess
import sys

splits = [
    ("dev", "eval/cases"),
    ("holdout v1", "eval/holdout"),
    ("holdout v2", "eval/holdout-v2"),
    ("holdout v3", "eval/holdout-v3"),
]
print("| split | top-k | must | should |")
print("| --- | ---: | ---: | ---: |")
for label, path in splits:
    for top_k in (10, 30):
        raw = subprocess.check_output(
            [
                "./target/release/olk",
                "eval",
                "--cases",
                path,
                "--top-k",
                str(top_k),
                "--json",
            ],
            text=True,
        )
        report = json.loads(raw)
        overall = report["overall"]
        must = f"{overall['must_found']}/{overall['must_total']}"
        should = (
            f"{overall['should_found']}/{overall['should_total']}"
            if overall["should_total"]
            else "-"
        )
        print(f"| {label} | {top_k} | {must} | {should} |")
PY
eval_status=$?
eval_end="$(date +%s.%N)"
python3 - "$eval_status" "$eval_start" "$eval_end" <<'PY'
import sys
status, start, end = int(sys.argv[1]), float(sys.argv[2]), float(sys.argv[3])
result = "ok" if status == 0 else "fail"
print(f"<== olk eval aggregates: {result} ({end - start:.1f}s)")
PY
exit "$eval_status"
