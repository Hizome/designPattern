// 状态模式：对象在内部状态改变时改变行为。 
        trait State { // 定义状态接口。 
            fn name(&self) -> &'static str; // 返回状态名。 
            fn next(self: Box<Self>) -> Box<dyn State>; // 消耗当前状态并返回下一个状态。 
        } // State trait 结束。 

        struct Draft; // 具体状态：草稿。 
        struct Review; // 具体状态：审核中。 
        struct Published; // 具体状态：已发布。 

        impl State for Draft { // 为草稿状态实现接口。 
            fn name(&self) -> &'static str { // 返回状态名。 
                "Draft" // 草稿状态名称。 
            } // name 结束。 
            fn next(self: Box<Self>) -> Box<dyn State> { // 转移到下一个状态。 
                Box::new(Review) // 草稿之后进入审核。 
            } // next 结束。 
        } // Draft 实现结束。 

        impl State for Review { // 为审核状态实现接口。 
            fn name(&self) -> &'static str { // 返回状态名。 
                "Review" // 审核状态名称。 
            } // name 结束。 
            fn next(self: Box<Self>) -> Box<dyn State> { // 转移到下一个状态。 
                Box::new(Published) // 审核之后进入发布。 
            } // next 结束。 
        } // Review 实现结束。 

        impl State for Published { // 为发布状态实现接口。 
            fn name(&self) -> &'static str { // 返回状态名。 
                "Published" // 发布状态名称。 
            } // name 结束。 
            fn next(self: Box<Self>) -> Box<dyn State> { // 已发布状态的下一步仍是自己。 
                self // 返回当前状态对象。 
            } // next 结束。 
        } // Published 实现结束。 

        struct Document { // 上下文对象：文档。 
            state: Option<Box<dyn State>>, // 用 Option 包住状态，便于 take 移出状态值。 
        } // Document 结构体结束。 

        impl Document { // 为文档实现状态切换方法。 
            fn new() -> Self { // 创建新文档。 
                Self { state: Some(Box::new(Draft)) } // 初始状态是草稿。 
            } // new 结束。 
            fn publish(&mut self) { // 触发状态迁移。 
                let state = self.state.take().expect("state exists"); // take 把 Option 中的值取出并留下 None。 
                self.state = Some(state.next()); // 调用当前状态决定下一个状态。 
            } // publish 结束。 
            fn state_name(&self) -> &'static str { // 查询当前状态名。 
                self.state.as_ref().expect("state exists").name() // as_ref 把 Option<Box<T>> 转成 Option<&Box<T>>。 
            } // state_name 结束。 
        } // Document 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let mut document = Document::new(); // 创建文档上下文。 
            document.publish(); // 从草稿进入审核。 
            document.publish(); // 从审核进入发布。 
            println!("State: {}", document.state_name()); // 打印当前状态。 
        } // run 函数结束。
