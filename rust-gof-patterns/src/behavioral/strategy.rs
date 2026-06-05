// 策略模式：把算法封装起来并允许互换。 
        trait SortStrategy { // 定义排序策略接口。 
            fn sort(&self, data: &mut Vec<i32>); // 声明排序方法。 
        } // SortStrategy trait 结束。 

        struct Ascending; // 具体策略：升序。 
        struct Descending; // 具体策略：降序。 

        impl SortStrategy for Ascending { // 为升序策略实现接口。 
            fn sort(&self, data: &mut Vec<i32>) { // 排序数据。 
                data.sort(); // 使用标准库升序排序。 
            } // sort 结束。 
        } // Ascending 实现结束。 

        impl SortStrategy for Descending { // 为降序策略实现接口。 
            fn sort(&self, data: &mut Vec<i32>) { // 排序数据。 
                data.sort_by(|a, b| b.cmp(a)); // 使用闭包改变比较顺序。 
            } // sort 结束。 
        } // Descending 实现结束。 

        struct Sorter { // 上下文对象。 
            strategy: Box<dyn SortStrategy>, // 保存当前策略。 
        } // Sorter 结构体结束。 

        impl Sorter { // 为上下文对象实现方法。 
            fn sort(&self, data: &mut Vec<i32>) { // 执行排序。 
                self.strategy.sort(data); // 委托给当前策略。 
            } // sort 结束。 
        } // Sorter 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let mut asc_data = vec![3, 1, 2]; // 创建升序排序数据。 
            let mut desc_data = vec![3, 1, 2]; // 创建降序排序数据。 
            let asc_sorter = Sorter { strategy: Box::new(Ascending) }; // 选择升序策略。 
            let sorter = Sorter { strategy: Box::new(Descending) }; // 选择降序策略。 
            asc_sorter.sort(&mut asc_data); // 执行升序策略。 
            sorter.sort(&mut desc_data); // 执行降序策略。 
            println!("Strategy: asc={:?}, desc={:?}", asc_data, desc_data); // 打印两种策略的排序结果。 
        } // run 函数结束。
