use std::sync::atomic::Ordering;

use super::CpuController;

impl CpuController {
    pub(in crate::game::rooms) fn cancel(&mut self) {
        if let Some(pending) = self.pending.take() {
            pending.live.store(false, Ordering::Release);
        }
        self.invalidate_continuation();
        self.committed_teleporter = None;
    }

    pub(in crate::game::rooms) const fn has_pending(&self) -> bool {
        self.pending.is_some()
    }

    pub(in crate::game::rooms) fn clear_escape_origin(&mut self) {
        self.escape_origin = None;
        self.escape_origin_epoch = None;
    }

    pub(in crate::game::rooms) fn validate_escape_epoch(&mut self, command_epoch: u64) {
        self.validate_easy68_epoch(command_epoch);
        if self.escape_origin.is_some() && self.escape_origin_epoch != Some(command_epoch) {
            self.clear_escape_origin();
            self.cancel();
        }
    }
}

impl Drop for CpuController {
    fn drop(&mut self) {
        self.cancel();
    }
}
