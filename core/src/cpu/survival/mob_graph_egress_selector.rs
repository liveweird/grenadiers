use crate::cpu::policy::MobGraphIntent;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum GraphEgressSelector {
    MovingBranch,
    MovingBranchAndStoppedOneTurn,
    RetainedStoppedOneTurn,
    JunctionSightlineV74,
}

impl GraphEgressSelector {
    pub(super) const fn permits_stopped_one_turn(self) -> bool {
        match self {
            Self::MovingBranch => false,
            Self::MovingBranchAndStoppedOneTurn
            | Self::RetainedStoppedOneTurn
            | Self::JunctionSightlineV74 => true,
        }
    }

    pub(super) const fn retries_retained_guidance(self, intent: MobGraphIntent) -> bool {
        self.retains_guidance() && intent.retry_shorter_after_invalidation
    }

    pub(super) const fn retains_guidance(self) -> bool {
        match self {
            Self::MovingBranch | Self::MovingBranchAndStoppedOneTurn => false,
            Self::RetainedStoppedOneTurn | Self::JunctionSightlineV74 => true,
        }
    }

    pub(super) const fn selects_junction_sightline(self) -> bool {
        matches!(self, Self::JunctionSightlineV74)
    }
}
