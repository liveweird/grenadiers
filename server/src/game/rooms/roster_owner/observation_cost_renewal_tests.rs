use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

use grenadiers_core::{game::SeatId, room::CpuProfile};
use tokio::time::Instant as TokioInstant;

use super::continuation_owner_support::{CPUS, driver_with_profiles};

thread_local! {
    static OBSERVATION_CLOCK: RefCell<(Option<Instant>, u64)> =
        const { RefCell::new((None, 0)) };
}

fn deterministic_observation_clock() -> Instant {
    OBSERVATION_CLOCK.with(|state| {
        let mut state = state.borrow_mut();
        let origin = *state.0.get_or_insert_with(Instant::now);
        let current = state.1;
        state.1 += 1;
        origin + Duration::from_nanos(current * 10)
    })
}

#[test]
fn eligible_continuation_renewals_are_measured_and_exclude_trace_updates() {
    let profiles = [CpuProfile::RECOVERY_V62_STANDARD, CpuProfile::HARD_V70];
    let (mut owner, planner) = driver_with_profiles(false, profiles);
    let enabled = owner.enable_authentic_cost_for_experiment();
    assert!(enabled.is_ok());
    owner.set_authentic_observation_clock_for_test(deterministic_observation_clock);
    OBSERVATION_CLOCK.with(|state| *state.borrow_mut() = (None, 0));

    let mut failed_work = 0;
    for _ in 0..500 {
        let pump = planner.pump_for_test(usize::MAX);
        failed_work += pump.failed;
        owner.tick(TokioInstant::now()).unwrap();
    }

    let traces = owner
        .cpus
        .iter()
        .map(|cpu| cpu.continuation_trace_for_test())
        .collect::<Vec<_>>();
    let snapshot = owner
        .take_authentic_cost_for_experiment()
        .expect("enabled observation-cost snapshot");
    assert_eq!(failed_work, 0);

    for (index, seat) in CPUS.into_iter().enumerate() {
        let trace = traces[index];
        let observation = snapshot.observation[seat.index()];
        assert_eq!(trace.maximum_renewal_work, 1_498);
        assert_eq!(trace.renewal_commits, 108);
        assert_eq!(observation.calls, 166);
        assert_eq!(observation.diagnostic_exclusions, 316);
        assert_eq!(observation.diagnostic_excluded_nanos, 3_160);
        assert_eq!(observation.gross_nanos, 7_980);
        assert_eq!(observation.elapsed_nanos, 4_820);
        assert_eq!(observation.native_admission_exclusions, 0);
        assert_eq!(observation.native_admission_excluded_nanos, 0);
        assert_eq!(
            observation.gross_nanos,
            observation
                .elapsed_nanos
                .saturating_add(observation.diagnostic_excluded_nanos)
                .saturating_add(observation.native_admission_excluded_nanos)
        );
    }
    OBSERVATION_CLOCK.with(|state| assert!(state.borrow().1 > 0));
    assert_eq!(snapshot.active, [false, false, true, true]);
    assert_eq!(CPUS, [SeatId::Three, SeatId::Four]);
}
