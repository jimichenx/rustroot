---
title: 单线程共享与内部可变性
description: 在单线程前提下拆解引用计数 Rc<T> 与 Weak<T>、内部可变性 Cell<T> 与 RefCell<T>，以及共享可变图与索引图 Arena 的工程取舍。
id: shared-and-interior-mutability
---

前面各篇立下的两条规则——「一份数据只有一个所有者」与「共享就只读、可变就独占」——覆盖了绝大多数顺序代码。

但在链表、树、图、观察者列表或测试桩这类结构里，数据常常需要被多处共同持有，甚至在只读方法签名 `&self` 下局部改写内部状态。本章留在**单线程**范围内，先把这套需求用到的两类工具和它们的代价拆开：

- [Rc\<T\> 与 Weak\<T\>：单线程引用计数](/guide/concurrency/rc-and-weak/)：让堆上同一份数据拥有多个栈上持有者，并用 `Weak<T>` 切断循环引用泄漏。
- [Cell\<T\> 与 RefCell\<T\>：内部可变性](/guide/concurrency/cell-and-refcell/)：理解值整进整出的 `Cell<T>`，以及把读写排他检查移到运行时的 `RefCell<T>`。
- [Rc\<RefCell\<T\>\> 与索引图（Arena）](/guide/concurrency/rc-refcell-and-arena/)：组合两者构建双向链表或图结构，看清跨调用重入导致 `panic` 的风险，并对比 `Vec<T> + usize` 索引图的静态安全方案。

本章所有工具都不包含线程同步指令。跨线程共享与并发修改留在下一章[多线程与并发](/guide/concurrency/threads-and-concurrency/)展开。
