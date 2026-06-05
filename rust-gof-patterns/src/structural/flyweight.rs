// 享元模式：共享大量对象中的内部状态。 
        use super::*; // 引入 HashMap 和 Rc。 

        #[derive(Debug)] // 自动实现 Debug。 
        struct TreeType { // 享元对象，保存可共享的内部状态。 
            name: String, // 树种名称。 
            color: String, // 树叶颜色。 
        } // TreeType 结构体结束。 

        struct TreeFactory { // 享元工厂，负责复用对象。 
            types: HashMap<String, Rc<TreeType>>, // HashMap 根据键保存共享 TreeType，Rc 允许多处共享。 
        } // TreeFactory 结构体结束。 

        impl TreeFactory { // 为享元工厂实现方法。 
            fn new() -> Self { // 创建空工厂。 
                Self { types: HashMap::new() } // 初始化空 HashMap。 
            } // new 结束。 
            fn get_tree_type(&mut self, name: &str, color: &str) -> Rc<TreeType> { // 获取或创建共享树类型。 
                let key = format!("{}:{}", name, color); // 用名称和颜色组合成唯一键。 
                self.types.entry(key).or_insert_with(|| Rc::new(TreeType { name: name.to_string(), color: color.to_string() })).clone() // 不存在则创建，存在则克隆 Rc 指针。 
            } // get_tree_type 结束。 
        } // TreeFactory 实现结束。 

        #[derive(Debug)] // 自动实现 Debug。 
        struct Tree { // 上下文对象，保存外部状态和享元引用。 
            x: i32, // 外部状态：横坐标。 
            y: i32, // 外部状态：纵坐标。 
            tree_type: Rc<TreeType>, // 内部状态通过 Rc 共享。 
        } // Tree 结构体结束。 

        pub fn run() { // 暴露运行示例函数。 
            let mut factory = TreeFactory::new(); // 创建享元工厂。 
            let oak = factory.get_tree_type("oak", "green"); // 获取橡树类型。 
            let tree_a = Tree { x: 1, y: 2, tree_type: oak.clone() }; // 创建第一棵树，克隆 Rc 而不是复制 TreeType。 
            let tree_b = Tree { x: 3, y: 4, tree_type: factory.get_tree_type("oak", "green") }; // 创建第二棵树并复用同一享元。 
            println!("Flyweight: ({}, {}) {} {}, ({}, {}) {} {}, shared={}", tree_a.x, tree_a.y, tree_a.tree_type.name, tree_a.tree_type.color, tree_b.x, tree_b.y, tree_b.tree_type.name, tree_b.tree_type.color, Rc::ptr_eq(&tree_a.tree_type, &tree_b.tree_type)); // 显式读取外部状态和共享内部状态。 
        } // run 函数结束。
