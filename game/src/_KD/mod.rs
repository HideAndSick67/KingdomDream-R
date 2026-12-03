//! Изолированные модули переноса KingdomDream. Карта и происхождение описаны в levels.
//! Нет пока: подключение остальных механик КД.
pub(crate) mod levels;
mod floor_hatch;

pub(crate) use floor_hatch::install;
