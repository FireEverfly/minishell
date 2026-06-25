# MiniShell-RS

基于 Rust 实现的轻量级自定义 Shell 命令行工具。

本项目为 Rust 课程期末项目，使用 Rust 标准库完成，实现了一个可以在 Windows 环境运行的简单 Shell，支持命令解析、命令执行、历史记录、输入输出重定向以及管道功能。

---

# 1. 项目简介

Shell 是用户与操作系统交互的重要工具，负责接收用户输入并调用系统资源执行任务。

本项目实现了一个简易 Shell：

```

MiniShell-RS

```

用户可以通过命令行输入指令，Shell 会完成：

1. 命令解析
2. 参数处理
3. 命令分类
4. 程序执行
5. 错误处理


项目主要运行环境：

- Windows
- Rust 2021 Edition


---

# 2. 功能介绍

## 2.1 Shell交互

启动后进入：

```

MiniShell>

```

用户可以输入命令。


示例：

```

MiniShell> pwd

```


---

## 2.2 内置命令

支持以下 Shell 内置命令：

|命令|功能|
|-|-|
|pwd|显示当前目录|
|cd|切换目录|
|history|显示历史命令|
|help|显示帮助|
|exit|退出Shell|


示例：

```

MiniShell> cd ..

MiniShell> pwd

```


---

## 2.3 外部程序执行

支持调用 Windows 外部程序。

例如：

```

MiniShell> notepad

```


或者：

```

MiniShell> ping localhost

```


---

## 2.4 命令参数解析

支持普通参数：

输入：

```

echo hello

```

解析为：

```

program = echo

args = ["hello"]

```


同时支持双引号：

```

echo "hello world"

```


---

## 2.5 输出重定向


支持：

```

>

```

和：

```

> >

```


示例：

```

MiniShell> dir > test.txt

```


将命令输出保存到：

```

test.txt

```


追加：

```

MiniShell> echo hello >> test.txt

```


---

## 2.6 管道功能


支持：

```

|

```


示例：

```

MiniShell> dir | findstr txt

```


实现：

```

程序1 stdout

```
    |
```

程序2 stdin

```


---

## 2.7 历史记录


记录用户执行过的命令。


示例：

输入：

```

pwd

dir

help

```


执行：

```

history

```


输出：

```

1 pwd
2 dir
3 help

```


---

# 3. 项目结构


```

minishell

├── Cargo.toml

├── README.md

└── src

```
├── main.rs

├── command.rs

├── parser.rs

├── executor.rs

├── history.rs

└── error.rs
```

````


模块说明：

|文件|功能|
|-|-|
|main.rs|程序入口以及Shell循环|
|command.rs|命令结构定义|
|parser.rs|命令解析|
|executor.rs|命令执行|
|history.rs|历史记录管理|
|error.rs|错误处理|


---

# 4. Rust特性使用


## 4.1 Struct


使用结构体保存命令信息：

```rust
struct Command {

    program:String,

    args:Vec<String>

}
````

用于封装用户输入。

---

## 4.2 Enum

使用枚举表示命令类型：

```rust
enum CommandType{

    Builtin,

    External

}
```

区分：

* Shell内部命令
* 外部程序

---

## 4.3 Trait

定义命令执行接口：

```rust
trait Executable
```

提高代码抽象能力。

---

## 4.4 Ownership

Rust所有权机制保证数据安全。

例如：

Command对象在模块之间传递时，通过所有权控制生命周期。

---

## 4.5 Borrowing

项目大量使用引用：

例如：

```rust
&str

&Vec<String>
```

减少数据复制。

---

## 4.6 Result错误处理

项目没有大量使用：

```
unwrap()
```

而使用：

```rust
Result<T,ShellError>
```

统一处理：

* IO错误
* 解析错误
* 执行错误

---

# 5. 环境要求

## 软件环境

需要：

* Rust
* Cargo
* Windows系统

Rust版本：

建议：

```
Rust 1.80+
```

检查：

```powershell
rustc --version

cargo --version
```

---

# 6. 编译运行

## 进入项目目录

```powershell
cd minishell
```

---

## 格式化代码

```powershell
cargo fmt
```

---

## 编译

```powershell
cargo build
```

---

## 运行

```powershell
cargo run
```

启动后：

```
MiniShell>
```

---

# 7. 测试

运行：

```powershell
cargo test
```

测试内容包括：

* Command创建
* 命令类型判断
* Parser解析
* History记录
* Executor初始化

示例结果：

```
running 8 tests

test result: ok
```

---

# 8. 示例

启动：

```
==============================
        MiniShell-RS
   Rust Custom Shell Project
==============================

MiniShell>
```

查看目录：

```
MiniShell> dir
```

查看路径：

```
MiniShell> pwd
```

历史记录：

```
MiniShell> history
```

重定向：

```
MiniShell> dir > test.txt
```

管道：

```
MiniShell> dir | findstr txt
```

退出：

```
MiniShell> exit
```

---

# 9. 遇到的问题

## Windows命令兼容问题

部分命令如：

```
dir
```

属于 cmd 内部命令。

因此项目针对 Windows 环境进行了适配。

---

## Rust所有权问题

开发过程中遇到：

```
borrow of moved value
```

原因：

Vec<String>所有权被移动。

解决：

使用引用：

```rust
&Vec<String>
```

利用 Rust Borrowing 机制解决。

---

## 编译环境问题

遇到：

```
kernel32.lib not found
```

原因：

缺少 Windows C++ Build Tools。

解决：

安装：

* Visual Studio Build Tools
* Windows SDK

---

# 10. 项目总结

MiniShell-RS 基于 Rust 完成了一个简易 Shell 系统工具。

项目实现了：

* 命令解析
* 命令执行
* 历史记录
* 文件重定向
* 管道通信
* 错误处理

同时实践了 Rust 的：

* Struct
* Enum
* Trait
* Ownership
* Borrowing
* Result错误处理

