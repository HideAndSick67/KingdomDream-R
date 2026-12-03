"""Выбор оригинальных YAML-записей без пересериализации тегов Robust."""
from pathlib import Path
import re

import yaml

from vicho_dependencies import ResourceLoader, pack_path


def records(root: Path, relative: str):
    """Последовательность (ключ прототипа, неизменённый текст записи)."""
    path = pack_path(root, relative)
    text = path.read_text(encoding="utf-8-sig")
    tree = yaml.compose(text, Loader=ResourceLoader)
    data = yaml.load(text, Loader=ResourceLoader)
    if not isinstance(tree, yaml.SequenceNode) or not isinstance(data, list):
        raise ValueError(f"Ожидался список прототипов: {relative}")
    if tree.flow_style or tree.start_mark.column != 0:
        raise ValueError(f"Ожидался блочный список прототипов: {relative}")
    for node, item in zip(tree.value, data, strict=True):
        start = item_start(text, node.start_mark.index, relative)
        key = None
        if isinstance(item, dict) and isinstance(item.get("type"), str) and isinstance(item.get("id"), str):
            key = (item["type"], item["id"])
        yield key, text[start:node.end_mark.index].rstrip()


def item_start(text: str, index: int, relative: str) -> int:
    """Начало записи включая исходный дефис и пробелы, включая дефис на отдельной строке."""
    start = text.rfind("\n", 0, index) + 1
    prefix = text[start:index]
    if re.fullmatch(r"-[ \t]+", prefix):
        return start
    if not prefix.strip():
        while start > 0:
            previous = text.rfind("\n", 0, start - 1) + 1
            line = text[previous:start - 1]
            if re.fullmatch(r"-[ \t]*(?:#.*)?", line):
                return previous
            if line.strip() and not line.lstrip().startswith("#"):
                break
            start = previous
    raise ValueError(f"Ожидалась запись верхнего уровня: {relative}")


def write(path: Path, source, title: str):
    path.parent.mkdir(parents=True, exist_ok=True)
    fragments = list(source)
    path.write_text(f"# {title}\n\n" + ("\n\n".join(fragments) if fragments else "[]") + "\n",
                    encoding="utf-8")
