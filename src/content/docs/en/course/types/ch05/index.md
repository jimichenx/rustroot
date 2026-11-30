---
title: Functions and structs
description: Start from explicit function signatures, the 0-byte unit type (), and expression-oriented control flow to build flat inline structs, field-level partial moves, the three method receivers, and place-expression rules.
share: "Structs lay out fields flat without headers; methods state permissions via `&self`, `&mut self`, and `self`."
id: custom-types
---

The previous two chapters unpacked the core type constructors built into the language and standard library—references, arrays, slices, `Vec<T>`, strings, and `HashMap<K, V>`. This chapter turns to custom data modeling and behavior: writing function signatures, assembling composite types, and encoding access permissions directly into method receivers.

Programmers arriving from object-oriented languages typically hit three immediate differences on functions and structs: Rust has no `void` keyword, and an extra semicolon `;` on the last line of a function triggers a type error; `struct` declares flat inline data fields with no hidden object header, and moving one field out leaves the remaining fields individually usable; methods carry no implicit `this` pointer, requiring **`&self`**, **`&mut self`**, or **`self`** as an explicit first parameter.

This chapter builds that model in four steps:

- **Tuples, the unit type `()`, function signatures, and expression control flow.** Establish heterogeneous fixed-length tuples and the 0-byte unit type `()` that replaces `void`; see how explicit function signatures act as compile-time check boundaries, how a trailing semicolon `;` turns a value-producing expression into a `()`-yielding statement, and how `{ ... }`, `if / else`, and `loop` evaluate directly to values.
- **Structs (`struct`) and field-level partial moves.** Unpack the flat inline layout of named-field, tuple, and unit structs, explain why custom structs move by default unless marked `#[derive(Clone, Copy)]`, and trace how the compile-time state table tracks validity down to individual fields after a partial move.
- **The three method receivers and dot-call resolution.** Separate data layout (`struct`) from behavior (`impl`), distinguish associated functions (`::`) from methods (`.`), map `&self`, `&mut self`, and `self` onto borrowing and move rules, and pin down the exact safety boundary of autoref and autoderef.
- **Place expressions and value expressions.** Separate place expressions designating existing memory slots (`x`, `*r`, `v[i]`, `p.f`) from value expressions computing fresh results, unifying assignment targets with the compile-time rules governing when non-`Copy` values may move out of a slot.

When you finish this chapter, you should be able to answer four questions directly:

1. How does adding or omitting a trailing semicolon `;` at the end of a function body or `if / else` branch change the type it evaluates to?
2. After a non-`Copy` field moves out of a struct, what is the compile-time status of the moved field, the struct as a whole, and its untouched sibling fields?
3. When designing or reviewing methods, how do you choose among `&self`, `&mut self`, and consuming `self`—and why can an immutable binding not call `.push(...)`?
4. Why does Rust allow moving a `String` out of a struct field `p.f` while rejecting moves out of an indexed slot `v[i]` or a dereferenced reference `*r`?
