//! Mounts the checked-in Vicho resources from KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Not included: other KingdomDream maps or a replacement for the SS14 base resources.

use std::path::Path;

use astrocore_resources::Resources;

const BUNDLED_VICHO: &str = "content/_KD/Vicho/Resources";

pub(crate) fn mount(resources: &mut Resources) {
    if Path::new(BUNDLED_VICHO).is_dir() {
        resources.mount(BUNDLED_VICHO);
    }
}
