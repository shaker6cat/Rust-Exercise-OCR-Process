fn generate() {
    use std::env;
    let argument: Vec<String> = env::args().collect();
    for (index, value) in argument.iter().enumerate(){println!("索引：{index}，内容：{value}");}
    let input_dir = &argument[1];
    let output_dir = &argument[2];
    println!("输入：{input_dir}, \n输出：{output_dir}");
}