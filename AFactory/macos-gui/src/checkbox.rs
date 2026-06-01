use gui::Checkbox;
// 从 gui crate 导入 Checkbox 特征
// 这样我们就可以为 MacCheckbox 实现这个特征

pub struct MacCheckbox;
// 定义 MacCheckbox 单元结构体
// 和 MacButton 一样，用类型本身区分平台，不需要字段

impl Checkbox for MacCheckbox {
// 为 MacCheckbox 实现 Checkbox 特征

    fn switch(&self) {
    // 实现 switch 方法

        println!("Mac checkbox switched.");
        // 打印 Mac 风格复选框的切换动作
        // 在 Mac GUI 中，复选框通常是一个小方框，点击后打勾

    }
    // switch 方法实现结束

}
// MacCheckbox 的 Checkbox 特征实现结束
