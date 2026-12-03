"""Опись ссылок карт Vicho. Не заменяет загрузку карты движком."""
from collections import defaultdict, deque

from vicho_bundle_paths import collections
from vicho_dependencies import values


def reachable(initial, donor, baseline, build):
    catalogs = {"build": build, "donor": donor, "baseline": baseline}
    by_id = defaultdict(set)
    for catalog in catalogs.values():
        for key in catalog:
            by_id[key[1]].add(key)
    queue = deque(sorted(initial))
    visited, selected, missing, ambiguous = set(), {}, set(), {}
    while queue:
        key = queue.popleft()
        if key in visited:
            continue
        visited.add(key)
        for origin, catalog in catalogs.items():
            entries = catalog.get(key, ())
            if entries:
                break
        else:
            if key != ("tile", "Space"):
                missing.add(key)
            continue
        if len(entries) != 1:
            ambiguous[key] = [path for path, _ in entries]
            continue
        path, record = entries[0]
        selected[key] = (origin, path, record)
        queue.extend((key[0], parent) for parent in values(record.get("parent")))
        queue.extend(("soundCollection", bank) for bank in collections(record))
        if key[0] == "tile":
            queue.extend(("tile", tile) for tile in values(record.get("baseTurf")))
            queue.extend(("entity", item) for item in values(record.get("itemDrop")))
        # Подхватываем только однозначные ID из известных типов. Свободный текст,
        # локализация и неоднозначные имена остаются за пределами этого прохода.
        for field, node in record.items():
            if field in {"id", "type", "parent", "name", "description", "suffix"}:
                continue
            for token in values(node):
                if len(by_id[token]) == 1:
                    queue.extend(by_id[token])
    return selected, missing, ambiguous
