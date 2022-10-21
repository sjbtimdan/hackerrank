use std::env;
use std::fs::File;
use std::io::{self, BufRead, Write};
use std::collections::HashSet;

/*
 * Complete the 'twoPluses' function below.
 * https://www.hackerrank.com/challenges/two-pluses/problem?isFullScreen=true
 * 
 * The function is expected to return an INTEGER.
 * The function accepts STRING_ARRAY grid as parameter.
 */

fn two_pluses(grid: &[String]) -> i32 {
  let x_max = grid[0].len();
  let y_max = grid.len();
  let grid = Grid::from_strings(grid);
  let mut plusses = vec![];
  for y in 0..y_max {
    for x in 0..x_max {
      if !grid.is_good(x, y) {
        continue;
      }
      let plusses_at_xy = grid.find_plusses(x, y);
      plusses_at_xy.iter().for_each(|p| plusses.push(p.clone()));
    }
  } 
  plusses.sort_by_key(|p| p.len());
  let mut best_score = 0;
  while plusses.len() > 1 {
    let largest = plusses.pop().unwrap();
    let next_largest_size = find_non_overlapping_score(&plusses, &largest);
    if next_largest_size.is_some() {
      let next_largest_size = next_largest_size.unwrap();
      let score = largest.len() * next_largest_size;
      if score > best_score {
        best_score = score;
      }
      }
  }
  best_score as i32
}

fn find_non_overlapping_score(plusses: &Vec<HashSet<usize>>, reference: &HashSet<usize>) -> Option<usize> {
  let non_overlapping = plusses.iter().rfind(|ps| reference.is_disjoint(ps));
  non_overlapping.map(|ps| ps.len())
}

struct Grid {
  rows: Vec<Vec<bool>>,
  x_size: usize,
}

impl Grid {
  fn from_strings(strs: &[String]) -> Grid {
    let rows = strs.iter().map(|row| row.chars().map(|c| c != 'B').collect::<Vec<_>>()).collect::<Vec<_>>();
    Grid { rows, x_size: strs[0].len() }
  }

  fn find_plusses(&self, x: usize, y: usize) -> Vec<HashSet<usize>> {
    let mut max_radius = *vec![x, y, self.x_size - x - 1, self.rows.len() - y - 1].iter().min().unwrap();
    if max_radius == 0 {
      return vec![HashSet::from([self.coord(x, y)])];
    }
    let mut r_left = 1;
    while r_left <= max_radius && self.is_good(x - r_left, y) {
      r_left += 1;
    }
    max_radius = max_radius.min(r_left - 1);
    let mut r_right = 1;
    while r_right <= max_radius && self.is_good(x + r_right, y) {
      r_right += 1;
    }
    max_radius = max_radius.min(r_right - 1);
    let mut r_up = 1;
    while r_up <= max_radius && self.is_good(x, y - r_up) {
      r_up += 1;
    }
    max_radius = max_radius.min(r_up - 1);
    let mut r_down = 1;
    while r_down <= max_radius && self.is_good(x, y + r_down) {
      r_down += 1;
    }
    max_radius = max_radius.min(r_down - 1);
    
    let mut plusses = vec![];
    let mut plus = HashSet::from([self.coord(x, y)]);
    for d in 1..=max_radius {
      plus.insert(self.coord(x - d, y));
      plus.insert(self.coord(x + d, y));
      plus.insert(self.coord(x, y - d));
      plus.insert(self.coord(x, y + d));
      plusses.push(plus.clone());
    }
    plusses
  }

  fn is_good(&self, x: usize, y: usize) -> bool {
    self.rows[y][x]
  }

  fn coord(&self, x: usize, y: usize) -> usize {
    y * self.x_size + x
  }
}

fn main() {
  let stdin = io::stdin();
  let mut stdin_iterator = stdin.lock().lines();

  let mut fptr = File::create(env::var("OUTPUT_PATH").unwrap()).unwrap();

  let first_multiple_input: Vec<String> = stdin_iterator.next().unwrap().unwrap()
      .split(' ')
      .map(|s| s.to_string())
      .collect();

  let n = first_multiple_input[0].trim().parse::<i32>().unwrap();

  let _m = first_multiple_input[1].trim().parse::<i32>().unwrap();

  let mut grid: Vec<String> = Vec::with_capacity(n as usize);

  for _ in 0..n {
    let grid_item = stdin_iterator.next().unwrap().unwrap();
    grid.push(grid_item);
  }

  let result = two_pluses(&grid);

  writeln!(&mut fptr, "{}", result).ok();
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sample_1() {
    let rows = [
      "BGBBGB".to_string(),
      "GGGGGG".to_string(),
      "BGBBGB".to_string(),
      "GGGGGG".to_string(),
      "BGBBGB".to_string(),
      "BGBBGB".to_string(),
    ];
    let grid = Grid::from_strings(&rows);

    assert_eq!(vec![HashSet::from([1, 6, 7, 8, 13])], grid.find_plusses(1, 1));
    assert_eq!(25, two_pluses(&rows));
  }

  #[test]
  fn sample_0() {
    let rows = [
      "GGGGGG".to_string(),
      "GBBBGB".to_string(),
      "GGGGGG".to_string(),
      "GGBBGB".to_string(),
      "GGGGGG".to_string(),
    ];
    let grid = Grid::from_strings(&rows);

    assert_eq!(vec![HashSet::from([10, 15, 16, 17, 22])], grid.find_plusses(4, 2));
    assert_eq!(5, two_pluses(&rows));
  }

  #[test]
  fn test_10() {
    let rows = [
      "GGGGGGGGGGGG".to_string(),
      "GB*GBBBBBBBG".to_string(),
      "GB*GBBBBBBBG".to_string(),
      "*****GGGGGGG".to_string(), // 36 - 40
      "GG*!GGGGGGGG".to_string(),
      "GG*!GGGGGGGG".to_string(),
      "G!!!!!GGGGGG".to_string(), // 73 - 77
      "GBG!BBBBBBBG".to_string(),
      "GBG!BBBBBBBG".to_string(),
      "GBGGBBBBBBBG".to_string(),
      "GGGGGGGGGGGG".to_string(),
      "GBGGBBBBBBBG".to_string(),
    ];

    assert_eq!(81, two_pluses(&rows));
  }
}