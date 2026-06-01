pub mod button;
// 声明并公开 button 模块
// 这行告诉 Rust：在这个 crate 里有一个叫 button 的模块，请去 button.rs 文件里找
// pub 表示外部代码可以通过 macos_gui::button 访问这个模块

pub mod checkbox;
// 声明并公开 checkbox 模块，对应 checkbox.rs 文件

pub mod factory;
// 声明并公开 factory 模块，对应 factory.rs 文件
// 这三个模块共同组成了 macOS 平台的 GUI 实现
