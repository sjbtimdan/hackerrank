use std::env;
use std::fs::File;
use std::io::{self, BufRead, Write};

/*
 * Complete the 'boardCutting' function below.
 *
 * The function is expected to return an INTEGER.
 * The function accepts following parameters:
 *  1. INTEGER_ARRAY cost_y
 *  2. INTEGER_ARRAY cost_x
 */

fn board_cutting(costs_y: &[i32], costs_x: &[i32]) -> i32 {
  let modulo = 1_000_000_007;
  let count = costs_x.len() + costs_y.len();
  let mut costs_x = sorted(costs_x);
  let mut costs_y = sorted(costs_y);
  let mut num_horiz_slices = 1;
  let mut num_vert_slices = 1;
  let mut cost = 0;
  for _i in 0..count {
    let largest_cost_x = *costs_x.last().unwrap_or(&0);
    let largest_cost_y = *costs_y.last().unwrap_or(&0);
    let inc_cost;
    if largest_cost_x > largest_cost_y {
      costs_x.pop();
      inc_cost = largest_cost_x * num_vert_slices;
      num_horiz_slices += 1;
    } else {
      costs_y.pop();
      inc_cost = largest_cost_y * num_horiz_slices;
      num_vert_slices += 1;
    }
    cost = (cost + inc_cost % modulo) % modulo;
  }
  cost as i32
}

fn sorted(xs: &[i32]) -> Vec<u64> {
    let mut v = xs.to_vec().iter().map(|&x| x as u64).collect::<Vec<_>>();
    v.sort();
    v
}


fn main() {
  let stdin = io::stdin();
  let mut stdin_iterator = stdin.lock().lines();

  let mut fptr = File::create(env::var("OUTPUT_PATH").unwrap()).unwrap();

  let q = stdin_iterator.next().unwrap().unwrap().trim().parse::<i32>().unwrap();

  for _ in 0..q {
    let first_multiple_input: Vec<String> = stdin_iterator.next().unwrap().unwrap()
        .split(' ')
        .map(|s| s.to_string())
        .collect();

    let _m = first_multiple_input[0].trim().parse::<i32>().unwrap();

    let _n = first_multiple_input[1].trim().parse::<i32>().unwrap();

    let cost_y: Vec<i32> = stdin_iterator.next().unwrap().unwrap()
        .trim_end()
        .split(' ')
        .map(|s| s.to_string().parse::<i32>().unwrap())
        .collect();

    let cost_x: Vec<i32> = stdin_iterator.next().unwrap().unwrap()
        .trim_end()
        .split(' ')
        .map(|s| s.to_string().parse::<i32>().unwrap())
        .collect();

    let result = board_cutting(&cost_y, &cost_x);

    writeln!(&mut fptr, "{}", result).ok();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sample_0() {
    assert_eq!(4, board_cutting(&[1], &[2]));
  }

  #[test]
  fn sample_1() {
    assert_eq!(42, board_cutting(&[2, 1, 3, 1, 4], &[4, 1, 2]));
  }
}
