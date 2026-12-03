//! Урон CEZLevelDamageSystem.cs и модификаторы из Content.Shared/_CE/ZLevels/Damage,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентской вспышки и пыли CEDustEffect.

mod modifiers;
mod nearby;
mod system;

pub use modifiers::{FallingDamage, FallingOnTargets, FellOn, TargetsUnderFaller};
pub(crate) use system::install;
