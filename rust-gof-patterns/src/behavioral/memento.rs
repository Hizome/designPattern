// 备忘录模式：在不暴露内部实现的情况下保存和恢复状态。 
        #[derive(Clone)] // Clone 让备忘录可以被复制保存。 
        struct Memento { // 备忘录对象。 
            state: String, // 保存对象状态。 
        } // Memento 结构体结束。 

        struct TextEditor { // 原发器对象。 
            state: String, // 当前文本状态。 
        } // TextEditor 结构体结束。 

        impl TextEditor { // 为文本编辑器实现方法。 
            fn new() -> Self { // 创建空编辑器。 
                Self { state: String::new() } // 初始化为空字符串。 
            } // new 结束。 
            fn type_text(&mut self, text: &str) { // 输入文本。 
                self.state.push_str(text); // 把文本追加到状态中。 
            } // type_text 结束。 
            fn save(&self) -> Memento { // 创建备忘录。 
                Memento { state: self.state.clone() } // 克隆当前状态保存起来。 
            } // save 结束。 
            fn restore(&mut self, memento: Memento) { // 从备忘录恢复状态。 
                self.state = memento.state; // 移动备忘录中的状态回编辑器。 
            } // restore 结束。 
        } // TextEditor 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let mut editor = TextEditor::new(); // 创建编辑器。 
            editor.type_text("hello"); // 输入第一段文字。 
            let saved = editor.save(); // 保存当前状态。 
            editor.type_text(" world"); // 继续修改状态。 
            editor.restore(saved); // 恢复到保存点。 
            println!("Memento: {}", editor.state); // 打印恢复后的状态。 
        } // run 函数结束。
