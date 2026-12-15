use crate::cpu::WorkBudget;
use crate::game::CellId;

use super::mob_graph_geometry_primitives::{
    DIRECTIONS, PUBLIC_GRAPH_CELL_WORK, adjacent, two_core,
};

pub(super) fn waypoint_has_clipped_two_core(
    waypoint: CellId,
    radius: u16,
    work: &mut WorkBudget,
    mut is_open: impl FnMut(CellId) -> bool,
) -> Option<bool> {
    let diameter = radius.checked_mul(2)?.checked_add(1)?;
    let area = u32::from(diameter).checked_mul(u32::from(diameter))?;
    let cell_work = area.checked_mul(u32::try_from(PUBLIC_GRAPH_CELL_WORK).ok()?)?;
    work.try_take(cell_work).ok()?;

    let mut open = Vec::with_capacity(usize::try_from(area).ok()?);
    for local_row in 0..diameter {
        for local_column in 0..diameter {
            let column = i32::from(waypoint.column) + i32::from(local_column) - i32::from(radius);
            let row = i32::from(waypoint.row) + i32::from(local_row) - i32::from(radius);
            let cell = u16::try_from(column)
                .ok()
                .zip(u16::try_from(row).ok())
                .map(|(column, row)| CellId::new(column, row));
            open.push(cell.is_some_and(&mut is_open));
        }
    }

    let core = two_core(diameter, diameter, &open);
    let center = CellId::new(radius, radius);
    let index =
        |cell: CellId| usize::from(cell.row) * usize::from(diameter) + usize::from(cell.column);
    Some(
        core[index(center)]
            && DIRECTIONS
                .into_iter()
                .filter_map(|direction| adjacent(center, direction))
                .filter(|neighbor| core[index(*neighbor)])
                .count()
                >= 3,
    )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    const RADIUS: u16 = 3;

    fn check(open: &BTreeSet<CellId>, limit: u32) -> (Option<bool>, u32) {
        let mut work = WorkBudget::new(limit);
        let result =
            waypoint_has_clipped_two_core(CellId::new(RADIUS, RADIUS), RADIUS, &mut work, |cell| {
                open.contains(&cell)
            });
        (result, work.spent())
    }

    fn cells(cells: &[(u16, u16)]) -> BTreeSet<CellId> {
        cells
            .iter()
            .map(|&(column, row)| CellId::new(column, row))
            .collect()
    }

    #[test]
    fn a_dangling_t_is_not_a_graph_core_junction() {
        let open = cells(&[(3, 3), (2, 3), (1, 3), (4, 3), (5, 3), (3, 2), (3, 1)]);
        assert_eq!(check(&open, 1_568), (Some(false), 1_568));
    }

    #[test]
    fn a_true_junction_on_internal_cycles_survives() {
        let open = (1..=5)
            .flat_map(|row| (1..=5).map(move |column| CellId::new(column, row)))
            .collect();
        assert_eq!(check(&open, 1_568), (Some(true), 1_568));
    }

    #[test]
    fn clipping_does_not_invent_off_crop_cycle_edges() {
        let open = cells(&[
            (3, 3),
            (2, 3),
            (1, 3),
            (0, 3),
            (4, 3),
            (5, 3),
            (6, 3),
            (3, 2),
            (3, 1),
            (3, 0),
        ]);
        assert_eq!(check(&open, 1_568), (Some(false), 1_568));
    }

    #[test]
    fn crop_work_is_bounded_and_required_up_front() {
        let open = BTreeSet::new();
        assert_eq!(check(&open, 1_568), (Some(false), 1_568));
        assert_eq!(check(&open, 1_567), (None, 0));
    }
}
