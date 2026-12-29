---
title: "异步并发：async / await、Future 与 Pin<P>"
description: 从 OS 线程的高并发 I/O 成本出发，拆解编译器生成的无栈状态机、Future::poll 与 Waker 唤醒机制、tokio 并发避坑以及 Pin<P> 对自引用状态机的固定保证。
id: async-and-pin
---

上一章解决的是「多线程同时操作同一份内存时如何避免数据竞争」。当服务需要同时维持数万条网络 I/O 连接，且每条连接大部分时间都在等待对端响应时，为每个连接分配一个操作系统线程会在栈内存与上下文切换上付出高昂代价。

本章换到另一套执行模型，用少量工作线程协同推进海量挂起任务：

- [异步编程全景：状态机与运行时](/guide/concurrency/async-overview/)：拆开编译器生成的无栈 `enum` 状态机，以及事件循环与工作线程池怎样协作推进任务。
- [Future Trait 与 poll：状态机的推进机制](/guide/concurrency/future-and-poll/)：理解惰性 `Future`、`Poll` 返回值与就绪唤醒句柄 `Waker`，亲手写出最小异步执行器。
- [async / await 实战与并发避坑](/guide/concurrency/async-await-in-practice/)：在 `tokio` 中区分顺序 `.await`、`join!` 与 `spawn`，避开阻塞工作线程与持锁跨 `.await` 两类高频事故。
- [自引用状态机与 Pin\<P\>](/guide/concurrency/pin-and-self-reference/)：看清跨 `.await` 借用局部变量为什么会造出自引用结构体，以及 `Pin<P>` 与 `Unpin` 如何阻止它在建立自引用后被搬移。
