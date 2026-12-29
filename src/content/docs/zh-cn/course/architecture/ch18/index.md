---
title: "生产级工程基建：数据边界、错误追踪与服务治理"
description: 按生产服务的完整运行链路打通 serde 零反射数据边界与配置装配、thiserror 与 anyhow 分层错误架构、tracing 异步结构化追踪，以及显式依赖装配、超时取消与平滑停机。
id: error-and-observability
---

走完模块封装、类型驱动设计与编译期宏之后，沿着生产服务从请求进门到进程退出的完整链路，还需要立起四块日常高频的基础设施：外部数据反序列化、多层异构错误传播、高并发异步日志追踪，以及运行期状态与停机治理。

本章串联代数数据类型、转换 Trait、动态分发、异步状态机与过程宏，分四节把整条链路打通：

- [跨系统数据边界：serde 零反射模型、类型校验衔接与配置装配](/guide/architecture/serde-and-config/)：用编译期数据模型隔开业务类型与外部格式，以 `#[serde(try_from)]` 守住 `Newtype` 私有构造边界，并完成启动期强类型配置装配。
- [工业级错误处理架构：Error Trait、thiserror 与 anyhow](/guide/architecture/error-architecture/)：从 `std::error::Error` 基础协议出发，确立领域内层 `thiserror` 闭合枚举、应用顶层 `anyhow` 类型擦除与惰性上下文的分层规范。
- [从 Log4j 到 tracing：门面解耦、结构化日志与异步 Span 追踪](/guide/architecture/logging-and-tracing/)：推演 `ThreadLocal` 在多线程异步轮询下的串台与丢失，掌握 `tracing` 结构化键值、`Span` 区间追踪与顶层单点错误记录。
- [服务状态与并发韧性：显式依赖装配、select! 超时取消与平滑停机](/guide/architecture/service-lifecycle/)：用 `Arc<AppState>` 显式传递依赖，从 `Drop` 状态机即取消理解 `timeout`、`tokio::select!` 取消安全性及在途任务排空。
