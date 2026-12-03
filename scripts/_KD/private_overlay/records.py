"""Выбор оригинальных YAML-записей без пересериализации тегов Robust."""
from pathlib import Path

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
    for node, item in zip(tree.value, data, strict=True):
        if node.start_mark.column != 2:
            raise ValueError(f"Ожидалась запись верхнего уровня: {relative}")
        key = None
        if isinstance(item, dict) and isinstance(item.get("type"), str) and isinstance(item.get("id"), str):
            key = (item["type"], item["id"])
        yield key, "- " + text[node.start_mark.index:node.end_mark.index].rstrip()


def write(path: Path, source, title: str):
    path.parent.mkdir(parents=True, exist_ok=True)
    fragments = list(source)
    path.write_text(f"# {title}\n\n" + ("\n\n".join(fragments) if fragments else "[]") + "\n",
                    encoding="utf-8")
