// 迭代器模式：顺序访问集合元素而不暴露内部结构。 
        struct Countdown { // 自定义迭代器类型。 
            current: i32, // 保存当前计数。 
        } // Countdown 结构体结束。 

        impl Iterator for Countdown { // 实现标准库 Iterator trait。 
            type Item = i32; // 指定迭代器每次产出的元素类型。 
            fn next(&mut self) -> Option<Self::Item> { // next 返回 Some(元素) 或 None。 
                if self.current == 0 { None } else { let value = self.current; self.current -= 1; Some(value) } // 计数到 0 时结束，否则返回当前值并递减。 
            } // next 结束。 
        } // Iterator 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let values: Vec<i32> = Countdown { current: 3 }.collect(); // collect 把迭代器产出的值收集成 Vec。 
            println!("Iterator: {:?}", values); // 打印迭代结果。 
        } // run 函数结束。
