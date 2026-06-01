use gui::{Button, Checkbox, GuiFactory, GuiFactoryDynamic};
// 批量导入所需的特征

use crate::button::WindowsButton;
// 导入本 crate 的 WindowsButton

use crate::checkbox::WindowsCheckbox;
// 导入本 crate 的 WindowsCheckbox

pub struct WindowsFactory;
// 定义 Windows 平台的具体工厂
// 它是抽象工厂模式中另一个"具体工厂"

impl GuiFactory for WindowsFactory {
// 为 WindowsFactory 实现静态分发工厂特征

    type B = WindowsButton;
    // 关联按钮类型为 WindowsButton
    // 这样这个工厂就专门生产 Windows 风格的控件

    type C = WindowsCheckbox;
    // 关联复选框类型为 WindowsCheckbox

    fn create_button(&self) -> Self::B {
    // 创建 Windows 按钮

        WindowsButton
        // 返回 WindowsButton 实例

    }
    // create_button 实现结束

    fn create_checkbox(&self) -> Self::C {
    // 创建 Windows 复选框

        WindowsCheckbox
        // 返回 WindowsCheckbox 实例

    }
    // create_checkbox 实现结束

}
// GuiFactory 实现结束

impl GuiFactoryDynamic for WindowsFactory {
// 为 WindowsFactory 实现动态分发工厂特征

    fn create_button(&self) -> Box<dyn Button> {
    // 动态创建按钮

        Box::new(WindowsButton)
        // 装箱后返回 trait object

    }
    // create_button 动态版本实现结束

    fn create_checkbox(&self) -> Box<dyn Checkbox> {
    // 动态创建复选框

        Box::new(WindowsCheckbox)
        // 装箱后返回

    }
    // create_checkbox 动态版本实现结束

}
// GuiFactoryDynamic 实现结束
