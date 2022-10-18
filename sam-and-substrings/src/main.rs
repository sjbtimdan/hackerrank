use std::env;
use std::fs::File;
use std::io::{self, BufRead, Write};

// 1234
// 1 + 10 + 100 + 1000
// 2 + 20 + 200 + 2 + 20 + 200
// 3 + 30 + 3 + 30 + 3 + 30
// 4 + 4 + 4 + 4

fn substrings(n: &str) -> i32 {
  let digits = n.bytes().map(|b| u8_to_digit(b)).rev().collect::<Vec<_>>();
  let len = n.len();
  let modulo = 1_000_000_007;
  let mut sum = 0;
  let mut multiplier = 1;
  for (i, &digit) in digits.iter().enumerate() {
    sum = (sum + (multiplier * (len - i) * digit)) % modulo;
    multiplier = (multiplier * 10 + 1) % modulo;
  }
  sum as i32
}

#[inline]
fn u8_to_digit(c: u8) -> usize {
    (c as usize) - 48
}

fn main() {
    let stdin = io::stdin();
    let mut stdin_iterator = stdin.lock().lines();

    let mut fptr = File::create(env::var("OUTPUT_PATH").unwrap()).unwrap();

    let n = stdin_iterator.next().unwrap().unwrap();

    let result = substrings(&n);

    writeln!(&mut fptr, "{}", result).ok();
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn two_digits() {
    assert_eq!(23, substrings("16"));
  }

  #[test]
  fn three_digits() {
    assert_eq!(164, substrings("123"));
  }

  #[test]
  fn with_zeroes() {
    assert_eq!(231, substrings("203"));
  }

  #[test]
  fn test_case_1() {
    assert_eq!(445677619, substrings("972698438521"))
  }
}


