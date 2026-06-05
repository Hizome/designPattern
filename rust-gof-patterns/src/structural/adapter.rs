// 适配器模式：把一个接口转换成客户端期望的接口。 
        trait UsbC { // 客户端期望的接口。 
            fn charge_with_usb_c(&self) -> String; // 声明 USB-C 充电方法。 
        } // UsbC trait 结束。 

        struct LightningPhone; // 已有类型，只支持 Lightning。 

        impl LightningPhone { // 为已有类型实现自身方法。 
            fn charge_with_lightning(&self) -> String { // 已有的旧接口方法。 
                "charging with Lightning".to_string() // 返回旧接口结果。 
            } // charge_with_lightning 结束。 
        } // LightningPhone 实现结束。 

        struct LightningToUsbCAdapter { // 定义适配器类型。 
            phone: LightningPhone, // 适配器内部持有被适配对象。 
        } // 适配器结构体结束。 

        impl UsbC for LightningToUsbCAdapter { // 让适配器实现新接口。 
            fn charge_with_usb_c(&self) -> String { // 实现客户端需要的方法。 
                self.phone.charge_with_lightning() // 在内部转调旧接口。 
            } // charge_with_usb_c 结束。 
        } // UsbC 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let adapter = LightningToUsbCAdapter { phone: LightningPhone }; // 创建适配器并包住旧手机。 
            println!("Adapter: {}", adapter.charge_with_usb_c()); // 客户端按新接口使用。 
        } // run 函数结束。
