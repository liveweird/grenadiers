use std::io::{BufRead, Read};

use serde_json::{Value, json};

use super::session::{EpisodeSession, SessionCase, SessionError, SessionFinish, SessionStep};

pub(super) const PREFIX: &str = "CPU_LAB_V1 ";
const MAX_REQUEST_BYTES: usize = 4_096;

pub(super) fn read_request(reader: &mut impl BufRead) -> Result<Option<String>, String> {
    let mut bytes = Vec::with_capacity(MAX_REQUEST_BYTES + 2);
    let mut bounded = reader.take((MAX_REQUEST_BYTES + 2) as u64);
    bounded
        .read_until(b'\n', &mut bytes)
        .map_err(|_| "requestRead")?;
    if bytes.is_empty() {
        return Ok(None);
    }
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
        if bytes.last() == Some(&b'\r') {
            bytes.pop();
        }
    }
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err("requestTooLarge".to_owned());
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| "requestUtf8".to_owned())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum BridgeOutput {
    Response(String),
    Close,
}

pub(super) struct Bridge {
    session: Option<EpisodeSession>,
    last_finish: Option<SessionFinish>,
    next_id: u64,
}

impl Default for Bridge {
    fn default() -> Self {
        Self {
            session: None,
            last_finish: None,
            next_id: 1,
        }
    }
}

impl Bridge {
    pub(super) fn handle_line(&mut self, line: &str) -> Result<BridgeOutput, String> {
        if line.len() > MAX_REQUEST_BYTES {
            return Err("requestTooLarge".to_owned());
        }
        let request: Value = serde_json::from_str(line).map_err(|_| "malformedJson")?;
        let object = request.as_object().ok_or("invalidRequest")?;
        let operation = object
            .get("op")
            .and_then(Value::as_str)
            .ok_or("invalidRequest")?;
        if operation == "close" {
            self.finish_active()?;
            return Ok(BridgeOutput::Close);
        }
        let id = object
            .get("id")
            .and_then(Value::as_u64)
            .ok_or("invalidRequest")?;
        if id != self.next_id {
            return self.error(id, "staleId");
        }
        self.next_id = self.next_id.checked_add(1).ok_or("requestIdOverflow")?;
        match operation {
            "reset" => self.reset(id, object),
            "step" => self.step(id, object),
            _ => self.error(id, "invalidOperation"),
        }
    }

    fn reset(
        &mut self,
        id: u64,
        object: &serde_json::Map<String, Value>,
    ) -> Result<BridgeOutput, String> {
        let Some(case) = reset_case(object) else {
            return self.error(id, "invalidReset");
        };
        self.finish_active()?;
        let next = match EpisodeSession::new(case) {
            Ok(session) => session,
            Err(error) => return self.error(id, session_error(error)),
        };
        self.session = Some(next);
        let step = self
            .session
            .as_ref()
            .ok_or("missingEpisode")?
            .snapshot()
            .map_err(session_error)?;
        self.frame(id, "reset", step)
    }

    fn step(
        &mut self,
        id: u64,
        object: &serde_json::Map<String, Value>,
    ) -> Result<BridgeOutput, String> {
        let Some(action) = object.get("action").and_then(Value::as_u64) else {
            return self.error(id, "invalidAction");
        };
        let Ok(action) = u8::try_from(action) else {
            return self.error(id, "invalidAction");
        };
        let Some(session) = self.session.as_mut() else {
            return self.error(id, "episodeRequired");
        };
        if let Err(error) = session.apply_action(action) {
            return self.error(id, session_error(error));
        }
        let step = session.advance_three().map_err(session_error)?;
        self.frame(id, "step", step)
    }

    fn finish_active(&mut self) -> Result<(), String> {
        let Some(session) = self.session.take() else {
            return Ok(());
        };
        let finish = session.finish().map_err(session_error)?;
        if !finish.shadow_exact || !finish.replay_exact || finish.outstanding_queue != 0 {
            return Err("incompleteCleanup".to_owned());
        }
        self.last_finish = Some(finish);
        Ok(())
    }

    fn frame(&self, id: u64, operation: &str, step: SessionStep) -> Result<BridgeOutput, String> {
        if step.features.len() != 1_576
            || step
                .features
                .iter()
                .any(|value| !value.is_finite() || !(-1.0..=1.0).contains(value))
        {
            return Err("invalidFeatures".to_owned());
        }
        response(json!({
            "id": id,
            "op": operation,
            "featureVersion": 1,
            "features": step.features,
            "reward": step.reward,
            "terminated": step.terminated,
            "truncated": step.truncated,
            "info": {
                "physicalTick": step.physical_tick,
                "runningUpdates": step.running_updates,
            },
        }))
    }

    fn error(&self, id: u64, error: &str) -> Result<BridgeOutput, String> {
        response(json!({"id": id, "op": "error", "error": error}))
    }

    #[cfg(test)]
    pub(super) fn snapshot_for_test(&self) -> Option<SessionStep> {
        self.session
            .as_ref()
            .and_then(|session| session.snapshot().ok())
    }

    #[cfg(test)]
    pub(super) const fn last_finish_for_test(&self) -> Option<SessionFinish> {
        self.last_finish
    }
}

fn reset_case(object: &serde_json::Map<String, Value>) -> Option<SessionCase> {
    let byte = |name| u8::try_from(object.get(name)?.as_u64()?).ok();
    let update_cap = object.get("updateCap")?.as_u64()?;
    if !(1..=10_800).contains(&update_cap) {
        return None;
    }
    Some(SessionCase {
        arena_seed: byte("arenaSeed")?,
        simulation_seed: byte("simulationSeed")?,
        opponent_seed: byte("opponentSeed")?,
        update_cap,
    })
}

fn response(value: Value) -> Result<BridgeOutput, String> {
    let encoded = serde_json::to_string(&value).map_err(|_| "responseJson")?;
    if PREFIX.len() + encoded.len() > 65_536 {
        return Err("responseTooLarge".to_owned());
    }
    Ok(BridgeOutput::Response(format!("{PREFIX}{encoded}")))
}

const fn session_error(error: SessionError) -> &'static str {
    match error {
        SessionError::InvalidUpdateCap => "invalidReset",
        SessionError::InvalidAction => "invalidAction",
        SessionError::ActionRequired => "actionRequired",
        SessionError::AdvanceRequired => "advanceRequired",
        SessionError::EpisodeFinished => "episodeFinished",
        SessionError::Engine => "engineError",
        SessionError::FairCoverage => "fairCoverage",
    }
}

#[cfg(test)]
#[path = "cpu_challenger_bridge_tests.rs"]
mod tests;
