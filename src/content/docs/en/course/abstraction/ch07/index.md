---
title: Generics and traits
description: Derive compile-time monomorphization from headerless stack data, master traits, associated types, the standard-library trait map, conversion and view traits, and the orphan rule, and see how Rust's tiny kernel divides labor with libraries.
share: "Headerless data drives compile-time monomorphization; traits split behavior, views, and coherence from type definitions."
id: generics-and-traits
---

The previous part focused on **using** type constructors supplied by the standard library: plugging `i32` into `Vec<T>` to form `Vec<i32>`, plugging `String` into `Option<T>` to form `Option<String>`, and attaching methods to one concrete type at a time with inherent `impl` blocks.

This chapter shifts from individual concrete types to cross-type abstraction. When you define your own generic structs and functions with `<T>`, what machine code does the compiler emit? And when unrelated types need to expose a shared capability without class inheritance, how do **traits** enforce static checking, bridge diverse input types, and preserve global coherence across crates?

This chapter builds that model in nine steps:

- **Generics and monomorphization**: trace `<T>` across its four syntactic positions and derive from headerless stack values why generic functions expand into separate machine-code routines per concrete type at compile time.
- **Traits and generic bounds**: see why a trait cannot serve as a parameter type directly, why an unconstrained `<T>` rejects even `+`, and how `<T: Trait>` enforces two-way signature checking and retroactive extension.
- **Generic traits and associated types**: compare `trait From<T>` with `trait Iterator { type Item; }`, separating traits a type may implement many times (one-to-many) from traits that lock down one output type (one-to-one).
- **The standard-library trait landscape**: map standard-library traits across compiler language hooks (`#[lang]`), everyday `#[derive]` staples, and pure library conventions, setting up the conversion and view traits that follow.
- **`From`, `Into`, and blanket implementations**: start from conversion direction and lossless widening, unpack how a blanket implementation grants `Into` automatically to every `From` implementation, and apply both to zero-copy layered mapping, `<T: Into<Target>>` inputs, and `?` error unification.
- **View traits and read-only APIs**: use `AsRef`, `AsMut`, and `?Sized` to accept varied inputs and expose custom buffers without heap allocation, and distinguish `Borrow`'s hash-and-equality guarantee for `HashMap` lookups.
- **Fallible conversions, slice upgrades, and cost prefixes**: enforce validation boundaries with `TryFrom`, upgrade dynamically sized slices to owned heap containers with `ToOwned` (contrasting `.to_owned()` with `.to_string()`), supply explicit defaults with `Default`, and review APIs by `as_`, `to_`, and `into_` prefixes.
- **The orphan rule and coherence**: trace why uniqueness stops at crate boundaries, decode foreign-container restrictions (`E0117`) and blanket overlaps (`E0119`), and apply the newtype and extension-trait patterns.
- **Kernel mechanisms, lang items, and library policy**: step back to see how `#[lang]` string hooks and library conventions keep Rust's language kernel tiny enough to run under `#![no_std]` across `core`, `alloc`, and `std`.

When you finish this chapter, you should be able to answer five questions directly:

1. Given headerless raw bytes on the stack, how does `fn swap<T>(a: T, b: T)` handle both 1-byte `u8` values and 24-byte `String` values without runtime overhead?
2. Why does `fn notify(item: Summary)` fail to compile unlike a Java interface parameter, and what does `<T: Summary>` check inside the function body versus at call sites?
3. Both `<T: Into<Endpoint>>` and `<P: AsRef<Path>>` widen accepted argument types—how do they differ in ownership transfer and heap allocation, and why does `HashMap<String, V>::get("key")` require `Borrow<str>` instead of `AsRef<str>`?
4. Why does implementing `From<ParseIntError>` for a top-level error enum let `?` convert `ParseIntError` automatically, and why must narrowing conversions use `TryFrom` instead?
5. Why does `impl From<LocalId> for Vec<u8>` compile while `impl Display for Vec<LocalId>` violates the orphan rule, and into which two camps do standard-library traits divide relative to the compiler?
