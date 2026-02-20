use std::{fs, error::Error};
mod titles;
use first_test::{clean_ocr_text, read_contents, generate_output_path};
use std::env;


fn main() -> Result<(), Box<dyn Error>>{
    //使用arge()，必须在启动时添加文件绝对路径的地址，即启动参数，即
    //cargo run -- file_absolute_path
    let args: Vec<String> = env::args().collect();
    let input_path = &args[1];
    let cleaned_text = clean_ocr_text(&read_contents(input_path)?, &titles::STORY_TITLES);
    let output_path = generate_output_path(input_path)?;
    fs::write(&output_path, cleaned_text)?;
    println!("{}", output_path.display());
    Ok(())
}