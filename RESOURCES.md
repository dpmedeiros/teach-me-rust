# Rust resources

## Knowledge

- [The Rust Programming Language](https://doc.rust-lang.org/book/)
  The primary reading for this course. Prefer its explanations and examples in tutorial links, beginning with [ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html) and [Cargo](https://doc.rust-lang.org/book/ch01-03-hello-cargo.html). For lesson 02, read the opening of [References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html), then [String Slices as Parameters](https://doc.rust-lang.org/book/ch04-03-slices.html#string-slices-as-parameters) for the `&str` signature.
- [The Rust Reference](https://doc.rust-lang.org/reference/)
  Optional lookup for detailed language rules after the tutorial explanation. Relevant sections include [drop scopes](https://doc.rust-lang.org/reference/destructors.html#drop-scopes) and [function-parameter cleanup](https://doc.rust-lang.org/reference/destructors.html#scopes-of-function-parameters).
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
  Official runnable examples. Use for quick syntax comparisons and small experiments after a concept has been introduced.
- [The Cargo Book](https://doc.rust-lang.org/cargo/)
  Optional lookup for command behavior, manifests, dependencies, and project organization. Introduce Cargo through the Rust Book first; detailed command pages include [cargo check](https://doc.rust-lang.org/cargo/commands/cargo-check.html) and [cargo run](https://doc.rust-lang.org/cargo/commands/cargo-run.html).
- [Rust standard library documentation](https://doc.rust-lang.org/std/)
  Optional API lookup after the tutorial explanation. Use for specific questions about types and methods, such as [String](https://doc.rust-lang.org/std/string/struct.String.html) and [Copy](https://doc.rust-lang.org/std/marker/trait.Copy.html). These online docs may describe a newer compiler than the locally installed version.

### Readings for the requested lessons

- **Format strings and formatted output:** begin with the Rust Book's [Printing Values with println! Placeholders](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html#printing-values-with-println-placeholders), which distinguishes variable capture from expression arguments. For returning an owned result, read the format! example under [Combining strings](https://doc.rust-lang.org/book/ch08-02-strings.html#concatenating-with--or-format). Practice in [lesson 03](lessons/0003-format-text-and-numbers.html). Use [Rust by Example: Formatted Print](https://doc.rust-lang.org/rust-by-example/hello/print.html) for runnable examples of argument selection, numeric bases, alignment, padding, and the output macros. Keep [std::fmt syntax and options](https://doc.rust-lang.org/std/fmt/index.html) as an optional detailed lookup for precision, literal braces, and other formatting options.
- **Unsafe Rust and C interoperability:** use the Rust Book's [Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html) as the primary tutorial. It covers raw pointers, unsafe functions, safe abstractions, foreign-function calls, mutable statics, unsafe traits, and unions. Read it after references, borrowing, and lifetimes; revisit the parts requiring traits or data-layout knowledge when those concepts have been introduced. Verify edition-specific syntax and the exact safety contracts of APIs when preparing the exercises.
- **Fn traits and closures:** start with the Rust Book's [Closures](https://doc.rust-lang.org/book/ch13-01-closures.html), including capture behavior and `Fn`/`FnMut`/`FnOnce`; follow with [Advanced Functions and Closures](https://doc.rust-lang.org/book/ch20-04-advanced-functions-and-closures.html) for function pointers and returning closures.
- **Annotations and attributes:** use the Rust Book's [How to Write Tests](https://doc.rust-lang.org/book/ch11-01-writing-tests.html) for attributes in a concrete Cargo workflow, with [Rust by Example: Attributes](https://doc.rust-lang.org/rust-by-example/attribute.html) as a syntax supplement. Teach [lifetime annotations](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) separately from attributes. The [compiler guide's language items](https://rustc-dev-guide.rust-lang.org/lang-items.html) are an optional later lookup for internal annotations such as `#[lang]`.
- **Operator overloading:** use the Rust Book's [Operator Overloading](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html#using-default-generic-parameters-and-operator-overloading) and [Deref](https://doc.rust-lang.org/book/ch15-02-deref.html) explanations. Keep [std::ops](https://doc.rust-lang.org/std/ops/index.html) and [std::cmp](https://doc.rust-lang.org/std/cmp/index.html) as optional operator-to-trait lookup tables. Check API stability against the installed toolchain when preparing exercises.

## Wisdom (Communities)

No community preference has been established. Choose a community when a practical question would benefit from other Rust programmers' experience.
