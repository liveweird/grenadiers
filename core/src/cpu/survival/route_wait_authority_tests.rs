use super::*;

#[test]
fn compatible_revalidation_preserves_the_admitted_stop_interval() {
    let (basis, route) = multi_leg_route();
    let lane = route.lane(Tick(1)).unwrap().clone();
    let first_movement = first_movement(&route);
    let mut committed =
        CommittedRoute::admit(route, basis.clone(), &basis, Tick(0), first_movement).unwrap();
    let stop_update = lane.stop_update(0).unwrap();
    let RouteStatus::Submit(stop) = committed.poll_command(Tick(stop_update.0 - 1), None) else {
        panic!("expected Stop")
    };
    assert!(committed.commit_command(stop));
    #[cfg(feature = "cpu-experiments")]
    let admitted_authority = committed.finite_stop_authority().unwrap();
    let (position, heading) = lane.pose_at(stop_update).unwrap();
    assert_eq!(
        committed.observe(&later(&basis, stop_update.0, position, heading)),
        RouteStatus::Wait
    );
    #[cfg(feature = "cpu-experiments")]
    {
        let authority = committed.finite_stop_authority().unwrap();
        assert_eq!(authority.first_update, admitted_authority.first_update);
        assert_eq!(authority.last_update, admitted_authority.last_update);
        assert_ne!(authority.validated_at, admitted_authority.validated_at);
        assert_eq!(authority.first_update, stop_update);
        assert_eq!(
            authority.last_update,
            Tick(lane.ready_update(0).unwrap().0 - 1)
        );
        assert_eq!(authority.validated_at, stop_update);
    }
    let RouteStatus::Submit(next) =
        committed.poll_command(Tick(lane.ready_update(0).unwrap().0 - 1), Some(stop_update))
    else {
        panic!("expected second leg")
    };
    assert_ne!(next.movement(), MovementIntent::Stop);
    assert!(committed.commit_command(next));
}
