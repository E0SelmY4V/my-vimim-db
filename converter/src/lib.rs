use clap::Parser;

#[derive(Parser)]
pub struct Input {
    /// 输出到哪个文件
    pub to_file_name: String,
    /// 从哪些文件开始转换
    pub from_glob: Vec<String>,
}
impl Input {
    pub fn get() -> Input {
        Input::parse()
    }
}
