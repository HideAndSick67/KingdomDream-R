"""Локальная копия оригинального люка Vicho с его спрайтами и звуками.

Источник: Resources/Prototypes/Entities/Structures/Doors/Floor/floorhatch.yml
KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
Нет пока: механики KDFloorDoor; ничего не генерирует и не публикует.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

from vicho_dependencies import pack_path


def stage(source: Path, output: Path, hashes: dict[str, str]) -> None:
    if output.resolve().is_relative_to(source.resolve()):
        raise ValueError("Копия не может находиться внутри исходных Resources")
    if output.exists():
        raise FileExistsError(output)
    files = {}
    for relative, expected in hashes.items():
        data = pack_path(source, relative).read_bytes()
        if hashlib.sha256(data).hexdigest() != expected:
            raise ValueError(f"Не совпала контрольная сумма оригинала: {relative}")
        files[relative] = data
    output.mkdir(parents=True, exist_ok=False)
    for relative, data in files.items():
        path = pack_path(output, relative)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("source", type=Path, help="папка Resources оригинального КД")
    parser.add_argument("output", type=Path, help="новая локальная папка Resources")
    args = parser.parse_args()
    hashes = json.loads(Path(__file__).with_name("vicho-hatch-sha256.json").read_text())
    stage(args.source, args.output, hashes)
    print(f"Скопировано без изменений: {len(hashes)} файлов")


if __name__ == "__main__":
    main()
