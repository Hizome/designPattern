mod render;
// 声明 render 模块
// Rust 会查找同级目录下的 render.rs 文件作为该模块的内容
// mod 关键字用于引入模块，使当前文件可以使用 render 模块中的公开项

use render::render;
// 从 render 模块导入 render 函数
// 这里 ::render 表示模块 render 中的函数 render

use macos_gui::factory::MacFactory;
// 从 macos_gui crate 的 factory 模块导入 MacFactory 结构体
// 这是具体实现类，来自外部 crate
// Cargo.toml 中的 [dependencies] 声明让这些外部 crate 可用

use windows_gui::factory::WindowsFactory;
// 从 windows_gui crate 的 factory 模块导入 WindowsFactory 结构体

fn main() {
// 程序的入口函数
// 每个 Rust 可执行程序必须有一个 main 函数，作为执行的起点

    let windows = true;
    // 声明一个布尔变量 windows，初始值为 true
    // 这个变量模拟了一个"平台选择"的配置
    // 在真实应用中，这可能是从环境变量、配置文件或命令行参数读取的

    if windows {
    // 条件判断：如果 windows 为真

        render(WindowsFactory);
        // 调用 render 函数，传入 WindowsFactory 实例
        // WindowsFactory 是单元结构体，类型名就是构造器，不需要括号
        // 由于 impl GuiFactory，编译器在这里实例化出 render<WindowsFactory> 版本

    } else {
    // 否则（windows 为假）

        render(MacFactory);
        // 调用 render 函数，传入 MacFactory 实例
        // 编译器在这里实例化出 render<MacFactory> 版本

    }
    // if-else 结束

}
// main 函数结束
// 程序退出
