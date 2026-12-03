"""Локальные оригиналы Resources/Locale/{language}/_{KD,CE}.

KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
Нет пока: выборочного переноса изменений ванильных ключей из общих каталогов.
"""
from shutil import copyfile

from vicho_dependencies import pack_path


def stage_locale(output, donor, tracked=None):
    copied = []
    locale = donor / "Locale"
    if not locale.is_dir() or locale.is_symlink():
        return copied
    for language in sorted(locale.iterdir()):
        if not language.is_dir() or language.is_symlink():
            continue
        for scope in ("_KD", "_CE"):
            directory = language / scope
            if not directory.is_dir() or directory.is_symlink():
                continue
            for source in sorted(directory.rglob("*.ftl")):
                if not source.is_file() or source.is_symlink():
                    continue
                relative = source.relative_to(donor).as_posix()
                if tracked is not None and relative not in tracked:
                    continue
                destination = pack_path(output, relative)
                destination.parent.mkdir(parents=True, exist_ok=True)
                copyfile(source, destination)
                copied.append(relative)
    return copied
