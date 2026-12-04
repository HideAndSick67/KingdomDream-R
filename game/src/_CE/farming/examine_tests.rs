//! Требования к свету из CESharedFarmingSystem.Examine.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::light_warning;

#[test]
fn only_unmet_light_requirements_are_reported() {
    assert_eq!(light_warning(true, false, false), Some("ce-farming-producing-examine-need-sun"));
    assert_eq!(light_warning(false, true, true), Some("ce-farming-producing-examine-need-dark"));
    assert_eq!(light_warning(true, false, true), None);
    assert_eq!(light_warning(false, true, false), None);
    for daylight in [false, true] {
        assert_eq!(light_warning(true, true, daylight), None);
        assert_eq!(light_warning(false, false, daylight), None);
    }
}
