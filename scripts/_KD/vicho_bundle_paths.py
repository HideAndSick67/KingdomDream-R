"""Поиск путей к оригинальным текстурам и звукам в YAML KingdomDream.

Источники: Resources/Maps/_KD/Vicho и Resources/Prototypes/_KD, _CE
@ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
Нет пока: разбор строк локализации и ссылок из скомпилированных систем.
"""

from collections.abc import Iterator
from pathlib import PurePosixPath

from vicho_dependencies import values

_TEXTURES = {".rsi", ".png", ".jpg", ".jpeg", ".webp"}
_AUDIO = {".ogg", ".wav", ".flac", ".mp3"}


def assets(node) -> Iterator[str]:
    for value in values(node):
        relative = value.replace("\\", "/").lstrip("/")
        path = PurePosixPath(relative)
        if ".." in path.parts or ":" in relative:
            continue
        suffix = path.suffix.lower()
        if suffix in _TEXTURES:
            root = "Textures"
        elif suffix in _AUDIO:
            root = "Audio"
        else:
            continue
        if path.parts and path.parts[0] == root:
            yield path.as_posix()
        else:
            yield (PurePosixPath(root) / path).as_posix()


def collections(node) -> Iterator[str]:
    if isinstance(node, list):
        for item in node:
            yield from collections(item)
    elif isinstance(node, dict):
        name = node.get("collection")
        if isinstance(name, str) and name:
            yield name
        for value in node.values():
            yield from collections(value)
