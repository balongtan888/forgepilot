//! 授权与人工确认（ConsentGuard）。
//!
//! 规则（见 docs/policies/safety-and-legal.md）：
//! 1. 默认 authorized=false —— 任何写操作都会返回 NotAuthorized；
//! 2. 风险步骤（requires_confirmation）必须经 confirm() 回调确认；
//! 3. 没有 confirm 回调时视为拒绝（fail-closed）。

use crate::core::errors::{AdapterError, Result};
use crate::core::models::Plan;
use std::cell::RefCell;

type ConfirmFn = Box<dyn Fn(&str) -> bool>;

pub struct ConsentGuard {
    pub authorized: bool,
    pub operator: String,
    confirm: Option<ConfirmFn>,
    history: RefCell<Vec<String>>,
}

impl ConsentGuard {
    /// 显式授权 + 人工确认回调。
    pub fn new(authorized: bool, operator: &str, confirm: impl Fn(&str) -> bool + 'static) -> Self {
        Self {
            authorized,
            operator: operator.to_string(),
            confirm: Some(Box::new(confirm)),
            history: RefCell::new(Vec::new()),
        }
    }

    /// 无确认回调的显式授权（仅用于只读操作或 dry-run）。
    pub fn allowed_readonly() -> Self {
        Self {
            authorized: true,
            operator: "readonly".to_string(),
            confirm: None,
            history: RefCell::new(Vec::new()),
        }
    }

    /// 默认：未授权。
    pub fn denied() -> Self {
        Self {
            authorized: false,
            operator: "unknown".to_string(),
            confirm: None,
            history: RefCell::new(Vec::new()),
        }
    }

    pub fn authorize(&self, adapter: &str, operation: &str, _plan: Option<&Plan>) -> Result<()> {
        self.history
            .borrow_mut()
            .push(format!("authorize:{adapter}:{operation}"));
        if !self.authorized {
            return Err(AdapterError::NotAuthorized(format!(
                "未授权：adapter={adapter} operation={operation}。请在确认对设备拥有合法授权后，以 authorized=true 构造 ConsentGuard。"
            )));
        }
        Ok(())
    }

    pub fn request_confirmation(&self, prompt: &str) -> Result<bool> {
        self.history.borrow_mut().push(format!("confirm:{prompt}"));
        match &self.confirm {
            None => Err(AdapterError::ConfirmationDenied(format!(
                "无人工确认回调，拒绝执行：{prompt}"
            ))),
            Some(f) => {
                if f(prompt) {
                    Ok(true)
                } else {
                    Err(AdapterError::ConfirmationDenied(format!(
                        "人工确认被拒绝：{prompt}"
                    )))
                }
            }
        }
    }

    pub fn history(&self) -> Vec<String> {
        self.history.borrow().clone()
    }
}
