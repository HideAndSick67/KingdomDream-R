"""Собрать локальный кандидат оверлея Vicho из уже полученных оригиналов.

Источник: KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
Пишет в каталог вне Git. Манифест не подтверждает пригодность для запуска.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
import hashlib
import json
from pathlib import Path
from shutil import copyfile

from private_overlay.locale import stage_locale
from private_overlay.records import records, write
from private_overlay.reach import reachable
from vicho_bundle_paths import assets
from vicho_bundle_source import DONOR, regular_files, safe_output
from private_overlay.source_assets import original_path, required_defaults
from vicho_dependencies import index, map_requirements, pack_path, read, vicho_prototype


STATION_PATH = "Prototypes/_KD/Maps/Vicho.yml"


def roots(donor):
    game_map = vicho_prototype(donor)
    initial = {("gameMap", "Vicho")}
    paths = [game_map["mapPath"]]
    for station in game_map["stations"].values():
        if station.get("stationProto"):
            initial.add(("entity", station["stationProto"]))
        for item in station.get("components", ()):
            if item.get("type") == "CEStationZLevels":
                paths.extend(item.get("mapsBelow", ()))
                paths.extend(item.get("mapsAbove", ()))
    map_assets = set()
    for path in paths:
        doc = read(pack_path(donor, path))
        refs, _ = map_requirements(doc)
        initial.update(refs)
        map_assets.update(assets(doc))
    return paths, initial, map_assets


def stage_yaml(output, donor, baseline, build_index, baseline_index, selected):
    fragments = defaultdict(dict)
    for key, (origin, path, _) in selected.items():
        if origin == "donor":
            fragments[path][key] = None
    for filename, entries in fragments.items():
        for key, text in records(donor, filename):
            if key in entries:
                entries[key] = text

    replacements = defaultdict(dict)
    additions = defaultdict(dict)
    skipped = []
    build_paths = {path for entries in build_index.values() for path, _ in entries}
    for original, entries in fragments.items():
        for key, fragment in entries.items():
            paths = baseline_index.get(key, ())
            if fragment is None or len(paths) > 1:
                skipped.append(key)
            elif paths:
                dest = paths[0][0]
                if dest in build_paths:
                    skipped.append(key)
                else:
                    replacements[dest][key] = fragment
            else:
                source_id = hashlib.sha256(original.encode()).hexdigest()[:16]
                additions[source_id][key] = fragment

    for path, changes in sorted(replacements.items()):
        source = (changes.get(key, text) for key, text in records(baseline, path))
        write(pack_path(output, path), source, f"SS14 baseline + KingdomDream: {path}")
    for alias, items in sorted(additions.items()):
        write(output / "Prototypes/_KD/Imported/Local" / f"{alias}.yml",
              items.values(), "Оригинальные записи KingdomDream")
    return sorted(skipped)


def stage_assets(output, donor, baseline, build, refs):
    missing = []
    aliases = {}
    for relative in sorted(refs):
        src, original = original_path(donor, relative)
        dest = pack_path(output, relative)
        if original != relative:
            aliases[relative] = original
        if src.is_dir():
            if not (src / "meta.json").is_file():
                missing.append(relative)
                continue
            dest.mkdir(parents=True, exist_ok=True)
            for path in sorted(src.iterdir()):
                if path.is_file() and not path.name.endswith((".part", ".b64")):
                    copyfile(path, dest / path.name)
        elif src.is_file():
            dest.parent.mkdir(parents=True, exist_ok=True)
            copyfile(src, dest)
        elif not any(pack_path(root, relative).exists() for root in (baseline, build)):
            missing.append(relative)
    return missing, aliases


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("donor", type=Path, help="локальные Resources точной подборки оригинала")
    p.add_argument("baseline", type=Path, help="Resources пригодной ванильной базы")
    p.add_argument("build", type=Path, help="Resources текущего KingdomDream-R")
    p.add_argument("output", type=Path, help="новый каталог вне Git")
    p.add_argument(
        "--from-checkout", action="store_true",
        help="первый аргумент — корень чистой копии KingdomDream закреплённой ревизии",
    )
    args = p.parse_args()
    tracked = None
    if args.from_checkout:
        tracked = regular_files(args.donor)
        args.donor = args.donor / "Resources"
    target = safe_output(args.output, args.donor)
    donor, donor_errors = index(args.donor)
    baseline, baseline_errors = index(args.baseline)
    build, build_errors = index(args.build)
    paths, initial, requested_assets = roots(args.donor)
    selected, missing, ambiguity = reachable(initial, donor, baseline, build)
    target.mkdir(parents=True, exist_ok=False, mode=0o700)
    output = target / "Resources"
    for path in paths:
        dest = pack_path(output, path)
        dest.parent.mkdir(parents=True, exist_ok=True)
        copyfile(pack_path(args.donor, path), dest)
    skipped = stage_yaml(output, args.donor, args.baseline, build, baseline, selected)
    for origin, _, data in selected.values():
        if origin == "donor":
            requested_assets.update(assets(data))
            requested_assets.update(required_defaults(data))
    missing_assets, aliases = stage_assets(output, args.donor, args.baseline, args.build, requested_assets)
    manifest = {
        "donor_commit": DONOR if args.from_checkout else None,
        "resource_aliases": aliases,
        "runtime_verified": False,
        "maps": paths,
        "locale_files": stage_locale(output, args.donor, tracked),
        "selected": {f"{kind}:{name}": {"origin": src, "file": path}
                     for (kind, name), (src, path, _) in sorted(selected.items())},
        "unresolved": sorted(missing),
        "ambiguity": {f"{kind}:{name}": files for (kind, name), files in sorted(ambiguity.items())},
        "unmerged": skipped,
        "missing_assets": missing_assets,
        "parse_errors": {"donor": donor_errors, "baseline": baseline_errors, "build": build_errors},
    }
    (target / "overlay-manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
                                                   encoding="utf-8")
    print(f"Оверлей: {target} | прототипы: {len(selected)}, пропуски: {len(missing)}, ресурсы: {len(missing_assets)}")


if __name__ == "__main__":
    main()
