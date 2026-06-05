use std::cell::RefCell; // 引入 RefCell，供命令和中介者模式示例使用。 
use std::collections::HashMap; // 引入 HashMap，供解释器模式示例使用。 
use std::rc::Rc; // 引入 Rc，供命令和中介者模式共享对象使用。 

pub mod chain_of_responsibility; // 导出责任链模式示例模块。 
pub mod command; // 导出命令模式示例模块。 
pub mod interpreter; // 导出解释器模式示例模块。 
pub mod iterator; // 导出迭代器模式示例模块。 
pub mod mediator; // 导出中介者模式示例模块。 
pub mod memento; // 导出备忘录模式示例模块。 
pub mod observer; // 导出观察者模式示例模块。 
pub mod state; // 导出状态模式示例模块。 
pub mod strategy; // 导出策略模式示例模块。 
pub mod template_method; // 导出模板方法模式示例模块。 
pub mod visitor; // 导出访问者模式示例模块。 
