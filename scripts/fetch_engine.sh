#!/usr/bin/env bash
# Кладёт Astrocore Engine в соседний каталог ../Astrocore-Engine на ревизии из engine.rev.
# Build подключает Engine по пути; этот скрипт нужен после клонирования и после смены engine.rev.
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
rev=$(tr -d '[:space:]' < engine.rev)
dir=../Astrocore-Engine
source=https://github.com/HideAndSick67/Astrocore-Engine.git
if [ ! -d "$dir/.git" ]; then
    git clone "$source" "$dir"
fi
if [ -n "$(git -C "$dir" status --porcelain)" ]; then
    echo "В $dir есть незакоммиченные изменения: ревизию не меняю." >&2
    exit 1
fi
git -C "$dir" fetch --quiet origin
git -C "$dir" checkout --quiet "$rev"
echo "Astrocore Engine: $rev"
