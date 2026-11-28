pub mod circle;

pun use circle::area;


pub mod rectangle {
    pub fn area(width: f64, height: f64) -> f64 {
        width * height
    }
}

pub mod auth {

    pub struct User {
        pub username: String,
        password: String,
    }

    impl User {
        pub fn new(username: String, password: String) -> Self {
            User { username, password }
        }
    }
}

fn thisISaFunction() {
    println!("This is a function in lib.rs");
}

pub mod mymod {
    pub fn printThatLine() {
        super::thisISaFunction();
    }
}
