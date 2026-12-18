#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PressureMode {
    Disabled,
    Baseline,
    ExitCoverage,
}

impl PressureMode {
    pub(crate) const fn enabled(self) -> bool {
        !matches!(self, Self::Disabled)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FarmOriginMode {
    Nearest,
    VisibleYield,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PickupMode {
    Legacy,
    VisibleContention,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProgressMode {
    Legacy,
    ActorMovement,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpeningMode {
    Legacy,
    FarmOpportunity,
    PrebirthFarmOpportunity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GoalModes {
    pub(crate) pressure: PressureMode,
    pub(crate) farm_origin: FarmOriginMode,
    pub(crate) pickup: PickupMode,
    pub(crate) progress: ProgressMode,
    pub(crate) opening: OpeningMode,
}

impl GoalModes {
    pub(crate) const fn nearest(pressure: PressureMode) -> Self {
        Self {
            pressure,
            farm_origin: FarmOriginMode::Nearest,
            pickup: PickupMode::Legacy,
            progress: ProgressMode::Legacy,
            opening: OpeningMode::Legacy,
        }
    }

    pub(crate) const fn visible_yield() -> Self {
        Self {
            pressure: PressureMode::ExitCoverage,
            farm_origin: FarmOriginMode::VisibleYield,
            pickup: PickupMode::Legacy,
            progress: ProgressMode::Legacy,
            opening: OpeningMode::Legacy,
        }
    }

    pub(crate) const fn visible_yield_contention() -> Self {
        Self {
            pickup: PickupMode::VisibleContention,
            ..Self::visible_yield()
        }
    }

    pub(crate) const fn visible_yield_actor_progress() -> Self {
        Self {
            progress: ProgressMode::ActorMovement,
            ..Self::visible_yield_contention()
        }
    }

    pub(crate) const fn visible_yield_farm_opportunity() -> Self {
        Self {
            opening: OpeningMode::FarmOpportunity,
            ..Self::visible_yield_actor_progress()
        }
    }

    pub(crate) const fn visible_yield_prebirth_farm_opportunity() -> Self {
        Self {
            opening: OpeningMode::PrebirthFarmOpportunity,
            ..Self::visible_yield_actor_progress()
        }
    }
}
