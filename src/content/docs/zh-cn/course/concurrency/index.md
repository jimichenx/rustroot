---
title: 共享、并发与异步
description: 从单线程 Rc 与内部可变性出发，推进到多线程 Send / Sync、通道与锁，再收束到 async / await、Future 与 Pin。
---

前面四篇一直守着一条前提：同一份数据只有一个所有者，同一时刻最多一条可变路径（见[所有权与借用](/guide/memory/summary/)与[引用与可变引用](/guide/types/reference-constructors/)）。真实程序很快会越出这条单行道——图结构需要多处共同持有节点，多线程需要并行处理任务，高并发 I/O 需要让少量线程调度大量等待中的连接。

本篇按执行模型的复杂度分三章展开：

- [单线程共享与内部可变性](/guide/concurrency/shared-and-interior-mutability/)：把多个所有者与运行时借用检查放进单线程环境，拆解 `Rc<T>`、`Weak<T>`、`Cell<T>`、`RefCell<T>` 以及索引图（Arena）。
- [多线程与并发](/guide/concurrency/threads-and-concurrency/)：跨出单线程后，用 `Arc<T>`、`mpsc` 通道、`Mutex<T>` / `RwLock<T>` 处理数据共享与修改，并用 `Send`、`Sync` 两个标记 Trait 在编译期挡住数据竞争。
- [异步并发：async / await、Future 与 Pin\<P\>](/guide/concurrency/async-and-pin/)：用编译器生成的状态机替代阻塞式线程等待，拆解 `Future::poll`、`Waker`、`tokio` 并发实战，以及自引用状态机为何需要 `Pin<P>`。
