#!/bin/bash
# Links without Google's toolkit: every phone library is always listed, and its names are looked up on the phone.
D=$(cd "$(dirname "$0")" && pwd); A=(); for a in "$@"; do [ "$a" = --as-needed ] || A+=("$a"); done
exec ld.lld -m aarch64linux -L"$D/stub" --no-as-needed -lc -lm -ldl -llog -landroid "${A[@]}" --unresolved-symbols=ignore-all -z max-page-size=16384 --hash-style=both --build-id
