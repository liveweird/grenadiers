use serde_json::Value;
use std::io::{Cursor, Write};

use super::{Bridge, BridgeOutput, PREFIX, read_request};

fn response(bridge: &mut Bridge, request: &str) -> Value {
    let BridgeOutput::Response(line) = bridge.handle_line(request).unwrap() else {
        panic!("expected response");
    };
    assert!(line.starts_with(PREFIX));
    serde_json::from_str(&line[PREFIX.len()..]).unwrap()
}

fn reset(id: u64, cap: u64) -> String {
    format!(
        r#"{{"id":{id},"op":"reset","arenaSeed":11,"simulationSeed":101,"opponentSeed":31,"updateCap":{cap}}}"#
    )
}

#[test]
fn reset_step_and_close_emit_exact_bounded_protocol_frames() {
    let mut bridge = Bridge::default();
    let initial = response(&mut bridge, &reset(1, 12));
    assert_eq!(
        (initial["id"].as_u64(), initial["op"].as_str()),
        (Some(1), Some("reset"))
    );
    assert_eq!(initial["featureVersion"], 1);
    assert_eq!(initial["features"].as_array().unwrap().len(), 1_576);
    assert_eq!(
        (initial["reward"].as_f64(), initial["terminated"].as_bool()),
        (Some(0.0), Some(false))
    );
    assert_eq!(
        (
            initial["info"]["physicalTick"].as_u64(),
            initial["info"]["runningUpdates"].as_u64()
        ),
        (Some(180), Some(0))
    );

    let step = response(&mut bridge, r#"{"id":2,"op":"step","action":2}"#);
    assert_eq!(
        (step["op"].as_str(), step["info"]["runningUpdates"].as_u64()),
        (Some("step"), Some(3))
    );
    assert!(step["features"].as_array().unwrap().iter().all(|value| {
        value
            .as_f64()
            .is_some_and(|value| value.is_finite() && (-1.0..=1.0).contains(&value))
    }));

    assert_eq!(
        bridge.handle_line(r#"{"op":"close"}"#).unwrap(),
        BridgeOutput::Close
    );
    let finish = bridge.last_finish_for_test().unwrap();
    assert!(finish.shadow_exact && finish.replay_exact);
    assert_eq!(finish.outstanding_queue, 0);
}

#[test]
fn invalid_requests_do_not_advance_and_active_reset_is_cleanly_replaced() {
    let mut bridge = Bridge::default();
    response(&mut bridge, &reset(1, 12));
    let before = bridge.snapshot_for_test().unwrap();
    let invalid = response(&mut bridge, r#"{"id":2,"op":"step","action":10}"#);
    assert_eq!(
        (invalid["op"].as_str(), invalid["error"].as_str()),
        (Some("error"), Some("invalidAction"))
    );
    assert_eq!(bridge.snapshot_for_test().unwrap(), before);

    let replacement = response(&mut bridge, &reset(3, 1));
    assert_eq!(replacement["info"]["runningUpdates"], 0);
    let finish = bridge.last_finish_for_test().unwrap();
    assert!(finish.shadow_exact && finish.replay_exact);
    assert_eq!(finish.outstanding_queue, 0);
}

#[test]
fn stale_ids_and_unknown_operations_are_errors_without_physics_progress() {
    let mut bridge = Bridge::default();
    response(&mut bridge, &reset(1, 12));
    let stale = response(&mut bridge, r#"{"id":1,"op":"step","action":2}"#);
    assert_eq!(stale["error"], "staleId");
    assert_eq!(bridge.snapshot_for_test().unwrap().running_updates, 0);
    let unknown = response(&mut bridge, r#"{"id":2,"op":"launch"}"#);
    assert_eq!(unknown["error"], "invalidOperation");
    assert_eq!(bridge.snapshot_for_test().unwrap().running_updates, 0);
}

#[test]
fn invalid_reset_shapes_preserve_the_active_episode_without_advancing() {
    let mut bridge = Bridge::default();
    response(&mut bridge, &reset(1, 12));
    let before = bridge.snapshot_for_test().unwrap();

    for (request, expected) in [
        (reset(2, 0), "invalidReset"),
        (
            r#"{"id":3,"op":"reset","arenaSeed":256,"simulationSeed":101,"opponentSeed":31,"updateCap":12}"#.to_owned(),
            "invalidReset",
        ),
        (
            r#"{"id":4,"op":"reset","arenaSeed":11,"simulationSeed":true,"opponentSeed":31,"updateCap":12}"#.to_owned(),
            "invalidReset",
        ),
    ] {
        assert_eq!(response(&mut bridge, &request)["error"], expected);
        assert_eq!(bridge.snapshot_for_test().unwrap(), before);
    }

    assert_eq!(
        bridge.handle_line(r#"{"id":"5","op":"reset"}"#),
        Err("invalidRequest".to_owned())
    );
    assert_eq!(
        bridge.handle_line(r#"{"id":5,"op":7}"#),
        Err("invalidRequest".to_owned())
    );
    assert_eq!(bridge.snapshot_for_test().unwrap(), before);
    assert!(bridge.handle_line(r#"{"op":"close"}"#).is_ok());
}

#[test]
fn newline_free_oversized_input_is_rejected_after_a_bounded_read() {
    let mut input = Cursor::new(vec![b'x'; 5_010]);
    assert_eq!(read_request(&mut input), Err("requestTooLarge".to_owned()));
    assert!(input.position() <= 4_098);
}

#[test]
#[ignore = "persistent JSONL engine; run by the local learning transport"]
fn cpu_lab_v1_interactive() {
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let mut stdout = std::io::stdout().lock();
    let mut bridge = Bridge::default();
    while let Some(line) = read_request(&mut input).expect("bounded CPU lab request") {
        match bridge.handle_line(&line).expect("valid CPU lab request") {
            BridgeOutput::Response(response) => {
                writeln!(stdout, "{response}").expect("write CPU lab response");
                stdout.flush().expect("flush CPU lab response");
            }
            BridgeOutput::Close => return,
        }
    }
    bridge
        .handle_line(r#"{"op":"close"}"#)
        .expect("clean CPU lab EOF");
}
