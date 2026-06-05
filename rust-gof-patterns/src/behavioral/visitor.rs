// 访问者模式：把作用于对象结构的操作从对象中分离。 
        trait Visitor { // 定义访问者接口。 
            fn visit_circle(&self, circle: &Circle) -> String; // 访问圆形。 
            fn visit_rectangle(&self, rectangle: &Rectangle) -> String; // 访问矩形。 
        } // Visitor trait 结束。 

        trait Shape { // 定义元素接口。 
            fn accept(&self, visitor: &dyn Visitor) -> String; // 接受访问者。 
        } // Shape trait 结束。 

        struct Circle { // 具体元素：圆形。 
            radius: f64, // 半径字段。 
        } // Circle 结构体结束。 

        struct Rectangle { // 具体元素：矩形。 
            width: f64, // 宽度字段。 
            height: f64, // 高度字段。 
        } // Rectangle 结构体结束。 

        impl Shape for Circle { // 为圆形实现元素接口。 
            fn accept(&self, visitor: &dyn Visitor) -> String { // 接受访问者。 
                visitor.visit_circle(self) // 双分派入口，调用圆形对应的访问方法。 
            } // accept 结束。 
        } // Circle 实现结束。 

        impl Shape for Rectangle { // 为矩形实现元素接口。 
            fn accept(&self, visitor: &dyn Visitor) -> String { // 接受访问者。 
                visitor.visit_rectangle(self) // 调用矩形对应的访问方法。 
            } // accept 结束。 
        } // Rectangle 实现结束。 

        struct AreaVisitor; // 具体访问者：计算面积。 

        impl Visitor for AreaVisitor { // 为面积访问者实现访问接口。 
            fn visit_circle(&self, circle: &Circle) -> String { // 访问圆形。 
                format!("{:.2}", std::f64::consts::PI * circle.radius * circle.radius) // 计算圆面积并保留两位小数。 
            } // visit_circle 结束。 
            fn visit_rectangle(&self, rectangle: &Rectangle) -> String { // 访问矩形。 
                format!("{:.2}", rectangle.width * rectangle.height) // 计算矩形面积并保留两位小数。 
            } // visit_rectangle 结束。 
        } // AreaVisitor 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle { radius: 2.0 }), Box::new(Rectangle { width: 3.0, height: 4.0 })]; // 创建不同形状的集合。 
            let visitor = AreaVisitor; // 创建面积访问者。 
            let areas: Vec<String> = shapes.iter().map(|shape| shape.accept(&visitor)).collect(); // 遍历元素并应用访问者。 
            println!("Visitor: {:?}", areas); // 打印访问结果。 
        } // run 函数结束。
