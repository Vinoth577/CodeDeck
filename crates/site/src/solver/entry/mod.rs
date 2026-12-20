//! Solver entry: editor targets, captcha options and open flows.

/// Which problem/lesson to open in the solver.
#[derive(Clone, Debug)]
pub struct EditorTarget {
    pub level: i32,
    pub category: usize,
    pub track: usize,
    pub set_index: usize,
    pub problem: Option<usize>,
    pub program_id: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct CaptchaOptions<'a> {
    pub answer: Option<u32>,
    pub captcha_out: Option<&'a str>,
    pub captcha_dir: Option<&'a str>,
}

mod captcha;
mod flows;

pub use captcha::save_captcha_choice;
pub(crate) use captcha::submit_captcha;
pub use flows::open_editor;
