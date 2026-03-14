fn main() {
    println!("=== Rust 错误处理演示 ===\n");

    // 1. unwrap 和 expect
    let result: Result<i32, &str> = Ok(10);
    let value = result.unwrap();
    println!("unwrap: {}", value);

    let result_err: Result<i32, &str> = Err("error");
    // let panic_value = result_err.unwrap(); // 会 panic

    let expect_value = result.expect("应该成功");
    println!("expect: {}", expect_value);

    // 2. ? 操作符
    let r = read_number("42");
    match r {
        Ok(n) => println!("读取数字: {}", n),
        Err(e) => println!("错误: {}", e),
    }

    // 3. 链式错误处理
    let result = process_input("100");
    println!("process_input: {:?}", result);

    let result2 = process_input("abc");
    println!("process_input 错误: {:?}", result2);

    // 4. 自定义错误类型
    let config = load_config("valid.txt");
    println!("load_config: {:?}", config);

    let config_err = load_config("missing.txt");
    println!("load_config 错误: {:?}", config_err);

    // 5. 错误传播最佳实践
    let file_content = read_file_contents("test.txt");
    match file_content {
        Ok(content) => println!("文件内容: {}", content),
        Err(e) => println!("读取失败: {}", e),
    }

    println!("\n=== 总结 ===");
    println!("Rust 没有异常，使用 Result 处理可恢复错误");
    println!("unwrap/expect 用于确定成功的场景");
    println!("? 操作符简化错误传播");
    println!("自定义错误类型便于错误信息组织");
}

// 使用 ? 操作符传播错误
fn read_number(s: &str) -> Result<i32, std::num::ParseIntError> {
    let n: i32 = s.parse()?;
    Ok(n * 2)
}

// 组合多个可能失败的操作
fn process_input(input: &str) -> Result<i32, String> {
    let n: i32 = input.parse().map_err(|e| e.to_string())?;
    if n < 0 {
        return Err("数字不能为负".to_string());
    }
    Ok(n * 10)
}

// 自定义错误类型
#[derive(Debug)]
enum ConfigError {
    FileNotFound,
    ParseError,
    InvalidFormat,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::FileNotFound => write!(f, "文件未找到"),
            ConfigError::ParseError => write!(f, "解析错误"),
            ConfigError::InvalidFormat => write!(f, "无效格式"),
        }
    }
}

impl std::error::Error for ConfigError {}

fn load_config(path: &str) -> Result<String, ConfigError> {
    if path == "missing.txt" {
        return Err(ConfigError::FileNotFound);
    }
    Ok("配置内容".to_string())
}

// Box<dyn Error> 接受任何错误类型
use std::error::Error;
use std::fs::File;
use std::io::Read;

fn read_file_contents(path: &str) -> Result<String, Box<dyn Error>> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}
