#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StormCloudConfig {
    Disabled,
    Single,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MobNavigationPolicy {
    LegacyV1,
    EscapeV2,
    TimedEscapeV3,
    ReachedTargetV4,
    SightPatrolV5,
    SightEscapeV6,
    SightEscapeV7,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MobRewardPolicy {
    Disabled,
    BasicUpgradeV1,
}

impl MobRewardPolicy {
    #[must_use]
    pub const fn version(self) -> u16 {
        match self {
            Self::Disabled => 0,
            Self::BasicUpgradeV1 => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PunchActivationPolicy {
    ManualV1,
    ContactV2,
}

impl MobNavigationPolicy {
    #[must_use]
    pub const fn version(self) -> u16 {
        match self {
            Self::LegacyV1 => 1,
            Self::EscapeV2 => 2,
            Self::TimedEscapeV3 => 3,
            Self::ReachedTargetV4 => 4,
            Self::SightPatrolV5 => 5,
            Self::SightEscapeV6 => 6,
            Self::SightEscapeV7 => 7,
        }
    }

    pub(crate) const fn has_timed_escape_navigation(self) -> bool {
        matches!(
            self,
            Self::TimedEscapeV3
                | Self::ReachedTargetV4
                | Self::SightPatrolV5
                | Self::SightEscapeV6
                | Self::SightEscapeV7
        )
    }

    pub(crate) const fn has_escape_navigation(self) -> bool {
        !matches!(self, Self::LegacyV1)
    }

    pub(crate) const fn has_sight_navigation(self) -> bool {
        matches!(
            self,
            Self::SightPatrolV5 | Self::SightEscapeV6 | Self::SightEscapeV7
        )
    }

    pub(crate) const fn has_committed_escape_navigation(self) -> bool {
        matches!(self, Self::SightEscapeV6 | Self::SightEscapeV7)
    }
}
