---
title: Static dispatch, dynamic dispatch, and choosing polymorphism
description: Trace the boundary between compile-time monomorphization and runtime type erasure, unpack the 16-byte dyn Trait fat pointer and vtable, derive dyn compatibility, and establish a decision rule for enums versus traits without class inheritance.
share: "Monomorphization stops when types vary at runtime. Unpack 16-byte dyn Trait fat pointers, vtables, and closed-vs.-open polymorphism."
id: dispatch-and-architecture
---

Everything up to this point rests on **compile-time static resolution**: stack slot sizes are fixed before the program runs, cleanup instructions are inserted at scope exit, and generic `<T: Trait>` code expands through monomorphization into dedicated machine-code routines per concrete type (static dispatch).

That model hits a hard boundary whenever a function's return type depends on a runtime condition, or a single `Vec` needs to hold several distinct structs that implement the same trait. This chapter crosses the divide from compile-time static resolution to runtime dynamic dispatch in four steps:

- **Runtime limits of monomorphization**: test heterogeneous collections and runtime branching returns against `impl Trait`, expose why `impl Trait` remains static monomorphization, and align the static-to-dynamic switch with slice fat pointers.
- **`dyn Trait` and 16-byte fat pointers**: follow the same type-constructor pattern as `&[T]` to see why erasing a concrete type turns an 8-byte reference into a 16-byte fat pointer `(data_ptr, vtable_ptr)` backed by a read-only `vtable`.
- **Static vs. dynamic dispatch and `dyn` compatibility**: compare direct inlinable calls against vtable indirection and binary size, then derive the `E0038` `dyn` compatibility rules straight from vtable and stack-frame physics.
- **Organizing code and choosing polymorphism without `class`**: unbundle the traditional `class` into structs, inherent `impl` blocks, and traits, replacing inheritance trees with composition and the closed-`enum` versus open-trait decision rule.

When you finish this chapter, you should be able to answer four questions directly:

1. Why does `fn choose_item(flag: bool) -> impl Summary` fail to compile when its `if` and `else` branches return two different structs that both implement `Summary`?
2. Why does `&Article` occupy 8 bytes on a 64-bit target while `&dyn Summary` occupies 16 bytes, where does the second machine word point, and what lives inside that table?
3. Why does a trait with `fn clone_self(&self) -> Self` or a generic method `fn tag<U>(&self, x: U)` fail to form `&dyn Trait`?
4. When multiple domain variants share behavior, what criterion decides between an `enum`, a generic `<T: Trait>`, and `Box<dyn Trait>`?
