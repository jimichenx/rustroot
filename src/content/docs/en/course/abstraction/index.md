---
title: "Generics, traits, and functional composition"
description: Start from compile-time monomorphization and traits to express shared behavior across types, then connect ownership rules to dynamic dispatch, iterators, and closures.
---

The previous two parts unpacked the memory representation and safety constraints of individual concrete types: modeling AND relationships with product types (`struct`), OR relationships with sum types (`enum`), and catching dangling references and null pointers at compile time.

Once a codebase grows beyond a few types, the next architectural question surfaces: **when a dozen distinct concrete types share a processing pipeline or implement a common set of operations, how does Rust organize that shared behavior without `class extends` inheritance?**

Starting from where type metadata lives at compile time and runtime, this part progresses through three chapters:

- **[Generics and traits](/guide/abstraction/generics-and-traits/)**: trace generic type parameters `<T>` down to on-demand compile-time monomorphization, attach cross-type behavior, conversion views, and coherence boundaries via traits, and see how a minimal compiler kernel collaborates with standard libraries.
- **[Static dispatch, dynamic dispatch, and choosing polymorphism](/guide/abstraction/dispatch-and-architecture/)**: locate the runtime limits of monomorphization, unpack the 16-byte `dyn Trait` vtable fat pointer and `dyn` compatibility, and establish design criteria for closed `enum` types versus open traits.
- **[Iterators and closures](/guide/abstraction/iterators-and-closures/)**: strip away the syntactic sugar of `for` loops and `|x| ...` closures to see how the three receiver forms, associated types, and monomorphization converge into zero-cost functional pipelines.

Smart pointers and lifetime parameters across function boundaries belong to the next part; this part focuses on cross-type traits and the true runtime cost of polymorphism.
