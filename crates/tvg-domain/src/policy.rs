use std::time::{Duration, Instant}; // 引入模块 std::time::

#[derive(Debug, Clone, Copy, PartialEq, Eq)] // 派生常用特征实现
pub enum PolicyState { // 定义枚举 PolicyState
    Disarmed, // 构造或分支 Disarmed
    Monitoring, // 构造或分支 Monitoring
    Warning, // 构造或分支 Warning
    Enforcing, // 构造或分支 Enforcing
    Cooldown, // 构造或分支 Cooldown
    ParentMode, // 构造或分支 ParentMode
} // 结束代码块

impl PolicyState { // 实现方法或特征
    pub fn as_str(self) -> &'static str { // 定义公开函数 as_str
        match self { // 模式匹配分支
            Self::Disarmed => "disarmed", // 匹配分支处理
            Self::Monitoring => "monitoring", // 匹配分支处理
            Self::Warning => "warning", // 匹配分支处理
            Self::Enforcing => "enforcing", // 匹配分支处理
            Self::Cooldown => "cooldown", // 匹配分支处理
            Self::ParentMode => "parent_mode", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, PartialEq, Eq)] // 派生常用特征实现
pub enum PolicyAction { // 定义枚举 PolicyAction
    PlayWarning, // 构造或分支 PlayWarning
    PauseTv, // 构造或分支 PauseTv
    BlockTv, // 构造或分支 BlockTv
    ResumeTv, // 构造或分支 ResumeTv
} // 结束代码块

pub struct PolicyEngine { // 定义结构体 PolicyEngine
    state: PolicyState, // 字段/参数 state
    armed: bool, // 字段/参数 armed
    trigger_since: Option<Instant>, // 字段/参数 trigger_since
    clear_since: Option<Instant>, // 字段/参数 clear_since
    state_since: Instant, // 字段/参数 state_since
    last_warning_at: Option<Instant>, // 字段/参数 last_warning_at
    parent_until: Option<Instant>, // 字段/参数 parent_until
    config: PolicyTiming, // 字段/参数 config
} // 结束代码块

#[derive(Debug, Clone)] // 派生常用特征实现
pub struct PolicyTiming { // 定义结构体 PolicyTiming
    pub trigger: Duration, // 字段/参数 trigger
    pub grace: Duration, // 字段/参数 grace
    pub repeat_warn: Duration, // 字段/参数 repeat_warn
    pub clear: Duration, // 字段/参数 clear
    pub cooldown: Duration, // 字段/参数 cooldown
} // 结束代码块

impl Default for PolicyTiming { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            trigger: Duration::from_millis(1000), // 字段/参数 trigger
            grace: Duration::from_millis(8000), // 字段/参数 grace
            repeat_warn: Duration::from_millis(15000), // 字段/参数 repeat_warn
            clear: Duration::from_millis(3000), // 字段/参数 clear
            cooldown: Duration::from_millis(10000), // 字段/参数 cooldown
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl PolicyEngine { // 实现方法或特征
    pub fn new(armed: bool, timing: PolicyTiming) -> Self { // 定义公开函数 new
        let now = Instant::now(); // 绑定变量 now
        Self { // 构造或分支 Self
            state: if armed { // 字段/参数 state
                PolicyState::Monitoring // 执行语句
            } else { // 否则分支
                PolicyState::Disarmed // 执行语句
            }, // 结束代码块
            armed, // 传入或列举 armed
            trigger_since: None, // 字段/参数 trigger_since
            clear_since: None, // 字段/参数 clear_since
            state_since: now, // 字段/参数 state_since
            last_warning_at: None, // 字段/参数 last_warning_at
            parent_until: None, // 字段/参数 parent_until
            config: timing, // 字段/参数 config
        } // 结束代码块
    } // 结束代码块

    pub fn state(&self) -> PolicyState { // 定义公开函数 state
        self.state // 执行语句
    } // 结束代码块

    pub fn set_armed(&mut self, armed: bool, now: Instant) -> Vec<PolicyAction> { // 定义公开函数 set_armed
        let mut actions = Vec::new(); // 声明可变变量 actions
        if !armed { // 条件判断
            if matches!(self.state, PolicyState::Enforcing) { // 条件判断
                actions.push(PolicyAction::ResumeTv); // 执行语句
            } // 结束代码块
            self.state = PolicyState::Disarmed; // 赋值 self.state
            self.state_since = now; // 赋值 self.state_since
            self.trigger_since = None; // 赋值 self.trigger_since
            self.clear_since = None; // 赋值 self.clear_since
            self.last_warning_at = None; // 赋值 self.last_warning_at
        } else if !self.armed { // 否则若满足条件
            self.state = PolicyState::Monitoring; // 赋值 self.state
            self.state_since = now; // 赋值 self.state_since
        } // 结束代码块
        self.armed = armed; // 赋值 self.armed
        actions // 执行语句
    } // 结束代码块

    pub fn set_parent_mode(&mut self, until: Instant, now: Instant) -> Vec<PolicyAction> { // 定义公开函数 set_parent_mode
        let mut actions = Vec::new(); // 声明可变变量 actions
        if matches!(self.state, PolicyState::Enforcing) { // 条件判断
            actions.push(PolicyAction::ResumeTv); // 执行语句
        } // 结束代码块
        self.parent_until = Some(until); // 赋值 self.parent_until
        self.state = PolicyState::ParentMode; // 赋值 self.state
        self.state_since = now; // 赋值 self.state_since
        self.trigger_since = None; // 赋值 self.trigger_since
        self.clear_since = None; // 赋值 self.clear_since
        actions // 执行语句
    } // 结束代码块

    pub fn in_parent_mode(&self, now: Instant) -> bool { // 定义公开函数 in_parent_mode
        self.parent_until.map(|until| now < until).unwrap_or(false) // 执行语句
    } // 结束代码块

    pub fn clear_parent_mode(&mut self, now: Instant) { // 定义公开函数 clear_parent_mode
        self.parent_until = None; // 赋值 self.parent_until
        if self.state == PolicyState::ParentMode { // 条件判断
            self.state = if self.armed { // 赋值 self.state
                PolicyState::Monitoring // 执行语句
            } else { // 否则分支
                PolicyState::Disarmed // 执行语句
            }; // 结束代码块
            self.state_since = now; // 赋值 self.state_since
        } // 结束代码块
    } // 结束代码块

    pub fn update(&mut self, present: bool, now: Instant) -> Vec<PolicyAction> { // 定义公开函数 update
        if self.in_parent_mode(now) { // 条件判断
            return Vec::new(); // 返回结果
        } // 结束代码块
        if self.state == PolicyState::ParentMode { // 条件判断
            self.state = if self.armed { // 赋值 self.state
                PolicyState::Monitoring // 执行语句
            } else { // 否则分支
                PolicyState::Disarmed // 执行语句
            }; // 结束代码块
            self.state_since = now; // 赋值 self.state_since
            self.parent_until = None; // 赋值 self.parent_until
        } // 结束代码块
        let mut actions = Vec::new(); // 声明可变变量 actions
        match self.state { // 模式匹配分支
            PolicyState::Disarmed => {} // 匹配分支处理
            PolicyState::Monitoring => { // 匹配分支处理
                if present { // 条件判断
                    let since = *self.trigger_since.get_or_insert(now); // 绑定变量 since
                    if now.duration_since(since) >= self.config.trigger { // 条件判断
                        self.state = PolicyState::Warning; // 赋值 self.state
                        self.state_since = now; // 赋值 self.state_since
                        self.trigger_since = None; // 赋值 self.trigger_since
                        self.clear_since = None; // 赋值 self.clear_since
                        self.last_warning_at = Some(now); // 赋值 self.last_warning_at
                        actions.push(PolicyAction::PlayWarning); // 执行语句
                    } // 结束代码块
                } else { // 否则分支
                    self.trigger_since = None; // 赋值 self.trigger_since
                } // 结束代码块
            } // 结束代码块
            PolicyState::Warning => { // 匹配分支处理
                if !present { // 条件判断
                    let since = *self.clear_since.get_or_insert(now); // 绑定变量 since
                    if now.duration_since(since) >= self.config.clear { // 条件判断
                        self.state = PolicyState::Cooldown; // 赋值 self.state
                        self.state_since = now; // 赋值 self.state_since
                        self.clear_since = None; // 赋值 self.clear_since
                        self.trigger_since = None; // 赋值 self.trigger_since
                    } // 结束代码块
                } else { // 否则分支
                    self.clear_since = None; // 赋值 self.clear_since
                    if now.duration_since(self.state_since) >= self.config.grace { // 条件判断
                        self.state = PolicyState::Enforcing; // 赋值 self.state
                        self.state_since = now; // 赋值 self.state_since
                        actions.push(PolicyAction::PauseTv); // 执行语句
                        actions.push(PolicyAction::BlockTv); // 执行语句
                        if self // 条件判断
                            .last_warning_at // 调用方法 last_warning_at
                            .map(|at| now.duration_since(at) >= self.config.repeat_warn) // 映射转换值
                            .unwrap_or(true) // 调用方法 unwrap_or
                        { // 开始代码块
                            self.last_warning_at = Some(now); // 赋值 self.last_warning_at
                            actions.push(PolicyAction::PlayWarning); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            PolicyState::Enforcing => { // 匹配分支处理
                if present { // 条件判断
                    self.clear_since = None; // 赋值 self.clear_since
                    if self // 条件判断
                        .last_warning_at // 调用方法 last_warning_at
                        .map(|at| now.duration_since(at) >= self.config.repeat_warn) // 映射转换值
                        .unwrap_or(true) // 调用方法 unwrap_or
                    { // 开始代码块
                        self.last_warning_at = Some(now); // 赋值 self.last_warning_at
                        actions.push(PolicyAction::PlayWarning); // 执行语句
                    } // 结束代码块
                } else { // 否则分支
                    let since = *self.clear_since.get_or_insert(now); // 绑定变量 since
                    if now.duration_since(since) >= self.config.clear { // 条件判断
                        self.state = PolicyState::Cooldown; // 赋值 self.state
                        self.state_since = now; // 赋值 self.state_since
                        self.clear_since = None; // 赋值 self.clear_since
                        actions.push(PolicyAction::ResumeTv); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            PolicyState::Cooldown => { // 匹配分支处理
                if now.duration_since(self.state_since) >= self.config.cooldown { // 条件判断
                    self.state = PolicyState::Monitoring; // 赋值 self.state
                    self.state_since = now; // 赋值 self.state_since
                    self.trigger_since = None; // 赋值 self.trigger_since
                } // 结束代码块
            } // 结束代码块
            PolicyState::ParentMode => {} // 匹配分支处理
        } // 结束代码块
        actions // 执行语句
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*
    use std::thread::sleep; // 引入模块 std::thread::sleep

    fn fast_timing() -> PolicyTiming { // 定义函数 fast_timing
        PolicyTiming { // 构造或分支 PolicyTiming
            trigger: Duration::from_millis(30), // 字段/参数 trigger
            grace: Duration::from_millis(30), // 字段/参数 grace
            repeat_warn: Duration::from_millis(1000), // 字段/参数 repeat_warn
            clear: Duration::from_millis(30), // 字段/参数 clear
            cooldown: Duration::from_millis(30), // 字段/参数 cooldown
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn full_cycle() { // 定义函数 full_cycle
        let mut engine = PolicyEngine::new(true, fast_timing()); // 声明可变变量 engine
        let t0 = Instant::now(); // 绑定变量 t0
        assert!(engine.update(true, t0).is_empty()); // 断言校验结果
        sleep(Duration::from_millis(35)); // 调用 sleep
        let actions = engine.update(true, t0 + Duration::from_millis(35)); // 绑定变量 actions
        assert!(actions.contains(&PolicyAction::PlayWarning)); // 断言校验结果
        assert_eq!(engine.state(), PolicyState::Warning); // 断言校验结果
        sleep(Duration::from_millis(35)); // 调用 sleep
        let actions = engine.update(true, t0 + Duration::from_millis(70)); // 绑定变量 actions
        assert!(actions.contains(&PolicyAction::PauseTv)); // 断言校验结果
        assert!(actions.contains(&PolicyAction::BlockTv)); // 断言校验结果
        assert_eq!(engine.state(), PolicyState::Enforcing); // 断言校验结果
        sleep(Duration::from_millis(35)); // 调用 sleep
        let actions = engine.update(false, t0 + Duration::from_millis(105)); // 绑定变量 actions
        assert!(actions.is_empty()); // 断言校验结果
        sleep(Duration::from_millis(35)); // 调用 sleep
        let actions = engine.update(false, t0 + Duration::from_millis(140)); // 绑定变量 actions
        assert!(actions.contains(&PolicyAction::ResumeTv)); // 断言校验结果
        assert_eq!(engine.state(), PolicyState::Cooldown); // 断言校验结果
        sleep(Duration::from_millis(35)); // 调用 sleep
        engine.update(false, t0 + Duration::from_millis(175)); // 执行语句
        assert_eq!(engine.state(), PolicyState::Monitoring); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn disarm_resumes_tv() { // 定义函数 disarm_resumes_tv
        let mut engine = PolicyEngine::new(true, fast_timing()); // 声明可变变量 engine
        let t0 = Instant::now(); // 绑定变量 t0
        engine.update(true, t0); // 执行语句
        engine.update(true, t0 + Duration::from_millis(35)); // 执行语句
        engine.update(true, t0 + Duration::from_millis(70)); // 执行语句
        assert_eq!(engine.state(), PolicyState::Enforcing); // 断言校验结果
        let actions = engine.set_armed(false, t0 + Duration::from_millis(80)); // 绑定变量 actions
        assert!(actions.contains(&PolicyAction::ResumeTv)); // 断言校验结果
        assert_eq!(engine.state(), PolicyState::Disarmed); // 断言校验结果
    } // 结束代码块
} // 结束代码块
