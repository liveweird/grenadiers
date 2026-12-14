"""Diagnose ordinary mob-contact refusals from public Hard71 route tapes."""

import heapq
import json
from pathlib import Path
import sys


CELL = 1024
HALF_FOOTPRINT = 320
CONTACT = 2 * HALF_FOOTPRINT - 1
MOB_SPEED = 1536
UPDATES_PER_SECOND = 60


def interval_distance(value, interval):
    low, high = interval
    return max(0, low - value, value - high)


def contact_box(start, end):
    return tuple((min(a, b) - CONTACT, max(a, b) + CONTACT) for a, b in zip(start, end))


def wall_boxes(board):
    return [
        (
            (column * CELL - HALF_FOOTPRINT, (column + 1) * CELL + HALF_FOOTPRINT),
            (row * CELL - HALF_FOOTPRINT, (row + 1) * CELL + HALF_FOOTPRINT),
        )
        for row, tiles in enumerate(board)
        for column, tile in enumerate(tiles)
        if tile == '#'
    ]


def manhattan_to_box(point, box):
    return sum(interval_distance(value, interval) for value, interval in zip(point, box))


def cut_lower_bound(point, target, walls):
    """Relax every obstacle except the open intervals on one mandatory cut."""
    lower_bound = manhattan_to_box(point, target)
    for axis in (0, 1):
        other = 1 - axis
        start = point[axis]
        target_near = min(max(start, target[axis][0]), target[axis][1])
        low, high = sorted((start, target_near))
        boundaries = sorted({low, high} | {
            edge for wall in walls for edge in wall[axis] if low < edge < high
        })
        # Active wall intervals can only change across their edges. Doubled
        # coordinates let the cut sit strictly inside each possible slab.
        for left, right in zip(boundaries, boundaries[1:]):
            cut = left + right
            blocked = [wall[other] for wall in walls if 2 * wall[axis][0] < cut < 2 * wall[axis][1]]
            candidates = {point[other], *target[other]} | {edge for span in blocked for edge in span}
            allowed = (y for y in candidates if not any(bottom < y < top for bottom, top in blocked))
            allowance = min(abs(y - point[other]) + interval_distance(y, target[other]) for y in allowed)
            lower_bound = max(lower_bound, high - low + allowance)
    return lower_bound


def wall_clear(start, end, walls):
    return all(
        not all(min(a, b) < high and max(a, b) > low for a, b, (low, high) in zip(start, end, wall))
        for wall in walls
    )


def witness_path(point, target, walls, allowance):
    """Search actual wall-clear rectilinear paths up to the travel allowance."""
    if not wall_clear(point, point, walls):
        return None
    axes = [sorted({point[axis], *target[axis]} | {edge for wall in walls for edge in wall[axis]}) for axis in (0, 1)]
    start = tuple(axis.index(value) for axis, value in zip(axes, point))
    queue = [(manhattan_to_box(point, target), 0, start)]
    best = {start: 0}
    parent = {}
    while queue:
        _, distance, node = heapq.heappop(queue)
        if distance != best[node]:
            continue
        position = tuple(axis[index] for axis, index in zip(axes, node))
        if manhattan_to_box(position, target) == 0:
            path = [position]
            while node != start:
                node = parent[node]
                path.append(tuple(axis[index] for axis, index in zip(axes, node)))
            return distance, path[::-1]
        for axis in (0, 1):
            for change in (-1, 1):
                index = node[axis] + change
                if not 0 <= index < len(axes[axis]):
                    continue
                next_node = (index, node[1]) if axis == 0 else (node[0], index)
                endpoint = tuple(values[coordinate] for values, coordinate in zip(axes, next_node))
                next_distance = distance + abs(endpoint[axis] - position[axis])
                estimate = next_distance + manhattan_to_box(endpoint, target)
                if estimate > allowance or next_distance >= best.get(next_node, allowance + 1):
                    continue
                if wall_clear(position, endpoint, walls):
                    best[next_node] = next_distance
                    parent[next_node] = node
                    heapq.heappush(queue, (estimate, next_distance, next_node))
    return None


def contact_checks(basis, trace):
    poses = trace['poses']
    assert len(poses) == trace['surviveUntil'] - basis
    stationary_end = None
    for tick, (before, after) in enumerate(zip(poses, poses[1:]), basis + 1):
        if before == after:
            stationary_end = tick
            continue
        if stationary_end is not None:
            yield stationary_end, 'stopped before movement', before, before
            stationary_end = None
        yield tick, 'swept movement', before, after
    if stationary_end is not None:
        yield stationary_end, 'stopped terminal', poses[-1], poses[-1]


def refusal_screen(basis, trace):
    walls = wall_boxes(trace['immutableTerrain'])
    first_ordinary = None
    first_cut = None
    for tick, phase, before, after in contact_checks(basis, trace):
        target = contact_box(before, after)
        for source in trace['sources']:
            elapsed = tick - source['beginsAt']
            if elapsed < 0:
                continue
            travel = (MOB_SPEED * elapsed + UPDATES_PER_SECOND - 1) // UPDATES_PER_SECOND
            origin = source['origin']
            distance = manhattan_to_box(origin, target)
            if distance > travel:
                continue
            lower_bound = cut_lower_bound(origin, target, walls)
            detail = {
                'tick': tick, 'phase': phase, 'motion': [before, after], 'source': source,
                'travel': travel, 'distance': distance, 'cutBound': lower_bound,
            }
            if first_ordinary is None:
                first_ordinary = detail
            if lower_bound > travel:
                continue
            if first_cut is None:
                first_cut = detail
            path = witness_path(origin, target, walls, travel)
            if path is not None:
                assert lower_bound <= path[0] <= travel
                return first_ordinary, first_cut, {**detail, 'path': path}
    assert first_ordinary, 'ordinary NoRoute not reproduced from captured factors'
    return first_ordinary, first_cut, None


def main():
    if not __debug__:
        raise SystemExit('Run with assertions enabled')
    expected_cases = {(67, 792), (67, 807), (67, 822), (41, 837), (41, 846),
                      (29, 1641), (29, 1644), (29, 1647)}
    observed_cases = set()
    for name in sys.argv[1:]:
        with Path(name).open() as report:
            for line in report:
                if not line.startswith(('GRENADIERS_CPU_HARD71_MOB_PLANT_FEASIBILITY=', 'GRENADIERS_CPU_HARD71_MOB_PLANT_SCREEN=')):
                    continue
                payload = json.loads(line.split('=', 1)[1])
                for episode in payload.get('cases', [{'arenaSeed': 67, **payload}]):
                    for observation in episode['bases']:
                        trace = observation['contactTrace']
                        assert trace['contact'] == 'Err(NoRoute)'
                        basis = observation['basis']
                        case = (episode['arenaSeed'], basis)
                        assert case in expected_cases - observed_cases, case
                        observed_cases.add(case)
                        first_ordinary, first_cut, witness = refusal_screen(basis, trace)
                        print(json.dumps({
                            'map': episode['arenaSeed'], 'basis': basis, 'movement': trace['movement'],
                            'firstOrdinaryRefusal': first_ordinary, 'firstCutRefusal': first_cut,
                            'firstWallClearWitness': witness,
                        }))
    assert observed_cases == expected_cases, expected_cases - observed_cases


if __name__ == '__main__':
    main()
