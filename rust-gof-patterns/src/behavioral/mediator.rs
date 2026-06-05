// 中介者模式：用中心对象协调多个对象交互。 
        use super::*; // 引入行为型父模块中转入的 Rc 和 RefCell。 

        #[derive(Default)] // 自动实现默认值。 
        struct ChatRoom { // 中介者对象：聊天室。 
            messages: RefCell<Vec<String>>, // 用 RefCell 允许通过共享引用保存消息。 
        } // ChatRoom 结构体结束。 

        impl ChatRoom { // 为聊天室实现方法。 
            fn send(&self, from: &str, message: &str) { // 发送消息。 
                self.messages.borrow_mut().push(format!("{}: {}", from, message)); // 将消息写入共享消息列表。 
            } // send 结束。 
            fn history(&self) -> Vec<String> { // 返回历史消息。 
                self.messages.borrow().clone() // 克隆 Vec，让调用者拥有独立副本。 
            } // history 结束。 
        } // ChatRoom 实现结束。 

        struct User { // 同事对象：用户。 
            name: String, // 用户名。 
            room: Rc<ChatRoom>, // 用户共享同一个聊天室中介者。 
        } // User 结构体结束。 

        impl User { // 为用户实现方法。 
            fn say(&self, message: &str) { // 用户发言。 
                self.room.send(&self.name, message); // 不直接找其他用户，而是交给聊天室。 
            } // say 结束。 
        } // User 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let room = Rc::new(ChatRoom::default()); // 创建共享聊天室。 
            let alice = User { name: "Alice".to_string(), room: room.clone() }; // 创建用户 Alice。 
            let bob = User { name: "Bob".to_string(), room: room.clone() }; // 创建用户 Bob。 
            alice.say("hi"); // Alice 通过中介者发言。 
            bob.say("hello"); // Bob 通过中介者发言。 
            println!("Mediator: {:?}", room.history()); // 查看聊天室统一保存的消息。 
        } // run 函数结束。
