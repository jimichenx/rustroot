---
title: API 签名与类型驱动设计
description: "结合模块私有边界运用 Newtype、无重载灵活 API 与 Builder、编译期 Typestate 状态机以及写时复制 Cow<'a, B>，将业务规则编码进类型签名。"
id: type-driven-design
---

在上一章搭好模块边界、多包工作空间与测试体系之后，本章进入代码内部的接口与领域建模。

把上一章的模块私有字段边界，与前面建立的独立类型、泛型和所有权移动组合起来，就能把业务规则提前写进编译期类型签名，不给非法参数和乱序调用留出入口。本章按「单个值 → 多参数构造 → 调用顺序 → 读写分配 → 架构总纲」展开五节：

- [Newtype 模式与「解析而非校验」](/guide/architecture/newtype-and-parse/)：对比 `type` 别名与零内存开销的 `Newtype`，配合模块私有字段把校验收口在唯一构造入口。
- [灵活 API 签名设计：为什么没有函数重载与默认参数？](/guide/architecture/api-design-and-builder/)：从双向类型推断看清为何拒绝同名重载，掌握具名关联构造、转换 Trait 泛型、`..Default::default()` 与链式 `Builder`。
- [Typestate 模式：把业务状态流转编码进编译期](/guide/architecture/typestate-pattern/)：用零字节 `PhantomData` 状态标签与按值 `self` 约束调用顺序，并划清编译期 `Typestate` 与运行时 `enum` 的选型边界。
- [写时复制智能指针 Cow\<\'a, B\>](/guide/architecture/cow-clone-on-write/)：拆解 `Borrowed` / `Owned` 双变体枚举与 `Deref` 机制，在读多写少场景中消灭防御性堆分配。
- [设计模式重塑与人机协作](/guide/architecture/patterns-and-ai-rails/)：回看 1994 年 GoF 设计模式的历史成因，完成面向 Rust 的模式迁移，并总结 AI 协作时代用类型签名约束边界的方法。
