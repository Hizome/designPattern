// 建造者模式：分步骤构建复杂对象。 
        #[derive(Debug)] // 自动实现 Debug，方便 println!("{:?}") 打印结构体。 
        struct Meal { // 定义最终产品 Meal。 
            main: String, // 主食字段，String 拥有文本所有权。 
            drink: String, // 饮料字段。 
            dessert: String, // 甜点字段。 
        } // Meal 结构体结束。 

        struct MealBuilder { // 定义建造者，保存正在构建的字段。 
            main: String, // 主食字段。 
            drink: String, // 饮料字段。 
            dessert: String, // 甜点字段。 
        } // MealBuilder 结构体结束。 

        impl MealBuilder { // 为建造者实现链式方法。 
            fn new() -> Self { // 创建一个默认建造者。 
                Self { main: "rice".to_string(), drink: "water".to_string(), dessert: "fruit".to_string() } // 返回默认配置。 
            } // new 方法结束。 
            fn main(mut self, main: &str) -> Self { // 设置主食，mut self 表示方法会修改自身。 
                self.main = main.to_string(); // 把借用的字符串切片复制成拥有所有权的 String。 
                self // 返回 self，让调用者可以继续链式调用。 
            } // main 方法结束。 
            fn drink(mut self, drink: &str) -> Self { // 设置饮料。 
                self.drink = drink.to_string(); // 保存饮料字段。 
                self // 返回更新后的建造者。 
            } // drink 方法结束。 
            fn dessert(mut self, dessert: &str) -> Self { // 设置甜点。 
                self.dessert = dessert.to_string(); // 保存甜点字段。 
                self // 返回更新后的建造者。 
            } // dessert 方法结束。 
            fn build(self) -> Meal { // 消耗建造者并产出不可变产品。 
                Meal { main: self.main, drink: self.drink, dessert: self.dessert } // 移动字段到 Meal 中。 
            } // build 方法结束。 
        } // MealBuilder 实现结束。 

        pub fn run() { // 暴露运行示例函数。 
            let meal = MealBuilder::new().main("noodles").drink("tea").dessert("cake").build(); // 链式构建一份套餐。 
            println!("Builder: main={}, drink={}, dessert={}", meal.main, meal.drink, meal.dessert); // 显式读取字段并打印最终产品。 
        } // run 函数结束。
