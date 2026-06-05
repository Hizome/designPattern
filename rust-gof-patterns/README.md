# Rust GoF Design Patterns

这个目录包含一份可直接运行的 Rust 版 GoF 23 种设计模式示例。

运行方式：

```bash
cd /Users/harry/Play/designPattern/rust-gof-patterns
cargo run
```

程序入口：

- `/Users/harry/Play/designPattern/rust-gof-patterns/src/main.rs`

源码结构：

- `/Users/harry/Play/designPattern/rust-gof-patterns/src/creational/`：创建型模式
- `/Users/harry/Play/designPattern/rust-gof-patterns/src/structural/`：结构型模式
- `/Users/harry/Play/designPattern/rust-gof-patterns/src/behavioral/`：行为型模式

每个设计模式都拆成了独立文件，例如：

- `/Users/harry/Play/designPattern/rust-gof-patterns/src/creational/factory_method.rs`
- `/Users/harry/Play/designPattern/rust-gof-patterns/src/structural/adapter.rs`
- `/Users/harry/Play/designPattern/rust-gof-patterns/src/behavioral/observer.rs`

已覆盖的设计模式：

- 创建型：工厂方法、抽象工厂、建造者、原型、单例
- 结构型：适配器、桥接、组合、装饰器、外观、享元、代理
- 行为型：责任链、命令、解释器、迭代器、中介者、备忘录、观察者、状态、策略、模板方法、访问者

代码中的每一行 Rust 代码都配有中文注释，注释重点放在 Rust 写法、所有权、trait、trait object、泛型、`Rc`、`RefCell`、`OnceLock` 等学习点上。
