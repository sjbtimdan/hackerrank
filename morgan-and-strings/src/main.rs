use std::env;
use std::fs::File;
use std::io::{self, BufRead, Write};

/*
 * Complete the 'morganAndString' function below.
 *
 * The function is expected to return a STRING.
 * The function accepts following parameters:
 *  1. STRING a
 *  2. STRING b
 */

fn morgan_and_string(a: &str, b: &str) -> String {
  let mut result = vec![];
  let mut a = Vec::from_iter(a.chars().rev());
  let mut b = Vec::from_iter(b.chars().rev());
  while !a.is_empty() && !b.is_empty() {
    if a.last().unwrap() < b.last().unwrap() {
      result.push(a.pop().unwrap());
    } else if a.last().unwrap() > b.last().unwrap() {
      result.push(b.pop().unwrap());
    } else {
      handle_equal(&mut a, &mut b, &mut result)  
    };
  }
  a.iter().rev().for_each(|&c| result.push(c));
  b.iter().rev().for_each(|&c| result.push(c));
  String::from_iter(result.iter())
}

fn handle_equal(a: &mut Vec<char>, b: &mut Vec<char>, result: &mut Vec<char>) {
  let a_lt_b = if let Some((_, (&a_ch, &b_ch))) = a.iter().zip(b.iter())
    .enumerate()
    .find(|&(_, (&a_ch, &b_ch))| a_ch != b_ch) {
    a_ch < b_ch
  } else {
    false
  };
  let to_push = if a_lt_b {
    a.pop()
  } else {
    b.pop()
  };
  result.push(to_push.unwrap());
}

fn main() {
  let stdin = io::stdin();
  let mut stdin_iterator = stdin.lock().lines();
  let mut fptr = File::create(env::var("OUTPUT_PATH").unwrap()).unwrap();
  let t = stdin_iterator.next().unwrap().unwrap().trim().parse::<i32>().unwrap();

  for _ in 0..t {
    let a = stdin_iterator.next().unwrap().unwrap();
    let b = stdin_iterator.next().unwrap().unwrap();
    let result = morgan_and_string(&a, &b);
    writeln!(&mut fptr, "{}", result).ok();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn jack_daniel() {
    run_test("DAJACKNIEL", "JACK", "DANIEL");
  }

  #[test]
  fn abacaba() {
    run_test("AABABACABACABA", "ABACABA", "ABACABA");
  }

  #[test]
  fn equal() {
    run_test("BAABAC", "BAC", "BAA");
  }

  fn run_test(expected: &str, a: &str, b: &str) {
    assert_eq!(expected, morgan_and_string(a, b));
    assert_eq!(expected, morgan_and_string(b, a));
  }
}
