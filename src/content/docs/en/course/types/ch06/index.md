---
title: Enums, pattern matching, and error modeling
description: Model mutually exclusive states with closed sum types (enum), master pattern matching and compile-time exhaustiveness, and see how Option<T> and Result<T, E> replace null pointers and unchecked exceptions.
share: "Closed sum types and exhaustive matching turn `Option<T>` and `Result<T, E>` into compile-time guarantees."
id: enums-and-matching
---

The previous chapter used `struct` to bundle fields that exist **simultaneously** into a single ownership unit—a product type. Domain modeling needs the opposite relationship equally often: **expressing that a value stands in one of several mutually exclusive states (an OR relationship)**.

In C, C++, or early Java, `enum` is little more than a table of named integer constants. In Rust, **`enum`** is a full **sum type** from algebraic data types (ADTs). Combining that one core construct with two generic enums from the standard library eliminates null-pointer crashes (`Option<T>`) and implicit exception jumps (`Result<T, E>`) at compile time.

This chapter builds that foundation in five steps:

- **From constant enums to algebraic data types (ADTs).** Contrast ad-hoc tag-plus-fields structs and open class hierarchies with Rust's closed `enum`, seeing how a discriminant tag plus a shared payload sized to the largest variant fits heterogeneous branches into one fixed-size slot.
- **Pattern matching and compile-time exhaustiveness.** Trace why shared payloads forbid direct field access or `is` / `as` downcasts, master exhaustive `match` arms, derive refutability boundaries across `let`, `if let`, and `let else`, and check move-versus-borrow rules inside pattern bindings.
- **Eliminating null (`Option<T>` and niche optimization).** See why implicit `null` undermines static type guarantees, how `Option<T>` isolates absence in a distinct type while niche optimization keeps `Option<&T>` the exact width of `&T`, and how boundary unwrapping, `unwrap_or`, `as_ref`, and `take` keep application code flat.
- **Errors as values (`Result<T, E>` and `?` propagation).** Put success payloads and failure causes side by side in return signatures, desugaring suffix `?` into its equivalent early-return `match` over both `Result` and `Option`.
- **Engineering boundaries and `panic!`.** Draw a crisp line between failures a caller is expected to handle (`Result` / `Option`) and precondition or invariant violations (`panic!`), establishing review rules for `.unwrap()` versus `.expect()`.

When you finish this chapter, you should be able to answer four questions directly:

1. Where do open class hierarchies fall short when modeling a fixed set of mutually exclusive states, and how does a payload-carrying `enum` pack variants of different widths into one fixed byte size?
2. Why can tuples and structs destructure in a bare `let (a, b) = pair;` statement while `let Role::Member(p) = role;` fails to compile—and how do `match`, `if let`, and `let else` each handle non-matching branches?
3. Why is `Option<&i32>` the exact same byte size as `&i32` while `Option<u32>` grows wider than `u32`—and does zero spatial overhead erase the runtime semantic distinction between `Some` and `None`?
4. What control flow does suffix `?` expand to, and what primary criterion decides whether a failure returns `Option` / `Result` or triggers `panic!`?
