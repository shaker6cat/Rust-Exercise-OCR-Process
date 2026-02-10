use std::fs;
use std::error::Error;
use std::mem::take;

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
    //开始循环，逐行提取
    for line in lines {
        // 先去掉行首尾空格，将&str 修改为 mut string，后面涉及Write权限
        let mut trimmed_line = line.trim().to_string();
        // 使用｛变量重用｝，清洗ocr乱码
        trimmed_line = trimmed_line.chars().filter(|c| !blacklist.contains(c)).collect();
        // 清除ocr 分隔线
        if trimmed_line.contains("---"){
            trimmed_line = trimmed_line.replace("---", "");
        }
        // 判断此行是否为空，为空则不执行后续代码，回到for循环开头，执行下一行
        if trimmed_line.is_empty(){
            continue;
        }
        // 判断行是否为标题，设置标题特征“以#开头”
        if trimmed_line.starts_with('#'){
            // 在处理标题前，先确保buffer里面的内容为空，否则标题跑到上一行的行尾了
            if !buffer.is_empty(){
                result.push(take(&mut buffer));//.take()方法确保buffer为空
            }
            // trimmed_line是&str，是指针，用.to_string方法复制标题数据到result
            result.push(trimmed_line);
            continue;// 标题加入result后，不走后面代码，直接返回for循环开头，处理下一行了
        }
        // 将去除首尾空格的行存入buffer
        buffer.push_str(&trimmed_line);
        // 找到行尾字符
        let last_char: char = buffer.chars().last().ok_or("Empty line")?;
        // 判断行尾字符是不是与punctuation里的元素匹配，是则为段落结尾，直接放进result，否则不用写else
        if punctuation_marks.contains(&last_char){
            //使用.take()方法，交换地址，而不交换数据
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

