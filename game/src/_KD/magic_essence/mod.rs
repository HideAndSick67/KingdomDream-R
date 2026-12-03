//! Хранилище и чтение магических эссенций из Content.Shared/_KD/MagicEssence,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: расщепителя, притягивания и переноса раствора сборщиком.

mod components;
mod scan;

pub(super) use scan::install;
