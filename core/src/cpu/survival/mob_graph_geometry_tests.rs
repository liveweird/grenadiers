use super::*;

fn graph(width: u16, height: u16, cells: &[CellId]) -> PublicGraph {
    let mut open = vec![false; usize::from(width) * usize::from(height)];
    for cell in cells {
        open[usize::from(cell.row) * usize::from(width) + usize::from(cell.column)] = true;
    }
    PublicGraph {
        width,
        height,
        core: two_core(width, height, &open),
        exposed: vec![false; open.len()],
        open,
    }
}

#[test]
fn two_core_prunes_a_dangling_branch_but_preserves_its_cycle() {
    let cycle = [
        CellId::new(1, 1),
        CellId::new(2, 1),
        CellId::new(2, 2),
        CellId::new(1, 2),
    ];
    let mut cells = cycle.to_vec();
    cells.extend([CellId::new(2, 3), CellId::new(2, 4)]);
    let graph = graph(6, 6, &cells);

    assert!(cycle.into_iter().all(|cell| graph.in_core(cell)));
    assert!(!graph.in_core(CellId::new(2, 3)));
    assert!(!graph.in_core(CellId::new(2, 4)));
}

#[test]
fn approaching_requires_near_visible_cardinal_progress() {
    let actor = Position::center(CellId::new(7, 5));

    assert!(approaching(
        actor,
        Position::center(CellId::new(5, 5)),
        Direction::East
    ));
    assert!(!approaching(
        actor,
        Position::center(CellId::new(5, 5)),
        Direction::West
    ));
    assert!(!approaching(
        actor,
        Position::center(CellId::new(4, 5)),
        Direction::East
    ));
    assert!(!approaching(
        actor,
        Position::center(CellId::new(5, 6)),
        Direction::East
    ));
}

#[test]
fn equal_second_junctions_use_cardinal_order_deterministically() {
    let mut cells = Vec::new();
    for column in 1..=5 {
        cells.extend([
            CellId::new(column, 0),
            CellId::new(column, 2),
            CellId::new(column, 4),
        ]);
    }
    for row in 0..=4 {
        cells.extend([CellId::new(1, row), CellId::new(5, row)]);
    }
    cells.extend([CellId::new(3, 3), CellId::new(3, 4)]);
    cells.sort();
    cells.dedup();
    let graph = graph(7, 6, &cells);
    let first = CellId::new(3, 2);

    let selected = select_bend(&graph, first, Direction::South);

    assert_eq!(
        selected,
        Some(GraphWaypoint {
            direction: Direction::East,
            cell: CellId::new(5, 2),
        })
    );
}

fn reflected_area_graph(wider: Direction) -> PublicGraph {
    let center = CellId::new(4, 3);
    let mut cells = vec![center];
    for column in [2, 3, 5, 6] {
        cells.push(CellId::new(column, 3));
    }
    for row in [2, 4] {
        cells.extend([CellId::new(2, row), CellId::new(6, row)]);
    }
    let wider_column = match wider {
        Direction::West => 2,
        Direction::East => 6,
        _ => unreachable!("fixture supports horizontal reflection"),
    };
    cells.extend([CellId::new(wider_column, 1), CellId::new(wider_column, 5)]);
    let mut graph = graph(9, 7, &cells);
    graph.core.clone_from(&graph.open);
    graph
}

#[test]
fn wider_area_selection_reflects_with_public_geometry() {
    let center = CellId::new(4, 3);

    for (wider, expected_cell) in [
        (Direction::West, CellId::new(2, 3)),
        (Direction::East, CellId::new(6, 3)),
    ] {
        let selected = select_bend(&reflected_area_graph(wider), center, Direction::South);
        assert_eq!(
            selected,
            Some(GraphWaypoint {
                direction: wider,
                cell: expected_cell,
            })
        );
    }
}
