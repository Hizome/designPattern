// 命令模式：把请求封装为对象。 
        use super::*; // 引入行为型父模块中转入的 Rc 和 RefCell。 

        trait Command { // 定义命令接口。 
            fn execute(&self); // 声明执行方法。 
        } // Command trait 结束。 

        #[derive(Default)] // 自动提供默认值，String 默认是空字符串。 
        struct Editor { // 接收者对象，真正执行业务。 
            text: RefCell<String>, // RefCell 允许在只有共享引用时修改内部值。 
        } // Editor 结构体结束。 

        impl Editor { // 为编辑器实现方法。 
            fn write(&self, text: &str) { // 写入文本。 
                self.text.borrow_mut().push_str(text); // borrow_mut 获取可变借用并追加文本。 
            } // write 结束。 
            fn content(&self) -> String { // 读取文本内容。 
                self.text.borrow().clone() // borrow 获取不可变借用，clone 返回拥有所有权的 String。 
            } // content 结束。 
        } // Editor 实现结束。 

        struct PasteCommand { // 具体命令：粘贴文本。 
            editor: Rc<Editor>, // Rc 让命令和调用者共享同一个编辑器。 
            text: String, // 命令参数。 
        } // PasteCommand 结构体结束。 

        impl Command for PasteCommand { // 为粘贴命令实现命令接口。 
            fn execute(&self) { // 执行命令。 
                self.editor.write(&self.text); // 委托接收者完成实际写入。 
            } // execute 结束。 
        } // PasteCommand 实现结束。 

        struct Button { // 调用者对象，例如按钮。 
            command: Box<dyn Command>, // 按钮持有一个可执行命令。 
        } // Button 结构体结束。 

        impl Button { // 为按钮实现方法。 
            fn click(&self) { // 点击按钮。 
                self.command.execute(); // 调用命令对象而不是直接依赖接收者。 
            } // click 结束。 
        } // Button 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let editor = Rc::new(Editor::default()); // 创建共享编辑器。 
            let command = PasteCommand { editor: editor.clone(), text: "hello".to_string() }; // 创建粘贴命令。 
            let button = Button { command: Box::new(command) }; // 把命令绑定到按钮。 
            button.click(); // 点击按钮执行命令。 
            println!("Command: {}", editor.content()); // 打印编辑器内容。 
        } // run 函数结束。
