use std::fs;
use std::error::Error;
use std::mem::take;
mod titles;
use titles::STORY_TITLES;
use std::collections::HashSet;

fn main() ->Result<(), Box<dyn Error>> {
    //打开文件
    let contents = fs::read_to_string("/Users/diessen/Downloads/iflow清洗/用所选项目新建的文件夹/rust测试题/第一道测试题.md")?;
    //按行分割字符串
    let lines = contents.lines();
    // 建立字符串暂存区
    let mut buffer = String::new();
    // 建立字符串收集区，收集所有结果
    let mut result = Vec::new();
    // 建立段落行尾标点符号数组
    let punctuation_marks = ['。', '？', '！', '：', '”', '…'];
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
        let last_char = buffer.chars().last().ok_or("empty line")?;
        if punctuation_marks.contains(&last_char){
            result.push(take(&mut buffer));
        }
    }
    // 再检查循环结束后，buffer里有无遗留的内容，把这些内容全放到result，! 这是“非 not”的意思
    if !buffer.is_empty(){
        result.push(take(&mut buffer));
    }
    // .iter()专门为 vector 创建迭代器，.lines和.chars都是为string创建迭代器
    // .enumerate为.iter 创建元组，用来指称 vector里面的“索引+元素”
    for (i, para) in result.iter().enumerate(){
        println!("段落 {}: {}", i + 1, para);
    }
    Ok(())
}
