use std::{fs, error::Error, path::Path};
mod titles;
use first_text::{output_file_name, clean_ocr_text};

fn main()-> Result<(), Box<dyn Error>>{
    let input_path = "/Users/diessen/Downloads/iflow清洗/用所选项目新建的文件夹/杂文件/测试文本二.md";
    let contents = fs::read_to_string(input_path)?;
    let result = clean_ocr_text(&contents, &titles::STORY_TITLES);
    let output = result.join("\n\n");
    let input_path_str = Path::new(input_path);
    let output_name = output_file_name(&input_path_str)?;
    let output_path = input_path_str.with_file_name(&output_name);
    fs::write(&output_path, output)?;
    println!("{}", output_path.display());
    Ok(())
}
