---
title: "编译期元编程：宏"
description: 从 println! 为何不转移所有权切入，看清 Rust 如何通过编译期代码展开替代运行时反射，掌握声明宏与三类过程宏的工作机制，巡礼社区核心应用场景并划清编译成本边界。
id: macros
---

从最初的 `println!`、`vec!`、`#[derive(Debug, Clone)]`，到异步与测试里的 `#[tokio::main]`、`#[test]`、`assert_eq!`，宏贯穿了前面每一篇的代码实验。

由于 Rust 结构体没有对象头，编译后字段名被擦除、运行时不存在反射，这一章专门掀开编译期元编程的底层机制——看清带 `!` 和 `#[...]` 的语法如何在类型检查之前展开为普通 Rust 代码：

- [为什么需要宏：从 println! 破案到编译期代码生成](/guide/architecture/why-macros/)：拆开 `println!` 自动补 `&` 的展开过程，对比运行时反射与编译期展开，理解词法作用域隔离。
- [声明宏 macro_rules!：针对代码片段的模式匹配](/guide/architecture/declarative-macros/)：把声明宏还原为编译期的 `match`，写出 `my_vec!` 与批量生成 `Newtype` 的宏，并掌握展开调试工具。
- [过程宏祛魅：#[derive]、属性宏与函数式宏](/guide/architecture/procedural-macros/)：拆解运行在编译器里的 `TokenStream -> TokenStream` 函数与独立 `proc-macro` crate 要求，还原 `#[derive(Debug)]`、`#[tokio::main]` 与 `#[test]`。
- [生态全景与工程边界：社区用宏做什么，何时该克制](/guide/architecture/macros-in-ecosystem/)：巡礼 `serde`、`thiserror`、`clap`、内嵌 DSL 与 `sqlx::query!`，直面编译耗时与工具链成本并划清选型准则。
