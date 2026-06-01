mod render;
// 声明 render 模块
// 引入同级目录下的 render.rs

use render::render;
// 导入 render 模块中的 render 函数

use gui::GuiFactoryDynamic;
// 导入 GuiFactoryDynamic 特征
// 这里需要导入特征，因为下面要显式写出 &dyn GuiFactoryDynamic 类型

use macos_gui::factory::MacFactory;
// 导入 Mac 平台工厂

use windows_gui::factory::WindowsFactory;
// 导入 Windows 平台工厂

fn main() {
// 程序入口函数

    let windows = false;
    // 布尔变量，这次设为 false，所以会走 Mac 分支
    // 在动态分发场景中，这个值往往是运行时才确定的（用户输入、配置文件、运行时检测）

    // Allocate a factory object in runtime depending on unpredictable input.
    // 普通注释，解释下面的代码：根据不可预测的运行时输入分配工厂对象
    let factory: &dyn GuiFactoryDynamic = if windows {
    // 显式声明 factory 变量的类型为 &dyn GuiFactoryDynamic
    // 这是 trait object 引用，一个胖指针
    // if 表达式根据 windows 的值选择分支

        &WindowsFactory
        // 如果 windows 为真，取 WindowsFactory 的引用
        // & 获取不可变引用
        // 由于显式类型标注 &dyn GuiFactoryDynamic，这里会发生"强制类型转换"（coercion）
        // WindowsFactory 被转换为 GuiFactoryDynamic 的 trait object

    } else {
    // windows 为假时的分支

        &MacFactory
        // 取 MacFactory 的引用
        // 同样被强制转换为 &dyn GuiFactoryDynamic

    };
    // if 表达式结束
    // 关键：无论走哪个分支，最终 factory 的类型完全一样：&dyn GuiFactoryDynamic
    // 这就是为什么可以赋值给同一个变量

    // Factory invocation can be inlined right here.
    // 注释说明：工厂调用可以直接内联写在这里
    let button = factory.create_button();
    // 通过 trait object 调用 create_button
    // 运行时查 vtable，找到 MacFactory::create_button（因为 windows=false）
    // 返回 Box<dyn Button>

    button.press();
    // 调用 trait object 的 press 方法
    // 同样通过 vtable 间接调用 MacButton::press

    // Factory object can be passed to a function as a parameter.
    // 注释说明：工厂对象可以作为参数传递给函数
    render(factory);
    // 调用 render 函数，传入 factory
    // 由于 factory 已经是 &dyn GuiFactoryDynamic 类型，完全匹配 render 的参数类型
    // 这里不发生单态化，因为 render 只有一份机器码

}
// main 函数结束
