//! Дополнительные флаги слотов _CE в KingdomDream.
//! Источник: Content.Shared/Inventory/SlotFlags.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: шаблонов и отрисовки инвентаря КД; здесь только разбор исходных значений.

const NAMES: [(&str, u32); 9] = [
    ("RING", 1 << 16),
    ("PANTS", 1 << 17),
    ("SHIRT", 1 << 18),
    ("CLOAK", 1 << 19),
    ("UNDERCLOTHING", 1 << 20),
    ("BACK2", 1 << 21),
    ("WRISTRIGHT", 1 << 22),
    ("WRISTLEFT", 1 << 23),
    ("CRAUSE", 1 << 24),
];

pub(crate) fn named(name: &str) -> Option<u32> {
    NAMES
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(name))
        .map(|(_, bits)| *bits)
}

#[cfg(test)]
#[path = "inventory_flags_tests.rs"]
mod tests;
