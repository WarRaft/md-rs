#!/bin/bash
# md-rs and the page's parser (../website-rs/public/js/md.mjs) on the same
# texts: a file of them, a JSON string a line (texts with characters past
# the BMP left out: md.mjs counts UTF-16). Each text's trees compared; the
# number that differ said, the first of them shown.
set -euo pipefail
cd "$(dirname "$0")"
# Where cargo builds (Work/.cargo/config.toml shares one folder; else ./target).
built=$(cargo metadata --no-deps --format-version 1 < /dev/null | python3 -I -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
[ $# -eq 1 ] || { echo "usage: $0 texts.jsonl" >&2; exit 1; }
cargo build -q --release --example tree
rs=$(mktemp); js=$(mktemp)
trap 'rm -f "$rs" "$js"' EXIT
"$built/release/examples/tree" < "$1" > "$rs"
node examples/tree.mjs < "$1" > "$js"
paste -d'\n' "$rs" "$js" | awk 'NR%2==1{r=$0} NR%2==0{n++; if(r!=$0){d++; if(!shown){print "first at text " n ":\n rs " r "\n js " $0; shown=1}}} END{print n " texts, " d+0 " differ"; exit d>0}'
