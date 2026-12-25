//! 会话记忆：保留最近 N 轮 (问, 答, 工具) 三元组。
//!
//! 对应 Python 版 `agentops/agent/memory.py`。

use serde::{Deserialize, Serialize};

use crate::types::Message;

/// 一轮历史。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Turn {
    pub question: String,
    pub answer: String,
    pub tools: Vec<String>,
}

/// 会话记忆。
#[derive(Debug, Clone)]
pub struct SessionMemory {
    pub max_turns: usize,
    pub turns: Vec<Turn>,
}

impl SessionMemory {
    pub fn new(max_turns: usize) -> Self {
        Self { max_turns, turns: Vec::new() }
    }

    /// 记一轮；满了丢最老的。
    pub fn push(&mut self, question: &str, answer: &str, tools: &[String]) {
        self.turns.push(Turn {
            question: question.to_string(),
            answer: answer.to_string(),
            tools: tools.to_vec(),
        });
        while self.turns.len() > self.max_turns {
            self.turns.remove(0);
        }
    }

    /// 摊平成消息列表；被截断的旧轮次会插一条 system 提示。
    pub fn messages(&self) -> Vec<Message> {
        let mut out = Vec::new();
        if self.turns.is_empty() {
            return out;
        }
        out.push(Message::system("（更早的对话已省略）"));
        for t in &self.turns {
            out.push(Message::user(t.question.clone()));
            out.push(Message::assistant(t.answer.clone()));
        }
        out
    }

    /// 只保留最近 N 轮。
    pub fn turns(&self) -> Vec<Message> {
        self.messages()
    }
}
