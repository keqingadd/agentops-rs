//! 评测模块。

pub mod runner;

pub use runner::{judge, load_tasks, render_md, run_eval, EvalReport, Task, TaskResult};
