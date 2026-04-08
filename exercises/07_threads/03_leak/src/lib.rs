// TODO: Given a vector of integers, leak its heap allocation.
//  Then split the resulting static slice into two halves and
//  sum each half in a separate thread.
//  Hint: check out `Vec::leak`.

use std::thread;

pub fn sum(v: Vec<i32>) -> i32 {
    let x = Box::new(v);
    let slice: &'static mut Vec<i32> = Box::leak(x);

    let mid = slice.len()/2;

    let s1 = &slice[0..mid];
    let s2 = &slice[mid..slice.len()];

    let handle1 = std::thread::spawn(move || {
        let mut sum = 0;
        for val in s1 {
            sum = sum + val;
        }
        sum
    });

    let handle2 = std::thread::spawn(move || {
        let mut sum = 0;
        for val in s2 {
            sum = sum + val;
        }

        sum
    });

    let sum = handle1.join().unwrap() + handle2.join().unwrap();
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        assert_eq!(sum(vec![]), 0);
    }

    #[test]
    fn one() {
        assert_eq!(sum(vec![1]), 1);
    }

    #[test]
    fn five() {
        assert_eq!(sum(vec![1, 2, 3, 4, 5]), 15);
    }

    #[test]
    fn nine() {
        assert_eq!(sum(vec![1, 2, 3, 4, 5, 6, 7, 8, 9]), 45);
    }

    #[test]
    fn ten() {
        assert_eq!(sum(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), 55);
    }
}
