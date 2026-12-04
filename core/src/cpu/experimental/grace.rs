use crate::game::{CellId, Position};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct BombGrace {
    cells: [Option<CellId>; 2],
}

impl BombGrace {
    pub(super) fn grant_if_overlapping(&mut self, cell: CellId, position: Position) -> bool {
        if !crate::game::geometry::position_overlaps_cell(position, cell) {
            return false;
        }
        if self.permits(cell) {
            return true;
        }
        let Some(slot) = self.cells.iter_mut().find(|slot| slot.is_none()) else {
            return false;
        };
        *slot = Some(cell);
        true
    }

    pub(super) fn permits(self, cell: CellId) -> bool {
        self.cells.contains(&Some(cell))
    }

    pub(super) fn retain_overlapping(&mut self, position: Position) {
        for cell in &mut self.cells {
            if cell
                .is_some_and(|cell| !crate::game::geometry::position_overlaps_cell(position, cell))
            {
                *cell = None;
            }
        }
    }
}
