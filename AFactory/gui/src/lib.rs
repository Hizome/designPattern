pub trait Button {
// 定义一个公开的特征（trait）叫做 Button，相当于 Java/C++ 中的接口
// 特征描述了一类类型所共有的行为，任何实现了这个特征的类型都能被当作 Button 使用

    fn press(&self);
    // 声明一个方法 press，参数是 &self（对自身的不可变借用）
    // 这个方法没有默认实现，具体的实现必须由每个实现该特征的类型来提供
    // &self 表示调用时不需要获取所有权，只是读取/调用方法

}
// Button 特征的定义结束

pub trait Checkbox {
// 定义另一个公开特征 Checkbox，描述复选框的行为

    fn switch(&self);
    // 声明 switch 方法，&self 同样表示不可变借用
    // 复选框的切换操作在这里只声明，不实现

}
// Checkbox 特征定义结束

/// 静态分发版本：通过关联类型在编译期确定具体类型
// 文档注释（三个斜杠），用于生成文档，向使用者说明这个特征的用途
pub trait GuiFactory {
// 定义 GuiFactory 特征，这是抽象工厂模式的核心接口
// 一个工厂负责创建一组相关产品（Button 和 Checkbox）

    type B: Button;
    // 声明一个关联类型（Associated Type）B
    // 这个类型必须由实现者指定，且必须满足 Button 特征约束
    // 使用关联类型而不是泛型参数，是因为一个工厂实现只对应一种按钮类型

    type C: Checkbox;
    // 声明另一个关联类型 C，必须满足 Checkbox 特征约束
    // 关联类型让编译器在编译期就能确定 create_button 返回的具体类型是什么

    fn create_button(&self) -> Self::B;
    // 工厂方法：创建并返回一个按钮
    // Self::B 表示"我这个实现所关联的 B 类型"
    // 由于返回的是具体类型（Self::B），编译器知道它的大小，可以直接放在栈上

    fn create_checkbox(&self) -> Self::C;
    // 工厂方法：创建并返回一个复选框
    // 同样返回具体类型，零开销抽象

}
// GuiFactory 特征定义结束

/// 动态分发版本：通过 trait object 在运行期确定具体类型
// 文档注释，说明这是动态分发版本
pub trait GuiFactoryDynamic {
// 另一个工厂特征，用于动态分发场景
// 和 GuiFactory 的区别在于：返回的是 trait object 而不是具体类型

    fn create_button(&self) -> Box<dyn Button>;
    // 创建按钮，但返回的是 Box<dyn Button>
    // dyn Button 是"动态类型"，编译器不知道它具体多大
    // Box 是智能指针，把对象分配在堆上，返回一个拥有堆内存所有权的指针
    // 这样不同的工厂可以返回完全不同的类型，只要都实现了 Button

    fn create_checkbox(&self) -> Box<dyn Checkbox>;
    // 创建复选框，同样返回 Box<dyn Checkbox>
    // 动态分发牺牲了零开销，换取了运行时的灵活性

}
// GuiFactoryDynamic 特征定义结束
