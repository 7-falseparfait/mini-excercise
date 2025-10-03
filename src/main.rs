use std::process::id;

struct Dimensions {
    base: f64,
    height: f64,
}
struct Product {
    id: u32,
    name: String,
    description: Option<String>,
    stock_count: Option<u32>,
}

struct UserProfile {
    user_id: u32,
    username: String,
    bio: Option<String>,
    suspended_until: Option<u64>,
}

impl UserProfile {
    fn is_active(&self) -> bool {
        match &self.suspended_until {
            Some(_num) => false,
            None => true,
        }
    }
    fn summary(&self) {
        println!("Username is {}", self.username);
        let user_name = self.username.clone();
        match self.bio.as_ref() {
            Some(bio) => println!("This is our Bio {}", bio),
            None => println!("{} has no bio", user_name),
        }
    }
}
impl Product {
    fn display_inventory(products: &[Product]) {
        for product in products {
            match product.description.as_ref() {
                Some(desc) => println!("we have a value for desc and the val is {} ", desc),
                None => println!("we dont have a dec"),
            }
            match product.stock_count {
                Some(num) => println!("We have this available in this quantity {}", num),
                None => println!("we dont have any at the moment"),
            }
        }
    }
}
enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Square(f64),
    Parallelogram(Dimensions),
    Triangle(Dimensions),
}
impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(rad) => 3.14159265359 * rad * rad,
            Shape::Rectangle { width, height } => width * height,
            Shape::Square(val) => val * val,
            Shape::Parallelogram(val) => val.base * val.height,
            Shape::Triangle(val) => 0.5 * val.base * val.height,
        }
    }
}

#[derive(Debug)]
struct Coordinates {
    x: i32,
    y: i32,
}

#[derive(Debug)]
enum Notification {
    UserLoggedIn(String),
    WindowResize(Coordinates),
    StatusUpdate(String),
    Quit,
}
impl Notification {
    fn process(&self) {
        match self {
            Notification::Quit => (),
            Notification::StatusUpdate(mes) => {
                println!("User Status Update {}", mes)
            }
            Notification::UserLoggedIn(mes) => {
                println!("User Logged In Message {}", mes)
            }
            Notification::WindowResize(cord) => {
                println!("User Logged In Message {cord:#?}")
            }
        }
    }
}

fn main() {
    let mut product_vec: Vec<Product> = Vec::new();

    product_vec.push(Product {
        id: 34,
        name: String::from("Bread"),
        description: Some(String::from("Bread, duhhh")),
        stock_count: None,
    });

    product_vec.push(Product {
        id: 23,
        name: String::from("Yam"),
        description: Some(String::from("new yam")),
        stock_count: Some(8),
    });
    product_vec.push(Product {
        id: 23,
        name: String::from("Bag"),
        description: Some(String::from("new Bag")),
        stock_count: Some(5),
    });

    Product::display_inventory(&product_vec);

    let circle = Shape::Circle(5.0);
    println!("The area of the circle is {}", circle.area());
    let rectangle: Shape = Shape::Rectangle {
        width: (45.6),
        height: (45.5),
    };
    let log_instring = String::from("Log in");
    println!("the area of the circle is {}", rectangle.area());

    let notif = Notification::StatusUpdate(log_instring);
    notif.process();
    let square = Shape::Square(56.2);
    println!("The area of the square is {}", square.area());

    let my_profile = UserProfile {
        user_id: 23,
        username: String::from("Osuji"),
        bio: None,
        suspended_until: Some(45),
    };
    let check_active = my_profile.is_active();
    my_profile.summary();
    println!("is active {}", check_active)
}
