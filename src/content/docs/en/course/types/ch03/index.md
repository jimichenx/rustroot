---
title: Everything is a type
description: Break the object-oriented split between primitives and classes by establishing representation and constraints, type constructors, and orthogonal composition.
share: "No class keyword. A type records both how bytes sit in memory and how code may use them."
id: constructors
---

The first part derived ownership, moves, and borrowing from exclusive cleanup responsibility, then verified those rules across variable declarations, reassignment, and shadowing.

Conventional language tutorials move straight from variables into syntax tables for integers, arrays, strings, and structs. Taking that route in Rust without rethinking what a "type" actually is leaves two recurring blind spots: why `&i32` copies while `&mut i32` moves despite occupying the exact same eight bytes on the stack, and why signatures like `[i32; 4]`, `&[i32]`, `Vec<i32>`, and `Option<&str>` proliferate where other languages use a single type.

Before unpacking individual containers, this chapter takes three sections to establish the architecture of Rust's type system:

- **The two sides of a type and the compile-time type table.** With neither `class` definitions nor runtime object headers, every concrete type in Rust (including references bound to different valid spans) occupies its own entry in the compiler's type table, pairing physical representation with behavioral and safety constraints before the entire table is erased during code generation.
- **Type constructors and on-demand generation.** `T`, `&T`, and `&mut T` are three distinct types. Defining `struct User` adds one entry to the type table; type constructors then take compile-time arguments to generate `&User`, `&mut User`, `[User; 4]`, and `Vec<User>` on demand, with the outermost constructor rewriting size and `Copy` rules.
- **Orthogonal building blocks and outside-in reading.** Where garbage-collected languages bundle heap allocation, reclamation, mutability, and nullability into a single default reference, Rust splits them into composable constructors—some built into the compiler, most defined as ordinary standard-library types.

Examples in this chapter pass briefly through composite types such as `[i32; 4]`, `&[i32]`, `Vec<T>`, and `Option<T>` to demonstrate real compiler behavior. **You do not need to master their construction syntax or methods yet**—the remaining chapters of this part unpack each one from scratch. You are ready to move on once you can answer three structural questions:

1. **Same bytes, different rules**: why do `&i32` and `&mut i32` (or `String` and `Vec<u8>`) differ in assignment semantics and valid contents despite identical stack layouts, and where do those constraints go once machine code is emitted?
2. **Where new types come from**: when source code defines only `struct User`, what generates `&User` and `&mut User`, and why do two local borrows both spelled `&String` form two distinct concrete types inside the compiler?
3. **Which layer governs the variable**: given a nested signature like `Option<&[i32]>` or `&mut Vec<String>`, how do you read it from the outside in to determine stack size, copy versus move behavior, and cleanup responsibility?
