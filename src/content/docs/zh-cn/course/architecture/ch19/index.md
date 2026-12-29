---
title: unsafe 安全抽象与系统边界
description: 认识 unsafe 与裸指针，掌握标准库如何将 unsafe 封装进安全签名并严守 UB 红线，以及通过 FFI（C ABI）跨越语言边界。
id: unsafe-and-boundaries
---

前面各章都留在 Safe Rust 的静态保障之内。但标准库自身为了写出 `Vec<T>`、`Rc<T>`、`Arc<T>` 与 `split_at_mut`，以及与硬件寄存器、操作系统内核或外部 C / Python 代码交互时，都必须越过编译器自动证明的边界。

本章分三节展开：

- [为什么需要 unsafe：证明边界与裸指针](/guide/architecture/why-unsafe-and-raw-pointers/)：从编译期演绎证明与人工安全公理视角理解 `unsafe`，破除「关闭借用检查器」的误解，掌握裸指针与五项底层特权。
- [安全抽象与未定义行为红线](/guide/architecture/safe-abstractions-and-ub/)：复刻标准库 `split_at_mut`，理解为何安全抽象的信任边界是整个 `mod` 模块，并划清未定义行为（UB）红线与 `Miri` 检测工具。
- [跨越语言边界：FFI 与 C ABI](/guide/architecture/ffi-and-c-abi/)：理清标准 C ABI，掌握双向跨语言调用封装，以及用 `#[repr(C)]` 对齐结构体内存字节布局。

读完本章后，可进入不编号的独立[实战篇：端到端 Webhook 审计派发器](/guide/capstone/)完成一次双包工程综合演练，最后在[结语：从物理内存到类型系统](/guide/epilogue/)串联推导链并重看困难三角。
