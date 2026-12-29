---
title: 工程架构与系统边界
description: 向上掌握以 crate 与 mod 为边界的工程封装、类型驱动设计与生产级错误日志基建，横向看清编译期宏的代码生成机制，向下探明裸指针、unsafe 安全抽象边界与 FFI 系统边界。
---

走完前面五篇后，Rust 语言从单线程内存模型到高并发异步状态机的核心机制已经完整就位：[内存与所有权](/guide/memory/)、[类型](/guide/types/)、[泛型、Trait 与函数式组合](/guide/abstraction/)、[智能指针、借用与生命周期边界](/guide/pointers/)，以及[共享、并发与异步](/guide/concurrency/)。

作为本指南的收官之篇，视野转向工业级工程的顶层架构、编译期元编程、生产可观测性与底层公理边界，按五个章节收束全书：

- [项目组织、多包架构与测试体系](/guide/architecture/project-and-testing/)：理清最小编译单元 `crate` 与模块树 `mod` 的可见性规则，扩展到 Cargo `[workspace]` 多包缓存共享、`Features` 加法条件编译与 `Cargo.lock` 准则，并建立单元测试、集成测试与文档测试体系。
- [API 签名与类型驱动设计](/guide/architecture/type-driven-design/)：结合模块私有字段边界落地 `Newtype`（解析而非校验）、无重载灵活 API 与 `Builder`、零字节开销的 `Typestate` 与 `Cow<'a, B>`，重塑传统设计模式并总结 AI 协作时代的签名约束方法。
- [编译期元编程：宏](/guide/architecture/macros/)：从 `println!` 为何不移走变量切入，揭开编译期语法树展开与词法作用域隔离；掌握声明宏 `macro_rules!` 与三类过程宏，巡礼社区应用场景并划清编译成本边界。
- [生产级工程基建：数据边界、错误追踪与服务治理](/guide/architecture/error-and-observability/)：用 `serde` 与 `#[serde(try_from)]` 守住外部数据边界，用 `thiserror` 与 `anyhow` 分层治理错误，用 `tracing` 追踪异步上下文，并完成 `Arc<AppState>` 装配、`select!` 超时取消与平滑停机。
- [unsafe 安全抽象与系统边界](/guide/architecture/unsafe-and-boundaries/)：接回指针家族第三支裸指针 `*const T` / `*mut T`，盘点 `unsafe` 五项特权与未定义行为（UB）红线，复刻 `split_at_mut` 安全抽象，经 FFI（`#[repr(C)]` / `extern "C"`）跨越语言边界。

走完本篇后，先进入不编号的独立[实战篇：端到端 Webhook 审计派发器](/guide/capstone/)把核心机制串联成一个双包可运行工程，再到[结语：从物理内存到类型系统](/guide/epilogue/)回望主线并回到困难三角收束。
