use std::env;
use std::fs::File;
use std::io::{self, BufRead, Write};

fn sherlock_and_anagrams(s: &str) -> i32 {
  let mut count = 0;  
  for str_len in 1..s.len() {
    for s1_start in 0..s.len() - str_len {
      let s1 = &s[s1_start..s1_start + str_len];
      let letter_counts = letter_counts(s1);
      for s2_start in s1_start + 1..s.len() - str_len + 1 {
        let s2 = &s[s2_start..s2_start + str_len]; 
        if is_anagram(letter_counts.clone(), s2) {
          count += 1;
        }
      }
    } 
  }
  count
}

fn letter_counts(s: &str) -> [usize; 26] {
  let mut counts = [0; 26];
  for index in s.chars().map(|ch| to_index(ch)) {
    counts[index] += 1;
  }
  counts 
}

fn is_anagram(mut letter_counts: [usize; 26], s: &str) -> bool {
    for index in s.chars().map(|ch| to_index(ch)) {
      if letter_counts[index] == 0 {
        return false;
      }
      letter_counts[index] -= 1;    
    }
    true
}

fn to_index(ch: char) -> usize {
  ch as usize - 97    
}

fn main() {
  let stdin = io::stdin();
  let mut stdin_iterator = stdin.lock().lines();
  let mut fptr = File::create(env::var("OUTPUT_PATH").unwrap()).unwrap();
  let q = stdin_iterator.next().unwrap().unwrap().trim().parse::<i32>().unwrap();
  for _ in 0..q {
    let s = stdin_iterator.next().unwrap().unwrap();
    let result = sherlock_and_anagrams(&s);
     writeln!(&mut fptr, "{}", result).ok();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sample_abcs() {
    assert_eq!(0, sherlock_and_anagrams("abcd"));
  }

  #[test]
  fn sample_abba() {
    assert_eq!(4, sherlock_and_anagrams("abba"));
  }

  #[test]
  fn sample_cdcd() {
    assert_eq!(5, sherlock_and_anagrams("cdcd"));
  }

  #[test]
  fn sample_ifailuhkqq() {
    assert_eq!(3, sherlock_and_anagrams("ifailuhkqq"));
  }

  #[test]
  fn sample_kkkk() {
    assert_eq!(10, sherlock_and_anagrams("kkkk"));
  }
}