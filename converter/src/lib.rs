use clap::Parser;

#[derive(Parser)]
pub struct Input {
    /// 从哪些文件开始转换
    pub from: Vec<String>,
}
impl Input {
    pub fn get() -> Input {
        Input::parse()
    }
}
