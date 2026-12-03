# Rust lessons

Revision notes built from the comments in this repo, checked against [The Rust Programming Language](https://doc.rust-lang.org/book/).

Each lesson has the rule, a short sample, and a link to the comment it came from. A **Correction** means the original comment was wrong or incomplete. The comments in the code have since been corrected, so the linked lines show the fixed text. The wording quoted here is the original. A few lessons come from code that had no comment (marked "no comment") because the neighbouring lessons need them.

Samples marked `compile_fail` are meant to be rejected, and the error code is in the block header or a comment. You can check every sample in this file with:

```sh
rustdoc --test --edition 2021 LESSONS.md
```

**Chapter numbers.** Folder names follow the 2024 book. The current book added an async chapter at 17, so your `17.x` is now chapter 18, `18.x` is 19, and `20` is 21. Links below go to the current book. The edition you used is close to the [1.77 copy](https://doc.rust-lang.org/1.77.0/book/).

## Contents

- [Start here: notes to unlearn](#start-here-notes-to-unlearn)
- [1. Basics](#1-basics): expressions, shadowing, labels and ranges
- [2. Ownership and borrowing](#2-ownership-and-borrowing): move, borrow rules, slices, partial moves, methods, `dbg!`
- [3. Enums and patterns](#3-enums-and-patterns): `Option`, `match`, patterns elsewhere
- [4. Collections](#4-collections): `Vec`, `String`, `HashMap`
- [5. Errors](#5-errors): `Result`, `?`, validating constructors
- [6. Generics and lifetimes](#6-generics-and-lifetimes)
- [7. Closures and iterators](#7-closures-and-iterators)
- [8. Testing](#8-testing)
- [9. Smart pointers](#9-smart-pointers): `Box`, `Deref`, `Drop`, `Rc`, `RefCell`, `Weak`
- [10. Concurrency](#10-concurrency): threads, channels, `Arc<Mutex<T>>`, thread pool
- [11. Trait objects and the state pattern](#11-trait-objects-and-the-state-pattern)
- [Self-test](#self-test)
- [Code in this repo to fix](#code-in-this-repo-to-fix)
- [Book topics with no code here](#book-topics-with-no-code-here)

## Start here: notes to unlearn

| Your original comment | What is true | Lesson |
| --- | --- | --- |
| A string literal is stored on the stack ([4.1:7](4.1/ownership/src/main.rs#L7)) | The text is in the compiled binary. The `&'static str` (pointer and length) is on the stack. | [2.3](#23-slices-and-str) |
| Using `s1` after `let s2 = s1` is a double free error ([4.1:11](4.1/ownership/src/main.rs#L11)) | It is a "borrow of moved value" compile error. Moving is how Rust prevents the double free. | [2.1](#21-move-clone-copy) |
| Can't mix `&` and `&mut` in the same scope ([4.3:56](4.3/slice/src/main.rs#L56)) | You can, if the shared reference is not used again after the `&mut` is created. | [2.2](#22-borrowing-rules) |
| `dbg!` borrows and returns the value ([5.2:38](5.2/example_program/src/main.rs#L38)) | `dbg!` takes ownership and returns it. Your comment at line 27 is right. | [2.6](#26-println-borrows-dbg-takes-ownership) |
| Catch all with `_` or `_other` ([6.2:24](6.2/match-control-flow/src/main.rs#L24)) | `_` binds nothing. `_other` is a variable and can move the value. | [3.2](#32-match-is-exhaustive) |
| `push` will reallocate ([8.1:37](8.1/vectors/src/main.rs#L37)) | It might, when capacity runs out. The borrow checker rejects it either way. | [4.1](#41-vec) |
| `?` works the same way as `match` ([9.2:31](9.2/propagating-errors/src/main.rs#L31)) | Almost. `?` also converts the error with `From`. | [5.2](#52-the--operator) |
| `string2` must live to the end of the inner scope ([10.2:19](10.2/lifetimes/src/main.rs#L19)) | It must live to the end of the **outer** scope, where `result` is used. | [6.2](#62-lifetimes) |
| `_c` and `_d` drop after this line ([15.3:19](15.3/drop-trait/src/main.rs#L19)) | They drop at the end of `main`, in reverse order. Shadowing `_d` does not drop it. | [9.3](#93-drop) |
| `sleep` stops the main thread ([16.1:7](16.1/threads/src/main.rs#L7)) | `sleep` pauses the thread that calls it, here the spawned one. | [10.1](#101-spawn-and-join) |
| Rust will compile if we use `Rc` ([16.3:6](16.3/shared-state/src/main.rs#L6)) | It will not. `Rc` is not `Send`. | [10.4](#104-arcmutext) |
| The mutex is borrowed by the first thread ([16.3:8](16.3/shared-state/src/main.rs#L8)) | It is moved into the first thread's closure. | [10.4](#104-arcmutext) |
| `/sleep` blocks the server for 5 seconds ([20:32](20/hello/src/main.rs#L32)) | True before the thread pool. Now it blocks one of 4 workers. | [10.5](#105-thread-pool) |

## 1. Basics

### 1.1 Expressions and statements

A block evaluates to its last expression. A semicolon turns that expression into a statement, so the block evaluates to `()`.

```rust
fn plus_one(x: i32) -> i32 {
    x + 1 // no semicolon: this is the return value
}

fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    assert_eq!(y, 4);
    assert_eq!(plus_one(5), 6);

    // `if` is an expression too.
    let label = if y > 3 { "big" } else { "small" };
    assert_eq!(label, "big");
}
```

Adding the semicolon breaks the return type:

```rust,compile_fail,E0308
fn plus_one(x: i32) -> i32 {
    x + 1; // E0308 mismatched types: expected `i32`, found `()`
}
```

Assignment has no useful value, so `x = y = 6` does not set both to 6.

From [3.3:30](3.3/functions/src/main.rs#L30), [3.3:35](3.3/functions/src/main.rs#L35). Book: [3.3](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html).

### 1.2 Shadowing and parsing input

`let` with an existing name makes a new variable, so the type can change. `mut` allows a new value but keeps the type. `parse` needs to know the target type.

```rust
fn main() {
    let guess = String::from("42\n");
    let guess: u32 = match guess.trim().parse() { // trim drops the newline from read_line
        Ok(n) => n,
        Err(_) => 0, // in the guessing game loop this arm is `continue`
    };
    assert_eq!(guess, 42);
}
```

Replacing `.expect(...)` with `match` turns a crash into handled input.

From [2:27](2/guess_game/src/main.rs#L27). Book: [2](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html).

### 1.3 Loop labels and ranges

`break` exits the innermost loop unless you name a label. `1..4` excludes 4, and `1..=4` includes it.

```rust
fn main() {
    let mut count = 0;
    'outer: loop {
        loop {
            if count == 2 {
                break 'outer;
            }
            break;
        }
        count += 1;
    }
    assert_eq!(count, 2);

    let countdown: Vec<i32> = (1..4).rev().collect();
    assert_eq!(countdown, [3, 2, 1]);

    // `loop` can return a value through break.
    let mut n = 0;
    let found = loop {
        n += 1;
        if n * n > 50 {
            break n;
        }
    };
    assert_eq!(found, 8);
}
```

From [3.5:3](3.5/multiple_loops/src/main.rs#L3), [3.5:52](3.5/multiple_loops/src/main.rs#L52). Book: [3.5](https://doc.rust-lang.org/book/ch03-05-control-flow.html).

## 2. Ownership and borrowing

### 2.1 Move, clone, Copy

Each value has one owner. Assigning or passing a `String` copies its pointer, length, and capacity, then invalidates the old variable. That is a move. `clone` copies the heap data. `Copy` types (integers, floats, `bool`, `char`, shared references, and tuples or arrays made only of `Copy` types) are duplicated and stay valid.

```rust
fn takes(s: String) -> usize {
    s.len()
} // s is dropped here

fn main() {
    let s1 = String::from("hello");
    let mut s2 = s1.clone(); // separate heap data
    s2.push_str(", world!");
    assert_eq!(s1, "hello");

    assert_eq!(takes(s1), 5); // s1 moved, unusable from here

    let x = 5;
    let y = x; // i32 is Copy
    assert_eq!(x + y, 10);
}
```

```rust,compile_fail,E0382
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;
    println!("{s1}"); // E0382 borrow of moved value
}
```

**Correction.** Your comment calls this a "double free" error. A double free is what would happen if both variables freed the same heap memory. Invalidating `s1` prevents it.

From [4.1:11](4.1/ownership/src/main.rs#L11), [4.1:36](4.1/ownership/src/main.rs#L36), [4.1:54](4.1/ownership/src/main.rs#L54). Book: [4.1](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html).

### 2.2 Borrowing rules

At any time you can have either one `&mut` or any number of `&` to a value. A reference lasts from its creation to its **last use**, which can be earlier than the closing brace. References must never outlive the value.

```rust
fn change(s: &mut String) {
    s.push_str(", world!");
}

fn main() {
    let mut s = String::from("hello");

    let r1 = &s;
    let r2 = &s;
    println!("{r1} {r2}"); // last use of r1 and r2

    change(&mut s); // allowed
    assert_eq!(s, "hello, world!");
}
```

```rust,compile_fail,E0502
fn main() {
    let mut s = String::from("hello");
    let r1 = &s;
    let r2 = &mut s; // E0502: r1 is still used below
    println!("{r1} {r2}");
}
```

Two live `&mut` borrows give E0499. Returning a reference to a local is rejected too, so return the owned value:

```rust
fn no_dangle() -> String {
    let s = String::from("hello");
    s // ownership moves out, nothing is freed
}

fn main() {
    assert_eq!(no_dangle(), "hello");
}
```

This rule prevents data races at compile time.

From [4.2:26](4.2/references_and_borrowing/src/main.rs#L26), [4.2:46](4.2/references_and_borrowing/src/main.rs#L46), [4.2:60](4.2/references_and_borrowing/src/main.rs#L60). Book: [4.2](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html).

### 2.3 Slices and `&str`

A slice borrows part of a collection, so the compiler stops you from changing the owner while the slice is in use. Your `first_word_1` returned a plain `usize`, which stayed 5 after `s.clear()`. Take `&str` as a parameter: it accepts `&String`, slices, and literals.

```rust
fn first_word(s: &str) -> &str {
    for (i, &b) in s.as_bytes().iter().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let owned = String::from("hello world");
    assert_eq!(first_word(&owned), "hello"); // &String coerces to &str
    assert_eq!(first_word(&owned[6..]), "world");
    assert_eq!(first_word("hello world"), "hello");
}
```

```rust,compile_fail,E0502
fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s);
    s.clear(); // E0502: clear needs &mut while word is still used
    println!("{word}");
}
```

| Type | Owns data | Text is in | Mutable |
| --- | --- | --- | --- |
| `String` | yes | heap | with `mut` |
| `&str` from a `String` | no | that heap buffer | no |
| `&'static str` literal | no | the binary | no |

**Correction.** The error depends on `word` being used after `clear`. Delete the `println!` and the code compiles, even in the same scope.

From [4.1:7](4.1/ownership/src/main.rs#L7), [4.3:21](4.3/slice/src/main.rs#L21), [4.3:55](4.3/slice/src/main.rs#L55), [4.3:105](4.3/slice/src/main.rs#L105). Book: [4.3](https://doc.rust-lang.org/book/ch04-03-slices.html).

### 2.4 Struct update syntax and partial moves

`..user1` moves the remaining non-`Copy` fields. After that `user1` cannot be used as a whole, but fields that were not moved still work.

```rust
struct User {
    active: bool,
    username: String,
    email: String,
}

fn main() {
    let user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
    };
    let user2 = User {
        email: String::from("another@example.com"),
        ..user1 // moves username, copies active
    };

    assert!(user1.active); // Copy field
    assert_eq!(user1.email, "someone@example.com"); // never moved
    assert_eq!(user2.username, "someusername123");
    assert!(user2.active && user2.email.starts_with("another"));
    // user1.username is gone: E0382
}
```

Your [5.1/init_structs](5.1/init_structs/src/main.rs#L16) does not compile for this reason: `user2` moves `username`, then `user3` needs it through `..user1`.

A struct that holds `&str` needs a lifetime parameter, which is why the version at [5.1/ownership:1](5.1/ownership/src/main.rs#L1) fails. Own a `String`, or write `struct User<'a> { username: &'a str }`.

From [5.1/init_structs:23](5.1/init_structs/src/main.rs#L23). Book: [5.1](https://doc.rust-lang.org/book/ch05-01-defining-structs.html).

### 2.5 Methods and associated functions

| Receiver | Meaning | Caller keeps the value |
| --- | --- | --- |
| `&self` | read | yes |
| `&mut self` | change | yes |
| `self` | consume | no |
| none | associated function, called with `Type::name()` | not applicable |

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn square(size: u32) -> Self { // Self is Rectangle
        Self { width: size, height: size }
    }
    fn area(&self) -> u32 {
        self.width * self.height
    }
    fn grow(&mut self, by: u32) {
        self.width += by;
    }
    fn into_dimensions(self) -> (u32, u32) {
        (self.width, self.height)
    }
}

fn main() {
    let mut r = Rectangle::square(3);
    r.grow(1); // Rust writes (&mut r).grow(1) for you
    assert_eq!(r.area(), 12);
    assert_eq!(r.into_dimensions(), (4, 3)); // r is moved
}
```

From [5.3:10](5.3/methods/src/main.rs#L10), [5.3:20](5.3/methods/src/main.rs#L20), [5.3:54](5.3/methods/src/main.rs#L54). Book: [5.3](https://doc.rust-lang.org/book/ch05-03-method-syntax.html).

### 2.6 `println!` borrows, `dbg!` takes ownership

`dbg!` prints the file, line, expression, and value to stderr, then returns the value. Pass a reference to keep the original.

```rust
#[derive(Debug)] // needed for {:?}, {:#?} and dbg!
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let scale = 2;
    let r = Rectangle {
        width: dbg!(30 * scale), // takes the value and hands it back
        height: 50,
    };
    println!("{r:?}"); // borrows
    dbg!(&r); // takes the reference, r survives
    let r = dbg!(r); // takes r, returns it
    assert_eq!(r.width + r.height, 110);
}
```

From [5.2:24](5.2/example_program/src/main.rs#L24), [5.2:27](5.2/example_program/src/main.rs#L27), [5.2:38](5.2/example_program/src/main.rs#L38). Book: [5.2](https://doc.rust-lang.org/book/ch05-02-example-structs.html).

## 3. Enums and patterns

### 3.1 `Option`

Rust has no null. `Option<i8>` and `i8` are different types, so you must handle `None` before using the value. `unwrap` and `expect` panic on `None`.

```rust
fn main() {
    let x: i8 = 5;
    let y: Option<i8> = Some(5);
    let none: Option<i8> = None;

    assert_eq!(x + y.unwrap_or(0), 10);
    assert_eq!(none.unwrap_or(0), 0);
    assert_eq!(y.map(|v| v + 1), Some(6));

    if let Some(v) = y {
        assert_eq!(v, 5);
    }

    // let-else: bind the value or leave the function. Stable since Rust 1.65.
    let Some(v) = y else { return };
    assert_eq!(v, 5);
}
```

```rust,compile_fail,E0277
fn main() {
    let x: i8 = 5;
    let y: Option<i8> = Some(5);
    let sum = x + y; // E0277 cannot add `Option<i8>` to `i8`
}
```

From [6.1:4](6.1/enums/src/main.rs#L4), [6.3:13](6.3/if-let-control-flow/src/main.rs#L13). Book: [6.1](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html), [6.3](https://doc.rust-lang.org/book/ch06-03-if-let.html).

### 3.2 `match` is exhaustive

Arms must cover every case, and the first matching arm wins. An arm can bind data held in a variant.

```rust
enum Coin {
    Penny,
    Quarter(String),
}

fn cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Quarter(state) => {
            println!("quarter from {state}");
            25
        }
    }
}

fn main() {
    assert_eq!(cents(&Coin::Penny), 1);
    assert_eq!(cents(&Coin::Quarter(String::from("Alaska"))), 25);

    let roll = 9;
    let action = match roll {
        3 => String::from("add hat"),
        7 => String::from("remove hat"),
        other => format!("move {other}"), // binds the value
    };
    assert_eq!(action, "move 9");
}
```

**Correction.** `_` and `_other` are different. `_` binds nothing. `_other` is a normal variable that does not warn when unused, so it can move the value:

```rust
fn main() {
    let a = Some(String::from("kept"));
    if let Some(_) = a {}
    assert!(a.is_some()); // a was not moved

    let b = Some(String::from("moved"));
    if let Some(_s) = b {}
    // using b here is E0382: the String moved into _s
}
```

From [6.2:24](6.2/match-control-flow/src/main.rs#L24), [6.2:88](6.2/match-control-flow/src/main.rs#L88). Book: [6.2](https://doc.rust-lang.org/book/ch06-02-match.html).

### 3.3 Patterns elsewhere (no comment)

`let`, `for`, and function parameters need irrefutable patterns, which always match. `if let` and `while let` are for refutable ones. A name inside a pattern is a **new** variable that shadows any outer one.

```rust
fn describe(&(x, y): &(i32, i32)) -> String { // pattern in a parameter
    format!("({x}, {y})")
}

fn main() {
    let mut stack = vec![1, 2, 3];
    let mut popped = vec![];
    while let Some(top) = stack.pop() {
        popped.push(top);
    }
    assert_eq!(popped, [3, 2, 1]);
    assert_eq!(describe(&(3, 5)), "(3, 5)");

    let x = Some(5);
    let y = 10;
    let shadowed = match x {
        Some(y) => y, // new y, matches any Some
        None => 0,
    };
    assert_eq!(shadowed, 5);

    let guarded = match x {
        Some(n) if n == y => "equals outer y", // a guard can compare with outer y
        Some(1..=5) => "1 to 5",
        _ => "other",
    };
    assert_eq!(guarded, "1 to 5");
}
```

From [18.1](18.1/pattern-matching/src/main.rs#L6). Book: [19.1](https://doc.rust-lang.org/book/ch19-01-all-the-places-for-patterns.html), [19.2](https://doc.rust-lang.org/book/ch19-02-refutability.html), [19.3](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html).

## 4. Collections

### 4.1 `Vec`

`v[i]` panics when out of range. `v.get(i)` returns an `Option`. `for i in &mut v` needs `*i` to change the element.

```rust
fn main() {
    let mut v = vec![100, 32, 57];
    assert_eq!(v.get(100), None); // v[100] would panic

    for i in &mut v {
        *i += 50;
    }
    assert_eq!(v, [150, 82, 107]);
}
```

```rust,compile_fail,E0502
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4); // E0502: push might reallocate and leave `first` dangling
    println!("{first}");
}
```

**Correction.** `push` reallocates only when capacity runs out. The borrow checker rejects this regardless, because `push` takes `&mut v`.

From [8.1:28](8.1/vectors/src/main.rs#L28), [8.1:37](8.1/vectors/src/main.rs#L37), [8.1:49](8.1/vectors/src/main.rs#L49). Book: [8.1](https://doc.rust-lang.org/book/ch08-01-vectors.html).

### 4.2 `String` and UTF-8

`String` wraps `Vec<u8>`. `len` counts bytes. Range indices are byte offsets and panic if they split a character. `s[0]` does not compile.

```rust
fn main() {
    let hello = "Здравствуйте";
    assert_eq!(hello.len(), 24); // bytes
    assert_eq!(hello.chars().count(), 12);
    assert_eq!(&hello[0..4], "Зд"); // 2 bytes per letter
    assert_eq!(hello.get(0..1), None); // &hello[0..1] would panic

    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; // add(self, &str): s1 moves, s2 is borrowed
    assert_eq!(s3, "Hello, world!");

    let joined = format!("{s2}-{s3}"); // borrows both
    assert_eq!(joined, "world!-Hello, world!");
}
```

From [8.2:11](8.2/string/src/main.rs#L11), [8.2:23](8.2/string/src/main.rs#L23), [8.2:41](8.2/string/src/main.rs#L41). Book: [8.2](https://doc.rust-lang.org/book/ch08-02-strings.html).

### 4.3 `HashMap`

`insert` moves owned keys and values, and replaces an existing value. `entry(k).or_insert(v)` inserts only if missing and returns `&mut V`. Iteration order is arbitrary.

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Blue"), 25); // replaces
    scores.entry(String::from("Blue")).or_insert(50); // key exists, no effect

    // get gives Option<&i32>, copied gives Option<i32>
    assert_eq!(scores.get("Blue").copied().unwrap_or(0), 25);
    assert_eq!(scores.get("Red").copied().unwrap_or(0), 0);

    let mut counts = HashMap::new();
    for word in "hello world wonderful world".split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    assert_eq!(counts["world"], 2);
}
```

From [8.3:9](8.3/hash-map/src/main.rs#L9), [8.3:18](8.3/hash-map/src/main.rs#L18), [8.3:35](8.3/hash-map/src/main.rs#L35), [8.3:56](8.3/hash-map/src/main.rs#L56). Book: [8.3](https://doc.rust-lang.org/book/ch08-03-hash-maps.html).

## 5. Errors

### 5.1 Handling `Result`

Use `match` or `unwrap_or_else` when you can recover. Use `expect` with a message when failure is a bug. `unwrap` is `expect` without your message.

```rust,no_run
use std::{fs::File, io::ErrorKind};

fn main() {
    let _file = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("hello.txt").expect("should be able to create hello.txt")
        } else {
            panic!("Problem opening the file: {error:?}");
        }
    });
}
```

From [9.2/errors:11](9.2/errors/src/main.rs#L11), [9.2/errors:36](9.2/errors/src/main.rs#L36). Book: [9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html).

### 5.2 The `?` operator

`?` unwraps `Ok` or returns early with the `Err`. The enclosing function must return a compatible type such as `Result` or `Option`.

**Correction.** Unlike your hand-written `match`, `?` calls `From::from` on the error. That lets one function return several error types, which is why `run` in minigrep returns `Box<dyn Error>`.

```rust
use std::{error::Error, num::ParseIntError};

#[derive(Debug)]
enum AppError {
    BadNumber(ParseIntError),
}

impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::BadNumber(e)
    }
}

fn double(s: &str) -> Result<i32, AppError> {
    let n: i32 = s.parse()?; // ParseIntError becomes AppError
    Ok(n * 2)
}

fn sum(a: &str, b: &str) -> Result<f64, Box<dyn Error>> {
    Ok(a.parse::<i32>()? as f64 + b.parse::<f64>()?) // two error types
}

fn last_char_of_first_line(s: &str) -> Option<char> {
    s.lines().next()?.chars().last() // ? on Option
}

fn main() {
    assert_eq!(double("21").unwrap(), 42);
    let Err(AppError::BadNumber(e)) = double("x") else { panic!() };
    println!("{e}");
    assert_eq!(sum("1", "0.5").unwrap(), 1.5);
    assert!(sum("1", "x").is_err());
    assert_eq!(last_char_of_first_line("ab\nc"), Some('b'));
}
```

From [9.2/propagating:31](9.2/propagating-errors/src/main.rs#L31), [9.2/propagating:40](9.2/propagating-errors/src/main.rs#L40), [minigrep lib:10](12/minigrep/src/lib.rs#L10). Book: [9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html).

### 5.3 Exiting `main` cleanly

Print errors to stderr with `eprintln!` and exit with a nonzero code. Use `unwrap_or_else` when you need the success value, and `if let Err` when success is `()`.

```rust
use std::process;

fn build(args: &[&str]) -> Result<String, &'static str> {
    args.first().map(|s| s.to_string()).ok_or("Didn't get a query string")
}

fn run(query: &str) -> Result<(), String> {
    println!("searching for {query}");
    Ok(())
}

fn main() {
    let query = build(&["needle"]).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });
    if let Err(e) = run(&query) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}
```

From [minigrep main:6](12/minigrep/src/main.rs#L6), [minigrep main:14](12/minigrep/src/main.rs#L14). Book: [12.3](https://doc.rust-lang.org/book/ch12-03-improving-error-handling-and-modularity.html).

### 5.4 Validating constructors (no comment)

Keep the field private and check it in `new`. Any code that receives a `Guess` can rely on the range. Panic for caller bugs, return `Result` for expected bad input.

```rust
mod guess {
    pub struct Guess {
        value: i32, // private outside this module
    }

    impl Guess {
        pub fn new(value: i32) -> Result<Guess, String> {
            if !(1..=100).contains(&value) {
                return Err(format!("must be between 1 and 100, got {value}"));
            }
            Ok(Guess { value })
        }
        pub fn value(&self) -> i32 {
            self.value
        }
    }
}

fn main() {
    assert_eq!(guess::Guess::new(100).unwrap().value(), 100);
    assert!(guess::Guess::new(200).is_err());
}
```

From [9.3](9.3/panic/src/main.rs#L14). Book: [9.3](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html).

## 6. Generics and lifetimes

### 6.1 Generics (no comment)

Type parameters on `impl<...>` belong to the struct. Parameters on the method belong to that call. The compiler generates one copy per concrete type (monomorphization), so there is no runtime cost. Trait bounds say what `T` can do.

```rust
struct Point<X1, Y1> {
    x: X1,
    y: Y1,
}

impl<X1, Y1> Point<X1, Y1> {
    fn mixup<X2, Y2>(self, other: Point<X2, Y2>) -> Point<X1, Y2> {
        Point { x: self.x, y: other.y } // other.x is dropped
    }
}

// Generic version of the i32-only `largest` in folder 10.
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    let p = Point { x: 5, y: 10.4 }.mixup(Point { x: "Hello", y: 'c' });
    assert_eq!((p.x, p.y), (5, 'c'));
    assert_eq!(*largest(&[34, 50, 25]), 50);
    assert_eq!(*largest(&['y', 'm']), 'y');
}
```

From [10.1](10.1/generics/src/main.rs#L6), [10](10/function-extracting/src/main.rs#L13). Book: [10.1](https://doc.rust-lang.org/book/ch10-01-syntax.html), [10.2 on traits](https://doc.rust-lang.org/book/ch10-02-traits.html).

### 6.2 Lifetimes

A lifetime annotation describes how references relate. It never makes a value live longer. With the same `'a` on both inputs and the output, the result is usable only while **both** inputs are valid, so the shorter one decides.

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let string1 = String::from("long string is long");
    {
        let string2 = String::from("xyz");
        let result = longest(&string1, &string2);
        assert_eq!(result, "long string is long");
    }
}
```

```rust,compile_fail,E0597
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let string1 = String::from("long string is long");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(&string1, &string2); // E0597 string2 does not live long enough
    }
    println!("{result}"); // used in the outer scope
}
```

**Correction.** Your comment says `string2` must be valid to the end of the inner scope. It needs to be valid to the end of the outer scope, where `result` is printed. The compiler reads only the signature, so it does not know `string1` would be picked.

Annotate only the inputs that the output borrows from. In `search`, the results point into `contents`, so `query` gets no `'a`:

```rust
fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents.lines().filter(|line| line.contains(query)).collect()
}

fn main() {
    let contents = String::from("safe, fast, productive.\nPick three.");
    let hits;
    {
        let query = String::from("duct");
        hits = search(&query, &contents);
    } // query is dropped, hits is still valid
    assert_eq!(hits, ["safe, fast, productive."]);
}
```

Elision rules, which explain why `first_word(s: &str) -> &str` needs no annotation:

1. Each reference parameter gets its own lifetime.
2. If there is one input lifetime, the output gets it.
3. If one input is `&self` or `&mut self`, the output gets that lifetime.

`&'static str` is valid for the whole program. String literals have this type, so `Config::build` can return them as errors.

From [10.2:26](10.2/lifetimes/src/main.rs#L26), [minigrep lib:28](12/minigrep/src/lib.rs#L28), [minigrep lib:55](12/minigrep/src/lib.rs#L55). Your folder `10.2` is book [10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html).

## 7. Closures and iterators

### 7.1 Closure capture

A closure borrows as little as its body needs: `&`, then `&mut`, then ownership. A mutable capture lasts until the closure's last call. Each closure has one inferred signature.

```rust
fn main() {
    let list = vec![1, 2, 3];
    let only_borrows = || list.len();
    println!("{list:?}"); // fine, both are shared borrows
    assert_eq!(only_borrows(), 3);

    let mut list = vec![1, 2, 3];
    let mut borrows_mutably = || list.push(7);
    // println!("{list:?}"); // E0502 here
    borrows_mutably();
    assert_eq!(list, [1, 2, 3, 7]); // the borrow has ended
}
```

```rust,compile_fail,E0308
fn main() {
    let identity = |x| x;
    let s = identity("hello"); // x is now &str
    let n = identity(5); // E0308
}
```

From [13.1/closures:59](13.1/closures/src/main.rs#L59), [13.1/closures:73](13.1/closures/src/main.rs#L73). Book: [13.1](https://doc.rust-lang.org/book/ch13-01-closures.html).

### 7.2 `FnOnce`, `FnMut`, `Fn`

The trait depends on what the body does with captured values.

| Body | Implements | Callable |
| --- | --- | --- |
| moves a captured value out | `FnOnce` | once |
| mutates a captured value | `FnOnce`, `FnMut` | many times, needs `&mut` |
| only reads, or captures nothing | `FnOnce`, `FnMut`, `Fn` | many times, even concurrently if the captures are thread-safe |

```rust
fn call_once<F: FnOnce() -> String>(f: F) -> String { f() }
fn call_twice<F: FnMut()>(mut f: F) { f(); f(); }
fn call_shared<F: Fn() -> i32>(f: &F) -> i32 { f() + f() }

fn main() {
    let s = String::from("moved out");
    assert_eq!(call_once(move || s), "moved out"); // returns s, so FnOnce only

    let mut count = 0;
    call_twice(|| count += 1);
    assert_eq!(count, 2);

    let n = 5;
    assert_eq!(call_shared(&|| n), 10);
}
```

`unwrap_or_else` takes `FnOnce` because it calls the closure at most once. `sort_by_key` takes `FnMut` because it calls it many times, so a closure that moves a value out is rejected:

```rust,compile_fail,E0507
fn main() {
    let mut list = [3, 1, 2];
    let mut log = vec![];
    let value = String::from("called");
    list.sort_by_key(|n| {
        log.push(value); // E0507 cannot move out of a captured variable in an FnMut closure
        *n
    });
}
```

**Correction.** Your comment says `sort_by_key` calls the closure once per item. The count is not guaranteed. Your 3-item program prints `sorted in 4 operations` on Rust 1.100. Use `sort_by_cached_key` if you need one call per item.

From [13.1/fn-traits:1](13.1/fn-traits/src/main.rs#L1), [13.1/fn-traits:35](13.1/fn-traits/src/main.rs#L35), [13.1/fn-traits:40](13.1/fn-traits/src/main.rs#L40). Book: [13.1](https://doc.rust-lang.org/book/ch13-01-closures.html).

### 7.3 Iterators

Iterators are lazy. Adaptors (`map`, `filter`) return a new iterator and do nothing until a consumer (`sum`, `collect`, `for`) calls `next`.

| Call | Item |
| --- | --- |
| `iter()` | `&T` |
| `iter_mut()` | `&mut T` |
| `into_iter()` on a `Vec` | `T`, consumes the `Vec` |

```rust
fn main() {
    let v1 = vec![1, 2, 3];

    let mut it = v1.iter(); // mut because next changes its position
    assert_eq!(it.next(), Some(&1));
    let rest: i32 = it.sum(); // consumes it
    assert_eq!(rest, 5);

    let v2: Vec<_> = v1.iter().map(|x| x + 1).collect();
    assert_eq!(v2, [2, 3, 4]);

    let wanted = 2; // captured by the closure below
    let big: Vec<i32> = v1.into_iter().filter(|x| *x >= wanted).collect();
    assert_eq!(big, [2, 3]); // v1 is gone
}
```

A `for` loop needs no `mut` on the iterator because it takes ownership. Taking `impl Iterator<Item = String>` let `Config::build` own its arguments without cloning.

From [13.2 lib:24](13.2/iter/src/lib.rs#L24), [13.2 lib:47](13.2/iter/src/lib.rs#L47), [13.2 main:4](13.2/iter/src/main.rs#L4), [minigrep main:7](12/minigrep/src/main.rs#L7). Book: [13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html), [13.3](https://doc.rust-lang.org/book/ch13-03-improving-our-io-project.html).

## 8. Testing

- `#[cfg(test)]` compiles the module only for `cargo test`.
- `use super::*` lets unit tests reach private functions.
- Files in `tests/` are separate crates that see only the public API. They need a library crate.
- `#[should_panic(expected = "...")]` checks part of the message. Without `expected`, any panic passes.

```rust
pub fn add_two(a: i32) -> i32 {
    internal_add(a, 2)
}

fn internal_add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_function() {
        assert_eq!(internal_add(2, 2), 4, "custom message, got {}", internal_add(2, 2));
    }

    #[test]
    #[should_panic(expected = "less than or equal to 100")]
    fn panics() {
        panic!("Guess value must be less than or equal to 100, got 200.");
    }

    #[test]
    fn returns_result() -> Result<(), std::num::ParseIntError> {
        assert_eq!("4".parse::<i32>()?, add_two(2));
        Ok(())
    }
}

fn main() {
    assert_eq!(add_two(2), 4);
}
```

Useful commands: `cargo test name`, `cargo test -- --nocapture`, `cargo test -- --test-threads=1`.

From [11.1:51](11.1/adder/src/lib.rs#L51), [11.1:65](11.1/adder/src/lib.rs#L65), [11.1:124](11.1/adder/src/lib.rs#L124), [11.1:132](11.1/adder/src/lib.rs#L132). Book: [11.1](https://doc.rust-lang.org/book/ch11-01-writing-tests.html), [11.3](https://doc.rust-lang.org/book/ch11-03-test-organization.html).

## 9. Smart pointers

| Type | Owners | Borrows checked | Threads | Use for |
| --- | --- | --- | --- | --- |
| `Box<T>` | one | compile time | if `T` allows | heap data, recursive types, `dyn Trait` |
| `Rc<T>` | many | compile time, shared only | one thread | shared ownership |
| `RefCell<T>` | one | run time, panics | not shareable | mutating through `&` |
| `Arc<T>` | many | compile time, shared only | yes | shared ownership across threads |
| `Mutex<T>` | one | run time, blocks | yes | mutating across threads |

### 9.1 `Box` and recursive types

A type that contains itself has infinite size (E0072). `Box` is a pointer with a known size.

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}
use List::{Cons, Nil};

fn sum(list: &List) -> i32 {
    match list {
        Cons(n, rest) => n + sum(rest),
        Nil => 0,
    }
}

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Nil))));
    assert_eq!(sum(&list), 3);
}
```

```rust,compile_fail,E0072
enum List {
    Cons(i32, List), // E0072 recursive type has infinite size
    Nil,
}
```

From [15.1:8](15.1/boxes/src/main.rs#L8), [15.1:13](15.1/boxes/src/main.rs#L13). Book: [15.1](https://doc.rust-lang.org/book/ch15-01-box.html).

### 9.2 `Deref` and deref coercion

`*y` on a `Deref` type means `*(y.deref())`. When a reference does not match a parameter type, the compiler applies `deref` until it does: `&MyBox<String>` to `&String` to `&str`. This happens at compile time.

```rust
use std::ops::Deref;

struct MyBox<T>(T);

impl<T> Deref for MyBox<T> {
    type Target = T; // associated type
    fn deref(&self) -> &T {
        &self.0
    }
}

fn hello(name: &str) -> String {
    format!("Hello, {name}!")
}

fn main() {
    assert_eq!(*MyBox(5), 5);
    let m = MyBox(String::from("Rust"));
    assert_eq!(hello(&m), "Hello, Rust!"); // otherwise: hello(&(*m)[..])
}
```

`&mut T` can coerce to `&U`. `&T` never coerces to `&mut U`.

From [15.2:18](15.2/deref/src/main.rs#L18), [15.2:26](15.2/deref/src/main.rs#L26), [15.2:41](15.2/deref/src/main.rs#L41). Book: [15.2](https://doc.rust-lang.org/book/ch15-02-deref.html).

### 9.3 `Drop`

Variables drop at the end of their scope, in reverse order of creation. You can't call `x.drop()` (E0040), because Rust would drop it again. Use `drop(x)`, which moves `x` in and ends its life. Shadowing only hides the old value.

```rust
use std::cell::RefCell;

struct Noisy<'a>(&'static str, &'a RefCell<Vec<&'static str>>);

impl Drop for Noisy<'_> {
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0);
    }
}

fn main() {
    let log = RefCell::new(vec![]);
    {
        let _c = Noisy("c", &log);
        let _d = Noisy("first d", &log);
        let e = Noisy("e", &log);
        drop(e); // early drop
        let _d = Noisy("second d", &log); // hides first d, does not drop it
    }
    assert_eq!(*log.borrow(), ["e", "second d", "first d", "c"]);
}
```

**Correction.** Your comment puts the drop of `_c` and `_d` right after the `println!`. They drop at the end of `main`. Your program's output confirms the order above.

From [15.3:19](15.3/drop-trait/src/main.rs#L19), [15.3:24](15.3/drop-trait/src/main.rs#L24). Book: [15.3](https://doc.rust-lang.org/book/ch15-03-drop.html).

### 9.4 `Rc`

`Rc::clone` adds an owner without copying the data. The value drops when the strong count reaches 0.

```rust
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("shared"));
    let _b = Rc::clone(&a);
    {
        let _c = Rc::clone(&a);
        assert_eq!(Rc::strong_count(&a), 3);
    } // _c dropped
    assert_eq!(Rc::strong_count(&a), 2);
}
```

Your version prints `count after c goes out of scope = 3`. It lacks the inner `{ }` around `c`, which the book has.

From [15.4:15](15.4/reference-counter/src/main.rs#L15), [15.4:26](15.4/reference-counter/src/main.rs#L26). Book: [15.4](https://doc.rust-lang.org/book/ch15-04-rc.html).

### 9.5 `RefCell` and interior mutability (no comment)

`RefCell` applies the borrow rules at run time. Breaking them panics. Your `MockMessenger` needs it because `send` takes `&self` but must record messages. `Rc<RefCell<T>>` gives many owners of mutable data.

```rust
use std::{cell::RefCell, rc::Rc};

fn main() {
    let value = Rc::new(RefCell::new(5));
    let other = Rc::clone(&value);

    *value.borrow_mut() += 10;
    assert_eq!(*other.borrow(), 15);

    let first = value.borrow_mut();
    assert!(value.try_borrow_mut().is_err()); // borrow_mut() would panic
    drop(first);
    assert!(value.try_borrow_mut().is_ok());
}
```

From [15.5 lib:45](15.5/ref-cell/src/lib.rs#L45), [15.5 main:12](15.5/ref-cell/src/main.rs#L12). Book: [15.5](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html).

### 9.6 Reference cycles and `Weak`

Two `Rc`s that point at each other never reach a count of 0, so the memory leaks. Rust does not catch this. Let owners hold `Rc` and back-pointers hold `Weak`. `upgrade` returns `None` once the value is gone.

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,      // child does not own parent
    children: RefCell<Vec<Rc<Node>>>, // parent owns children
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    {
        let branch = Rc::new(Node {
            value: 5,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

        assert_eq!(leaf.parent.borrow().upgrade().map(|p| p.value), Some(5));
        assert_eq!(branch.children.borrow().len(), 1);
        assert_eq!((Rc::strong_count(&branch), Rc::weak_count(&branch)), (1, 1));
    } // branch dropped despite the Weak
    assert!(leaf.parent.borrow().upgrade().is_none());
    assert_eq!(leaf.value, 3);
}
```

From [15.6:46](15.6/weak-reference/src/main.rs#L46). Book: [15.6](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html).

## 10. Concurrency

### 10.1 `spawn` and `join`

When `main` ends, all spawned threads stop. `join` waits for one. Scheduling order is up to the OS. Joining right after each spawn makes the work sequential, so spawn everything first.

```rust
use std::thread;

fn main() {
    let handles: Vec<_> = (0..3).map(|i| thread::spawn(move || i * 10)).collect();
    let results: Vec<i32> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(results, [0, 10, 20]); // join returns the closure's value
}
```

**Correction.** `thread::sleep` pauses the thread that calls it. In your `spawn` closure that is the spawned thread.

From [16.1/threads:7](16.1/threads/src/main.rs#L7), [16.1/threads:13](16.1/threads/src/main.rs#L13), [16.1/threads-join:18](16.1/threads-join/src/main.rs#L18). Book: [16.1](https://doc.rust-lang.org/book/ch16-01-threads.html).

### 10.2 `move` closures

A spawned thread may outlive the function that started it, so its closure can't borrow locals. `move` makes the closure own what it uses.

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    thread::spawn(move || assert_eq!(v.len(), 3)).join().unwrap();

    // thread::scope allows borrowing, because it joins before returning.
    let v = vec![1, 2, 3];
    thread::scope(|s| {
        s.spawn(|| assert_eq!(v[0], 1));
        s.spawn(|| assert_eq!(v[2], 3));
    });
    assert_eq!(v.len(), 3); // still ours
}
```

```rust,compile_fail,E0382
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let handle = thread::spawn(move || println!("{v:?}"));
    drop(v); // E0382 use of moved value
    handle.join().unwrap();
}
```

**Trap in your version.** [16.1/use-move-closures](16.1/use-move-closures/src/main.rs#L4) uses `[1, 2, 3]`, an array of `i32`, which is `Copy`. `move` copies it, so uncommenting `drop(v)` compiles with a warning. Use `vec![1, 2, 3]` to see the error.

From [13.1/thread-and-move:7](13.1/thread-and-move/src/main.rs#L7), [16.1/use-move-closures:6](16.1/use-move-closures/src/main.rs#L6). Book: [16.1](https://doc.rust-lang.org/book/ch16-01-threads.html).

### 10.3 Channels

`mpsc` means many producers, one consumer. `send` moves the value, so the sender can't touch it afterwards. Clone `tx` for more producers. `for x in rx` ends when **every** `tx` is dropped, so a leftover `tx` hangs the loop.

```rust
use std::{sync::mpsc, thread};

fn main() {
    let (tx, rx) = mpsc::channel();
    for id in 0..2 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(format!("hi from {id}")).unwrap();
        });
    }
    drop(tx); // without this the loop below never ends

    let mut got: Vec<String> = rx.into_iter().collect();
    got.sort(); // arrival order is not fixed
    assert_eq!(got, ["hi from 0", "hi from 1"]);
}
```

Your example moves the original `tx` into the second thread, so it needs no `drop`.

From [16.2:4](16.2/channel/src/main.rs#L4), [16.2:15](16.2/channel/src/main.rs#L15), [16.2:48](16.2/channel/src/main.rs#L48). Book: [16.2](https://doc.rust-lang.org/book/ch16-02-message-passing.html).

### 10.4 `Arc<Mutex<T>>`

`Arc` gives each thread an owner. `Mutex` lets one thread at a time change the data. `lock` returns a guard that unlocks when dropped. `lock().unwrap()` panics if another thread panicked while holding the lock.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let counter = Arc::clone(&counter); // one owner per thread
        handles.push(thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        })); // guard dropped, lock released
    }
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(*counter.lock().unwrap(), 10);
}
```

```rust,compile_fail,E0277
use std::{rc::Rc, sync::Mutex, thread};

fn main() {
    let counter = Rc::new(Mutex::new(0));
    thread::spawn(move || {
        *counter.lock().unwrap() += 1; // E0277 Rc<Mutex<i32>> cannot be sent between threads safely
    });
}
```

**Correction.** Your comment says Rust will compile with `Rc`. It will not, because `Rc` updates its count without atomics. And without `Arc`, the first iteration *moves* the mutex into its closure, so the second has nothing to use.

`Send` means a value can move to another thread. `Sync` means `&T` can be shared between threads. The compiler derives both. A mutex does not prevent deadlocks.

From [16.3:5](16.3/shared-state/src/main.rs#L5). Book: [16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html), [16.4](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html).

### 10.5 Thread pool

Chapter 20 combines the earlier ideas:

| Piece | Why |
| --- | --- |
| `Box<dyn FnOnce() + Send + 'static>` | Closures have different types, so box them. A job runs once, crosses threads, and can't borrow locals of unknown lifetime. |
| `mpsc::Sender<Job>` in the pool | queues jobs |
| `Arc<Mutex<Receiver<Job>>>` | A receiver can't be cloned, so workers share it and take turns. |

```rust
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct ThreadPool {
    workers: Vec<thread::JoinHandle<()>>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    /// # Panics
    ///
    /// Panics if `size` is zero.
    fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size)
            .map(|_| {
                let receiver = Arc::clone(&receiver);
                thread::spawn(move || loop {
                    // The guard drops at the end of this `let`, before the job runs.
                    let message = receiver.lock().unwrap().recv();
                    match message {
                        Ok(job) => job(),
                        Err(_) => break, // sender dropped: shut down
                    }
                })
            })
            .collect();
        ThreadPool { workers, sender: Some(sender) }
    }

    fn execute<F: FnOnce() + Send + 'static>(&self, f: F) {
        self.sender.as_ref().unwrap().send(Box::new(f)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take()); // close the channel first
        for worker in self.workers.drain(..) {
            worker.join().unwrap();
        }
    }
}

fn main() {
    let total = Arc::new(Mutex::new(0));
    let pool = ThreadPool::new(4);
    for i in 1..=10 {
        let total = Arc::clone(&total);
        pool.execute(move || *total.lock().unwrap() += i);
    }
    drop(pool); // waits for every queued job
    assert_eq!(*total.lock().unwrap(), 55);
}
```

The repo stops before the `Drop` part, which the book covers in [21.3](https://doc.rust-lang.org/book/ch21-03-graceful-shutdown-and-cleanup.html).

**Why `let` and not `while let`.** A temporary in a `let` statement drops at the semicolon. In `while let` and `match` it lives to the end of the body, so the lock would be held while the job runs and the pool would process one job at a time.

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(Some(1));
    while let Some(_) = m.lock().unwrap().take() {
        assert!(m.try_lock().is_err()); // guard still alive
    }

    let m = Mutex::new(Some(1));
    let _n = m.lock().unwrap().take();
    assert!(m.try_lock().is_ok()); // guard already dropped
}
```

From [20 lib:41](20/hello/src/lib.rs#L41), [20 lib:57](20/hello/src/lib.rs#L57), [20 main:32](20/hello/src/main.rs#L32). Book: [21.2](https://doc.rust-lang.org/book/ch21-02-multithreaded.html).

## 11. Trait objects and the state pattern

`Box<dyn State>` can hold any type that implements `State`. The method is looked up at run time (dynamic dispatch). Generics pick it at compile time (static dispatch).

- `self: Box<Self>` consumes the old state and returns the next one.
- `Option::take` moves the state out of `&mut self` and leaves `None`, because you can't move a field out of a borrowed struct.
- `as_ref` turns `&Option<T>` into `Option<&T>`.

```rust
pub struct Post {
    state: Option<Box<dyn State>>,
    content: String,
}

impl Post {
    pub fn new() -> Post {
        Post { state: Some(Box::new(Draft)), content: String::new() }
    }
    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }
    pub fn content(&self) -> &str {
        self.state.as_ref().unwrap().content(self)
    }
    pub fn request_review(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.request_review());
        }
    }
    pub fn approve(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.approve());
        }
    }
}

trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn approve(self: Box<Self>) -> Box<dyn State>;
    fn content<'a>(&self, _post: &'a Post) -> &'a str {
        "" // default for unpublished states
    }
}

struct Draft;
struct PendingReview;
struct Published;

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> { Box::new(PendingReview) }
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
}

impl State for PendingReview {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
    fn approve(self: Box<Self>) -> Box<dyn State> { Box::new(Published) } // the repo returns self
}

impl State for Published {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
    fn content<'a>(&self, post: &'a Post) -> &'a str { &post.content }
}

fn main() {
    let mut post = Post::new();
    post.add_text("I ate a salad for lunch today");
    post.approve(); // no effect on a draft
    assert_eq!(post.content(), "");
    post.request_review();
    assert_eq!(post.content(), "");
    post.approve();
    assert_eq!(post.content(), "I ate a salad for lunch today");
}
```

The book also shows a version with a separate type per state (`DraftPost`, `PendingReviewPost`), where a wrong transition does not compile.

From [17.3 lib:42](17.3/state-pattern/src/lib.rs#L42). Book: [18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html), [18.3](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html).

## Self-test

Answer before opening.

<details><summary>1. <code>let s2 = s1;</code> with <code>String</code>: what is copied, and what happens to <code>s1</code>?</summary>

The pointer, length, and capacity are copied. `s1` becomes invalid, so the heap data has one owner. ([2.1](#21-move-clone-copy))
</details>

<details><summary>2. When does a shared reference stop blocking a <code>&mut</code>?</summary>

After its last use, which can be before the end of the scope. ([2.2](#22-borrowing-rules))
</details>

<details><summary>3. Why take <code>&str</code> over <code>&String</code>?</summary>

It accepts `&String`, slices, and literals. ([2.3](#23-slices-and-str))
</details>

<details><summary>4. After <code>..user1</code>, which fields of <code>user1</code> still work?</summary>

`Copy` fields and any field you set explicitly in the new struct. ([2.4](#24-struct-update-syntax-and-partial-moves))
</details>

<details><summary>5. What does <code>?</code> do that a plain <code>match</code> with <code>return Err(e)</code> does not?</summary>

It converts the error with `From::from`. ([5.2](#52-the--operator))
</details>

<details><summary>6. In <code>search&lt;'a&gt;(query: &str, contents: &'a str) -> Vec&lt;&'a str&gt;</code>, why does <code>query</code> have no <code>'a</code>?</summary>

The results borrow only from `contents`. ([6.2](#62-lifetimes))
</details>

<details><summary>7. Which Fn trait does a closure get if it returns a captured <code>String</code> by value?</summary>

`FnOnce` only. ([7.2](#72-fnonce-fnmut-fn))
</details>

<details><summary>8. What does <code>v.iter().map(|x| x + 1);</code> do on its own?</summary>

Nothing. Iterators are lazy, and the compiler warns. ([7.3](#73-iterators))
</details>

<details><summary>9. Does shadowing a variable drop the old value?</summary>

No. It drops at the end of its scope. ([9.3](#93-drop))
</details>

<details><summary>10. Parent and child point at each other. Which side is <code>Weak</code>?</summary>

The child's pointer to its parent. ([9.6](#96-reference-cycles-and-weak))
</details>

<details><summary>11. Why does <code>for x in rx</code> sometimes hang?</summary>

A `tx` is still alive. ([10.3](#103-channels))
</details>

<details><summary>12. Why is <code>while let Ok(job) = receiver.lock().unwrap().recv()</code> bad in a worker?</summary>

The lock guard lives until the end of the loop body, so only one job runs at a time. ([10.5](#105-thread-pool))
</details>

## Code in this repo to fix

Good exercises. I found these by running the code on Rust 1.100.1, and they are still unfixed. After fixing `5.1/init_structs` or `10.2/lifetimes`, remove it from `exclude` in `Cargo.toml`. After fixing the test in `11.1/adder`, remove `--skip` from `.github/workflows/ci.yml`.

| Where | Problem | Fix |
| --- | --- | --- |
| [5.1/init_structs:18](5.1/init_structs/src/main.rs#L18) | Does not compile: E0382, `username` moved twice | `user1.username.clone()` in `user2` |
| [10.2/lifetimes:21](10.2/lifetimes/src/main.rs#L21) | Does not compile: E0597 in `lifetime_2`, the book's failing example | Comment it out, or declare `string2` in the outer scope |
| [11.1/adder:122](11.1/adder/src/lib.rs#L122) | `greeting_not_contains_name` always fails | Delete it, or assert `contains` |
| [17.3/state-pattern:71](17.3/state-pattern/src/lib.rs#L71) | `PendingReview::approve` returns `self`, so a post can never be published | `Box::new(Published {})` |
| [17.1/objects:34](17.1/objects/src/lib.rs#L34) | Removing the last item makes the average `NaN` (0.0 / 0.0) | Make `average` return `Option<f64>` |
| [17.1/objects:7](17.1/objects/src/lib.rs#L7) | `default` is private, so other crates can't create the type | `impl Default for AveragedCollection` |
| [17.1/objects:55](17.1/objects/src/lib.rs#L55) | `it_panics` passes because its own `assert_eq!` fails | `assert_eq!(result, -1.0)` without `should_panic` |
| [15.4/reference-counter:31](15.4/reference-counter/src/main.rs#L31) | Prints 3 for "after c goes out of scope" | Put `c` in an inner block |
| [16.1/use-move-closures:4](16.1/use-move-closures/src/main.rs#L4) | Array is `Copy`, so `drop(v)` compiles | `vec![1, 2, 3]` |
| [9.2/errors:8](9.2/errors/src/main.rs#L8) | First `match` panics without `hello.txt`, so the recovery code below is never reached | Comment out the first `match` |
| [20/hello lib:13](20/hello/src/lib.rs#L13) | The `# Panics` doc comment is on the `impl`, not on `new` | Move it above `pub fn new` |
| [20/hello lib:6](20/hello/src/lib.rs#L6) | No graceful shutdown | See [10.5](#105-thread-pool) |

[6.1](6.1/enums/src/main.rs#L18), [6.2](6.2/match-control-flow/src/main.rs#L33), and [9.3](9.3/panic/src/main.rs#L5) panic when run. Those look intentional.

## Book topics with no code here

- Modules and crates: [chapter 7](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- Defining traits, bounds, and `impl Trait`: [10.2](https://doc.rust-lang.org/book/ch10-02-traits.html)
- Cargo profiles, docs, and workspaces: [chapter 14](https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html)
- Async and await, added after you read the book: [chapter 17](https://doc.rust-lang.org/book/ch17-00-async-await.html)
- Most pattern syntax (`@` bindings, nested destructuring): [19.3](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html)
- Unsafe Rust, advanced traits, and macros: [chapter 20](https://doc.rust-lang.org/book/ch20-00-advanced-features.html)
