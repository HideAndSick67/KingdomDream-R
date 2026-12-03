//! Падение в пропасть по TryMoveDownOrChasm и Content.Shared/Chasm,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: анимации уменьшения спрайта и реализации спасения крюком.

mod components;
mod system;

pub use system::ChasmAttempt;
pub(super) use system::{begin_below_network, in_progress, install};
