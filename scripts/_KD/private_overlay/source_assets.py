"""Точные локальные пути ресурсов Vicho, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

Алиасы сохраняют исходные байты при смене папки. Нет пока: общего разбора
ресурсных полей и значений по умолчанию всех систем KingdomDream.
"""
from vicho_dependencies import pack_path

_MOVED = {
    "Audio/_CP14/Ambience/normalizer_working.ogg":
        "Audio/_CE/Ambience/normalizer_working.ogg",
    "Textures/_CE/Structures/Storage/Crates/chest.rsi":
        "Textures/_CE/Structures/Furniture/Storage/Chests/chest.rsi",
}

# CP14MagicEssenceComponent.cs, CELockComponent.cs, CELockpickComponent.cs.
_DEFAULTS = {
    "CP14MagicEssence": {"consumeSound": "Audio/_CP14/Effects/essence_consume.ogg"},
    "CELock": {"embedSound": "Audio/_CE/Effects/lockpick_use.ogg"},
    "CELockpick": {
        "successSound": "Audio/_CE/Effects/lockpick_use.ogg",
        "failSound": "Audio/_CE/Effects/lockpick_fail.ogg",
    },
}

def original_path(donor, relative):
    direct = pack_path(donor, relative)
    if direct.exists() or relative not in _MOVED:
        return direct, relative
    original = _MOVED[relative]
    source = pack_path(donor, original)
    return (source, original) if source.exists() else (direct, relative)


def required_defaults(record):
    for component in record.get("components", ()):
        if not isinstance(component, dict):
            continue
        for field, path in _DEFAULTS.get(component.get("type"), {}).items():
            if field not in component:
                yield path
