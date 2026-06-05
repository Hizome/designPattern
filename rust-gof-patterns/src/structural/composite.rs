// 组合模式：把单个对象和对象组合统一对待。 
        trait Graphic { // 定义统一组件接口。 
            fn draw(&self) -> String; // 声明绘制方法。 
        } // Graphic trait 结束。 

        struct Dot; // 叶子节点：点。 

        impl Graphic for Dot { // 为叶子节点实现组件接口。 
            fn draw(&self) -> String { // 实现绘制。 
                "dot".to_string() // 返回点的绘制结果。 
            } // draw 结束。 
        } // Dot 实现结束。 

        struct CompoundGraphic { // 组合节点，可以包含多个组件。 
            children: Vec<Box<dyn Graphic>>, // Vec 存储多个 trait object 子节点。 
        } // CompoundGraphic 结构体结束。 

        impl CompoundGraphic { // 为组合节点实现自身方法。 
            fn new() -> Self { // 创建空组合。 
                Self { children: Vec::new() } // 返回没有子节点的组合。 
            } // new 结束。 
            fn add(&mut self, child: Box<dyn Graphic>) { // 添加子组件。 
                self.children.push(child); // 把子组件放进 Vec。 
            } // add 结束。 
        } // CompoundGraphic 实现结束。 

        impl Graphic for CompoundGraphic { // 组合节点也实现同一个组件接口。 
            fn draw(&self) -> String { // 绘制组合。 
                let drawings: Vec<String> = self.children.iter().map(|child| child.draw()).collect(); // 遍历子节点并收集绘制结果。 
                format!("group({})", drawings.join(", ")) // 用 format! 组合输出字符串。 
            } // draw 结束。 
        } // CompoundGraphic 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let mut group = CompoundGraphic::new(); // 创建组合节点。 
            group.add(Box::new(Dot)); // 添加第一个叶子节点。 
            group.add(Box::new(Dot)); // 添加第二个叶子节点。 
            println!("Composite: {}", group.draw()); // 客户端统一调用 draw。 
        } // run 函数结束。
