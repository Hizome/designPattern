use gui::{Button, Checkbox, GuiFactory, GuiFactoryDynamic};
// 批量导入 gui crate 中的四个特征
// 花括号表示同时导入多个项，用逗号分隔
// 这个工厂需要同时实现静态和动态两个工厂特征

use crate::button::MacButton;
// 从本 crate 的 button 模块导入 MacButton
// crate:: 表示"当前 crate 的根命名空间"
// 这是 Rust 2018 edition 起的模块路径语法

use crate::checkbox::MacCheckbox;
// 从本 crate 的 checkbox 模块导入 MacCheckbox

pub struct MacFactory;
// 定义 MacFactory 单元结构体
// 这个结构体就是抽象工厂模式中的"具体工厂"
// 它负责生产 Mac 风格的一整套 GUI 控件

impl GuiFactory for MacFactory {
// 为 MacFactory 实现静态分发的 GuiFactory 特征

    type B = MacButton;
    // 指定关联类型 B 的具体类型为 MacButton
    // 这意味着这个工厂创建的按钮永远是 MacButton
    // 编译器看到 Self::B 就会替换成 MacButton

    type C = MacCheckbox;
    // 指定关联类型 C 为 MacCheckbox
    // 一个工厂的两组关联类型保证了产品的配套性（Mac 按钮 + Mac 复选框）

    fn create_button(&self) -> Self::B {
    // 实现创建按钮的方法
    // 返回类型 Self::B 在这里就是 MacButton

        MacButton
        // 直接返回 MacButton 的一个实例
        // 因为 MacButton 是单元结构体，不需要 new()，类型名本身就是构造器

    }
    // create_button 实现结束

    fn create_checkbox(&self) -> Self::C {
    // 实现创建复选框的方法

        MacCheckbox
        // 返回 MacCheckbox 实例

    }
    // create_checkbox 实现结束

}
// GuiFactory 实现结束

impl GuiFactoryDynamic for MacFactory {
// 为 MacFactory 实现动态分发的 GuiFactoryDynamic 特征

    fn create_button(&self) -> Box<dyn Button> {
    // 创建按钮，但返回的是 Box<dyn Button>
    // dyn Button 是动态类型，必须用 Box 包装

        Box::new(MacButton)
        // Box::new() 在堆上分配内存，把 MacButton 放进去
        // 返回的 Box<dyn Button> 是一个胖指针（数据指针 + vtable 指针）
        // 调用者不知道里面具体是 MacButton 还是 WindowsButton，只知道它是某种 Button

    }
    // create_button 动态版本实现结束

    fn create_checkbox(&self) -> Box<dyn Checkbox> {
    // 创建复选框的动态版本

        Box::new(MacCheckbox)
        // 同样装箱后返回

    }
    // create_checkbox 动态版本实现结束

}
// GuiFactoryDynamic 实现结束
