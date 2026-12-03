"""Собрать локальную подборку точных исходных файлов Vicho 0/−1.

Источник: HideAndSick67/KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
Это вход переноса, не игровой оверлей и не доказательство полной совместимости.
"""
from __future__ import annotations

import argparse
from collections import deque
import hashlib
import json
from pathlib import Path

from vicho_bundle_paths import assets, collections
from vicho_bundle_source import DONOR, git, regular_files, safe_output
from vicho_dependencies import index, pack_path, read, report

GAME_MAP = "Prototypes/_KD/Maps/Vicho.yml"


def plan(source: Path, tracked: dict[str, str], inventory: dict) -> tuple[set[str], dict]:
    initial = {GAME_MAP, *(item["map"].lstrip("/") for item in inventory["floors"].values())}
    initial.update(inventory["prototype_files"])
    files = set()
    prototypes, _ = index(source)
    requested = deque(sorted(initial))
    unread, missing_assets, missing_collections = set(), set(), set()
    ambiguous_collections = {}
    while requested:
        relative = requested.popleft()
        if relative in files or relative in unread:
            continue
        if relative not in tracked:
            unread.add(relative)
            continue
        files.add(relative)
        node = read(pack_path(source, relative))
        for asset in assets(node):
            if asset.endswith(".rsi"):
                members = {path for path in tracked if path.startswith(asset + "/")}
                if f"{asset}/meta.json" not in members:
                    missing_assets.add(asset)
                else:
                    files.update(members)
            elif asset in tracked:
                files.add(asset)
            else:
                missing_assets.add(asset)

        for name in collections(node):
            matches = prototypes.get(("soundCollection", name), ())
            if len(matches) == 1:
                requested.append(matches[0][0])
            elif matches:
                ambiguous_collections[name] = sorted({path for path, _ in matches})
            else:
                missing_collections.add(name)

    if "migration.yml" in tracked:
        files.add("migration.yml")
    return files, {
        "files_not_tracked": sorted(unread),
        "assets_not_found": sorted(missing_assets),
        "collections_not_found": sorted(missing_collections),
        "ambiguous_collections": ambiguous_collections,
    }


def save(donor: Path, output: Path, inventory: dict, tracked: dict[str, str],
         files: set[str], gaps: dict) -> None:
    output.mkdir(parents=True, mode=0o700, exist_ok=False)
    staged = {}
    for relative in sorted(files):
        blob = tracked[relative]
        payload = git(donor, "cat-file", "blob", blob).stdout
        target = pack_path(output / "donor-files/Resources", relative)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(payload)
        staged[relative] = {
            "git_blob": blob,
            "sha256": hashlib.sha256(payload).hexdigest(),
            "bytes": len(payload),
        }
    receipt = {
        "source": "HideAndSick67/KingdomDream",
        "source_commit": DONOR,
        "kind": "private-originals-not-runtime-overlay",
        "floors": inventory["floors"],
        "absent_in_source": inventory["absent_in_source"],
        "ambiguous_in_source": inventory["ambiguous_in_source"],
        "absent_in_baseline": inventory["absent_in_baseline"],
        "parse_errors": inventory["parse_errors"],
        "gaps": gaps,
        "files": staged,
    }
    (output / "manifest.json").write_text(
        json.dumps(receipt, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("donor", type=Path, help="корень чистой копии оригинального KingdomDream")
    parser.add_argument("output", type=Path, help="новый локальный каталог вне Git")
    parser.add_argument("--baseline", type=Path, help="необязательные Resources ванильной базы")
    args = parser.parse_args()
    donor = args.donor.resolve()
    output = safe_output(args.output, donor)
    tracked = regular_files(donor)
    inventory = report(donor / "Resources", args.baseline)
    files, gaps = plan(donor / "Resources", tracked, inventory)
    save(donor, output, inventory, tracked, files, gaps)
    print(f"Локальный комплект: {output}; файлов: {len(files)}; опись: manifest.json")


if __name__ == "__main__":
    main()
