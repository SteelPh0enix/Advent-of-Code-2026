use std::ops::{Add, Sub};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl TryFrom<char> for Waypoint {
    type Error = char;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        use Waypoint::*;
        match value {
            'r' => Ok(Red),
            'o' => Ok(Orange),
            'y' => Ok(Yellow),
            'g' => Ok(Green),
            'b' => Ok(Blue),
            'v' => Ok(Violet),
            other => Err(other),
        }
    }
}

impl Sub for Waypoint {
    type Output = i32;
    fn sub(self, rhs: Self) -> Self::Output {
        (self as i32) - (rhs as i32)
    }
}

impl Add for Waypoint {
    type Output = i32;
    fn add(self, rhs: Self) -> Self::Output {
        (self as i32) + (rhs as i32)
    }
}

impl Waypoint {
    fn char(self) -> char {
        use Waypoint::*;
        match self {
            Red => 'r',
            Orange => 'o',
            Yellow => 'y',
            Green => 'g',
            Blue => 'b',
            Violet => 'v',
        }
    }
}

const WAYPOINTS_PATTERN: [Waypoint; 6] = [
    Waypoint::Red,
    Waypoint::Orange,
    Waypoint::Yellow,
    Waypoint::Green,
    Waypoint::Blue,
    Waypoint::Violet,
];

// we need to solve following problem:
// given the input and the repeating waypoint pattern, we have to find out how many steps (assuming
// that moving between waypoints is one step) would it take to walk the input path.
// Waypoints are repeating, and path always starts with red, so for example the input of "ogrb"
// results in going from red to orange (1 step), orange to green (2 step), green to red (3 step),
// and red to blue (4 step) == 10 steps.

fn steps_between_waypoints(a: Waypoint, b: Waypoint) -> u32 {
    if b > a {
        // going from a = Red = 1 to b = Yellow = 3 takes 2 steps -> (3 - 1)
        (b - a) as u32
    } else if a > b {
        // going from a = Blue = 5 to b = Orange = 2 takes 3 steps -> (6 - (5 - 2))
        (WAYPOINTS_PATTERN.len() as u32) - ((a - b) as u32)
    } else {
        // wrap around always takes the `pattern length` steps
        WAYPOINTS_PATTERN.len() as u32
    }
}

fn calculate_distance_of_path(path: &[Waypoint]) -> u32 {
    path.iter()
        .scan(Waypoint::Red, |prev, &next| {
            let distance = steps_between_waypoints(*prev, next);
            *prev = next;
            Some(distance)
        })
        .sum()
}

fn main() {
    let input: Vec<Waypoint> = aoc_input::from_args()
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| {
            Waypoint::try_from(c).unwrap_or_else(|unexpected| {
                panic!("unexpected character in input: {}", unexpected)
            })
        })
        .collect();

    println!(
        "distance travelled: {} steps",
        calculate_distance_of_path(&input)
    );
}
