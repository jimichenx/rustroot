---
title: Types
description: Rethink types through physical representation and compile-time constraints, and see how Rust assembles containers, structs, and enums out of orthogonal type constructors.
---

The previous part verified ownership, moves, and borrowing in runnable Rust code. Write a few dozen lines further, and two questions surface right away: why does `let t = s;` copy an integer or a read-only reference `&i32`, yet move a `String` or a mutable reference `&mut i32`? And why does data that another language represents with a single `List` or `String` split across `[i32; 4]`, `&[i32]`, `Vec<i32>`, `&str`, and `Option<&str>` in Rust?

Programmers coming from object-oriented languages tend to picture "types" as a short table of primitives (`int`, `float`, `boolean`) followed by `class` definitions for everything else. Carry that habit straight into Rust's containers and structs, and nested type signatures quickly turn into a catalog of disconnected syntax to memorize.

Rather than opening with a table of integer and floating-point widths (collected for quick reference in [Scalars, tuples, and the unit type](/guide/appendix/basics/scalars-and-tuples/)), this part rebuilds how you read and design types in four chapters:

- **[Everything is a type](/guide/types/constructors/)** steps back to establish the architecture: how Rust packs physical representation and safety constraints into a compile-time type table, and how type constructors generate concrete types on demand.
- **[References and data containers](/guide/types/references-and-slices/)** applies that constructor lens to everyday workhorses: `&T` and `&mut T`, arrays, slices, `Vec<T>`, strings, and `HashMap<K, V>`.
- **[Functions and structs](/guide/types/custom-types/)** sets function signature boundaries, defines custom `struct` layouts, and maps method receivers (`self`, `&self`, `&mut self`) plus place expressions back onto ownership and borrowing.
- **[Enums, pattern matching, and error modeling](/guide/types/enums-and-matching/)** models branching domain states with closed sum types (`enum`) and exhaustive matching, showing how ordinary library types (`Option<T>` and `Result<T, E>`) replace null pointers and unchecked exceptions.

This part stays focused on concrete types and single-owner data organization; generic polymorphism with traits, shared ownership, concurrency, and `unsafe` follow in later parts.

By the end of this part, reading or designing a multi-layered signature, whether in your own codebase or in AI-generated patches, becomes a direct check on memory layout, access permissions, and cleanup responsibility rather than trial and error with the compiler.
