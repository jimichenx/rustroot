---
title: References and data containers
description: Apply the type-constructor model to references and core containers—unpacking &T and &mut T, fixed-size arrays [T; N], slice fat pointers &[T], growable vectors Vec<T>, strings, and HashMap<K, V>.
share: "`&T`, `[T; N]`, `&[T]`, and `Vec<T>` are all concrete types built by filling constructor parameters."
id: references-and-slices
---

The previous chapter established our central analytical lens: every concrete type is produced by feeding compile-time parameters into a **type constructor**, pairing runtime byte layout with compile-time behavioral and safety constraints.

Starting from everyday usage, this chapter applies that lens to the references and data containers that appear in nearly every Rust file (all byte measurements assume a 64-bit target, where one machine word is 8 bytes):

- **Shared and mutable references (`&T` and `&mut T`).** Closing the gap left open in [References](/guide/memory/references/) (how to mutate data through an address), we trace how `&` and `&mut` generate two distinct types over the same 8-byte address representation, enforcing opposite `Copy` behavior and **aliasing-xor-mutability**.
- **Three contiguous sequence carriers (`[T; N]`, `&[T]`, and `Vec<T>`).** Fixed-size arrays `[T; N]` bake compile-time length `N` into the type; slice references `&[T]` erase `; N` into a dynamically sized type `[T]` and restore length inside a **16-byte fat pointer**; growable vectors `Vec<T>` manage a heap buffer through a **24-byte control header**, whose reallocation rules explain why borrowing an element blocks `push` and why indexing cannot move out non-`Copy` values.
- **UTF-8 strings and key-value maps (`str` / `String` and `HashMap<K, V>`).** Layering a valid-UTF-8 invariant atop `[u8]`, `&[u8]`, and `Vec<u8>` clarifies string ownership, three levels of text granularity, and char-boundary slicing; moving to the two-parameter `HashMap<K, V>` unpacks key-value ownership handoff, borrow conflicts across lookups, and in-place updates via the `Entry` API.

When you finish this chapter, whether writing application logic or reviewing AI-generated code, you should be able to answer three questions directly:

1. **Physical shape and storage location**: on a 64-bit target, is a variable on the stack an 8-byte thin pointer, a 16-byte slice fat pointer, a 24-byte container header, or inline contiguous elements—and do the target bytes live in the stack frame, a heap buffer, or read-only static data?
2. **Compile-time rejections and runtime panics**: why does holding a shared borrow (`&s`, `&v[0]`, or `map.get(k)`) block mutating methods like `push` or `insert`? Why can `v[0]` not move out a `String`? And why does slicing a string mid-character panic at runtime?
3. **Signature and container selection**: when designing function parameters, return types, and struct fields, how do you choose among `[T; N]`, `Vec<T>`, and `&[T]` (or between `String` and `&str`)—and why prefer `entry(k).or_insert(...)` when updating a `HashMap`?
