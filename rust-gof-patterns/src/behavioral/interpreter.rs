// 解释器模式：为简单语言定义解释规则。 
        use super::*; // 引入 HashMap。 

        trait Expression { // 定义表达式接口。 
            fn interpret(&self, context: &HashMap<String, i32>) -> i32; // 根据上下文解释为整数。 
        } // Expression trait 结束。 

        struct Number(i32); // 终结表达式：数字字面量，元组结构体只保存一个值。 
        struct Variable(String); // 终结表达式：变量名。 
        struct Add(Box<dyn Expression>, Box<dyn Expression>); // 非终结表达式：加法，保存左右表达式。 

        impl Expression for Number { // 为数字实现表达式接口。 
            fn interpret(&self, _context: &HashMap<String, i32>) -> i32 { // 数字不需要上下文，所以参数名前加下划线。 
                self.0 // 访问元组结构体的第一个字段。 
            } // interpret 结束。 
        } // Number 实现结束。 

        impl Expression for Variable { // 为变量实现表达式接口。 
            fn interpret(&self, context: &HashMap<String, i32>) -> i32 { // 根据上下文解释变量。 
                *context.get(&self.0).unwrap_or(&0) // 找不到变量时返回 0，星号解引用 &i32。 
            } // interpret 结束。 
        } // Variable 实现结束。 

        impl Expression for Add { // 为加法实现表达式接口。 
            fn interpret(&self, context: &HashMap<String, i32>) -> i32 { // 解释加法表达式。 
                self.0.interpret(context) + self.1.interpret(context) // 递归解释左右子表达式并相加。 
            } // interpret 结束。 
        } // Add 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let expr: Box<dyn Expression> = Box::new(Add(Box::new(Variable("x".to_string())), Box::new(Number(3)))); // 构建表达式 x + 3。 
            let mut context = HashMap::new(); // 创建变量上下文。 
            context.insert("x".to_string(), 7); // 设置变量 x 的值。 
            println!("Interpreter: {}", expr.interpret(&context)); // 解释表达式并打印结果。 
        } // run 函数结束。
