# Rust Error Handling Demo

## 简介

演示 Rust 错误处理的最佳实践。

## 基本原理

Rust 没有异常，使用 Result 处理可恢复错误，使用 panic 处理不可恢复错误。

## 启动和使用

```bash
cargo run
```

## 教程

### unwrap/expect

```rust
let value = result.unwrap();
let value = result.expect("应该成功");
```

### ? 操作符

```rust
fn read_number(s: &str) -> Result<i32, ParseIntError> {
    let n: i32 = s.parse()?;
    Ok(n * 2)
}
```

### 自定义错误类型

```rust
enum ConfigError {
    FileNotFound,
    ParseError,
}
```
