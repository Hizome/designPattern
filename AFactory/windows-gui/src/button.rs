use gui::Button;
// 导入 Button 特征

pub struct WindowsButton;
// 定义 Windows 平台的按钮类型
// 同样是单元结构体，通过类型名称区分平台

impl Button for WindowsButton {
// 为 WindowsButton 实现 Button 特征

    fn press(&self) {
    // 实现按下方法

        println!("Windows button pressed.");
        // 模拟 Windows 风格按钮的行为
        // 真实场景中可能是渲染一个 Win32 或 Fluent 风格的按钮

    }
    // press 方法实现结束

}
// WindowsButton 的 Button 特征实现结束
