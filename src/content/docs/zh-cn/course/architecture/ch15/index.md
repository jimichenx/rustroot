---
title: 项目组织、多包架构与测试体系
description: 从单文件内的 mod 容器树与最小编译单元 crate 出发，掌握 Cargo Workspace 多包缓存共享、Features 加法条件编译与 Cargo.lock 准则，并建立顺应模块边界的三层自动化测试防线。
id: project-and-testing
---

真实工业工程需要先立起物理骨架：几万行代码怎样拆进模块并封住敏感字段、多个子包怎样共享编译缓存与依赖版本锁、私有内部算法与对外公开 API 怎样通过自动化测试持续校验。

本章顺着从内到外的物理层级展开三节内容：

- [编译单元 crate 与模块封装边界](/guide/architecture/crates-and-modules/)：从单文件 `mod` 容器树理解父子可见性、多文件拆分、`::` 与 `.` 分工，以及 `mod` 级私有封装与 `pub use` 门面重导出。
- [多包工作空间、Features 条件编译与依赖治理](/guide/architecture/cargo-and-features/)：拆解 Cargo `[workspace]` 共享缓存与版本池、`Cargo.lock` 准则、特性并集的加法原则，以及日常检查与 Release 编译调优。
- [测试体系：单元测试、集成测试与文档测试](/guide/architecture/testing-system/)：顺着 `mod` 与 `crate` 边界组织同文件 `#[cfg(test)] mod tests`、外部黑盒 `tests/` 以及防止示例过期的 `///` 文档测试。
