use clap::Parser;

#[derive(Parser)]
pub struct Input {
    /// 从哪些文件开始转换
    pub from_glob: Vec<String>,
    /// 输出到哪个文件
    pub to_file: String,
}
impl Input {
    pub fn get() -> Input {
        Input::parse()
    }
}
