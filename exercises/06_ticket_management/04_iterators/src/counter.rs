use std::iter::IntoIterator;

struct Counter {
    pub count: usize,
}

// we want our count to start at one, so let's add a new() method to help.
// This isn't strictly necessary, but is convenient. Note that we start
// `count` at zero, we'll see why in `next()`'s implementation below.
impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

// Then, we implement `Iterator` for our `Counter`:

impl Iterator for &mut Counter {
    // we will be counting with usize
    type Item = usize;

    // next() is the only required method
    fn next(&mut self) -> Option<Self::Item> {
        
        // Increment our count. This is why we started at zero.
        self.count += 1;

        // Check to see if we've finished counting or not.
        if self.count < 6 {
            Some(self.count)
        } else {
            None
        }
    }
}

// impl IntoIterator for Counter {
//     type Item = u32;
//     type IntoIter = Counter;
// 
//     fn into_iter(self) -> Self::IntoIter {
//         self
//     }
//     
// }

fn main () {
    let mut counter = Counter::new();
    
    // println!("{}", counter.next().unwrap());
    // println!("{}", counter.next().unwrap());
    // println!("{}", counter.next().unwrap());
    
    for i in &mut counter {
        println!("{}", i);
    }
    
    println!("{}", counter.count);

}