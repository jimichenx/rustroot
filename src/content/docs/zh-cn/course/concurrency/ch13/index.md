---
title: 多线程与并发
description: 跨出单线程后，拆解线程创建与数据传递、Arc<T> 原子引用计数、mpsc 通道、Mutex<T> 与 RwLock<T> 互斥锁，以及 Send / Sync 编译期并发安全模型。
id: threads-and-concurrency
---

上一章在单线程前提下放宽了唯一所有权与编译期借用检查，但 `Rc<T>` 与 `RefCell<T>` 都不含任何硬件同步原语。一旦程序启动多个操作系统线程，多个 CPU 核心就会在同一时刻并发读写同一块内存。

本章沿「数据怎样跨线程流动」的脉络展开五节内容：

- [创建线程与数据传递](/guide/concurrency/threads-and-scope/)：用 `thread::spawn` 与 `move` 移交数据所有权，在作用域内借用时使用 `thread::scope`。
- [跨线程共享：Arc\<T\>](/guide/concurrency/arc-atomic-sharing/)：看清 `Rc<T>` 非原子计数的数据竞争，用硬件原子指令支持的 `Arc<T>` 跨线程共享只读数据。
- [消息传递：通道（Channel）](/guide/concurrency/message-passing-channels/)：用 `mpsc` 在线程之间按值转移所有权，掌握多生产者扇入、关闭发送端与有界反压。
- [共享状态与锁：Mutex\<T\> 与 RwLock\<T\>](/guide/concurrency/mutex-and-shared-state/)：把被保护的数据直接包进锁容器，借由守卫 `Drop` 自动解锁，并控制锁粒度与自死锁。
- [Send 与 Sync](/guide/concurrency/send-and-sync/)：理解编译器用来拦截数据竞争的两枚自动标记 Trait，以及遇到 `E0277` 时的排查路径。
