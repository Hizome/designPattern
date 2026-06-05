mod creational; // 声明创建型模式模块，Rust 会加载 src/creational/mod.rs。 
mod structural; // 声明结构型模式模块，Rust 会加载 src/structural/mod.rs。 
mod behavioral; // 声明行为型模式模块，Rust 会加载 src/behavioral/mod.rs。 

fn main() { // 程序入口函数，cargo run 会从这里开始执行。 
    println!("=== Creational Patterns / 创建型模式 ==="); // 打印创建型模式标题。 
    creational::factory_method::run(); // 运行工厂方法示例。 
    creational::abstract_factory::run(); // 运行抽象工厂示例。 
    creational::builder::run(); // 运行建造者示例。 
    creational::prototype::run(); // 运行原型示例。 
    creational::singleton::run(); // 运行单例示例。 
    println!("\n=== Structural Patterns / 结构型模式 ==="); // 打印结构型模式标题。 
    structural::adapter::run(); // 运行适配器示例。 
    structural::bridge::run(); // 运行桥接示例。 
    structural::composite::run(); // 运行组合示例。 
    structural::decorator::run(); // 运行装饰器示例。 
    structural::facade::run(); // 运行外观示例。 
    structural::flyweight::run(); // 运行享元示例。 
    structural::proxy::run(); // 运行代理示例。 
    println!("\n=== Behavioral Patterns / 行为型模式 ==="); // 打印行为型模式标题。 
    behavioral::chain_of_responsibility::run(); // 运行责任链示例。 
    behavioral::command::run(); // 运行命令示例。 
    behavioral::interpreter::run(); // 运行解释器示例。 
    behavioral::iterator::run(); // 运行迭代器示例。 
    behavioral::mediator::run(); // 运行中介者示例。 
    behavioral::memento::run(); // 运行备忘录示例。 
    behavioral::observer::run(); // 运行观察者示例。 
    behavioral::state::run(); // 运行状态示例。 
    behavioral::strategy::run(); // 运行策略示例。 
    behavioral::template_method::run(); // 运行模板方法示例。 
    behavioral::visitor::run(); // 运行访问者示例。 
} // main 函数结束。 
