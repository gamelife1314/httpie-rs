# HTTPie-rs

一个用 Rust 编写的用户友好的 HTTP 命令行客户端，灵感来自 Python 的 [HTTPie](https://httpie.io/)。

## 特性

- ✅ **简洁的语法**：直观的命令行界面，易于使用
- ✅ **JSON 支持**：自动 JSON 序列化和语法高亮输出
- ✅ **表单数据**：支持 `application/x-www-form-urlencoded`
- ✅ **文件上传**：支持 multipart/form-data 文件上传
- ✅ **认证**：Basic 和 Bearer Token 认证
- ✅ **会话管理**：持久化认证和 cookies
- ✅ **下载模式**：支持断点续传和进度条
- ✅ **代理支持**：HTTP 和 SOCKS5 代理
- ✅ **语法高亮**：JSON 和 HTML/XML 输出高亮
- ✅ **自定义头部**：灵活的请求头设置
- ✅ **查询参数**：便捷的 URL 查询参数添加

## 安装

### 从源码构建

```bash
git clone https://github.com/yourname/httpie-rs.git
cd httpie-rs
cargo build --release
```

编译后的二进制文件位于 `target/release/httpie`。

### 使用 Cargo 安装

```bash
cargo install --path .
```

## 使用方法

### 基本用法

```bash
# GET 请求
httpie https://httpbin.org/get

# POST 请求（自动推断）
httpie https://httpbin.org/post -j name=value

# 指定方法
httpie https://httpbin.org/post post -j name=value
httpie https://httpbin.org/put put -j name=value
httpie https://httpbin.org/delete delete
```

### JSON 数据

```bash
# 简单字符串值
httpie https://httpbin.org/post -j name=value

# 原始 JSON 值（使用 :=）
httpie https://httpbin.org/post -j count:=42 -j active:=true

# 复合 JSON
httpie https://httpbin.org/post -j user:='{"name": "John", "age": 30}'
```

### 表单数据

```bash
httpie https://httpbin.org/post -f name=value -f email=test@example.com
```

### 文件上传

```bash
# 上传文件
httpie https://httpbin.org/post --file file@/path/to/file.txt

# 上传多个文件
httpie https://httpbin.org/post --file avatar@/path/to/avatar.png --file doc@/path/to/doc.pdf
```

### 自定义头部

```bash
httpie https://httpbin.org/headers -H "X-Custom: value" -H "Authorization: Bearer token"
```

### 查询参数

```bash
httpie https://httpbin.org/get -q key=value -q page=1
```

### 认证

```bash
# Basic 认证
httpie https://httpbin.org/basic-auth/user/passwd -a user:passwd

# Bearer Token 认证
httpie https://httpbin.org/bearer -b your-token-here
```

### 会话管理

```bash
# 创建/使用会话
httpie https://httpbin.org/get --session mysession

# 只读会话
httpie https://httpbin.org/get --session-read-only /path/to/session.json
```

### 下载文件

```bash
# 下载文件
httpie https://example.com/file.zip -d

# 指定输出文件
httpie https://example.com/file.zip -d -o myfile.zip

# 显示进度条
httpie https://example.com/file.zip -d --progress

# 断点续传
httpie https://example.com/file.zip -d -c
```

### 代理

```bash
# HTTP 代理
httpie https://httpbin.org/get --proxy http://localhost:8080

# SOCKS5 代理
httpie https://httpbin.org/get --proxy socks5://localhost:1080
```

### 输出控制

```bash
# 打印请求头
httpie https://httpbin.org/get -p

# 打印响应头
httpie https://httpbin.org/get -P

# 打印请求和响应
httpie https://httpbin.org/get -A

# 详细模式
httpie https://httpbin.org/get -v

# 安静模式（只输出响应体）
httpie https://httpbin.org/get -s

# 禁用颜色
httpie https://httpbin.org/get --no-color
```

### 其他选项

```bash
# 设置超时（秒）
httpie https://httpbin.org/delay/5 -t 10

# 禁用 SSL 验证
httpie https://example.com --insecure

# 禁用重定向跟随
httpie https://httpbin.org/redirect-to?url=... --follow=false

# 设置最大重定向次数
httpie https://httpbin.org/redirect-to?url=... --max-redirects 5
```

## 命令行参数

| 参数 | 简写 | 描述 |
|------|------|------|
| `<URL>` | - | 请求的 URL（必需） |
| `[METHOD]` | - | HTTP 方法（可选，默认根据数据推断） |
| `-j, --json` | - | JSON 数据 key=value |
| `-f, --form` | - | 表单数据 key=value |
| `-r, --raw` | - | 原始请求体 |
| `--file` | - | 文件上传 file@path |
| `-H, --header` | - | 自定义头部 |
| `-q, --query` | - | 查询参数 |
| `-a, --auth` | - | Basic 认证 user[:pass] |
| `-b, --bearer` | - | Bearer Token |
| `--session` | - | 会话名称 |
| `--proxy` | - | 代理 URL |
| `-t, --timeout` | - | 超时时间（秒） |
| `-d, --download` | - | 下载模式 |
| `-o, --output` | - | 输出文件路径 |
| `-p` | - | 打印请求头 |
| `-P` | - | 打印响应头 |
| `-A` | - | 打印请求和响应 |
| `-v, --verbose` | - | 详细输出 |
| `-s, --silent` | - | 安静模式 |
| `--no-color` | - | 禁用颜色 |
| `--progress` | - | 显示下载进度 |
| `--insecure` | - | 允许不安全的 SSL |

## 与 HTTPie 的对比

| 功能 | HTTPie (Python) | HTTPie-rs (Rust) |
|------|-----------------|------------------|
| 性能 | 较慢 | 快速 |
| 安装 | 需要 Python | 独立二进制 |
| 启动时间 | 较慢 | 极快 |
| 内存占用 | 较高 | 较低 |
| 语法高亮 | ✅ | ✅ |
| JSON 支持 | ✅ | ✅ |
| 会话管理 | ✅ | ✅ |
| 下载模式 | ✅ | ✅ |

## 技术栈

- **clap** - 命令行参数解析
- **reqwest** - HTTP 客户端
- **tokio** - 异步运行时
- **serde** - JSON 序列化
- **syntect** - 语法高亮
- **colored** - 终端颜色
- **indicatif** - 进度条

## 许可证

MIT License

## 贡献

欢迎提交 Issue 和 Pull Request！