"""Опись первой пары Vicho (0/−1) на базе оригинальных YAML.
Источник: Resources/Prototypes/_KD/Maps/Vicho.yml и Resources/Maps/_KD/Vicho/
KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
Нет пока: переноса компонентов и проверки поведения.
"""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict, deque
import hashlib
import json
from pathlib import Path
from shutil import copyfile

import yaml


class ResourceLoader(getattr(yaml, "CSafeLoader", yaml.SafeLoader)):
    """Сохраняет данные с тегами SS14, не создавая объекты C#."""


def tagged(loader, tag, node):
    if isinstance(node, yaml.MappingNode):
        return {**loader.construct_mapping(node, deep=True), "$tag": tag}
    if isinstance(node, yaml.SequenceNode):
        return loader.construct_sequence(node, deep=True)
    return loader.construct_scalar(node)


ResourceLoader.add_multi_constructor("!", tagged)


def read(path):
    return yaml.load(path.read_text(encoding="utf-8-sig"), Loader=ResourceLoader)


def as_list(data):
    return data if isinstance(data, list) else []


def pack_path(root, value):
    path = (root / value.lstrip("/")).resolve()
    if not path.is_relative_to(root.resolve()):
        raise ValueError(f"Путь вне Resources: {value!r}")
    return path


def vicho_prototype(resources):
    maps = read(resources / "Prototypes/_KD/Maps/Vicho.yml")
    return next(p for p in maps if p.get("type") == "gameMap" and p.get("id") == "Vicho")


def pair(resources):
    selected = vicho_prototype(resources)
    levels = [
        component for station in selected["stations"].values()
        for component in station["components"]
        if component.get("type") == "CEStationZLevels"
    ]
    if len(levels) != 1 or not levels[0].get("mapsBelow"):
        raise ValueError("Vicho: ожидается одна сеть Z с нижним этажом")
    # В референсе последний mapsBelow имеет глубину −1.
    return {0: selected["mapPath"], -1: levels[0]["mapsBelow"][-1]}


def map_requirements(doc):
    refs = set()
    components = Counter()
    for source in as_list(doc.get("entities")):
        if source.get("proto"):
            refs.add(("entity", source["proto"]))
        for entity in as_list(source.get("entities")):
            components.update(
                c["type"] for c in as_list(entity.get("components"))
                if isinstance(c, dict) and "type" in c
            )
    refs.update(("tile", tile) for tile in doc.get("tilemap", {}).values())
    return refs, components


def index(resources):
    found = defaultdict(list)
    errors = []
    for path in sorted((resources / "Prototypes").rglob("*.yml")):
        try:
            entries = as_list(read(path))
        except (OSError, ValueError, yaml.YAMLError) as err:
            errors.append({"file": path.relative_to(resources).as_posix(), "error": str(err).splitlines()[0]})
            continue
        for item in entries:
            if isinstance(item, dict) and isinstance(item.get("id"), str) and "type" in item:
                file = path.relative_to(resources).as_posix()
                found[(item["type"], item["id"])].append((file, item))
    return found, errors


def values(node):
    if isinstance(node, str):
        yield node
    elif isinstance(node, list):
        for item in node:
            yield from values(item)
    elif isinstance(node, dict):
        for item in node.values():
            yield from values(item)


def closure(initial, indexed):
    queue = deque(sorted(initial))
    seen, assets = set(), set()
    selected, absent, ambiguous = {}, [], {}
    while queue:
        kind, id_ = key = queue.popleft()
        if key in seen:
            continue
        seen.add(key)
        candidates = indexed.get(key, [])
        if kind == "tile" and not candidates:
            aliases = indexed.get(("tileAlias", id_), [])
            if len(aliases) == 1 and isinstance(aliases[0][1].get("target"), str):
                file, alias = aliases[0]
                selected[("tileAlias", id_)] = file
                queue.append(("tile", alias["target"]))
                continue
            candidates = aliases
        if len(candidates) != 1:
            if candidates:
                ambiguous[f"{kind}:{id_}"] = [file for file, _ in candidates]
            else:
                absent.append(f"{kind}:{id_}")
            continue
        file, prototype = candidates[0]
        selected[key] = file
        queue.extend((kind, parent) for parent in values(prototype.get("parent")))
        if kind == "tile":
            queue.extend(("tile", item) for item in values(prototype.get("baseTurf")))
            queue.extend(("entity", item) for item in values(prototype.get("itemDrop")))
        assets.update(path.lstrip("/") for path in values(prototype)
                      if path.startswith(("/Textures/", "/Audio/")))
    return selected, sorted(absent), ambiguous, sorted(assets)


def report(source, baseline):
    src_index, src_errors = index(source)
    base_index, base_errors = index(baseline) if baseline else ({}, [])
    floors = {}
    stations = vicho_prototype(source)["stations"]
    required = {("entity", s["stationProto"]) for s in stations.values() if s.get("stationProto")}
    for z, path in pair(source).items():
        data = read(pack_path(source, path))
        refs, components = map_requirements(data)
        required.update(refs)
        floors[str(z)] = {
            "map": path,
            "declared_entities": data.get("meta", {}).get("entityCount"),
            "entity_ids": sorted(id_ for kind, id_ in refs if kind == "entity"),
            "tile_ids": sorted(id_ for kind, id_ in refs if kind == "tile"),
            "component_overrides": dict(sorted(components.items())),
        }
    selected, absent, ambiguous, assets = closure(required, src_index)
    return {
        "floors": floors,
        "parse_errors": {"source": src_errors, "baseline": base_errors},
        "prototype_files": sorted(set(selected.values())),
        "prototypes": {f"{kind}:{id_}": file for (kind, id_), file in sorted(selected.items())},
        "absent_in_source": absent,
        "ambiguous_in_source": ambiguous,
        "absent_in_baseline": sorted(f"{kind}:{id_}" for kind, id_ in required if (kind, id_) not in base_index)
        if baseline else None,
        "explicit_assets": assets,
        "asset_paths_missing_in_source": [p for p in assets if not pack_path(source, p).exists()],
        "yaml_errors_in_source": src_errors,
        "yaml_errors_in_baseline": base_errors,
        "not_checked": ["component behavior", "sound collections", "relative RSI paths", "Fluent keys"],
    }



def stage_tiles(source, output, inventory):
    """Собирает только тайлы пары в новый локальный каталог Resources."""
    wanted = {}
    for ref, relative in inventory["prototypes"].items():
        kind, id_ = ref.split(":", 1)
        if kind in ("tile", "tileAlias"):
            wanted.setdefault(relative, set()).add((kind, id_))
    missing = [ref for ref in inventory["absent_in_source"] if ref.startswith("tile:") and ref != "tile:Space"]
    ambiguous = [ref for ref in inventory["ambiguous_in_source"] if ref.startswith(("tile:", "tileAlias:"))]
    if missing or ambiguous:
        raise ValueError(f"Неоднозначные или недостающие тайлы: {missing + ambiguous}")
    if output.resolve().is_relative_to(source.resolve()):
        raise ValueError("Оверлей нельзя записывать в исходные Resources")
    chunks, assets = {}, set()
    for relative, required in wanted.items():
        path = pack_path(source, relative)
        text = path.read_text(encoding="utf-8-sig")
        document = yaml.compose(text, Loader=ResourceLoader)
        entries = as_list(yaml.load(text, Loader=ResourceLoader))
        if not isinstance(document, yaml.SequenceNode) or len(document.value) != len(entries):
            raise ValueError(f"Неожиданный формат списка тайлов: {relative}")
        selected = []
        for start, entry in zip(document.value, entries, strict=True):
            if not isinstance(entry, dict) or (entry.get("type"), entry.get("id")) not in required:
                continue
            if start.start_mark.column != 2:
                raise ValueError(f"Нужен верхнеуровневый список без отступа: {relative}")
            selected.append("- " + text[start.start_mark.index:start.end_mark.index].rstrip())
            assets.update(value.lstrip("/") for value in values(entry)
                          if value.startswith(("/Textures/", "/Audio/")))
        if len(selected) != len(required):
            raise ValueError(f"Изменился набор тайлов в {relative}")
        chunks[relative] = "\n\n".join(selected) + "\n"
    sources = {relative: pack_path(source, relative) for relative in sorted(assets)}
    absent_assets = [relative for relative, path in sources.items() if not path.is_file()]
    if absent_assets:
        raise ValueError(f"Текстуры/звуки отсутствуют: {absent_assets}")
    output.mkdir(parents=True, exist_ok=False)
    hashes = {}
    for relative, text in chunks.items():
        destination = pack_path(output, relative)
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_text(text, encoding="utf-8")
        hashes[relative] = hashlib.sha256(pack_path(source, relative).read_bytes()).hexdigest()
    for relative, path in sources.items():
        destination = pack_path(output, relative)
        destination.parent.mkdir(parents=True, exist_ok=True)
        copyfile(path, destination)
        hashes[relative] = hashlib.sha256(path.read_bytes()).hexdigest()
    return {"definitions": len(chunks), "assets": len(sources), "source_sha256": hashes}

def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("source", type=Path, help="папка Resources исходного KingdomDream")
    parser.add_argument("--baseline", type=Path, help="Resources ванильной базы Astrocore")
    parser.add_argument("--tile-overlay", type=Path, help="новый локальный каталог для поднабора тайлов")
    args = parser.parse_args()
    result = report(args.source, args.baseline)
    if args.tile_overlay:
        result["staged_tiles"] = stage_tiles(args.source, args.tile_overlay, result)
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
