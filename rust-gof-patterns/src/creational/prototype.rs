// 原型模式：通过克隆已有对象创建新对象。 
        #[derive(Clone, Debug)] // Clone 让类型可复制，Debug 让类型可打印。 
        struct Shape { // 定义可克隆的原型对象。 
            kind: String, // 图形类型字段。 
            color: String, // 颜色字段。 
        } // Shape 结构体结束。 

        pub fn run() { // 暴露运行示例函数。 
            let circle = Shape { kind: "circle".to_string(), color: "red".to_string() }; // 创建一个原型实例。 
            let mut cloned = circle.clone(); // 克隆原型，得到独立的新对象。 
            cloned.color = "blue".to_string(); // 修改克隆体，不影响原型。 
            println!("Prototype: original {} {}, clone {} {}", circle.color, circle.kind, cloned.color, cloned.kind); // 显式读取两个对象字段验证独立性。 
        } // run 函数结束。
