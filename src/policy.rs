use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyState {
    Disarmed,
    Monitoring,
    Warning,
    Enforcing,
    Cooldown,
    ParentMode,
}

impl PolicyState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disarmed => "disarmed",
            Self::Monitoring => "monitoring",
            Self::Warning => "warning",
            Self::Enforcing => "enforcing",
            Self::Cooldown => "cooldown",
            Self::ParentMode => "parent_mode",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyAction {
    PlayWarning,
    PauseTv,
    BlockTv,
    ResumeTv,
}

pub struct PolicyEngine {
    state: PolicyState,
    armed: bool,
    trigger_since: Option<Instant>,
    clear_since: Option<Instant>,
    state_since: Instant,
    last_warning_at: Option<Instant>,
    parent_until: Option<Instant>,
    config: PolicyTiming,
}

#[derive(Debug, Clone)]
pub struct PolicyTiming {
    pub trigger: Duration,
    pub grace: Duration,
    pub repeat_warn: Duration,
    pub clear: Duration,
    pub cooldown: Duration,
}

impl Default for PolicyTiming {
    fn default() -> Self {
        Self {
            trigger: Duration::from_millis(1000),
            grace: Duration::from_millis(8000),
            repeat_warn: Duration::from_millis(15000),
            clear: Duration::from_millis(3000),
            cooldown: Duration::from_millis(10000),
        }
    }
}

impl PolicyEngine {
    pub fn new(armed: bool, timing: PolicyTiming) -> Self {
        let now = Instant::now();
        Self {
            state: if armed {
                PolicyState::Monitoring
            } else {
                PolicyState::Disarmed
            },
            armed,
            trigger_since: None,
            clear_since: None,
            state_since: now,
            last_warning_at: None,
            parent_until: None,
            config: timing,
        }
    }

    pub fn state(&self) -> PolicyState {
        self.state
    }

    pub fn set_armed(&mut self, armed: bool, now: Instant) -> Vec<PolicyAction> {
        let mut actions = Vec::new();
        if !armed {
            if matches!(self.state, PolicyState::Enforcing) {
                actions.push(PolicyAction::ResumeTv);
            }
            self.state = PolicyState::Disarmed;
            self.state_since = now;
            self.trigger_since = None;
            self.clear_since = None;
            self.last_warning_at = None;
        } else if !self.armed {
            self.state = PolicyState::Monitoring;
            self.state_since = now;
        }
        self.armed = armed;
        actions
    }

    pub fn set_parent_mode(&mut self, until: Instant, now: Instant) -> Vec<PolicyAction> {
        let mut actions = Vec::new();
        if matches!(self.state, PolicyState::Enforcing) {
            actions.push(PolicyAction::ResumeTv);
        }
        self.parent_until = Some(until);
        self.state = PolicyState::ParentMode;
        self.state_since = now;
        self.trigger_since = None;
        self.clear_since = None;
        actions
    }

    pub fn in_parent_mode(&self, now: Instant) -> bool {
        self.parent_until.map(|until| now < until).unwrap_or(false)
    }

    pub fn clear_parent_mode(&mut self, now: Instant) {
        self.parent_until = None;
        if self.state == PolicyState::ParentMode {
            self.state = if self.armed {
                PolicyState::Monitoring
            } else {
                PolicyState::Disarmed
            };
            self.state_since = now;
        }
    }

    pub fn update(&mut self, present: bool, now: Instant) -> Vec<PolicyAction> {
        if self.in_parent_mode(now) {
            return Vec::new();
        }
        if self.state == PolicyState::ParentMode {
            self.state = if self.armed {
                PolicyState::Monitoring
            } else {
                PolicyState::Disarmed
            };
            self.state_since = now;
            self.parent_until = None;
        }
        let mut actions = Vec::new();
        match self.state {
            PolicyState::Disarmed => {}
            PolicyState::Monitoring => {
                if present {
                    let since = *self.trigger_since.get_or_insert(now);
                    if now.duration_since(since) >= self.config.trigger {
                        self.state = PolicyState::Warning;
                        self.state_since = now;
                        self.trigger_since = None;
                        self.clear_since = None;
                        self.last_warning_at = Some(now);
                        actions.push(PolicyAction::PlayWarning);
                    }
                } else {
                    self.trigger_since = None;
                }
            }
            PolicyState::Warning => {
                if !present {
                    let since = *self.clear_since.get_or_insert(now);
                    if now.duration_since(since) >= self.config.clear {
                        self.state = PolicyState::Cooldown;
                        self.state_since = now;
                        self.clear_since = None;
                        self.trigger_since = None;
                    }
                } else {
                    self.clear_since = None;
                    if now.duration_since(self.state_since) >= self.config.grace {
                        self.state = PolicyState::Enforcing;
                        self.state_since = now;
                        actions.push(PolicyAction::PauseTv);
                        actions.push(PolicyAction::BlockTv);
                        if self
                            .last_warning_at
                            .map(|at| now.duration_since(at) >= self.config.repeat_warn)
                            .unwrap_or(true)
                        {
                            self.last_warning_at = Some(now);
                            actions.push(PolicyAction::PlayWarning);
                        }
                    }
                }
            }
            PolicyState::Enforcing => {
                if present {
                    self.clear_since = None;
                    if self
                        .last_warning_at
                        .map(|at| now.duration_since(at) >= self.config.repeat_warn)
                        .unwrap_or(true)
                    {
                        self.last_warning_at = Some(now);
                        actions.push(PolicyAction::PlayWarning);
                    }
                } else {
                    let since = *self.clear_since.get_or_insert(now);
                    if now.duration_since(since) >= self.config.clear {
                        self.state = PolicyState::Cooldown;
                        self.state_since = now;
                        self.clear_since = None;
                        actions.push(PolicyAction::ResumeTv);
                    }
                }
            }
            PolicyState::Cooldown => {
                if now.duration_since(self.state_since) >= self.config.cooldown {
                    self.state = PolicyState::Monitoring;
                    self.state_since = now;
                    self.trigger_since = None;
                }
            }
            PolicyState::ParentMode => {}
        }
        actions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::sleep;

    fn fast_timing() -> PolicyTiming {
        PolicyTiming {
            trigger: Duration::from_millis(30),
            grace: Duration::from_millis(30),
            repeat_warn: Duration::from_millis(1000),
            clear: Duration::from_millis(30),
            cooldown: Duration::from_millis(30),
        }
    }

    #[test]
    fn full_cycle() {
        let mut engine = PolicyEngine::new(true, fast_timing());
        let t0 = Instant::now();
        assert!(engine.update(true, t0).is_empty());
        sleep(Duration::from_millis(35));
        let actions = engine.update(true, t0 + Duration::from_millis(35));
        assert!(actions.contains(&PolicyAction::PlayWarning));
        assert_eq!(engine.state(), PolicyState::Warning);
        sleep(Duration::from_millis(35));
        let actions = engine.update(true, t0 + Duration::from_millis(70));
        assert!(actions.contains(&PolicyAction::PauseTv));
        assert!(actions.contains(&PolicyAction::BlockTv));
        assert_eq!(engine.state(), PolicyState::Enforcing);
        sleep(Duration::from_millis(35));
        let actions = engine.update(false, t0 + Duration::from_millis(105));
        assert!(actions.is_empty());
        sleep(Duration::from_millis(35));
        let actions = engine.update(false, t0 + Duration::from_millis(140));
        assert!(actions.contains(&PolicyAction::ResumeTv));
        assert_eq!(engine.state(), PolicyState::Cooldown);
        sleep(Duration::from_millis(35));
        engine.update(false, t0 + Duration::from_millis(175));
        assert_eq!(engine.state(), PolicyState::Monitoring);
    }

    #[test]
    fn disarm_resumes_tv() {
        let mut engine = PolicyEngine::new(true, fast_timing());
        let t0 = Instant::now();
        engine.update(true, t0);
        engine.update(true, t0 + Duration::from_millis(35));
        engine.update(true, t0 + Duration::from_millis(70));
        assert_eq!(engine.state(), PolicyState::Enforcing);
        let actions = engine.set_armed(false, t0 + Duration::from_millis(80));
        assert!(actions.contains(&PolicyAction::ResumeTv));
        assert_eq!(engine.state(), PolicyState::Disarmed);
    }
}
