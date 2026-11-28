pub fn run() {}

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];

    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    largest
}



// E10.2 Define a Pair<T> { a: T, b: T }
// Implement a method cmp_display that prints the larger value
// but only for T: PartialOrd + Display.

#[derive(Debug)]
struct Pair<T> {
    a: T,
    b: T,
}

impl<T> Pair<T> {
    fn new(a: T, b: T) -> Self {
        Self { a, b }
    }
}

impl<T> Pair<T>
where
    T: PartialOrd + Display,
{
    fn cmp_display(&self) {
        if self.a > self.b {
            println!("Larger value: {}", self.a);
        } else {
            println!("Larger value: {}", self.b);
        }
    }
}