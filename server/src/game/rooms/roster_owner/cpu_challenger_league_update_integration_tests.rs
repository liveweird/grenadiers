use grenadiers_core::game::SeatId;

use super::{
    Focal, LeagueCase, ReferenceProfile, run, run_with_authentic_cost, update_series::ResourcePhase,
};

fn case(focal: Focal, seat: SeatId, reference: ReferenceProfile) -> LeagueCase {
    LeagueCase {
        label: "update-cost-integration",
        arena_seed: 11,
        simulation_seed: 101,
        focal_seed: 47,
        reference_seed: 31,
        focal,
        focal_seat: seat,
        reference,
    }
}

#[test]
fn ordinary_mode_omits_update_cost_without_changing_the_report() {
    let league_case = case(Focal::Search, SeatId::One, ReferenceProfile::Hard70);
    let ordinary = run(league_case, 4).expect("ordinary report");
    let measured = run_with_authentic_cost(league_case, 4).expect("measured report");

    assert!(ordinary.update_cost.is_none());
    assert!(measured.update_cost.is_some());
    super::authentic_cost_tests::assert_nontiming_parity(&measured, &ordinary);
}

#[test]
fn zero_work_report_has_applicable_phases_with_empty_raw_series() {
    let report = run_with_authentic_cost(
        case(Focal::Search, SeatId::One, ReferenceProfile::Hard70),
        0,
    )
    .expect("zero-work report");
    let cost = report.update_cost.expect("update cost");

    assert_eq!(cost.scope, "league-update-cost-v1");
    assert_eq!(cost.running_updates, 0);
    assert_eq!(cost.seats.len(), 2);
    assert!(cost.seats.iter().all(|row| {
        row.phases
            .iter()
            .all(|series| series.values_nanos.is_empty() && series.counts.is_empty())
    }));
    assert_eq!(cost.collection_overhead.sample_calls, 0);
}

#[test]
fn raw_series_cover_each_completed_update_for_mixed_orientations_and_cadences() {
    let cases = [
        case(Focal::Search, SeatId::One, ReferenceProfile::Hard70),
        case(Focal::Search, SeatId::Two, ReferenceProfile::Standard62),
        case(
            Focal::Hard70,
            SeatId::One,
            ReferenceProfile::AggressiveReactive,
        ),
        case(
            Focal::Hard70,
            SeatId::Two,
            ReferenceProfile::AggressiveReactive,
        ),
    ];
    for (index, league_case) in cases.into_iter().enumerate() {
        let cap = [1_u64, 3, 4, 4][index];
        let report = run_with_authentic_cost(league_case, cap).expect("bounded update report");
        let cost = report.update_cost.expect("update cost");
        assert_eq!(cost.running_updates, report.running_updates);
        assert_eq!(
            cost.collection_overhead.sample_calls,
            report.running_updates
        );
        for row in &cost.seats {
            for series in &row.phases {
                assert_eq!(series.values_nanos.len() as u64, report.running_updates);
                assert_eq!(series.counts.len(), series.values_nanos.len());
                assert_eq!(
                    series.summary.total_nanos,
                    series.values_nanos.iter().sum::<u64>()
                );
                assert_eq!(
                    series.summary.event_count,
                    series.counts.iter().sum::<u64>()
                );
            }
        }
        assert!(cost.seats.iter().any(|row| row.phases.iter().any(|series| {
            matches!(
                series.phase,
                ResourcePhase::LaboratoryProjection
                    | ResourcePhase::LaboratoryDecisionLegacy
                    | ResourcePhase::LaboratoryApply
                    | ResourcePhase::LaboratoryLease
            )
        })));
    }
}

#[test]
fn terminal_update_is_the_last_running_sample_and_excludes_terminal_worker_drain() {
    const CAP: u64 = 7_000;
    let league_case = LeagueCase {
        arena_seed: 11,
        focal_seat: SeatId::Two,
        ..case(Focal::Search, SeatId::Two, ReferenceProfile::Standard62)
    };
    let report = run_with_authentic_cost(league_case, CAP).expect("terminal update report");
    let cost = report.update_cost.as_ref().expect("update cost");

    assert!(report.terminal && !report.censored);
    assert!(report.running_updates < CAP);
    assert_eq!(cost.running_updates, report.running_updates);
    assert_eq!(
        cost.update_index_basis,
        "zero-based-running-update-before-step"
    );
    assert!(cost.seats.iter().all(|row| row.phases.iter().all(|series| {
        series.values_nanos.len() as u64 == report.running_updates
            && series.counts.len() == series.values_nanos.len()
            && series.values_nanos.last().is_some()
            && series.counts.last().is_some()
    })));

    let native_observation = report
        .authentic_observation_cost
        .as_ref()
        .expect("native observation cost");
    for row in &native_observation.seats {
        let update_row = cost
            .seats
            .iter()
            .find(|candidate| candidate.seat == row.seat)
            .expect("native update row");
        let series = update_row
            .phases
            .iter()
            .find(|series| series.phase == ResourcePhase::AuthenticObservation)
            .expect("native observation series");
        assert_eq!(row.running.calls, report.running_updates.div_ceil(3));
        assert_eq!(series.counts.last(), Some(&1));
        assert_eq!(series.counts.iter().sum::<u64>(), row.running.calls);
        assert_eq!(
            series.values_nanos.iter().sum::<u64>(),
            row.running.elapsed_nanos
        );
    }

    let worker = report.authentic_worker_cost.as_ref().expect("worker cost");
    for row in &worker.seats {
        let update_row = cost
            .seats
            .iter()
            .find(|candidate| candidate.seat == row.seat)
            .expect("worker update row");
        let dequeue = update_row
            .phases
            .iter()
            .find(|series| series.phase == ResourcePhase::AuthenticWorkerDequeue)
            .expect("worker dequeue series");
        let execution = update_row
            .phases
            .iter()
            .find(|series| series.phase == ResourcePhase::AuthenticWorkerExecution)
            .expect("worker execution series");
        assert_eq!(dequeue.counts.iter().sum::<u64>(), row.running.dequeue.jobs);
        assert_eq!(
            dequeue.values_nanos.iter().sum::<u64>(),
            row.running.dequeue.elapsed_nanos
        );
        assert_eq!(
            execution.counts.iter().sum::<u64>(),
            row.running.execution.jobs
        );
        assert_eq!(
            execution.values_nanos.iter().sum::<u64>(),
            row.running.execution.elapsed_nanos
        );
    }
}
