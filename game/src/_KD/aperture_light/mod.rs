//! Свет через проёмы по KDZLevelProjectedLightingSystem.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: слияния полос проёмов, масок направленных ламп и отдельного
//! освещения нижнего слоя offscreen. Виртуальные лампы ускоряют обычный
//! световой проход на том этаже, где сейчас стоит игрок.

mod projector;
mod system;

pub(super) use system::install;
