// 工厂方法模式：把创建对象的决定交给子类型或工厂实现。 
        trait Button { // 定义产品接口，Rust 中用 trait 表示共同能力。 
            fn render(&self) -> String; // 声明渲染按钮的方法，返回 String 表示结果。 
        } // Button trait 定义结束。 

        struct WindowsButton; // 定义具体产品：Windows 风格按钮。 
        struct MacButton; // 定义具体产品：macOS 风格按钮。 

        impl Button for WindowsButton { // 为 WindowsButton 实现 Button trait。 
            fn render(&self) -> String { // 实现 render 方法。 
                "Render Windows button".to_string() // 返回 Windows 按钮文本，to_string 创建拥有所有权的 String。 
            } // render 方法结束。 
        } // WindowsButton 的 trait 实现结束。 

        impl Button for MacButton { // 为 MacButton 实现 Button trait。 
            fn render(&self) -> String { // 实现 render 方法。 
                "Render macOS button".to_string() // 返回 macOS 按钮文本。 
            } // render 方法结束。 
        } // MacButton 的 trait 实现结束。 

        trait Dialog { // 定义创建者接口，包含工厂方法 create_button。 
            fn create_button(&self) -> Box<dyn Button>; // 返回 trait object，让调用者不关心具体按钮类型。 
            fn render(&self) { // 定义默认业务流程，trait 可以提供默认方法。 
                let button = self.create_button(); // 调用工厂方法创建按钮。 
                println!("Factory Method: {}", button.render()); // 使用产品接口完成业务。 
            } // render 默认方法结束。 
        } // Dialog trait 定义结束。 

        struct WindowsDialog; // 定义具体创建者：Windows 对话框。 
        struct MacDialog; // 定义具体创建者：macOS 对话框。 

        impl Dialog for WindowsDialog { // 为 WindowsDialog 实现 Dialog。 
            fn create_button(&self) -> Box<dyn Button> { // 实现工厂方法。 
                Box::new(WindowsButton) // 把具体按钮装箱成 trait object。 
            } // create_button 方法结束。 
        } // WindowsDialog 实现结束。 

        impl Dialog for MacDialog { // 为 MacDialog 实现 Dialog。 
            fn create_button(&self) -> Box<dyn Button> { // 实现工厂方法。 
                Box::new(MacButton) // 返回 macOS 按钮的 trait object。 
            } // create_button 方法结束。 
        } // MacDialog 实现结束。 

        pub fn run() { // 暴露运行示例的函数。 
            let dialogs: Vec<Box<dyn Dialog>> = vec![Box::new(WindowsDialog), Box::new(MacDialog)]; // 用 Vec 保存多个不同具体类型。 
            for dialog in dialogs { // 遍历每个对话框，所有权会移动进循环变量。 
                dialog.render(); // 调用统一接口，具体创建逻辑由实现者决定。 
            } // for 循环结束。 
        } // run 函数结束。
