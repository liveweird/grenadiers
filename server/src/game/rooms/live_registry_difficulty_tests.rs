use super::*;
use grenadiers_core::room::CpuProfile;

#[test]
fn live_registry_selects_matching_runtime_and_controller_cpu_profiles() {
    let rooms = rooms(std::time::Instant::now());
    for (difficulty, runtime, controller) in [
        (
            CpuDifficulty::Easy,
            CpuProfile::HARD_V70,
            CpuProfile::CERTIFIED_CADENCE_V68_EASY,
        ),
        (
            CpuDifficulty::Standard,
            CpuProfile::HARD_V70,
            CpuProfile::RECOVERY_V62_STANDARD,
        ),
        (
            CpuDifficulty::Hard,
            CpuProfile::HARD_V71,
            CpuProfile::HARD_V71,
        ),
    ] {
        let configuration = configuration(
            &[
                SeatControl::Human,
                SeatControl::Cpu,
                SeatControl::Cpu,
                SeatControl::Cpu,
            ],
            Some(difficulty),
        );
        assert_eq!(
            rooms
                .live_cpu_profiles_for_test(configuration.into())
                .unwrap(),
            (Some(runtime), vec![controller; 3]),
        );
    }
}

#[tokio::test]
async fn all_live_cpu_tiers_publish_gameplay21_with_weighted_room_identity() {
    for (difficulty, wire) in [
        (CpuDifficulty::Easy, "easy"),
        (CpuDifficulty::Standard, "standard"),
        (CpuDifficulty::Hard, "hard"),
    ] {
        let now = std::time::Instant::now();
        let rooms = rooms(now);
        let admission = rooms
            .create_live(
                binding(1),
                sequence(1),
                now,
                configuration(
                    &[
                        SeatControl::Human,
                        SeatControl::Cpu,
                        SeatControl::Cpu,
                        SeatControl::Cpu,
                    ],
                    Some(difficulty),
                ),
            )
            .await
            .unwrap();
        let frame = personal(&admission);
        // Gameplay version is negotiated by authentication, not repeated in admission.
        assert_eq!(frame["type"], "admitted");
        let room = &frame["room"];
        assert_eq!(room["configuration"]["cpuDifficulty"], wire);
        assert_eq!(room["settings"]["bombCapacityDropMultiplier"], 5);
        for row in &room["seats"].as_array().unwrap()[1..] {
            assert_eq!(
                row["controller"],
                serde_json::json!({"type":"cpu", "difficulty":wire})
            );
            assert_eq!(row["connection"]["type"], "serverControlled");
        }
    }
}
