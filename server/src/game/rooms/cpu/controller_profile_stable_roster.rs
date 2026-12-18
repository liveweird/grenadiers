use super::CpuController;

impl CpuController {
    pub(super) const fn supports_stable_dead_roster(&self) -> bool {
        matches!(
            self.profile,
            grenadiers_core::room::CpuProfile::TELEPORTER_V48_STANDARD
                | grenadiers_core::room::CpuProfile::TELEPORTER_V48_EASY
                | grenadiers_core::room::CpuProfile::TELEPORTER_V50_STANDARD
                | grenadiers_core::room::CpuProfile::TELEPORTER_V50_EASY
                | grenadiers_core::room::CpuProfile::PIT_AVOIDANCE_V52_STANDARD
                | grenadiers_core::room::CpuProfile::PIT_AVOIDANCE_V52_EASY
                | grenadiers_core::room::CpuProfile::RECOVERY_V54_STANDARD
                | grenadiers_core::room::CpuProfile::RECOVERY_V54_EASY
                | grenadiers_core::room::CpuProfile::CORNER_REFUGES_V56_STANDARD
                | grenadiers_core::room::CpuProfile::CORNER_REFUGES_V56_EASY
                | grenadiers_core::room::CpuProfile::HARD_V49
                | grenadiers_core::room::CpuProfile::HARD_V51
                | grenadiers_core::room::CpuProfile::HARD_V53
                | grenadiers_core::room::CpuProfile::HARD_V55
                | grenadiers_core::room::CpuProfile::HARD_V57
                | grenadiers_core::room::CpuProfile::HARD_V58
                | grenadiers_core::room::CpuProfile::HARD_V59
                | grenadiers_core::room::CpuProfile::CONTACT_PUNCH_V60_STANDARD
                | grenadiers_core::room::CpuProfile::CONTACT_PUNCH_V60_EASY
                | grenadiers_core::room::CpuProfile::HARD_V61
                | grenadiers_core::room::CpuProfile::RECOVERY_V62_STANDARD
                | grenadiers_core::room::CpuProfile::RECOVERY_V62_EASY
                | grenadiers_core::room::CpuProfile::CERTIFIED_CADENCE_V68_EASY
                | grenadiers_core::room::CpuProfile::HARD_V63
                | grenadiers_core::room::CpuProfile::HARD_V64
                | grenadiers_core::room::CpuProfile::HARD_V65
                | grenadiers_core::room::CpuProfile::HARD_V66
                | grenadiers_core::room::CpuProfile::HARD_V67
                | grenadiers_core::room::CpuProfile::HARD_V69
                | grenadiers_core::room::CpuProfile::HARD_V70
                | grenadiers_core::room::CpuProfile::HARD_V71
                | grenadiers_core::room::CpuProfile::HARD_V72
                | grenadiers_core::room::CpuProfile::HARD_V73
                | grenadiers_core::room::CpuProfile::HARD_V74
                | grenadiers_core::room::CpuProfile::HARD_V75
        )
    }
}
