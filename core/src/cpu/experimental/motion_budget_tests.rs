use crate::cpu::WorkBudget;
use crate::cpu::forecast::TickWindow;
use crate::game::Tick;

#[test]
fn dense_interval_scan_charges_each_visited_window_before_claiming_clear() {
    let windows = (0..32)
        .map(|index| TickWindow {
            start: Tick(index * 2),
            end: Tick(index * 2 + 1),
        })
        .collect::<Vec<_>>();
    let mut work = WorkBudget::new(31);
    assert_eq!(
        super::hazard::windows_contain_charged(&windows, Tick(100), &mut work),
        Err(super::motion::MotionError::WorkExhausted)
    );
    assert_eq!(work.spent(), 31);
}
