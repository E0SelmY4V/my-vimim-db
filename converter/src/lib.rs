use clap::Parser;

#[derive(Parser)]
pub struct Input {
    /// 从哪个文件开始转换
    pub from: String,
}
