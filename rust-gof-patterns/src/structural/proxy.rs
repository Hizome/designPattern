// 代理模式：用代理控制对真实对象的访问。 
        trait Image { // 定义图片接口。 
            fn display(&mut self) -> String; // 声明显示图片的方法。 
        } // Image trait 结束。 

        struct RealImage { // 真实对象，加载成本较高。 
            filename: String, // 图片文件名。 
        } // RealImage 结构体结束。 

        impl RealImage { // 为真实对象实现构造方法。 
            fn new(filename: &str) -> Self { // 创建真实图片。 
                println!("Proxy: loading {}", filename); // 模拟昂贵加载。 
                Self { filename: filename.to_string() } // 保存文件名。 
            } // new 结束。 
        } // RealImage 实现结束。 

        impl Image for RealImage { // 为真实对象实现图片接口。 
            fn display(&mut self) -> String { // 显示图片。 
                format!("display {}", self.filename) // 返回显示结果。 
            } // display 结束。 
        } // RealImage 实现结束。 

        struct ImageProxy { // 代理对象，延迟创建真实对象。 
            filename: String, // 保存文件名。 
            real: Option<RealImage>, // Option 表示真实对象可能还不存在。 
        } // ImageProxy 结构体结束。 

        impl ImageProxy { // 为代理对象实现构造方法。 
            fn new(filename: &str) -> Self { // 创建代理对象。 
                Self { filename: filename.to_string(), real: None } // 初始时不加载真实图片。 
            } // new 结束。 
        } // ImageProxy 实现结束。 

        impl Image for ImageProxy { // 代理也实现同一个接口。 
            fn display(&mut self) -> String { // 显示图片。 
                let real = self.real.get_or_insert_with(|| RealImage::new(&self.filename)); // 第一次调用时才加载真实图片。 
                real.display() // 委托给真实对象完成显示。 
            } // display 结束。 
        } // ImageProxy 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let mut image = ImageProxy::new("photo.png"); // 创建图片代理。 
            println!("Proxy: {}", image.display()); // 第一次显示会触发加载。 
            println!("Proxy: {}", image.display()); // 第二次显示复用已加载对象。 
        } // run 函数结束。
