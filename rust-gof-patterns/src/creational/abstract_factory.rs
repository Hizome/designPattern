// 抽象工厂模式：创建一族相关对象。 
        trait Button { // 定义按钮产品接口。 
            fn paint(&self) -> String; // 声明绘制按钮的方法。 
        } // Button trait 结束。 

        trait Checkbox { // 定义复选框产品接口。 
            fn paint(&self) -> String; // 声明绘制复选框的方法。 
        } // Checkbox trait 结束。 

        struct WinButton; // Windows 按钮产品。 
        struct WinCheckbox; // Windows 复选框产品。 
        struct MacButton; // macOS 按钮产品。 
        struct MacCheckbox; // macOS 复选框产品。 

        impl Button for WinButton { // 为 Windows 按钮实现接口。 
            fn paint(&self) -> String { // 实现 paint。 
                "Windows button".to_string() // 返回产品说明。 
            } // paint 结束。 
        } // WinButton 实现结束。 

        impl Checkbox for WinCheckbox { // 为 Windows 复选框实现接口。 
            fn paint(&self) -> String { // 实现 paint。 
                "Windows checkbox".to_string() // 返回产品说明。 
            } // paint 结束。 
        } // WinCheckbox 实现结束。 

        impl Button for MacButton { // 为 macOS 按钮实现接口。 
            fn paint(&self) -> String { // 实现 paint。 
                "macOS button".to_string() // 返回产品说明。 
            } // paint 结束。 
        } // MacButton 实现结束。 

        impl Checkbox for MacCheckbox { // 为 macOS 复选框实现接口。 
            fn paint(&self) -> String { // 实现 paint。 
                "macOS checkbox".to_string() // 返回产品说明。 
            } // paint 结束。 
        } // MacCheckbox 实现结束。 

        trait GuiFactory { // 定义抽象工厂接口。 
            fn create_button(&self) -> Box<dyn Button>; // 创建按钮产品。 
            fn create_checkbox(&self) -> Box<dyn Checkbox>; // 创建复选框产品。 
        } // GuiFactory trait 结束。 

        struct WinFactory; // Windows 产品族工厂。 
        struct MacFactory; // macOS 产品族工厂。 

        impl GuiFactory for WinFactory { // 实现 Windows 工厂。 
            fn create_button(&self) -> Box<dyn Button> { // 创建 Windows 按钮。 
                Box::new(WinButton) // 返回装箱后的按钮。 
            } // create_button 结束。 
            fn create_checkbox(&self) -> Box<dyn Checkbox> { // 创建 Windows 复选框。 
                Box::new(WinCheckbox) // 返回装箱后的复选框。 
            } // create_checkbox 结束。 
        } // WinFactory 实现结束。 

        impl GuiFactory for MacFactory { // 实现 macOS 工厂。 
            fn create_button(&self) -> Box<dyn Button> { // 创建 macOS 按钮。 
                Box::new(MacButton) // 返回装箱后的按钮。 
            } // create_button 结束。 
            fn create_checkbox(&self) -> Box<dyn Checkbox> { // 创建 macOS 复选框。 
                Box::new(MacCheckbox) // 返回装箱后的复选框。 
            } // create_checkbox 结束。 
        } // MacFactory 实现结束。 

        fn render(factory: &dyn GuiFactory) { // 客户端只依赖抽象工厂接口。 
            let button = factory.create_button(); // 创建同一产品族里的按钮。 
            let checkbox = factory.create_checkbox(); // 创建同一产品族里的复选框。 
            println!("Abstract Factory: {}, {}", button.paint(), checkbox.paint()); // 输出两个产品的协作结果。 
        } // render 函数结束。 

        pub fn run() { // 暴露运行示例函数。 
            render(&WinFactory); // 使用 Windows 工厂运行客户端代码。 
            render(&MacFactory); // 使用 macOS 工厂运行同一客户端代码。 
        } // run 函数结束。
