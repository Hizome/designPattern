// 装饰器模式：在不修改对象的前提下动态增加职责。 
        trait Notifier { // 定义通知接口。 
            fn send(&self, message: &str) -> String; // 声明发送消息的方法。 
        } // Notifier trait 结束。 

        struct EmailNotifier; // 基础组件：邮件通知。 

        impl Notifier for EmailNotifier { // 为邮件通知实现接口。 
            fn send(&self, message: &str) -> String { // 实现发送方法。 
                format!("Email({})", message) // 返回邮件通知结果。 
            } // send 结束。 
        } // EmailNotifier 实现结束。 

        struct SmsDecorator { // 具体装饰器：短信通知。 
            wrappee: Box<dyn Notifier>, // 持有被装饰的通知对象。 
        } // SmsDecorator 结构体结束。 

        impl Notifier for SmsDecorator { // 装饰器也实现同一接口。 
            fn send(&self, message: &str) -> String { // 实现发送方法。 
                format!("{} + SMS({})", self.wrappee.send(message), message) // 先调用被装饰对象，再追加短信能力。 
            } // send 结束。 
        } // SmsDecorator 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let notifier: Box<dyn Notifier> = Box::new(SmsDecorator { wrappee: Box::new(EmailNotifier) }); // 用短信装饰邮件通知。 
            println!("Decorator: {}", notifier.send("hello")); // 通过统一接口调用增强后的对象。 
        } // run 函数结束。
