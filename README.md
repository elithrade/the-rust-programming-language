# The Rust Programming Language 🦀

This repo holds some of the learning exercises in the online book [The Rust Programming Language](https://doc.rust-lang.org/book/).

It serves as documented journey to motivate me to keep learning the language.

## Lessons

[LESSONS.md](LESSONS.md) has revision notes taken from the comments in the code, with samples, links to the book, and a list of code to fix.

## Layout

Each folder is a chapter or section of the 2024 book, close to the [1.77 copy](https://doc.rust-lang.org/1.77.0/book/). The current book added an async chapter at 17, so `17.x` here is now chapter 18, `18.x` is 19, and `20` is 21. `10.2/lifetimes` is section 10.3 of the book.

## Running the code

Install Rust with [rustup](https://rustup.rs), then run a crate from its own folder. Some programs read files relative to it.

```sh
cd 4.1/ownership
cargo run
```

From the repo root:

```sh
cargo test --workspace --no-fail-fast
cargo clippy --workspace --all-targets
cargo fmt --all
rustdoc --test --edition 2021 LESSONS.md
```

`5.1/init_structs` and `10.2/lifetimes` do not compile yet and are excluded from the workspace. One test in `11.1/adder` always fails. `LESSONS.md` explains the fixes.

## Resources

- [Rust By Example](https://doc.rust-lang.org/rust-by-example/index.html)
- [rustlings](https://github.com/rust-lang/rustlings)
- [rust-how-do-i-start](https://github.com/jondot/rust-how-do-i-start)
- [PNGme](https://jrdngr.github.io/pngme_book/introduction.html)
