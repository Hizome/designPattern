// 观察者模式：对象状态变化时通知订阅者。 
        trait Observer { // 定义观察者接口。 
            fn update(&self, event: &str); // 声明接收事件的方法。 
        } // Observer trait 结束。 

        struct Logger; // 具体观察者：日志器。 

        impl Observer for Logger { // 为日志器实现观察者接口。 
            fn update(&self, event: &str) { // 接收事件。 
                println!("Observer: logger received {}", event); // 打印收到的事件。 
            } // update 结束。 
        } // Logger 实现结束。 

        struct Subject { // 被观察者对象。 
            observers: Vec<Box<dyn Observer>>, // 保存观察者列表。 
        } // Subject 结构体结束。 

        impl Subject { // 为被观察者实现方法。 
            fn new() -> Self { // 创建被观察者。 
                Self { observers: Vec::new() } // 初始没有订阅者。 
            } // new 结束。 
            fn subscribe(&mut self, observer: Box<dyn Observer>) { // 添加订阅者。 
                self.observers.push(observer); // 把观察者放入列表。 
            } // subscribe 结束。 
            fn notify(&self, event: &str) { // 通知所有观察者。 
                for observer in &self.observers { // 遍历观察者引用。 
                    observer.update(event); // 调用观察者接口。 
                } // for 循环结束。 
            } // notify 结束。 
        } // Subject 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let mut subject = Subject::new(); // 创建被观察者。 
            subject.subscribe(Box::new(Logger)); // 订阅日志观察者。 
            subject.notify("file saved"); // 发布事件。 
        } // run 函数结束。
