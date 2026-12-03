use grenadiers_core::room::{MatchChange, MatchPhase};

use super::{
    error::RosterRuntimeError,
    publication, publication_v15, publication_v16, publication_v17, publication_v18,
    publication_v19, publication_v20, publication_v21,
    runtime::{EnvironmentProfile, RosterRuntime, SpikePublicationVersion},
    types::{RosterNotice, RosterPublication},
};

impl RosterRuntime {
    pub(super) fn publish_current(&mut self) -> Result<RosterNotice, RosterRuntimeError> {
        let next = self.next_revision()?;
        let body = self.sim.as_ref().filter(|_| {
            matches!(
                self.lifecycle.phase(),
                MatchPhase::Running | MatchPhase::Result { .. } | MatchPhase::MatchResult { .. }
            )
        });
        let notice = match self.environment_profile {
            Some(EnvironmentProfile::StormV7(environment)) => {
                let room = publication_v15::room_view(
                    &self.identity,
                    &self.lifecycle,
                    environment,
                    next,
                    self.settings_revision,
                    self.settings_authority_locked(),
                )?;
                if let Some(sim) = body {
                    publication_v15::snapshot(
                        room,
                        sim.epoch,
                        &sim.state,
                        &self.reports,
                        sim.generation,
                    )?
                } else {
                    publication_v15::view_notice(room)
                }
            }
            Some(EnvironmentProfile::LairsV8 { cloud, tuning }) => {
                let room = publication_v16::room_view(
                    &self.identity,
                    &self.lifecycle,
                    EnvironmentProfile::LairsV8 { cloud, tuning },
                    next,
                    self.settings_revision,
                    self.settings_authority_locked(),
                )?;
                if let Some(sim) = body {
                    publication_v16::snapshot(
                        room,
                        sim.epoch,
                        &sim.state,
                        &self.reports,
                        sim.generation,
                    )?
                } else {
                    publication_v16::view_notice(room)
                }
            }
            Some(EnvironmentProfile::RespawnV9 { cloud, tuning }) => {
                let room = publication_v17::room_view(
                    &self.identity,
                    &self.lifecycle,
                    EnvironmentProfile::RespawnV9 { cloud, tuning },
                    next,
                    self.settings_revision,
                    self.settings_authority_locked(),
                )?;
                if let Some(sim) = body {
                    publication_v17::snapshot(
                        room,
                        sim.epoch,
                        &sim.state,
                        &self.reports,
                        sim.generation,
                    )?
                } else {
                    publication_v17::view_notice(room)
                }
            }
            Some(EnvironmentProfile::SpikeV10 {
                cloud,
                lairs,
                spike_pits,
            }) => {
                let profile = EnvironmentProfile::SpikeV10 {
                    cloud,
                    lairs,
                    spike_pits,
                };
                if self.spike_publication == SpikePublicationVersion::V21 {
                    let room = publication_v21::room_view(
                        &self.identity,
                        &self.lifecycle,
                        profile,
                        next,
                        self.settings_revision,
                        self.settings_authority_locked(),
                    )?;
                    if let Some(sim) = body {
                        publication_v21::snapshot(
                            room,
                            sim.epoch,
                            &sim.state,
                            &self.reports,
                            sim.generation,
                            self.construction_profile,
                            self.mob_reward_policy,
                        )?
                    } else {
                        publication_v21::view_notice(room)
                    }
                } else if self.spike_publication == SpikePublicationVersion::V20 {
                    let room = publication_v20::room_view(
                        &self.identity,
                        &self.lifecycle,
                        profile,
                        next,
                        self.settings_revision,
                        self.settings_authority_locked(),
                    )?;
                    if let Some(sim) = body {
                        publication_v20::snapshot(
                            room,
                            sim.epoch,
                            &sim.state,
                            &self.reports,
                            sim.generation,
                            self.construction_profile,
                        )?
                    } else {
                        publication_v20::view_notice(room)
                    }
                } else if self.spike_publication == SpikePublicationVersion::V19 {
                    let room = publication_v19::room_view(
                        &self.identity,
                        &self.lifecycle,
                        profile,
                        next,
                        self.settings_revision,
                        self.settings_authority_locked(),
                    )?;
                    if let Some(sim) = body {
                        publication_v19::snapshot(
                            room,
                            sim.epoch,
                            &sim.state,
                            &self.reports,
                            sim.generation,
                        )?
                    } else {
                        publication_v19::view_notice(room)
                    }
                } else {
                    let room = publication_v18::room_view(
                        &self.identity,
                        &self.lifecycle,
                        profile,
                        next,
                        self.settings_revision,
                        self.settings_authority_locked(),
                    )?;
                    if let Some(sim) = body {
                        publication_v18::snapshot(
                            room,
                            sim.epoch,
                            &sim.state,
                            &self.reports,
                            sim.generation,
                        )?
                    } else {
                        publication_v18::view_notice(room)
                    }
                }
            }
            None => {
                let room = publication::room_view(
                    &self.identity,
                    &self.lifecycle,
                    next,
                    self.settings_revision,
                )?;
                if let Some(sim) = body {
                    publication::snapshot(
                        room,
                        sim.epoch,
                        &sim.state,
                        &self.reports,
                        sim.generation,
                    )?
                } else {
                    publication::view_notice(room)
                }
            }
        };
        self.cpu_publication = notice.legacy_cpu_publication().cloned();
        self.environment_cpu_publication = match &notice.publication {
            RosterPublication::Environment(_, publication) => publication.clone(),
            RosterPublication::Legacy(_, _) => None,
            RosterPublication::Lairs(_, _)
            | RosterPublication::Respawn(_, _)
            | RosterPublication::Spike(_, _)
            | RosterPublication::SpikeV19(_, _)
            | RosterPublication::SpikeV20(_, _)
            | RosterPublication::SpikeV21(_, _) => None,
        };
        self.lair_cpu_publication = match &notice.publication {
            RosterPublication::Lairs(_, publication) => publication.clone(),
            RosterPublication::Legacy(_, _)
            | RosterPublication::Environment(_, _)
            | RosterPublication::Respawn(_, _)
            | RosterPublication::Spike(_, _)
            | RosterPublication::SpikeV19(_, _)
            | RosterPublication::SpikeV20(_, _)
            | RosterPublication::SpikeV21(_, _) => None,
        };
        self.respawn_cpu_publication = match &notice.publication {
            RosterPublication::Respawn(_, publication) => publication.clone(),
            RosterPublication::Legacy(_, _)
            | RosterPublication::Environment(_, _)
            | RosterPublication::Lairs(_, _)
            | RosterPublication::Spike(_, _)
            | RosterPublication::SpikeV19(_, _)
            | RosterPublication::SpikeV20(_, _)
            | RosterPublication::SpikeV21(_, _) => None,
        };
        self.spike_cpu_publication = match &notice.publication {
            RosterPublication::Spike(_, publication) => publication.clone(),
            _ => None,
        };
        self.spike_v19_cpu_publication = match &notice.publication {
            RosterPublication::SpikeV19(_, publication) => publication.clone(),
            _ => None,
        };
        self.spike_v20_cpu_publication = match &notice.publication {
            RosterPublication::SpikeV20(_, publication) => publication.clone(),
            _ => None,
        };
        self.spike_v21_cpu_publication = match &notice.publication {
            RosterPublication::SpikeV21(_, publication) => publication.clone(),
            _ => None,
        };
        self.revision = next;
        self.reports.clear();
        Ok(notice)
    }

    pub(super) fn publish_view(&mut self) -> Result<RosterNotice, RosterRuntimeError> {
        let next = self.next_revision()?;
        let notice = match self.environment_profile {
            Some(EnvironmentProfile::StormV7(environment)) => {
                publication_v15::view_notice(publication_v15::room_view(
                    &self.identity,
                    &self.lifecycle,
                    environment,
                    next,
                    self.settings_revision,
                    self.settings_authority_locked(),
                )?)
            }
            Some(EnvironmentProfile::LairsV8 { cloud, tuning }) => {
                publication_v16::view_notice(publication_v16::room_view(
                    &self.identity,
                    &self.lifecycle,
                    EnvironmentProfile::LairsV8 { cloud, tuning },
                    next,
                    self.settings_revision,
                    self.settings_authority_locked(),
                )?)
            }
            Some(EnvironmentProfile::RespawnV9 { cloud, tuning }) => {
                publication_v17::view_notice(publication_v17::room_view(
                    &self.identity,
                    &self.lifecycle,
                    EnvironmentProfile::RespawnV9 { cloud, tuning },
                    next,
                    self.settings_revision,
                    self.settings_authority_locked(),
                )?)
            }
            Some(EnvironmentProfile::SpikeV10 {
                cloud,
                lairs,
                spike_pits,
            }) => {
                let profile = EnvironmentProfile::SpikeV10 {
                    cloud,
                    lairs,
                    spike_pits,
                };
                if self.spike_publication == SpikePublicationVersion::V21 {
                    publication_v21::view_notice(publication_v21::room_view(
                        &self.identity,
                        &self.lifecycle,
                        profile,
                        next,
                        self.settings_revision,
                        self.settings_authority_locked(),
                    )?)
                } else if self.spike_publication == SpikePublicationVersion::V20 {
                    publication_v20::view_notice(publication_v20::room_view(
                        &self.identity,
                        &self.lifecycle,
                        profile,
                        next,
                        self.settings_revision,
                        self.settings_authority_locked(),
                    )?)
                } else if self.spike_publication == SpikePublicationVersion::V19 {
                    publication_v19::view_notice(publication_v19::room_view(
                        &self.identity,
                        &self.lifecycle,
                        profile,
                        next,
                        self.settings_revision,
                        self.settings_authority_locked(),
                    )?)
                } else {
                    publication_v18::view_notice(publication_v18::room_view(
                        &self.identity,
                        &self.lifecycle,
                        profile,
                        next,
                        self.settings_revision,
                        self.settings_authority_locked(),
                    )?)
                }
            }
            None => publication::view_notice(publication::room_view(
                &self.identity,
                &self.lifecycle,
                next,
                self.settings_revision,
            )?),
        };
        self.revision = next;
        self.cpu_publication = None;
        self.environment_cpu_publication = None;
        self.lair_cpu_publication = None;
        self.respawn_cpu_publication = None;
        self.spike_cpu_publication = None;
        self.spike_v19_cpu_publication = None;
        self.spike_v20_cpu_publication = None;
        self.spike_v21_cpu_publication = None;
        Ok(notice)
    }

    pub(super) fn notice_for(
        &mut self,
        change: MatchChange,
        include_state: bool,
    ) -> Result<Option<RosterNotice>, RosterRuntimeError> {
        if change == MatchChange::Unchanged {
            Ok(None)
        } else if include_state {
            self.publish_current().map(Some)
        } else {
            self.publish_view().map(Some)
        }
    }
}
