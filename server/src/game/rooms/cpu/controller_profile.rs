use super::CpuController;

impl CpuController {
    pub(super) fn supports_execution_certificate(
        &self,
        execution: &grenadiers_core::cpu::survival::ExecutionCertificate,
    ) -> bool {
        if execution.requires_owned_combination_support() {
            return self.supports_owned_combination();
        }
        !execution.requires_reactive_support() || self.supports_reactive_execution()
    }

    pub(super) const fn supports_owned_combination(&self) -> bool {
        matches!(
            self.profile,
            grenadiers_core::room::CpuProfile::HARD_V67
                | grenadiers_core::room::CpuProfile::HARD_V69
                | grenadiers_core::room::CpuProfile::HARD_V70
                | grenadiers_core::room::CpuProfile::HARD_V71
                | grenadiers_core::room::CpuProfile::HARD_V72
                | grenadiers_core::room::CpuProfile::HARD_V73
                | grenadiers_core::room::CpuProfile::HARD_V74
                | grenadiers_core::room::CpuProfile::HARD_V75
        )
    }

    pub(super) const fn supports_reactive_execution(&self) -> bool {
        matches!(
            self.profile,
            grenadiers_core::room::CpuProfile::HARD_V65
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

    #[cfg(test)]
    pub(in crate::game::rooms) fn supports_execution_certificate_for_test(
        &self,
        execution: &grenadiers_core::cpu::survival::ExecutionCertificate,
    ) -> bool {
        self.supports_execution_certificate(execution)
    }

    pub(super) fn profile_supports(&self, rules_version: u16) -> bool {
        if self.profile.difficulty == grenadiers_core::room::CpuDifficulty::Hard {
            return rules_version == 10
                && matches!(
                    self.profile,
                    grenadiers_core::room::CpuProfile::HARD_V28
                        | grenadiers_core::room::CpuProfile::HARD_V29
                        | grenadiers_core::room::CpuProfile::HARD_V32
                        | grenadiers_core::room::CpuProfile::HARD_V34
                        | grenadiers_core::room::CpuProfile::HARD_V35
                        | grenadiers_core::room::CpuProfile::HARD_V37
                        | grenadiers_core::room::CpuProfile::HARD_V39
                        | grenadiers_core::room::CpuProfile::HARD_V41
                        | grenadiers_core::room::CpuProfile::HARD_V43
                        | grenadiers_core::room::CpuProfile::HARD_V45
                        | grenadiers_core::room::CpuProfile::HARD_V47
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
                );
        }
        match rules_version {
            5 => self.profile.policy.version() <= 16,
            6 => matches!(
                self.profile,
                grenadiers_core::room::CpuProfile::MULTIPLAYER_STANDARD
                    | grenadiers_core::room::CpuProfile::MULTIPLAYER_EASY
            ),
            7 => matches!(
                self.profile,
                grenadiers_core::room::CpuProfile::ENVIRONMENT_STANDARD
                    | grenadiers_core::room::CpuProfile::ENVIRONMENT_EASY
            ),
            8 => matches!(
                self.profile,
                grenadiers_core::room::CpuProfile::LAIRS_STANDARD
                    | grenadiers_core::room::CpuProfile::LAIRS_EASY
            ),
            9 => matches!(
                self.profile,
                grenadiers_core::room::CpuProfile::RESPAWN_LAIRS_STANDARD
                    | grenadiers_core::room::CpuProfile::RESPAWN_LAIRS_EASY
                    | grenadiers_core::room::CpuProfile::RESPAWN_V22_STANDARD
                    | grenadiers_core::room::CpuProfile::RESPAWN_V22_EASY
                    | grenadiers_core::room::CpuProfile::RESPAWN_V24_STANDARD
                    | grenadiers_core::room::CpuProfile::RESPAWN_V24_EASY
                    | grenadiers_core::room::CpuProfile::RESPAWN_V23_STANDARD
                    | grenadiers_core::room::CpuProfile::RESPAWN_V23_EASY
                    | grenadiers_core::room::CpuProfile::RESPAWN_V21_STANDARD
                    | grenadiers_core::room::CpuProfile::RESPAWN_V21_EASY
            ),
            10 => matches!(
                self.profile,
                grenadiers_core::room::CpuProfile::SPIKE_PITS_STANDARD
                    | grenadiers_core::room::CpuProfile::SPIKE_PITS_EASY
                    | grenadiers_core::room::CpuProfile::RELIABLE_V27_STANDARD
                    | grenadiers_core::room::CpuProfile::RELIABLE_V27_EASY
                    | grenadiers_core::room::CpuProfile::PICKUP_V31_STANDARD
                    | grenadiers_core::room::CpuProfile::PICKUP_V31_EASY
                    | grenadiers_core::room::CpuProfile::REFUGE_V33_STANDARD
                    | grenadiers_core::room::CpuProfile::REFUGE_V33_EASY
                    | grenadiers_core::room::CpuProfile::FARM_REFUGES_V36_STANDARD
                    | grenadiers_core::room::CpuProfile::FARM_REFUGES_V36_EASY
                    | grenadiers_core::room::CpuProfile::FARM_ORIGINS_V38_STANDARD
                    | grenadiers_core::room::CpuProfile::FARM_ORIGINS_V38_EASY
                    | grenadiers_core::room::CpuProfile::CONTACT_TOPOLOGY_V40_STANDARD
                    | grenadiers_core::room::CpuProfile::CONTACT_TOPOLOGY_V40_EASY
                    | grenadiers_core::room::CpuProfile::BLOCKED_BIRTHS_V42_STANDARD
                    | grenadiers_core::room::CpuProfile::BLOCKED_BIRTHS_V42_EASY
                    | grenadiers_core::room::CpuProfile::CONTINUATION_V44_STANDARD
                    | grenadiers_core::room::CpuProfile::CONTINUATION_V44_EASY
                    | grenadiers_core::room::CpuProfile::TELEPORTER_V46_STANDARD
                    | grenadiers_core::room::CpuProfile::TELEPORTER_V46_EASY
                    | grenadiers_core::room::CpuProfile::TELEPORTER_V48_STANDARD
                    | grenadiers_core::room::CpuProfile::TELEPORTER_V48_EASY
                    | grenadiers_core::room::CpuProfile::TELEPORTER_V50_STANDARD
                    | grenadiers_core::room::CpuProfile::TELEPORTER_V50_EASY
                    | grenadiers_core::room::CpuProfile::PIT_AVOIDANCE_V52_STANDARD
                    | grenadiers_core::room::CpuProfile::PIT_AVOIDANCE_V52_EASY
                    | grenadiers_core::room::CpuProfile::RECOVERY_V54_STANDARD
                    | grenadiers_core::room::CpuProfile::RECOVERY_V54_EASY
                    | grenadiers_core::room::CpuProfile::CORNER_REFUGES_V56_STANDARD
                    | grenadiers_core::room::CpuProfile::CORNER_REFUGES_V56_EASY
                    | grenadiers_core::room::CpuProfile::CONTACT_PUNCH_V60_STANDARD
                    | grenadiers_core::room::CpuProfile::CONTACT_PUNCH_V60_EASY
                    | grenadiers_core::room::CpuProfile::RECOVERY_V62_STANDARD
                    | grenadiers_core::room::CpuProfile::RECOVERY_V62_EASY
                    | grenadiers_core::room::CpuProfile::CERTIFIED_CADENCE_V68_EASY
            ),
            _ => false,
        }
    }

    pub(super) const fn supports_refuge_handoff(&self) -> bool {
        matches!(
            self.profile,
            grenadiers_core::room::CpuProfile::HARD_V35
                | grenadiers_core::room::CpuProfile::HARD_V37
                | grenadiers_core::room::CpuProfile::HARD_V39
                | grenadiers_core::room::CpuProfile::HARD_V41
                | grenadiers_core::room::CpuProfile::HARD_V43
                | grenadiers_core::room::CpuProfile::HARD_V45
                | grenadiers_core::room::CpuProfile::HARD_V47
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

    pub(super) const fn supports_contact_topology(&self) -> bool {
        matches!(
            self.profile,
            grenadiers_core::room::CpuProfile::CONTACT_TOPOLOGY_V40_STANDARD
                | grenadiers_core::room::CpuProfile::CONTACT_TOPOLOGY_V40_EASY
                | grenadiers_core::room::CpuProfile::HARD_V41
                | grenadiers_core::room::CpuProfile::BLOCKED_BIRTHS_V42_STANDARD
                | grenadiers_core::room::CpuProfile::BLOCKED_BIRTHS_V42_EASY
                | grenadiers_core::room::CpuProfile::HARD_V43
                | grenadiers_core::room::CpuProfile::CONTINUATION_V44_STANDARD
                | grenadiers_core::room::CpuProfile::CONTINUATION_V44_EASY
                | grenadiers_core::room::CpuProfile::HARD_V45
                | grenadiers_core::room::CpuProfile::TELEPORTER_V46_STANDARD
                | grenadiers_core::room::CpuProfile::TELEPORTER_V46_EASY
                | grenadiers_core::room::CpuProfile::HARD_V47
                | grenadiers_core::room::CpuProfile::TELEPORTER_V48_STANDARD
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

    pub(super) const fn supports_blocked_birth_contact(&self) -> bool {
        matches!(
            self.profile,
            grenadiers_core::room::CpuProfile::BLOCKED_BIRTHS_V42_STANDARD
                | grenadiers_core::room::CpuProfile::BLOCKED_BIRTHS_V42_EASY
                | grenadiers_core::room::CpuProfile::HARD_V43
                | grenadiers_core::room::CpuProfile::CONTINUATION_V44_STANDARD
                | grenadiers_core::room::CpuProfile::CONTINUATION_V44_EASY
                | grenadiers_core::room::CpuProfile::HARD_V45
                | grenadiers_core::room::CpuProfile::TELEPORTER_V46_STANDARD
                | grenadiers_core::room::CpuProfile::TELEPORTER_V46_EASY
                | grenadiers_core::room::CpuProfile::HARD_V47
                | grenadiers_core::room::CpuProfile::TELEPORTER_V48_STANDARD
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

    pub(super) const fn supports_continuation(&self) -> bool {
        matches!(
            self.profile,
            grenadiers_core::room::CpuProfile::CONTINUATION_V44_STANDARD
                | grenadiers_core::room::CpuProfile::CONTINUATION_V44_EASY
                | grenadiers_core::room::CpuProfile::HARD_V45
                | grenadiers_core::room::CpuProfile::TELEPORTER_V46_STANDARD
                | grenadiers_core::room::CpuProfile::TELEPORTER_V46_EASY
                | grenadiers_core::room::CpuProfile::HARD_V47
                | grenadiers_core::room::CpuProfile::TELEPORTER_V48_STANDARD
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

    pub(super) const fn supports_teleporter_step(&self) -> bool {
        matches!(
            self.profile,
            grenadiers_core::room::CpuProfile::TELEPORTER_V46_STANDARD
                | grenadiers_core::room::CpuProfile::TELEPORTER_V46_EASY
                | grenadiers_core::room::CpuProfile::HARD_V47
                | grenadiers_core::room::CpuProfile::TELEPORTER_V48_STANDARD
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

#[cfg(test)]
#[path = "controller_profile_tests.rs"]
mod tests;
