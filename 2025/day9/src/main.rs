use std::{
    cmp::{max, min},
    collections::HashMap,
    iter,
    ops::RangeInclusive,
};

use advent_rust_lib::{direction::Direction, posn::Pos, read::input};

type Pos2D = Pos<u64, 2>;

#[derive(Debug, Clone)]
pub struct PerimeterLine {
    // If false, in yx dir
    dir: Direction,
    line: (u64, [u64; 2]),
}

/// Perimeter and inside lines must be sorted by first element.
fn line_intersect(
    outside: &[(u64, [u64; 2])],
    perimeter_match: &[(u64, [u64; 2])],
    perimeter_diff: &[(u64, [u64; 2])],
    line: (u64, [u64; 2]),
) -> bool {
    println!("Line: {line:?}");
    let outside_search_start = outside.partition_point(|(idx, _)| *idx < line.1[0]);

    outside
        .iter()
        .skip(outside_search_start)
        .take_while(|(idx, _)| *idx <= line.1[1])
        .filter(|(_, [start, end])| (*start <= line.0) && (*end >= line.0))
        .filter(|(idx, _)| {
            let inside_search_start =
                perimeter_match.partition_point(|(part_idx, _)| part_idx < idx);
            perimeter_match
                .iter()
                .skip(inside_search_start)
                .take_while(|(perimeter_idx, _)| perimeter_idx == idx)
                .all(|(_, [per_start, per_end])| (*per_start > line.0) && (*per_end < line.0))
        })
        .any(|(idx, [start, end])| {
            let inside_search_start =
                perimeter_diff.partition_point(|(part_idx, _)| part_idx < start);
            println!("Search check: {:?}", &perimeter_diff[inside_search_start..]);
            println!("Overlap line: {:?}", [start, end]);
            perimeter_diff
                .iter()
                .skip(inside_search_start)
                .take_while(|(perimeter_idx, _)| perimeter_idx <= end)
                .all(|(_, [per_start, per_end])| {
                    println!("Overlap check on {idx}: {per_start}, {per_end}");
                    (per_start > idx) || (per_end < idx)
                })
        })
}

fn main() {
    let red_tiles: Vec<_> = input()
        .map(|line| {
            let (x, y) = line.split_once(',').unwrap();
            Pos2D::new([x.parse().unwrap(), y.parse().unwrap()])
        })
        .collect();

    println!(
        "Part 1: {}",
        red_tiles
            .iter()
            .enumerate()
            .flat_map(|(idx, lhs)| {
                red_tiles.iter().skip(idx.saturating_add(1)).map(|rhs| {
                    let diff = lhs.abs_diff(rhs);
                    let fluffed = Pos2D::new(diff.coordinates.map(|dim| dim + 1));
                    fluffed.area()
                })
            })
            .max()
            .unwrap()
    );

    // Part 2
    {
        let mut green_tiles_xy = Vec::new();
        let mut green_tiles_yx = Vec::new();

        let mut perimeter_data = Vec::new();

        red_tiles
            .iter()
            .zip(red_tiles.iter().skip(1).chain(red_tiles.iter().take(1)))
            .for_each(|(lhs, rhs)| match (lhs.coordinates, rhs.coordinates) {
                ([lhs_x, lhs_y], [rhs_x, rhs_y]) if (lhs_y == rhs_y) && (lhs_x == rhs_x) => {
                    panic!("Duplicate tile!");
                }
                ([lhs_x, lhs_y], [rhs_x, rhs_y]) if lhs_y == rhs_y => {
                    let min_x = min(lhs_x, rhs_x);
                    let max_x = max(lhs_x, rhs_x);
                    let line = (lhs_y, [min_x, max_x]);

                    green_tiles_yx.push(line);
                    perimeter_data.push(PerimeterLine {
                        dir: if lhs_x < rhs_x {
                            Direction::Right
                        } else {
                            Direction::Left
                        },
                        line,
                    });
                }
                ([lhs_x, lhs_y], [rhs_x, rhs_y]) if lhs_x == rhs_x => {
                    let min_y = min(lhs_y, rhs_y);
                    let max_y = max(lhs_y, rhs_y);
                    let line = (lhs_x, [min_y, max_y]);

                    green_tiles_xy.push(line);
                    perimeter_data.push(PerimeterLine {
                        dir: if lhs_y < rhs_y {
                            Direction::Up
                        } else {
                            Direction::Down
                        },
                        line,
                    });
                }
                _ => panic!("WTF: {lhs}, {rhs}"),
            });

        // Not needed for general correctness but allows me to skip some logic
        assert!(
            perimeter_data
                .iter()
                .zip(
                    perimeter_data
                        .iter()
                        .skip(1)
                        .chain(perimeter_data.iter().take(1))
                )
                .all(|(lhs, rhs)| lhs.dir != rhs.dir)
        );

        let mut perimeter_xy = Vec::new();
        let mut perimeter_yx = Vec::new();

        for (lhs, rhs) in perimeter_data.iter().zip(
            perimeter_data
                .iter()
                .skip(1)
                .chain(perimeter_data.iter().take(1)),
        ) {
            match rhs.dir {
                Direction::Left => {
                    assert!((lhs.dir == Direction::Up) || (lhs.dir == Direction::Down));
                    if let Some(shifted_y) = lhs.line.0.checked_add(1) {
                        perimeter_xy.push((shifted_y, lhs.line.1));
                    }
                }
                Direction::Right => {
                    assert!((lhs.dir == Direction::Up) || (lhs.dir == Direction::Down));
                    if let Some(shifted_y) = lhs.line.0.checked_sub(1) {
                        perimeter_xy.push((shifted_y, lhs.line.1));
                    }
                }
                Direction::Up => {
                    assert!((lhs.dir == Direction::Right) || (lhs.dir == Direction::Left));
                    if let Some(shifted_x) = lhs.line.0.checked_sub(1) {
                        perimeter_yx.push((shifted_x, lhs.line.1));
                    }
                }
                Direction::Down => {
                    assert!((lhs.dir == Direction::Right) || (lhs.dir == Direction::Left));
                    if let Some(shifted_x) = lhs.line.0.checked_add(1) {
                        perimeter_yx.push((shifted_x, lhs.line.1));
                    }
                }
            }
        }

        let mut candidates = red_tiles
            .iter()
            .enumerate()
            .flat_map(|(idx, lhs)| {
                red_tiles
                    .iter()
                    .skip(idx.saturating_add(1))
                    .map(move |rhs| {
                        let diff = lhs.abs_diff(rhs);
                        let fluffed = Pos2D::new(diff.coordinates.map(|dim| dim + 1));
                        (fluffed.area(), lhs, rhs)
                    })
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();

        candidates.sort_unstable_by_key(|(area, _, _)| *area);

        green_tiles_yx.sort_unstable_by_key(|(idx, _)| *idx);
        green_tiles_xy.sort_unstable_by_key(|(idx, _)| *idx);
        perimeter_yx.sort_unstable_by_key(|(idx, _)| *idx);
        perimeter_xy.sort_unstable_by_key(|(idx, _)| *idx);

        println!("XY: {perimeter_xy:#?}");

        let mut valid_cand_iter = candidates
            .into_iter()
            .rev()
            .filter(|(_, lhs, rhs)| {
                println!("Test: {lhs}, {rhs}");
                let [lhs_x, lhs_y] = lhs.coordinates;
                let [rhs_x, rhs_y] = rhs.coordinates;

                let min_x = min(lhs_x, rhs_x);
                let max_x = max(lhs_x, rhs_x);
                let min_y = min(lhs_y, rhs_y);
                let max_y = max(lhs_y, rhs_y);

                let xy_lines = [(min_x, [min_y, max_y]), (max_x, [min_y, max_y])];
                let yx_lines = [(min_y, [min_x, max_x]), (max_y, [min_x, max_x])];

                let xy_overlap = xy_lines.into_iter().any(|line| {
                    let res = line_intersect(&perimeter_yx, &green_tiles_yx, &green_tiles_xy, line);
                    println!("{res}");
                    res
                });
                let yx_overlap = yx_lines.into_iter().any(|line| {
                    let res = line_intersect(&perimeter_xy, &green_tiles_xy, &green_tiles_yx, line);
                    println!("{res}");
                    res
                });

                (!xy_overlap) && (!yx_overlap)
            })
            .inspect(|(_, lhs, rhs)| println!("lhs, rhs: {lhs}, {rhs}"))
            .map(|(sum, _, _)| sum);

        println!("Part 2: {}", valid_cand_iter.next().unwrap());
    }
}
