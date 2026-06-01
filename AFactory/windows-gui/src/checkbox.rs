use gui::Checkbox;
// 导入 Checkbox 特征

pub struct WindowsCheckbox;
// 定义 Windows 平台的复选框类型

impl Checkbox for WindowsCheckbox {
// 为 WindowsCheckbox 实现 Checkbox 特征

    fn switch(&self) {
    // 实现切换方法

        println!("Windows checkbox switched.");
        // 模拟 Windows 复选框的切换

    }
    // switch 方法实现结束

}
// WindowsCheckbox 的 Checkbox 特征实现结束
