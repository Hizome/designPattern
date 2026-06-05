// 桥接模式：把抽象部分和实现部分分离。 
        trait Device { // 定义实现层接口。 
            fn set_volume(&mut self, volume: u8); // 声明设置音量的方法。 
            fn name(&self) -> &'static str; // 声明返回设备名称的方法。 
        } // Device trait 结束。 

        struct Radio { // 具体实现：收音机。 
            volume: u8, // 保存音量。 
        } // Radio 结构体结束。 

        struct Tv { // 具体实现：电视。 
            volume: u8, // 保存音量。 
        } // Tv 结构体结束。 

        impl Device for Radio { // 为 Radio 实现设备接口。 
            fn set_volume(&mut self, volume: u8) { // 设置音量。 
                self.volume = volume; // 修改结构体字段。 
            } // set_volume 结束。 
            fn name(&self) -> &'static str { // 返回设备名。 
                "Radio" // 字符串字面量拥有 'static 生命周期。 
            } // name 结束。 
        } // Radio 实现结束。 

        impl Device for Tv { // 为 Tv 实现设备接口。 
            fn set_volume(&mut self, volume: u8) { // 设置音量。 
                self.volume = volume; // 修改结构体字段。 
            } // set_volume 结束。 
            fn name(&self) -> &'static str { // 返回设备名。 
                "TV" // 返回电视名称。 
            } // name 结束。 
        } // Tv 实现结束。 

        struct Remote<D: Device> { // 抽象层：遥控器，泛型 D 表示任意设备实现。 
            device: D, // 遥控器持有一个设备。 
        } // Remote 结构体结束。 

        impl<D: Device> Remote<D> { // 为所有实现 Device 的设备提供遥控器方法。 
            fn volume_up(&mut self) { // 定义提高音量的方法。 
                self.device.set_volume(10); // 通过实现层接口操作具体设备。 
                println!("Bridge: {} volume set", self.device.name()); // 打印被控制的设备名称。 
            } // volume_up 结束。 
        } // Remote 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let mut radio_remote = Remote { device: Radio { volume: 0 } }; // 创建控制收音机的遥控器。 
            let mut tv_remote = Remote { device: Tv { volume: 0 } }; // 创建控制电视的遥控器。 
            radio_remote.volume_up(); // 调用同一抽象操作控制收音机。 
            tv_remote.volume_up(); // 调用同一抽象操作控制电视。 
        } // run 函数结束。
