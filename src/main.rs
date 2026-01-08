// basic

// fn main() {
//     println!("Hello, world!");
// }

// immutability

// fn main() {
//     let original_list = vec![1, 2, 3];
//     let new_list: Vec<_> = original_list.iter().map(|x| x * 2).collect();

//     assert_eq!(original_list, vec![1, 2, 3]);
//     assert_eq!(new_list, vec![2, 4, 6]);

//     let mut mutable_list = vec![];

//     mutable_list.push(1);
//     mutable_list.push(2);
//     mutable_list.push(3);

//     assert_eq!(mutable_list, vec![1, 2, 3]);
// }

// HOFs

// fn apply_and_log(f: fn(i32) -> i32, x: i32) -> i32 {
//     println!("Applying function to {}...", x);
//     f(x)
// }

// fn multiplier(mul: i32) -> impl Fn(i32) -> i32 {
//     move |num| num * mul
// }

// fn square(n: i32) -> i32 {
//     n * n
// }

// fn main() {
//     let result = apply_and_log(square, 10);

//     let doubler = multiplier(2);
//     assert_eq!(doubler(5), 10);
//     let tripler = multiplier(3);
//     assert_eq!(tripler(5), 15);
// }

// purity

// fn fetch_tax_rate() -> f64 {
//     0.07
// }

// fn calculate_final_price_impure(item_price: f64) -> f64 {
//     println!("Fetching tax rate...");
//     let tax_rate = fetch_tax_rate();
//     item_price * (1.0 + tax_rate)
// }

// fn calculate_total(price: f64, tax_rate: f64) -> f64 {
//     price * (1.0 + tax_rate)
// }

// fn calculate_total_fp(price: f64, tax_fetcher: impl Fn() -> f64) -> f64 {
//     price * (1.0 + tax_fetcher())
// }

// fn fetch_current_tax_rate() -> f64 {
//     println!("Fetching tax rate...");
//     0.07 // The data from the outside world
// }

// fn main() {
//     let item_price = 100.0;
//     let current_tax = fetch_current_tax_rate();

//     let final_price = calculate_total(item_price, current_tax);
//     let final_price_2 = calculate_total_fp(item_price, fetch_current_tax_rate);
//     let final_price_3 = calculate_total_fp(item_price, || 0.);

//     assert_eq!(calculate_final_price_impure(item_price), 107.0);
//     assert_eq!(final_price, 107.0);
//     assert_eq!(final_price_2, 107.0);
//     assert_eq!(final_price_3, 100.0);
// }

// separation of data and behaviour

// trait CanBeSummarized {
//     fn summarize(&self) -> String;
// }

// struct BlogPost {
//     title: String,
//     content: String,
// }

// impl CanBeSummarized for BlogPost {
//     fn summarize(&self) -> String {
//         format!("Blog Post: {}", self.title)
//     }
// }

// struct Product {
//     name: String,
//     price: f64,
// }

// impl CanBeSummarized for Product {
//     fn summarize(&self) -> String {
//         format!("Product: {} - ${}", self.name, self.price)
//     }
// }

// fn print_summary(item: &impl CanBeSummarized) {
//     println!("{}", item.summarize());
// }

// fn main() {
//     let blog_post = BlogPost {
//         content: "foo".to_string(),
//         title: "bar".to_string(),
//     };
//     let product = Product {
//         name: "p".to_string(),
//         price: 0.1,
//     };

//     print_summary(&blog_post);
//     print_summary(&product);
// }

// monads

// enum DivisionError {
//     DivisionByZero,
// }

// fn safe_division(a: f32, b: f32) -> Result<f32, DivisionError> {
//     match b {
//         0_f32 => Err(DivisionError::DivisionByZero),
//         _ => Ok(a / b),
//     }
// }

// fn safe_division_opt(a: f32, b: f32) -> Option<f32> {
//     match b {
//         0_f32 => None,
//         _ => Some(a / b),
//     }
// }

// fn main() {
//     let foo = safe_division(3.00, 0.);
//     let incbyhalf = foo.map(|num| num + 0.5);
//     match incbyhalf {
//         Ok(n) => println!("Result is {}", n),
//         Err(_) => println!("div by zero :("),
//     }

//     let fooo = safe_division_opt(3.00, 0.);
//     let incbyhalfo = fooo.map(|num| num + 0.5);
//     match incbyhalfo {
//         Some(n) => println!("Result is {}", n),
//         None => println!("div by zero :("),
//     }
// }

// final example

#![allow(warnings)]
use std::collections::HashMap;

// --- Data Models and Types ---

#[derive(Debug, Clone, PartialEq)]
enum PermissionLevel {
    Admin,
    User,
    Guest,
}

#[derive(Debug, Clone)]
struct User {
    id: u32,
    name: String,
    permission_level: PermissionLevel,
}

// Represents an incoming web request with headers.
struct Request {
    headers: HashMap<String, String>,
}

// A custom error enum to represent all possible failure points.
#[derive(Debug)]
enum Error {
    MissingHeader,
    InvalidId,
    UserNotFound,
}

// --- Fake Database Component ---

struct Database {
    users: HashMap<u32, User>,
}

impl Database {
    // Creates a new database with some pre-loaded users.
    fn new() -> Self {
        let mut users = HashMap::new();
        users.insert(
            1,
            User {
                id: 1,
                name: "Alice".into(),
                permission_level: PermissionLevel::Admin,
            },
        );
        users.insert(
            2,
            User {
                id: 2,
                name: "Bob".into(),
                permission_level: PermissionLevel::User,
            },
        );
        Self { users }
    }

    // A fallible function to find a user.
    fn find_user_by_id(&self, id: u32) -> Result<User, Error> {
        self.users.get(&id).cloned().ok_or(Error::UserNotFound)
    }
}

// --- The "Pyramid of Doom" Implementation ---

fn get_permission_level_nested(request: &Request, db: &Database) {
    println!("Attempting nested retrieval...");
    // 1. Check for the header.
    match request.headers.get("user-id") {
        Some(id_str) => {
            // 2. Try to parse the ID.
            match id_str.parse::<u32>() {
                Ok(id) => {
                    // 3. Try to find the user in the database.
                    match db.find_user_by_id(id) {
                        Ok(user) => {
                            println!("  Success! Permission level: {:?}", user.permission_level);
                        }
                        Err(e) => {
                            println!("  Error finding user: {:?}", e);
                        }
                    }
                }
                Err(_) => {
                    println!("  Error: Header 'user-id' is not a valid number.");
                }
            }
        }
        None => {
            println!("  Error: Missing 'user-id' header.");
        }
    }
}

// --- The Elegant Pipeline Implementation ---

fn get_permission_level_pipeline(
    request: &Request,
    db: &Database,
) -> Result<PermissionLevel, Error> {
    // The logic reads like a linear recipe, where `?` handles any failure.
    let user_id_str = request.headers.get("user-id").ok_or(Error::MissingHeader)?;
    let user_id = user_id_str.parse::<u32>().map_err(|_| Error::InvalidId)?;
    let user = db.find_user_by_id(user_id)?;

    Ok(user.permission_level)
}

// --- Main function to run the examples ---

fn main() {
    let db = Database::new();

    // --- Test Case 1: Successful run ---
    println!("--- 1. Successful Case ---");
    let mut headers = HashMap::new();
    headers.insert("user-id".to_string(), "1".to_string());
    let req1 = Request { headers };

    get_permission_level_nested(&req1, &db);
    match get_permission_level_pipeline(&req1, &db) {
        Ok(level) => println!("  Pipeline Success! Level: {:?}", level),
        Err(e) => println!("  Pipeline Error: {:?}", e),
    }

    // --- Test Case 2: Invalid ID ---
    println!("\n--- 2. Invalid ID Case ---");
    let mut headers = HashMap::new();
    headers.insert("user-id".to_string(), "not-a-number".to_string());
    let req2 = Request { headers };

    get_permission_level_nested(&req2, &db);
    match get_permission_level_pipeline(&req2, &db) {
        Ok(level) => println!("  Pipeline Success! Level: {:?}", level),
        Err(e) => println!("  Pipeline Error: {:?}", e),
    }

    // --- Test Case 3: User not found ---
    println!("\n--- 3. User Not Found Case ---");
    let mut headers = HashMap::new();
    headers.insert("user-id".to_string(), "99".to_string());
    let req3 = Request { headers };

    get_permission_level_nested(&req3, &db);
    match get_permission_level_pipeline(&req3, &db) {
        Ok(level) => println!("  Pipeline Success! Level: {:?}", level),
        Err(e) => println!("  Pipeline Error: {:?}", e),
    }

    // --- Test Case 4: Missing header ---
    println!("\n--- 4. Missing Header Case ---");
    let req4 = Request {
        headers: HashMap::new(),
    };

    get_permission_level_nested(&req4, &db);
    match get_permission_level_pipeline(&req4, &db) {
        Ok(level) => println!("  Pipeline Success! Level: {:?}", level),
        Err(e) => println!("  Pipeline Error: {:?}", e),
    }

    // --- Test Case 5: nested match ---
    get_permission_level_nested(&req4, &db);
    match get_permission_level_pipeline(&req4, &db) {
        Ok(level) => println!("  Pipeline Success! Level: {:?}", level),
        Err(e) => match e {
            // try to use rust lsp to do the `fill match arms` refactor
        },
    }
}
