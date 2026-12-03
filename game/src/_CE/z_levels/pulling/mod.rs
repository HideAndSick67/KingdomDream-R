//! Перетаскивание между этажами: CEZLevelPullingSystem и
//! CEZLevelPullingTransitionComponent из KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентского предсказания и отдельного переноса пристёгнутых.

mod state;
mod system;

pub(super) use system::install;
