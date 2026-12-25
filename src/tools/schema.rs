//! 参数校验器：把「模型填错参数」变成可回灌的结构化错误。
//!
//! 对应 Python 版用 pydantic BaseModel 做参数校验；这里手写 trait，
//! 好处是零依赖、可精确控制错误信息（模型看到哪条提示，就按哪条修）。

use serde_json::Value;

/// 校验器：判断一个字段的值是否合法。
pub trait Validator: Send + Sync {
    /// 字段名。
    fn field(&self) -> &str;
    /// 校验值；返回 Err 时给出人话错误信息。
    fn validate(&self, value: &Value) -> Result<(), String>;
    /// 该字段的 JSON Schema 类型。
    fn json_type(&self) -> &str {
        "string"
    }
}

/// 非空字符串。
pub struct RequiredString {
    pub name: String,
    pub min_len: usize,
    pub max_len: usize,
}

impl RequiredString {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), min_len: 1, max_len: 2000 }
    }

    pub fn with_len(mut self, min_len: usize, max_len: usize) -> Self {
        self.min_len = min_len;
        self.max_len = max_len;
        self
    }
}

impl Validator for RequiredString {
    fn field(&self) -> &str {
        &self.name
    }

    fn validate(&self, value: &Value) -> Result<(), String> {
        let s = match value {
            Value::String(s) => s,
            _ => return Err("必须是字符串".to_string()),
        };
        let n = s.chars().count();
        if n < self.min_len {
            return Err(format!("不能为空（至少 {} 个字符）", self.min_len));
        }
        if n > self.max_len {
            return Err(format!("太长了（最多 {} 个字符，当前 {}）", self.max_len, n));
        }
        Ok(())
    }
}

/// 整数区间。
pub struct IntRange {
    pub name: String,
    pub min: i64,
    pub max: i64,
}

impl IntRange {
    pub fn new(name: &str, min: i64, max: i64) -> Self {
        Self { name: name.to_string(), min, max }
    }
}

impl Validator for IntRange {
    fn field(&self) -> &str {
        &self.name
    }

    fn json_type(&self) -> &str {
        "integer"
    }

    fn validate(&self, value: &Value) -> Result<(), String> {
        let n = match value {
            Value::Number(x) => x.as_i64().unwrap_or(i64::MIN),
            _ => return Err("必须是整数".to_string()),
        };
        if n < self.min || n > self.max {
            return Err(format!("必须在 {} 到 {} 之间（当前 {}）", self.min, self.max, n));
        }
        Ok(())
    }
}

/// 枚举取值。
pub struct OneOf {
    pub name: String,
    pub options: Vec<String>,
}

impl OneOf {
    pub fn new(name: &str, options: Vec<String>) -> Self {
        Self { name: name.to_string(), options }
    }
}

impl Validator for OneOf {
    fn field(&self) -> &str {
        &self.name
    }

    fn validate(&self, value: &Value) -> Result<(), String> {
        let s = match value {
            Value::String(s) => s,
            _ => return Err("必须是字符串".to_string()),
        };
        if self.options.iter().any(|o| o == s) {
            Ok(())
        } else {
            Err(format!("只能是 {:?} 之一", self.options))
        }
    }
}

/// 可选字符串（允许空）。
pub struct OptionalString {
    pub name: String,
}

impl OptionalString {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string() }
    }
}

impl Validator for OptionalString {
    fn field(&self) -> &str {
        &self.name
    }

    fn validate(&self, value: &Value) -> Result<(), String> {
        match value {
            Value::String(_) => Ok(()),
            _ => Err("必须是字符串".to_string()),
        }
    }
}
