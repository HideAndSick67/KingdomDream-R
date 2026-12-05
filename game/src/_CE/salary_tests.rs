//! Таймер из CESalarySystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use super::*;

#[test]
fn salary_catches_up_whole_periods_and_keeps_cadence() {
    let mut counter = CESalaryCounter { salary: 50, frequency: Duration::from_secs(60), ..Default::default() };
    counter.update(Duration::from_secs(20));
    counter.update(Duration::from_secs(79));
    assert_eq!(counter.unpaid_salary, 0);
    counter.update(Duration::from_secs(204));
    assert_eq!(counter.unpaid_salary, 150);
    assert_eq!(counter.next_salary_time, Duration::from_secs(260));
    counter.update(Duration::from_secs(204));
    assert_eq!(counter.unpaid_salary, 150);
}
