use std::{collections::HashMap, iter::repeat_n, str::FromStr, string::ParseError};

use advent_rust_lib::read::input;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Waypoint {
    pub fn distance(&self, rhs: &Self) -> u8 {
        let rhs_spun = if self >= rhs {
            (*rhs as u8) + 6
        } else {
            *rhs as u8
        };

        rhs_spun - (*self as u8)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct InvalidWaypointChar(pub char);

impl TryFrom<char> for Waypoint {
    type Error = InvalidWaypointChar;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(InvalidWaypointChar(value)),
        }
    }
}

fn main() {
    let program = {
        let mut program = Vec::new();
        for line in input() {
            program.extend(line.chars().map(|c| Waypoint::try_from(c).unwrap()));
        }
        program.into_boxed_slice()
    };

    part1(&program);
    part2(&program);
}

fn walk<'a, I>(program: I) -> u64
where
    I: IntoIterator<Item = &'a Waypoint>,
{
    let mut pos = Waypoint::Red;
    let mut distance: u64 = 0;

    for step in program {
        distance += pos.distance(step) as u64;
        pos = *step;
    }

    distance
}

fn part1(program: &[Waypoint]) {
    println!("Part 1: {}", walk(program))
}

fn part2(program: &[Waypoint]) {
    let mut counts = [0; 6];

    for step in program {
        counts[*step as usize] += 1;
    }

    let optimal_arrangement = repeat_n(&Waypoint::Red, counts[0])
        .chain(repeat_n(&Waypoint::Violet, counts[5]))
        .chain(repeat_n(&Waypoint::Blue, counts[4]))
        .chain(repeat_n(&Waypoint::Green, counts[3]))
        .chain(repeat_n(&Waypoint::Yellow, counts[2]))
        .chain(repeat_n(&Waypoint::Orange, counts[1]));

    println!("Part 2: {}", walk(optimal_arrangement))
}
