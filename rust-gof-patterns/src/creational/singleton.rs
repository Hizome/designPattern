// 单例模式：全局只有一个共享实例。 
        use super::*; // 引入父模块中的 OnceLock。 

        #[derive(Debug)] // 自动实现 Debug。 
        struct Config { // 定义全局配置对象。 
            app_name: String, // 应用名称字段。 
        } // Config 结构体结束。 

        static CONFIG: OnceLock<Config> = OnceLock::new(); // static 定义全局变量，OnceLock 保证只初始化一次。 

        fn global_config() -> &'static Config { // 返回具有 'static 生命周期的全局配置引用。 
            CONFIG.get_or_init(|| Config { app_name: "Design Patterns in Rust".to_string() }) // 第一次调用时创建配置，之后复用。 
        } // global_config 函数结束。 

        pub fn run() { // 暴露运行示例函数。 
            let first = global_config(); // 获取第一次配置引用。 
            let second = global_config(); // 获取第二次配置引用。 
            println!("Singleton: {} / same={}", first.app_name, std::ptr::eq(first, second)); // ptr::eq 比较两个引用是否指向同一对象。 
        } // run 函数结束。
