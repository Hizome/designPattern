use gui::GuiFactory;
// 导入 GuiFactory 特征
// 注意这里只导入了特征本身，没有导入任何具体工厂或产品
// 这就是依赖倒置原则：高层模块（render）依赖抽象（trait），不依赖具体实现

pub fn render(factory: impl GuiFactory) {
// 定义一个公开的 render 函数
// impl GuiFactory 是泛型的语法糖，等价于 <T: GuiFactory>(factory: T)
// 这意味着这个函数可以接受任何实现了 GuiFactory 的具体类型
// 编译器会在编译期为每个具体类型（WindowsFactory/MacFactory）生成一份代码

    let button1 = factory.create_button();
    // 调用工厂的 create_button 方法创建第一个按钮
    // 由于 impl GuiFactory，编译器知道这里返回的具体类型是什么（如 WindowsButton）
    // 变量 button1 的类型在编译期就确定了，是栈上的具体值

    let button2 = factory.create_button();
    // 创建第二个按钮
    // 同一个工厂方法被调用两次，得到两个相同类型的按钮实例

    let checkbox1 = factory.create_checkbox();
    // 调用工厂的 create_checkbox 方法创建第一个复选框
    // 由于关联类型的约束，这个复选框的类型和按钮是配套的（都是 Windows 或都是 Mac）

    let checkbox2 = factory.create_checkbox();
    // 创建第二个复选框

    use gui::{Button, Checkbox};
    // 在函数内部局部导入 Button 和 Checkbox 特征
    // 这样下面调用 press() 和 switch() 时，编译器能找到这些方法
    // use 放在这里而不是文件顶部，是为了限制作用域，只在需要的地方导入

    button1.press();
    // 调用 button1 的 press 方法
    // 由于静态分发，编译器直接内联成 WindowsButton::press 或 MacButton::press

    button2.press();
    // 调用第二个按钮的 press 方法

    checkbox1.switch();
    // 调用第一个复选框的 switch 方法

    checkbox2.switch();
    // 调用第二个复选框的 switch 方法

}
// render 函数结束
// 这个函数完全不关心传入的是 WindowsFactory 还是 MacFactory
// 这就是抽象工厂模式的好处：客户端代码与具体产品解耦
