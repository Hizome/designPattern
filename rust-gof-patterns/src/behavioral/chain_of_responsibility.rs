// 责任链模式：让多个处理者按顺序尝试处理请求。 
        trait Handler { // 定义处理者接口。 
            fn handle(&self, request: &str) -> Option<String>; // 返回 Some 表示已处理，None 表示交给下一个。 
        } // Handler trait 结束。 

        struct AuthHandler; // 具体处理者：认证。 
        struct CacheHandler; // 具体处理者：缓存。 

        impl Handler for AuthHandler { // 为认证处理者实现接口。 
            fn handle(&self, request: &str) -> Option<String> { // 尝试处理请求。 
                if request.contains("token") { Some("auth passed".to_string()) } else { None } // 有 token 就处理，否则返回 None。 
            } // handle 结束。 
        } // AuthHandler 实现结束。 

        impl Handler for CacheHandler { // 为缓存处理者实现接口。 
            fn handle(&self, request: &str) -> Option<String> { // 尝试处理请求。 
                if request.contains("cached") { Some("cache hit".to_string()) } else { None } // 命中缓存就处理，否则返回 None。 
            } // handle 结束。 
        } // CacheHandler 实现结束。 

        struct Chain { // 责任链对象。 
            handlers: Vec<Box<dyn Handler>>, // 保存多个处理者。 
        } // Chain 结构体结束。 

        impl Chain { // 为责任链实现方法。 
            fn handle(&self, request: &str) -> String { // 处理请求。 
                self.handlers.iter().find_map(|handler| handler.handle(request)).unwrap_or_else(|| "no handler".to_string()) // 依次寻找第一个能处理的处理者。 
            } // handle 结束。 
        } // Chain 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let chain = Chain { handlers: vec![Box::new(CacheHandler), Box::new(AuthHandler)] }; // 构建责任链。 
            println!("Chain: {}", chain.handle("request with token")); // 请求沿链条被处理。 
        } // run 函数结束。
