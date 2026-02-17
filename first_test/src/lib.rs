use std::collections::HashSet;
use std::error::Error;
use std::mem::take;
use std::path::Path;

//生成输出结果的文件名
pub fn output_file_name(input_path_str: &Path)-> Result<String, Box<dyn Error>> {
    let stem = input_path_str.file_stem().ok_or("无法获得文件名")?.to_str().ok_or("文件名有非法字符")?;
    let extension = input_path_str.extension().ok_or("无法获取后缀名")?.to_str().ok_or("后缀名有非法字符")?;
    let output_file_name = format!("{}（已清洗）.{}", stem, extension);
    Ok(output_file_name)
}

//进行ocr清洗
pub fn clean_ocr_text(contents: &str, story_titles: &[&str]) -> Vec<String>{
    //将&str切分为 行
    let lines = contents.lines();
    //建立Vec 存储结果
    let mut result: Vec<String> = Vec::new();
    //建立运行时 行 单元暂存区
    let mut buffer = String::new();
    //建立段落结尾标点符号数组
    let punctuation = ['。', '？', '！', '”', '…'];
    //建立特殊字符组数
    let blacklist = ['·', '−', 'b', '√', 'i'];
    //建立HashSet
    let titles: HashSet<&str> = story_titles.iter().cloned().collect();
    for line in lines{
        //把&str转为 String，从只读到可改
        let mut line = line.trim().to_string();
        //去除不需要的行
        if line.is_empty()||line.contains(".png")||line.contains("---"){
            continue;
        }
        //过滤黑名单字符
        line = line.chars().filter(|c| !blacklist.contains(c)).collect();
        //捕捉原一级标题
        if line.starts_with("#"){
            if !buffer.is_empty(){result.push(take(&mut buffer));}
            result.push(line);
            continue;
        }
        //捕捉真正的标题
        if titles.contains(line.as_str()){
            if !buffer.is_empty(){result.push(take(&mut buffer));}
            line = format!("# {}", line);
            result.push(line);
            continue;
        }
        //合并段落内多余的空行
        buffer.push_str(&line);
        if let Some(last_char) = buffer.chars().last(){
            if punctuation.contains(&last_char){result.push(take(&mut buffer));}
        }
        //清空buffer
        if !buffer.is_empty(){result.push(take(&mut buffer));}
    }
    result
}