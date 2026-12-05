use super::{
    control_report::LaboratoryCostRouting,
    update_collector::{CollectionError, UpdateCostCollector},
    update_collector_finish::FinalAuthorities,
    update_collector_tests::{laboratory_inputs, search_case, search_snapshots},
};
use crate::game::rooms::cpu::PumpReport;

#[test]
fn final_reconciliation_uses_finalized_legacy_side_metrics_as_authority() {
    let league_case = search_case();
    let (authentic, worker) = search_snapshots();
    let costs = LaboratoryCostRouting::new(true, league_case, true, false);
    let mut collector =
        UpdateCostCollector::new(league_case, 1, laboratory_inputs(&costs, authentic, worker))
            .unwrap();
    let mut sampled = laboratory_inputs(&costs, authentic, worker);
    sampled.laboratory_decisions[league_case.focal_seat.index()] = (4, 1);
    collector.sample(sampled);
    let mut final_legacy = [(0, 0); 4];
    final_legacy[league_case.focal_seat.index()] = (5, 1);

    assert_eq!(
        collector.finish_reconciled(
            1,
            FinalAuthorities {
                running_authentic: Some(authentic),
                setup_worker: Some(worker),
                running_worker: Some(worker),
                terminal_worker: Some(worker),
                queue: &PumpReport::default(),
                final_legacy,
            },
        ),
        Err(CollectionError::Reconciliation)
    );
}
