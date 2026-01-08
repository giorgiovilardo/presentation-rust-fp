---
marp: true
paginate: true
theme: rose-pine-moon
style: |
  .columns {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1rem;
  }
---

<!-- header: "" -->
# Functional Programming and Rust 101

Giorgio Vilardo
Voxy Hacking Fridays
July 25 2025

---

## Today's agenda

- Types and type systems: a gentle introduction
- Functional programming: the core ideas
- Rust design and principles
- Strongly typed FP: putting it all together

---

<!-- header: "Types and type systems: a gentle introduction" -->
## Types and type systems: a gentle introduction

A type system is a set of rules that assigns a "type" to data. It can prevent errors by ensuring that operations only happen on data they know how to handle. We can group type systems into two main families based on how they decide if a type is valid for an operation.

---

<div class="columns">
<div>

### Nominal typing

The most traditional form of static typing, seen in languages like Java or C#. A type is a subtype of another only if it is explicitly declared as such (`class Dog extends Animal`).

Two classes could have the exact same fields and methods, but if they don't share a declared ancestry, the type system sees them as completely unrelated.

</div>
<div>

### Structural typing

More modern systems move away from named hierarchies. Structural typing, used by languages like Go or TypeScript, says "if it walks like a duck and quacks like a duck, it's a duck."

Compatibility is determined by the type's shape or structure, not its name. If a function expects an object with a `name` property, you can pass it any object that has that property.

</div>
</div>

*Rust is technically a nominal language, but the lack of inheritance and the pervasive use of traits makes it similar to a structural language. Python is nominal, but being dynamic enables structural behaviour. Think of types in structural languages as "sets of things that can do X," which is far more flexible and powerful than rigid nominal hierarchies.*

---

<!-- header: "Functional programming: the core ideas" -->
## What is Functional Programming (FP from now on)?

It's a programming paradigm, just like OOP. It has roots in *"Lambda calculus"*, a mathematical modeling of computation. It prefers using functions as the basic building block for software. In the strongly typed version, it uses some other powerful abstractions to better encode the program logic.

A "functional" programming language is a PL that helps you develop in functional style. Some examples: Lisp, Scala, Haskell, Clojure, F#, Typescript/Javascript. Most languages today are starting to incorporate (or are designed from the start with) FP elements in them, like C#, Kotlin, Rust and Python.

---

## Is it helpful?

Yes. It's not a magical silver bullet like some people want you to believe, but applying FP techniques to your code WILL create safer, stronger, more debuggable, more easily understandable software. The basic techniques gives a lot of mileage, so knowing and applying them is definitely a good idea, but sometimes we need OOP/imperative styles; every paradigm has its strong points.

---

## Core principles

<div class="columns">
<div>

* Immutability
* Function totality
* High Order Functions
* Function purity

</div>
<div>

* Function composition
* Minimizing state
* Separation of data and behaviour

</div>
</div>

If you need to learn something today, the left column has the biggest impact with the least amount of effort!

---

### Immutability

Data should be immutable; if I pass something to a function, I'll get back a new thing, not the original one. Mutable state, specially if implicit, is an endless source of bugs, hidden changes, race conditions.

<div class="columns">
<div>

```rust
fn main() {
  let original_list = vec![1, 2, 3];
  let new_list: Vec<_> = original_list
      .iter()
      .map(|x| x * 2)
      .collect();

  assert_eq!(original_list, vec![1, 2, 3]);
  assert_eq!(new_list, vec![2, 4, 6]);
}
```

</div>
<div>

```rust
fn main() {
  // If I remove the mut,
  // does not compile
  let mut mutable_list = vec![];

  mutable_list.push(1);
  mutable_list.push(2);
  mutable_list.push(3);

  assert_eq!(mutable_list, vec![1, 2, 3]);
}
```

</div>
</div>

---

### Function totality

<div class="columns">
<div>

If a function has an output for every possible input, we're talking about a *total* function; otherwise it's a *partial* function. Total functions are awesome; they're easily testable and offer big guarantees for callesr.

```py
def partial_division(a, b):
    if b == 0:
      raise ValueError("div by 0")
    return a / b

def total_division(a, b):
    if b == 0:
      return ("error", "div by 0")
    return ("ok", a / b)
```

</div>
<div>

![Total function](image.png)

</div>
</div>

---

### High Order Functions

Functions are values, just like numbers or strings. This means they can be passed as arguments to other functions or be returned as results. Functions that operate on other functions are called High Order Functions. It's basically the Strategy pattern but with less ceremony, enabled by functions being values we can pass around (functions as first class citizens). The most known HOFs are `map, reduce, filter, flatMap` ...

<div class="columns">
<div>

```rust
fn apply_and_log(f: fn(i32) -> i32, x: i32) -> i32 {
    println!("Applying function to {}...", x);
    f(x)
}

fn square(n: i32) -> i32 { n * n }

fn main() {
    let result = apply_and_log(square, 10);
}
```

</div>
<div>

```rust
fn multiplier(mul: i32) -> impl Fn(i32) -> i32 {
    move |num| num * mul
}

fn main() {
    let doubler = multiplier(2);
    assert_eq!(doubler(5), 10);
    let tripler = multiplier(3);
    assert_eq!(tripler(5), 15);
}
```

</div>
</div>

---

### Function purity

A function is pure if it has no *side effects.* A side effect is an observable effect other than its primary effect of reading the value of its arguments and returning a value to the invoker of the operation. Example side effects include modifying a non-local variable, raising exceptions, performing IO. In the presence of side effects, a program's behaviour may depend on history; that is, the order of evaluation matters. A total function with no side effects is "referentially transparent".

Functional programming aims to minimize or eliminate side effects. The lack of side effects makes it easier to do *formal verification* of a program. Functional languages usually do not restrict side effects, but it is customary for programmers to avoid them.

*Side effects are useful things! We just want to properly account for them and keep them under control.*

---

### Function purity

<div class="columns">
<div>

```rust
// An impure function
fn calculate_final_price_impure(item_price: f64) -> f64 {
    println!("Fetching tax rate...");
    let tax_rate = fetch_tax_rate();
    item_price * (1.0 + tax_rate)
}
```

Refactor to purity:

```rust
// A pure function
// Deterministic, testable, predictable.
fn calculate_total(price: f64, tax_rate: f64) -> f64 {
  price * (1.0 + tax_rate)
}
```

</div>
<div>

```rust
// Impure Part: The "side-effectful" action.
// Its only job is to interact with the outside world.
fn fetch_current_tax_rate() -> f64 {
  println!("Fetching tax rate...");
  0.07 // The data from the outside world
}

fn main() {
  let item_price = 100.0;
  let current_tax = fetch_current_tax_rate();

  let final_price = calculate_total(item_price, current_tax);

  assert_eq!(final_price, 107.0);
}
```

</div>
</div>

---

### Function composition

A big word to explain a simple concept: imagine function signatures like this: `int -> str`, or `Database -> UserId -> User`, written only with types. Composition is the idea of "adding" many functions sequentially to create another function. It's just like Lego, to create a "workflow", or a data processing pipeline.

We might have these functions: `str -> int`, `int -> UserId`, `UserId -> User`, `User -> UserProfile`, `UserProfile -> UserName`, by composing them we might create a `str -> UserName` function.

Rust has no special support for function composition; it's just a useful technique to force you to think in data transformations and types.

---

### Minimizing state

Given how much we use functions, it's a bit difficult to keep state around unless using closures. Minimizing state is a better technique ~ pass everything and be explicit about it. Passing arguments might be boring, but there are tools for that, like partial application of functions (i.e. `partial()` in python's `functools`). In general if you need to pass too many arguments, your design might be improvable.

Really think when something is "state" or not; and in general, if it *REALLY* is state, try to keep it at the edge of your program (search "Functional Core, Imperative Shell" for more). OOP is better at handling state, while FP works better in the domain or inner part, to express pure business logic.

---

### Separation of data and behaviour

Instead of coupling data and its operations tightly within a single class, we treat them as separate concerns. Data is held in simple structures, and behaviour is defined in functions that operate on that data.

Polymorphism is not only granted by `is a` relationships like in Java (nominal relationships), but it can also be behaviour based (structural).

In Rust, *traits* are the perfect tool for this. A trait defines a shared behaviour that can be implemented for any data structure, allowing for powerful polymorphism without forcing the data and behaviour to live together. Python equivalent: `typing.Protocol`

---

### Separation of data and behaviour

<div class="columns">
<div>

```rust
// These structs only describe the shape
// of the data. No methods.
struct BlogPost {
    title: String,
    content: String,
}

struct Product {
    name: String,
    price: f64,
}

// This trait defines a behavior,
// but is separate from the data.
trait CanBeSummarized {
    fn summarize(&self) -> String;
}
```

</div>
<div>

```rust
// We implement the behavior
// for each data type.
impl CanBeSummarized for BlogPost {
    fn summarize(&self) -> String {
        format!("Blog Post: {}", self.title)
    }
}

impl CanBeSummarized for Product {
    fn summarize(&self) -> String {
        format!(
          "Product: {} - ${}",
          self.name,
          self.price
        )
    }
}

// This function operates on any
// data that has the `CanBeSummarized` behavior.
fn print_summary(item: &impl CanBeSummarized) {
    println!("{}", item.summarize());
}
```

</div>
</div>

---

<!-- header: "Rust design and principles" -->
## Rust design and principles - core principles

* Designed as a **safe** C++ replacement (yes, also in performance - yes it's fast)
  * Memory safety, correctness, soundness as [ilities](https://en.wikipedia.org/wiki/List_of_system_quality_attributes): "if it compiles, it runs"
* No garbage collection but also no manual memory management
  * Memory is managed at compile-time via `ownership` and `borrowing`
  * All data in Rust has a single owner; if owner goes out of scope, data is dropped
  * To use data without transferring ownership, you can "borrow" it, following strict rules enforced by the compiler that prevent simultaneous mutable access.
* Modern toolchain
  * `cargo` as a package manager and build tool, `clippy` as a linter, etc.
  * Massively helpful compiler with advanced error detection and correction
  * Cross compilation to native binaries (makes deployment EASY)

---

<!-- header: "Rust design and principles" -->
## Rust design and principles - language design

* Related to ML languages, but with much syntax; hard to learn, easy to forget
* Not strictly functional; promotes functional patterns
  * Immutability by default
  * Powerful enums, pattern matching, iterators
  *  Traits - polymorphism by behaviour
  * First class `Option` and `Result` monads
  * No exceptions, no inheritance, no classes, no nulls
  * Testing as a first class citizen; unit tests go in the same file of the code
* Can be very low level, but is also able to operate at a high level
  * Some low-levelness always leaks though, mostly due to the borrow checker

---

<!-- header: "Strongly typed FP: putting it all together" -->
## Strongly typed FP: putting it all together

FP techniques alone *will* improve your code in a very noticeable way, they will also change how you think about programming.

STFP goes the extra mile: it wants your code to be provably (actually proven: by the compiler) correct; uncrashable, basically. To do that, it needs a powerful type system and FP techniques. It’s about building software that encodes most - if not all - of its invariants into the types it uses: *make illegal states unrepresentable*. 

The new tools a powerful static type system will give us are enums (or sum types/discriminated unions), pattern matching, and monads.

---

### Some daily Python code

```py
class Payment:
    def __init__(self, method, card_number=None, paypal_email=None, crypto_addr=None):
        self.method = method
        self.card_number = card_number
        self.paypal_email = paypal_email
        self.crypto_addr = crypto_addr

def execute_transaction(payment: Payment):
    if payment.method == "credit_card":
        ...  # call stripe
    # elif and so on

# Valid state.
p1 = Payment("paypal", paypal_email="user@example.com")
# Oops, invalid state. Will it crash? Will it be readable when stored in the db?
p2 = Payment("crypto", paypal_email="user@example.com", crypto_addr="0xabc...")
```

---

### Rust version; now `enum` powered

```rust
// We reflect the domain and the business logic with types.
// A Rust enum is not a lookup table; it bundles the variant and its data together.
enum Payment {
    CreditCard { number: String, cvv2: u8 },
    PayPal { email: String },
    Crypto { address: String },
}

fn main() {
    // Valid state.
    let p1 = Payment::PayPal { email: "user@example.com".into() };

    // The same invalid state of the python version is now IMPOSSIBLE.
    // The program will not even compile.
    let p2 = Payment::Crypto {
        address: "foo".into(),
        email: "user@example.com".into(),
    };
}
```

---

### Pattern matching with `match`

```rust
fn process_payment(payment: &Payment) {
    match payment {
        Payment::CreditCard { number, .. } => {
            println!("Processing credit card ending in {}", &number[12..]);
            // Logic for credit cards...
        }
        Payment::PayPal { email } => {
            println!("Processing PayPal payment for {}", email);
            // Logic for PayPal...
        }
        Payment::Crypto { address } => {
            println!("Processing payment to address {}", address);
            // Logic for crypto...
        }
    }
}
```

---

### The superpower of pattern matching

Let's add a new type of payment: `BankTransfer`. Guess what happens.

```rust
enum Payment {
    CreditCard { number: String, cvv2: u8 },
    PayPal { email: String },
    Crypto { address: String },
    BankTransfer { iban: String },
}
```

---

### The compiler as a helpful colleague

```
error[E0004]: non-exhaustive patterns: `&Payment::BankTransfer { .. }` not covered
 --> src/main.rs:9:11
  |
9 |     match payment {
  |           ^^^^^^^ pattern `&Payment::BankTransfer { .. }` not covered
  |
note: `Payment` defined here
 --> src/main.rs:1:6
  |
1 | enum Payment {
  |      ^^^^^^^
...
5 |     BankTransfer { iban: String },
  |     ------------ not covered
  = note: the matched value is of type `&Payment`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
  |
21~         },
22+         &Payment::BankTransfer { .. } => todo!()
  |

For more information about this error, try `rustc --explain E0004`.
```

---

### Pattern matching is exhaustive!

If we forget to exhaust all the cases, the compiler throws an error. It seems like a toy example here, but it is EXTREMELY powerful. Refactor freely, something will break and you can fix it. Before it breaks prod.

```rust
fn process_payment(payment: &Payment) {
    match payment {
        // ... the other kinds
        Payment::BankTransfer { iban } => {
            println!("Sending big money to {}", iban);
        }
    }
}
```

---

### Why an ABC/interface isn't the same?

Isn't this the same as an ABC/interface? The critical difference is the closed-world assumption and the guarantees it provides.

With an enum, the set of variants is closed. The compiler knows every single possibility a `Payment` can be. This is what allows match to be exhaustive and guarantee that you've handled every case.

With inheritance, the set of subclasses is open. Anyone can add a new subclass later. This means the compiler can never guarantee that you've handled all possible payment types in a given function. The enum and match combination provides a level of compile-time proof and safety that is simply not available in the inheritance-based model.

---

### Polymorphism with traits

<div class="columns">
<div>

```rust
struct BlogPost {
    title: String,
    content: String,
}

struct Product {
    name: String,
    price: f64,
}

trait CanBeSummarized {
    fn summarize(&self) -> String;
}
```

</div>
<div>

```rust
impl CanBeSummarized for BlogPost {
    fn summarize(&self) -> String {
        format!("Blog Post: {}", self.title)
    }
}

impl CanBeSummarized for Product {
    fn summarize(&self) -> String {
        format!(
          "Product: {} - ${}",
          self.name,
          self.price
        )
    }
}

fn print_summary(item: &impl CanBeSummarized) {
    println!("{}", item.summarize());
}
```

---

### Again, why is this better than an ABC/interface?

Mostly for one big, giant reason: Rust traits can be implemented even on non-owned types, like types from the language, types from a library, types from a different bounded context you don't want to "contaminate" with other concerns.

```rust
impl CanBeSummarized for u32 {  // yeah, a number can be a UserRepository. Why not.
    fn summarize(&self) -> String {
        format!("I'm the number {}", self)
    }
}
```

Libraries can export traits, and we can implement those on our types.

Some important standard library traits: `Clone, Copy, PartialEq, Eq, PartialOrd, Ord, From, Into, TryFrom, TryInto, Debug, Display, Iterator, Drop, Default, Send, and Sync.` Some of these are automatically derivable (aka autoimplemented).

---

### Trait implementation, auto derivation

```rust
#[derive(Debug, Clone)]  // look ma, no impl block
struct BlogPost {
    title: String,
    content: String,
}

impl From<&str> for BlogPost {
    fn from(value: &str) -> Self {
        let first: Vec<&str> = value.split('|').collect();
        Self { title: first[0].to_string(), content: first[1].to_string(), }
    }
}

let post = BlogPost::from("titolo|contenuto");
println!("{:?}", post); // uses the Debug implementation which unlocks the :? formatter
let post_2: BlogPost = "some|text".into(); // Into is automatically derived from From
println!("{:?}", post_2);
```

---

### Enter the monads: `Result` and `Option`

Think of a monad as a context, a box in which a value lives. `Result<T, E>` represents a computation that can produce a value of type `T` or an error of type `E`. `Option<T>` represents a computation that can produce a value of type `T` or `None`.

<div class="columns">
<div>


```rust
enum DivisionError {
    DivisionByZero,
}

fn safe_division(a: f32, b: f32) -> Result<f32, DivisionError> {
    match b {
        0_f32 => Err(DivisionError::DivisionByZero),
        _ => Ok(a / b),
    }
}
```

</div>
<div>

```rust
fn safe_division(a: f32, b: f32) -> Option<f32> {
    match b {
        0_f32 => None,
        _ => Some(a / b),
    }
}
```

</div>
</div>

We can then operate on these values with HOFs like `map()`, which applies a function to the values inside the box, but only if the value is there. If you know JS `Promise`, you know monads.

---

```rust
enum DivisionError {
    DivisionByZero,
}

fn safe_division(a: f32, b: f32) -> Result<f32, DivisionError> {
    match b {
        0_f32 => Err(DivisionError::DivisionByZero),
        _ => Ok(a / b),
    }
}

fn main() {
    let foo = safe_division(3.00, 0.);
    let incbyhalf = foo.map(|num| num + 0.5);
    match incbyhalf {
        Ok(n) => println!("Result is {}", n),
        Err(_) => println!("div by zero :("),
    }
}
```

---

### Functional pipelines and Railway Oriented Programming

Imagine to be on a two track railway: one is the happy path, the other one you finish if you do a mistake on the happy path.

![alt text](image-1.png)

If we structure our data transformations as monad-powered functional pipelines, we can basically stop caring about errors if not at the periphery of our code. In this example, any failure on the green track sends us directly to the error track, which skips further processing. No need to check nulls, exceptions, anything. Just pure data transformations.

---

### Demo time

Goal: From an incoming web request, get a user's permission level.

Steps:
- Get the `user-id` header from the request (is it present?)
- Parse the ID into a number (what if I send `abc` as an id?)
- Look up the user in the database with that ID (does it exists?)
- Get the user's permission level

---

### The data

<div class="columns">
<div>

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
enum PermissionLevel { Admin, User, Guest, }

#[derive(Debug, Clone)]
struct User {
    id: u32,
    name: String,
    permission_level: PermissionLevel,
}

struct Request {
    headers: HashMap<String, String>,
}

#[derive(Debug)]
enum Error { MissingHeader, InvalidId, UserNotFound, }
```

</div>
<div>

```rust
struct Database {
    users: HashMap<u32, User>,
}

impl Database {
    fn new() -> Self {
        let mut users = HashMap::new();
        users.insert(
            1,
            User { id: 1,
                name: "Alice".into(),
                permission_level: PermissionLevel::Admin, },
        );
        // more...
        Self { users }
    }

    fn find_user_by_id(&self, id: u32) -> Result<User, Error> {
        self.users.get(&id).cloned().ok_or(Error::UserNotFound)
    }
}

```

</div>
</div>

---

### STFP: clear and refactorable.

```rust
fn get_permission_level_nested(request: &Request, db: &Database) {
    match request.headers.get("user-id") {
        Some(id_str) => {
            match id_str.parse::<u32>() {
                Ok(id) => {
                    match db.find_user_by_id(id) {
                        Ok(user) => { println!("  Success! Permission level: {:?}", user.permission_level); }
                        Err(e) => { println!("  Error finding user: {:?}", e); }
                    }
                }
                Err(_) => { println!("  Error: Header 'user-id' is not a valid number."); }
            }
        }
        None => { println!("  Error: Missing 'user-id' header."); }
    }
}
```

---

### I was trolling you

That code sucks. This is working with the monads directly, by going all the time inside the context to get the value, creating a terrible pyramid. We want our code to be beautiful, linear and on railways.

```rust
fn get_permission_level_pipeline(request: &Request, db: &Database) -> Result<PermissionLevel, Error> {
    // The logic reads like a linear recipe, where `?` handles any failure.
    let user_id_str = request.headers.get("user-id").ok_or(Error::MissingHeader)?;
    let user_id = user_id_str.parse::<u32>().map_err(|_| Error::InvalidId)?;
    let user = db.find_user_by_id(user_id)?;

    Ok(user.permission_level)
}
```

Much better. It's impossible to crash this code. I'm not kidding. We'll just `match` on the result of this function, and decide what to do. Intermediate code just needs to operate on the monad, with no interest of the inside value. `?` is syntax-sugar that reads "if you're an Error instance, return error, continue otherwise".

---

```rust
fn main() {
    // setup our fake data
    let db = Database::new();
    let mut headers = HashMap::new();
    headers.insert("user-id".to_string(), "1".to_string());
    let req1 = Request { headers };

    // this could be in a API controller
    match get_permission_level_pipeline(&req1, &db) {
        Ok(level) => println!("  Pipeline Success! Level: {:?}", level),
        Err(e) => println!("  Pipeline Error: {:?}", e),
    }
    // or return a 200 with data or a 400 with error, etc.

    // more cases...
}
```

<!--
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
    let req4 = Request { headers: HashMap::new() };

    get_permission_level_nested(&req4, &db);
    match get_permission_level_pipeline(&req4, &db) {
        Ok(level) => println!("  Pipeline Success! Level: {:?}", level),
        Err(e) => println!("  Pipeline Error: {:?}", e),
    }
}
-->

---

### Drawbacks

* Potential overtyping: type but do not type too much, otherwise you'll drown in constructors and destructuring (i.e. no `UserId`, just use `String`...no `StringLowerThan50Characters` for a `name` property...this one is debatable)
* You need to have a certain software design sensibility, probably better to work with the idea of bounded contexts already in mind, specially when working with `Result`, as you'll want to map error enums around, from the external context to your context
* You'll spend a lot of time working before it compiles
* You'll hit brickwalls like "how do I transform a `List<Option<T>>` into a `Option<List<T>>` without writing a ton of shitty code?"
  * Welcome to the black hole of monad transformers, `traverse`, etc.

---

## Wrapping it up - some precious resources

* [The Rust Programming Language](https://doc.rust-lang.org/book/)
* [Scott Wlaschin website, a goldmine for basic FP with no jargon](https://fsharpforfunandprofit.com/)
* [Functional Core, Imperative Shell - original](https://www.destroyallsoftware.com/screencasts/catalog/functional-core-imperative-shell)
* [Moving IO to the edges of your app: Functional Core, Imperative Shell - Scott Wlaschin's take](https://www.youtube.com/watch?v=P1vES9AgfC4)