"""Чтение закреплённых оригиналов Vicho из Git без перезаписи исходника."""

from pathlib import Path
import subprocess

DONOR = "bb84097c31a1bab3c6d1712fb9aab865ca1e56c4"


def git(root: Path, *args: str, check: bool = True) -> subprocess.CompletedProcess:
    return subprocess.run(["git", "-C", str(root), *args], capture_output=True, check=check)


def regular_files(root: Path) -> dict[str, str]:
    root = root.resolve()
    head = git(root, "rev-parse", "HEAD").stdout.decode().strip()
    if head != DONOR:
        raise ValueError(f"Закреплённый оригинал Vicho: {DONOR}, получен {head}")
    status = git(root, "status", "--porcelain=v1", "--untracked-files=all", "--", "Resources")
    if status.stdout:
        raise ValueError("Resources рабочего оригинала должны совпадать с закреплённой ревизией")
    tracked = {}
    tree = git(root, "ls-tree", "-r", "-z", DONOR, "--", "Resources/").stdout
    for record in tree.split(b"\0"):
        if not record:
            continue
        header, raw_path = record.split(b"\t", 1)
        mode, kind, oid = header.decode("ascii").split()
        if kind == "blob" and mode in {"100644", "100755"}:
            path = raw_path.decode("utf-8").removeprefix("Resources/")
            tracked[path] = oid

    resources = root / "Resources"
    for directory in ("Prototypes", "Maps/_KD/Vicho"):
        for path in (resources / directory).rglob("*.yml"):
            relative = path.relative_to(resources).as_posix()
            if relative not in tracked:
                raise ValueError(f"YAML не является обычным файлом оригинала: {relative}")
    return tracked


def safe_output(output: Path, donor: Path) -> Path:
    output = output.resolve()
    if output.is_relative_to(donor.resolve()) or output.exists():
        raise ValueError("Выбери новый локальный каталог вне дерева оригинала")
    parent = next(item for item in output.parents if item.exists())
    if git(parent, "rev-parse", "--is-inside-work-tree", check=False).returncode == 0:
        raise ValueError("Пакет с приватными оригиналами должен лежать вне рабочей копии Git")
    if git(parent, "rev-parse", "--is-bare-repository", check=False).stdout.strip() == b"true":
        raise ValueError("Пакет с приватными оригиналами нельзя складывать в Git-репозиторий")
    return output
