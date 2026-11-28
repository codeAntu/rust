use shapes::{auth::User, circle, rectangle};

fn main() {
    let radius = 5.0;
    let circle_area = circle::area(radius);
    println!("Area of the circle with radius {}: {}", radius, circle_area);

    let width = 4.0;
    let height = 6.0;
    let rectangle_area = rectangle::area(width, height);
    println!(
        "Area of the rectangle with width {} and height {}: {}",
        width, height, rectangle_area
    );

    let u = User::new(String::from("alice"), String::from("password123"));
    println!("Username: {}", u.username);
    // println!("Password: {}", u.password); // This line will cause a compilation error because `password` is private
}
