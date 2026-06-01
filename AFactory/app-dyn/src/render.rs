//! The code demonstrates that it doesn't depend on a concrete
//! factory implementation.
// 模块级文档注释（以 //! 开头），用于描述整个 render 模块的用途
// 这两行说明这个模块的核心思想：不依赖任何具体工厂实现
// 文档注释会出现在 rustdoc 生成的文档中

use gui::GuiFactoryDynamic;
// 导入动态分发的工厂特征
// 和 app 版本不同，这里只导入动态特征，因为 render 函数接收的是 trait object

/// Renders GUI.
// 文档注释，描述下面的 render 函数的功能：渲染 GUI
pub fn render(factory: &dyn GuiFactoryDynamic) {
// 定义公开的 render 函数
// &dyn GuiFactoryDynamic 是 trait object 的不可变引用
// dyn 关键字显式表明这是一个动态分发的特征对象
// & 表示借用，函数不拥有这个工厂，只是临时使用
// 关键区别：这里的 factory 参数类型在编译期是固定的（就是 &dyn GuiFactoryDynamic）
// 编译器不需要为不同工厂生成多份代码，只需要生成一份

    let button1 = factory.create_button();
    // 调用工厂的 create_button 方法
    // 返回的是 Box<dyn Button>，一个胖指针，指向堆上的某个按钮对象
    // 编译器不知道也不关心它到底是 MacButton 还是 WindowsButton

    let button2 = factory.create_button();
    // 创建第二个按钮
    // 两次调用返回的可能是不同类型（虽然在这个例子里是同一个工厂）
    // 但在动态分发下，两次返回的 Box<dyn Button> 可以来自完全不同的工厂

    let checkbox1 = factory.create_checkbox();
    // 创建第一个复选框
    // 返回 Box<dyn Checkbox>

    let checkbox2 = factory.create_checkbox();
    // 创建第二个复选框

    button1.press();
    // 调用 press 方法
    // 运行时通过 vtable 查找具体实现，然后跳转执行
    // 比静态分发多了一层间接调用

    button2.press();
    // 调用第二个按钮的 press 方法

    checkbox1.switch();
    // 调用第一个复选框的 switch 方法

    checkbox2.switch();
    // 调用第二个复选框的 switch 方法

}
// render 函数结束
// 虽然这个函数和 app 版本看起来几乎一样，但底层机制完全不同：
// - app 版本：编译期单态化，零开销
// - app-dyn 版本：运行时虚表调用，有间接开销
