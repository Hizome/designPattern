use gui::Button;
// 从 gui crate 中导入 Button 特征
// gui 是我们在 Cargo.toml 中声明的依赖
// use 表示我们想在这里使用 Button 这个名称，而不需要写完整路径 gui::Button

pub struct MacButton;
// 定义一个公开的结构体 MacButton
// 这里 MacButton 后面直接跟分号，表示它是一个"单元结构体"（unit struct）
// 单元结构体没有任何字段，大小为 0 字节，但类型上仍然是一个独立的类型
// 在抽象工厂中，不同平台的产品往往只需要类型区分，不需要额外状态

impl Button for MacButton {
// impl 关键字表示"为某个类型实现某个特征"
// 这里是为 MacButton 类型实现 Button 特征
// 只有实现了 Button，MacButton 才能被当作按钮使用

    fn press(&self) {
    // 实现 Button 特征中声明的 press 方法
    // &self 参数自动传入，这里 self 就是 MacButton 实例

        println!("Mac button pressed.");
        // 调用标准库的 println! 宏，向标准输出打印字符串
        // 这行模拟了 Mac 风格按钮被按下时的行为
        // 在真实应用中，这里可能是渲染一个 Aqua 风格的按钮动画

    }
    // press 方法实现结束

}
// MacButton 的 Button 特征实现结束
