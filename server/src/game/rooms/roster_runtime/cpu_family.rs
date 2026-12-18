use super::runtime::RosterRuntime;
use grenadiers_core::room::CpuProfile;

/// Planner identity is independent of arena generation and wire protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game::rooms) enum CpuPolicyFamily {
    Historical,
    Clearance,
    ReactiveHardV65,
    PickupHardV66,
    CombinationHardV67,
    CertifiedEasyV68,
    ProgressHardV69,
    OpportunityHardV70,
    MobGraphHardV71,
    OneTurnCorridorHardV72,
    RetainedPursuitHardV73,
    JunctionSightlineHardV74,
    PrebirthFarmHardV75,
}

impl RosterRuntime {
    pub(in crate::game::rooms) const fn uses_clearance_cpu_profiles(&self) -> bool {
        matches!(
            self.cpu_family,
            CpuPolicyFamily::Clearance
                | CpuPolicyFamily::ReactiveHardV65
                | CpuPolicyFamily::PickupHardV66
                | CpuPolicyFamily::CombinationHardV67
                | CpuPolicyFamily::CertifiedEasyV68
                | CpuPolicyFamily::ProgressHardV69
                | CpuPolicyFamily::OpportunityHardV70
                | CpuPolicyFamily::MobGraphHardV71
                | CpuPolicyFamily::OneTurnCorridorHardV72
                | CpuPolicyFamily::RetainedPursuitHardV73
                | CpuPolicyFamily::JunctionSightlineHardV74
                | CpuPolicyFamily::PrebirthFarmHardV75
        )
    }

    pub(in crate::game::rooms) const fn easy_cpu_profile(&self) -> Option<CpuProfile> {
        match self.cpu_family {
            CpuPolicyFamily::Historical => None,
            CpuPolicyFamily::Clearance
            | CpuPolicyFamily::ReactiveHardV65
            | CpuPolicyFamily::PickupHardV66
            | CpuPolicyFamily::CombinationHardV67 => Some(CpuProfile::RECOVERY_V62_EASY),
            CpuPolicyFamily::CertifiedEasyV68
            | CpuPolicyFamily::ProgressHardV69
            | CpuPolicyFamily::OpportunityHardV70
            | CpuPolicyFamily::MobGraphHardV71
            | CpuPolicyFamily::OneTurnCorridorHardV72
            | CpuPolicyFamily::RetainedPursuitHardV73
            | CpuPolicyFamily::JunctionSightlineHardV74
            | CpuPolicyFamily::PrebirthFarmHardV75 => Some(CpuProfile::CERTIFIED_CADENCE_V68_EASY),
        }
    }

    pub(in crate::game::rooms) const fn hard_cpu_profile(&self) -> Option<CpuProfile> {
        match self.cpu_family {
            CpuPolicyFamily::Historical => None,
            CpuPolicyFamily::Clearance => Some(CpuProfile::HARD_V64),
            CpuPolicyFamily::ReactiveHardV65 => Some(CpuProfile::HARD_V65),
            CpuPolicyFamily::PickupHardV66 => Some(CpuProfile::HARD_V66),
            CpuPolicyFamily::CombinationHardV67 | CpuPolicyFamily::CertifiedEasyV68 => {
                Some(CpuProfile::HARD_V67)
            }
            CpuPolicyFamily::ProgressHardV69 => Some(CpuProfile::HARD_V69),
            CpuPolicyFamily::OpportunityHardV70 => Some(CpuProfile::HARD_V70),
            CpuPolicyFamily::MobGraphHardV71 => Some(CpuProfile::HARD_V71),
            CpuPolicyFamily::OneTurnCorridorHardV72 => Some(CpuProfile::HARD_V72),
            CpuPolicyFamily::RetainedPursuitHardV73 => Some(CpuProfile::HARD_V73),
            CpuPolicyFamily::JunctionSightlineHardV74 => Some(CpuProfile::HARD_V74),
            CpuPolicyFamily::PrebirthFarmHardV75 => Some(CpuProfile::HARD_V75),
        }
    }
}
