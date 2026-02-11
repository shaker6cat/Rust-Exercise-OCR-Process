use std::fs;
use std::error::Error;
use std::mem::take;
mod titles;
use titles::STORY_TITLES;
use std::collections::HashSet;
use std::path::Path;

fn main() ->Result<(), Box<dyn Error>> {
    //打开文件
    let input_path_str = "/Users/diessen/Downloads/iflow清洗/用所选项目新建的文件夹/杂文件/测试文本二.md";
    let contents = fs::read_to_string(input_path_str)?;
    //按行分割字符串
    let lines = contents.lines();
    // 建立字符串暂存区
    let mut buffer = String::new();
    // 建立字符串收集区，收集所有结果
    let mut result = Vec::new();
    // 建立段落行尾标点符号数组
    let punctuation_marks: [char; 5] = ['。', '？', '！', '”', '…'];
    // 建立ocr乱码黑名单数组
    let blacklist = ['·', '−', 'b', '√', 'i'];
    // 使用HashSet来存储目录白名单，为第三步提供快速查找
    let titles_set: HashSet<&str> = STORY_TITLES.iter().cloned().collect();
    //开始循环，逐行提取
    for line in lines{
        let mut trimmed_line = line.trim().to_string();

        // 第一步：
        // 数据清洗：去空格、过滤黑名单字符、抹除分割线，去掉图片行
        if trimmed_line.is_empty()||trimmed_line.contains(".png")||trimmed_line.contains("---"){
            continue;
        }
        trimmed_line = trimmed_line.chars().filter(|c| !blacklist.contains(c)).collect();

        // 第二步：
        // 捕获带有markdown标记“#”的行，跳过后面代码，进入下一行的循环
        if trimmed_line.starts_with("#"){
            if !buffer.is_empty(){
                result.push(take(&mut buffer));
            }
            result.push(trimmed_line);
            continue;
        }
        // 第三步：
        // 捕获真正的标题行，加上“#”标记，跳过后面代码，进入下一行循环
        if titles_set.contains(trimmed_line.as_str()){
            if !buffer.is_empty(){
                result.push(take(&mut buffer));
            }
            trimmed_line = format!("# {}", trimmed_line);
            result.push(trimmed_line);
            continue;
        } 
        // 第四步：
        // 捕获普通段落文本行，检查行尾标点，是不是段落结束
        buffer.push_str(&trimmed_line);
        if let Some(last_char) = trimmed_line.chars().last(){
            if punctuation_marks.contains(&last_char){
                result.push(take(&mut buffer));
            }
        }
    }
    // 再检查循环结束后，buffer里有无遗留的内容，把这些内容全放到result，! 这是“非 not”的意思
    if !buffer.is_empty(){
        result.push(take(&mut buffer));
    }

    // 打印结果到控制台，用于初期调试
    //for (i, para) in result.iter().enumerate(){
    //    println!("段落 {}: {}", i + 1, para);
    //}

    // 把内存里的结果正式写入硬盘文件
    // 将&str类型变成 &path 类型，后面调用Path专用方法来处理 &path类型
    let input_path = Path::new(input_path_str);
    // 获取输入文件名的主干
    let stem = input_path.file_stem().ok_or("cannot get file name")?.to_str().ok_or("illegal file name")?;
    // 获取输入文件名的后缀
    let extension = input_path.extension().ok_or("cannot get file extension")?.to_str().ok_or("illegal file extension")?;
    // 构造输出文件名（字符串拼接）
    let output_file_name = format!("{}（已清洗）.{}", stem, extension);
    // 构造输出文件的完整路径
    let output_path = input_path.with_file_name(output_file_name);
    // 把结果写入输出文件（硬盘）
    let output_content = result.join("\n\n");
    fs::write(&output_path, output_content)?;
    println!("清洗完成，结果已写入文件，地址是：{}", output_path.display());
    Ok(())
}
