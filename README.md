Vigil
=====

[![Test and Build](https://github.com/valeriansaliou/vigil/actions/workflows/test.yml/badge.svg)](https://github.com/valeriansaliou/vigil/actions/workflows/test.yml) [![Build and Release](https://github.com/valeriansaliou/vigil/actions/workflows/build.yml/badge.svg)](https://github.com/valeriansaliou/vigil/actions/workflows/build.yml) [![dependency status](https://deps.rs/repo/github/valeriansaliou/vigil/status.svg)](https://deps.rs/repo/github/valeriansaliou/vigil) [![Buy Me A Coffee](https://img.shields.io/badge/buy%20me%20a%20coffee-donate-yellow.svg)](https://www.buymeacoffee.com/valeriansaliou)

**微服务状态监控页面。监控分布式基础设施并发送告警通知（Slack、短信、邮件等）。**

Vigil 是一个可自托管于自有基础设施上的开源状态监控页面（Status Page），用于监控您的所有服务器与应用服务，并可向用户公开展示（绑定至您自定义的域名，例如 `status.example.com`）。

它非常适合在微服务架构下同时监控前端应用与后端服务。当基础设施中的某个节点发生故障时，您可以通过 Slack 频道、邮件、Twilio 短信或 XMPP 等渠道实时收到状态变更通知。

_当前中文版已内置简体中文状态页面、中文告警通知，以及可配置时区（自动读取系统环境变量 `TZ`，未设置时默认东八区 `+08:00`）。_

_测试使用的 Rust 版本：`rustc 1.91.1 (ed61e7d7e 2025-11-07)`_

**🇭🇺 诞生于匈牙利布达佩斯。**

**👉 在线演示请访问 [Crisp Status Page](https://status.crisp.chat/)。**

**:newspaper: Vigil 项目发布博客请参阅[作者个人日志文章](https://valeriansaliou.name/blog/announcing-vigil-how-we-monitor-crisp-at-scale/)。**

[![Vigil](https://valeriansaliou.github.io/vigil/images/vigil.png)](https://status.crisp.chat/)

## 谁在使用 Vigil？

<table>
<tr>
<td align="center"><a href="https://crisp.chat/"><img src="https://valeriansaliou.github.io/vigil/images/crisp-icon.png" width="64" /></a></td>
<td align="center"><a href="https://www.meilisearch.com/"><img src="https://valeriansaliou.github.io/vigil/images/meilisearch-icon.png" width="64" /></a></td>
<td align="center"><a href="https://miragespace.com/"><img src="https://valeriansaliou.github.io/vigil/images/miragespace-icon.png" width="64" /></a></td>
<td align="center"><a href="https://www.redsmin.com/"><img src="https://valeriansaliou.github.io/vigil/images/redsmin-icon.png" width="64" /></a></td>
<td align="center"><a href="https://www.image-charts.com/"><img src="https://valeriansaliou.github.io/vigil/images/imagecharts-icon.png" width="64" /></a></td>
<td align="center"><a href="https://pikomit.com/"><img src="https://valeriansaliou.github.io/vigil/images/pikomit-icon.jpg" width="64" /></a></td>
<td align="center"><a href="https://notice.studio/"><img src="https://valeriansaliou.github.io/vigil/images/notice-icon.png" width="64" /></a></td>
<td align="center"><a href="https://bareconnect.com/"><img src="https://valeriansaliou.github.io/vigil/images/bareconnect-icon.png" width="64" /></a></td>
</tr>
<tr>
<td align="center">Crisp</td>
<td align="center">Meilisearch</td>
<td align="center">miragespace</td>
<td align="center">Redsmin</td>
<td align="center">Image-Charts</td>
<td align="center">Pikomit</td>
<td align="center">Notice</td>
<td align="center">Bareconnect</td>
</tr>
</table>

_👋 您也在使用 Vigil 并希望展示在此列表中？欢迎[联系作者](https://valeriansaliou.name/)。_

## 核心特性

* **自动监控您的基础设施服务**
* **服务宕机或恢复时即时告警**，支持以下通知渠道：
  * Email（邮件）
  * Twilio（短信）
  * Slack
  * Zulip
  * Telegram
  * Pushover
  * Gotify
  * XMPP
  * Matrix
  * Cisco Webex
  * Webhook
* **生成公开状态页面**，可托管在您自己的域名下向用户展示（例如 `https://status.example.com`）
* **支持发布公告**，例如提前通知用户即将进行的计划维护
* **支持灵活时区配置**，支持通过 `server.timezone_offset` 或系统环境变量 `TZ` 自定义显示与告警时区

## 工作原理

Vigil 会自动监控您的各项基础设施服务。您只需在配置文件中声明需要监控的目标服务，其余工作均由 Vigil 自动完成。

**Vigil 支持监控以下三类服务：**

* **HTTP / TCP / SSH / ICMP 服务**：Vigil 定期轮询探测 HTTP、TCP、SSH 或 ICMP 目标，检测其可达性与响应延迟。
* **应用层服务**：在您的应用（例如 NodeJS 应用）中集成 Vigil Reporter 库，当应用异常宕机或宿主机负载过高时主动上报状态。
* **内网/本地服务**：在 Vigil 主服务无法直接访问的内网环境中部署从属守护进程 [Vigil Local](https://github.com/valeriansaliou/vigil-local)，由其探测局域网内服务并将状态汇报至主服务。

建议为 Vigil、Vigil Reporter 或 Vigil Local 配置较短的探测间隔，以便在服务故障时第一时间收到通知，最大限度减少意外停机时间。

## 官方托管替代方案

**Vigil 需要您自行部署与维护。如果您不希望额外部署一套监控服务，[可以考虑使用 Crisp Status](https://crisp.chat/en/status/)。**

Crisp Status 是 Vigil 在 Crisp 客户支持平台上的直接移植版本。

Crisp Status 将状态页托管在 Crisp 平台上，具备 Vigil 的全部能力（并提供更多扩展功能），并与 [Crisp](https://crisp.chat/en/) 生态中的其他产品深度集成（如 [Crisp Chatbox](https://crisp.chat/en/livechat/) 与 [Crisp Helpdesk](https://crisp.chat/en/knowledge/)）。当状态页持续报告为 `dead` 时，可自动在聊天窗口和帮助中心向用户发出提示。

_如需查看 Crisp Status 的运行示例，可访问 [Enrich Status Page](https://status.enrich.email/en/)。_

## 使用指南

### 安装方式

Vigil 使用 Rust 编写。您可以从 [Vigil Releases](https://github.com/valeriansaliou/vigil/releases) 页面下载预编译版本、通过 `cargo install` 安装，或直接拉取源码编译。

**方式一：通过 Debian/Ubuntu 软件包安装**

Vigil 为基于 Debian 的系统（Debian、Ubuntu 等）提供了[预编译软件包](https://packagecloud.io/valeriansaliou/vigil)。

**重要提示：官方目前仅提供面向 Debian 11 & 12（代号 `bullseye` 与 `bookworm`）的 64 位安装包，但通常也可兼容其他 Debian 版本及 Ubuntu。**

首先添加 Vigil 的 APT 软件源（以 Debian `bookworm` 为例）：

```bash
echo "deb [signed-by=/usr/share/keyrings/valeriansaliou_vigil.gpg] https://packagecloud.io/valeriansaliou/vigil/debian/ bookworm main" > /etc/apt/sources.list.d/valeriansaliou_vigil.list
```

```bash
curl -fsSL https://packagecloud.io/valeriansaliou/vigil/gpgkey | gpg --dearmor -o /usr/share/keyrings/valeriansaliou_vigil.gpg
```

```bash
apt-get update
```

然后安装 Vigil 软件包：

```bash
apt-get install vigil
```

接着编辑预置的 Vigil 配置文件：

```bash
nano /etc/vigil/vigil.cfg
```

最后重启 Vigil 服务：

```bash
service vigil restart
```

**方式二：通过 Cargo 安装**

如果您偏好使用 Rust 的 Cargo 管理 `vigil`，可直接运行：

```bash
cargo install vigil-server
```

确保 `$PATH` 已包含 Cargo 二进制目录，随后即可使用 `vigil` 命令启动。

**方式三：从源码编译安装（中文版推荐）**

拉取当前中文版源码后，使用 `cargo` 编译：

```bash
cargo build --release
```

编译完成的可执行文件位于 `./target/release/` 目录下（Windows 下为 `vigil.exe`，Linux 下为 `vigil`）。

_在 Linux 上编译 Vigil 前，请先安装 `libssl-dev`（OpenSSL 开发头文件）；如启用了 XMPP 通知功能（`--features notifier-xmpp`），还需安装 `libstrophe-dev`。HTTPS 探测与邮件通知依赖 SSL 库。_

**方式四：通过 Docker 运行**

您可以使用 Docker 运行 Vigil，官方在 Docker Hub 提供了 [valeriansaliou/vigil](https://hub.docker.com/r/valeriansaliou/vigil/) 镜像，也可以基于本仓库自行构建中文版镜像：

```bash
# 本地构建中文版 Docker 镜像
docker build --platform linux/amd64 -t vigil:zh-cn .

# 启动容器（支持通过 -e TZ=... 指定时区）
docker run -d -p 8080:8080 \
  -e TZ=Asia/Shanghai \
  -v /path/to/your/vigil/config.cfg:/etc/vigil.cfg \
  vigil:zh-cn
```

如需拉取官方英文预编译镜像：

```bash
docker pull valeriansaliou/vigil:v1.29.0
docker run -p 8080:8080 -v /path/to/your/vigil/config.cfg:/etc/vigil.cfg valeriansaliou/vigil:v1.29.0
```

在配置文件中，请确保：

* `server.inet` 设置为 `0.0.0.0:8080`（允许从容器外部访问 Vigil）
* `assets.path` 设置为 `./res/assets/`（指向容器内的静态资源目录）

启动后可通过 `http://localhost:8080` 访问状态页。

### 配置说明

请参考示例配置文件 [config.cfg](./config.cfg)，并根据您的实际环境进行修改。

配置文件支持环境变量插值语法，例如 `manager_token = ${VIGIL_MANAGER_TOKEN}`。

**全部可用配置项及取值说明如下：**

**[server]**

* `log_level`（类型：_string_，可选值：`debug`、`info`、`warn`、`error`，默认值：`error`）— 日志输出级别，生产环境建议设为 `error`
* `inet`（类型：_string_，可选值：IPv4 / IPv6 + 端口，默认值：`[::1]:8080`）— Vigil 状态页监听的 IP 地址与 TCP 端口
* `workers`（类型：_integer_，可选值：正整数，默认值：`4`）— Vigil Web 服务的工作线程数
* `mcp_server`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否启用 MCP 服务端（启用后允许 AI Agent 通过 HTTP 路径 `/mcp/probes` 访问公开的探测数据）
* `timezone_offset`（类型：_string_，可选值：`auto`、`±HH:MM`、`UTC+8`、`UTC`、`Asia/Shanghai`、`Asia/Tokyo` 等，默认值：`auto`）— 状态页刷新时间、公告发布时间与告警通知的显示时区。设为 `auto`（或留空）时自动读取系统环境变量 `TZ`（支持 `Asia/Shanghai`、`Asia/Tokyo`、`CST-8`、`+08:00` 等格式）；若 `TZ` 未设置，则默认使用东八区 `+08:00`。若在配置文件中显式指定具体时区，则优先于 `TZ` 生效。
* `manager_token`（类型：_string_，可选值：密钥字符串，无默认值）— Manager 管理接口鉴权密钥
* `reporter_token`（类型：_string_，可选值：密钥字符串，无默认值）— Reporter 上报接口鉴权密钥

**[assets]**

* `path`（类型：_string_，可选值：文件系统路径，默认值：`./res/assets/`）— Vigil 静态资源与模板目录路径

**[branding]**

* `page_title`（类型：_string_，可选值：任意字符串，默认值：`服务状态监控`）— 状态页标题
* `page_url`（类型：_string_，可选值：URL，无默认值）— 状态页访问地址
* `company_name`（类型：_string_，可选值：任意字符串，无默认值）— 公司或组织名称
* `icon_color`（类型：_string_，可选值：十六进制色值，无默认值）— 图标背景色
* `icon_url`（类型：_string_，可选值：URL，无默认值）— 方形图标 URL，用作网页 Favicon（推荐 PNG 格式）
* `logo_color`（类型：_string_，可选值：十六进制色值，无默认值）— Logo 主色调（同时用于顶部按钮背景色）
* `logo_url`（类型：_string_，可选值：URL，无默认值）— 顶部导航栏展示的完整 Logo URL（推荐 SVG 格式）
* `website_url`（类型：_string_，可选值：URL，无默认值）— 顶部导航栏“访问官网”链接地址
* `support_url`（类型：_string_，可选值：URL，无默认值）— 顶部导航栏“联系支持”链接地址（支持 `https://` 或 `mailto:`）
* `custom_html`（类型：_string_，可选值：HTML 代码，默认为空）— 注入到状态页 `<head>` 中的自定义 HTML（可选）

**[metrics]**

* `poll_interval`（类型：_integer_，单位：秒，默认值：`120`）— `poll` 模式节点的轮询探测间隔
* `poll_retry`（类型：_integer_，可选值：整数，默认值：`2`）— `poll` 模式探测失败时的重试次数
* `poll_retry_wait`（类型：_integer_，单位：毫秒，默认值：`500`）— 每次 `poll_retry` 重试前的等待时间
* `poll_http_status_healthy_above`（类型：_integer_，可选值：HTTP 状态码，默认值：`200`）— HTTP 轮询判定为 `healthy` 的状态码下限（含）
* `poll_http_status_healthy_below`（类型：_integer_，可选值：HTTP 状态码，默认值：`400`）— HTTP 轮询判定为 `healthy` 的状态码上限（不含）
* `poll_delay_dead`（类型：_integer_，单位：秒，默认值：`10`）— `poll` 模式节点判定为 `dead`（超时故障）的响应延迟阈值
* `poll_delay_sick`（类型：_integer_，单位：秒，默认值：`5`）— `poll` 模式节点判定为 `sick`（响应缓慢）的响应延迟阈值
* `poll_parallelism`（类型：_integer_，可选值：正整数，默认值：`4`）— 并发轮询线程数上限（节点数量多或响应较慢时可适当调大）
* `push_delay_dead`（类型：_integer_，单位：秒，默认值：`20`）— `push` 模式节点超过上报间隔后判定为 `dead` 的宽限时间
* `push_system_cpu_sick_above`（类型：_float_，可选值：CPU 负载比例，默认值：`0.90`）— `push` 模式节点判定为 `sick` 的 CPU 系统负载阈值
* `push_system_ram_sick_above`（类型：_float_，可选值：内存占用比例，默认值：`0.90`）— `push` 模式节点判定为 `sick` 的内存使用率阈值
* `script_interval`（类型：_integer_，单位：秒，默认值：`300`）— `script` 模式节点的脚本执行间隔
* `script_parallelism`（类型：_integer_，可选值：正整数，默认值：`2`）— 并发脚本执行线程数上限
* `local_delay_dead`（类型：_integer_，单位：秒，默认值：`40`）— `local` 模式节点超时未上报后判定为 `dead` 的宽限时间

**[plugins]**

**[plugins.rabbitmq]**

* `api_url`（类型：_string_，可选值：URL，无默认值）— RabbitMQ 管理 API 地址（例如 `http://127.0.0.1:15672`）
* `auth_username`（类型：_string_，可选值：用户名，无默认值）— RabbitMQ API 认证用户名
* `auth_password`（类型：_string_，可选值：密码，无默认值）— RabbitMQ API 认证密码
* `virtualhost`（类型：_string_，可选值：Virtual Host 名称，无默认值）— 被监控队列所在的 RabbitMQ Virtual Host
* `queue_ready_healthy_below`（类型：_integer_，可选值：整数，无默认值）— 判定节点为 `healthy` 时队列 `ready` 消息数的上限
* `queue_nack_healthy_below`（类型：_integer_，可选值：整数，无默认值）— 判定节点为 `healthy` 时队列 `nack` 消息数的上限
* `queue_ready_dead_above`（类型：_integer_，可选值：整数，无默认值）— 超过该 `ready` 消息数阈值则判定节点为 `dead`（队列阻塞）
* `queue_nack_dead_above`（类型：_integer_，可选值：整数，无默认值）— 超过该 `nack` 消息数阈值则判定节点为 `dead`（队列阻塞）
* `queue_loaded_retry_delay`（类型：_integer_，单位：毫秒，无默认值）— 队列高负载时延迟重试检查的间隔，用于避免短暂积压导致的误报

**[notify]**

* `startup_notification`（类型：_boolean_，可选值：`true`、`false`，默认值：`true`）— 启动时是否发送初始健康状态通知
* `reminder_interval`（类型：_integer_，单位：秒，无默认值）— 故障持续期间重复发送提醒告警的时间间隔（可选）
* `reminder_backoff_function`（类型：_string_，可选值：`none`、`linear`、`square`、`cubic`，默认值：`none`）— 重复告警退避函数；启用后间隔按 `reminder_interval × pow(N, x)` 增长（`N` 为已提醒次数，`x` 为增长阶数）
* `reminder_backoff_limit`（类型：_integer_，可选值：整数，默认值：`3`）— 退避计数器的上限值
* `reminder_escalate`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否启用告警升级（第 1 次提醒仅高优先级通知第 1 个目标，第 2 次扩展至前 2 个目标，以此类推；仅支持多目标高优先级提醒的通知渠道）

**[notify.email]**

* `to`（类型：_string_，可选值：邮箱地址，无默认值）— 收件人邮箱地址
* `from`（类型：_string_，可选值：邮箱地址，无默认值）— 发件人邮箱地址
* `smtp_host`（类型：_string_，可选值：主机名 / IPv4 / IPv6，默认值：`localhost`）— SMTP 服务器地址
* `smtp_port`（类型：_integer_，可选值：TCP 端口，默认值：`587`）— SMTP 服务器端口
* `smtp_username`（类型：_string_，可选值：字符串，无默认值）— SMTP 认证用户名（可选）
* `smtp_password`（类型：_string_，可选值：字符串，无默认值）— SMTP 认证密码（可选）
* `smtp_encrypt`（类型：_boolean_，可选值：`true`、`false`，默认值：`true`）— 是否强制使用 `STARTTLS` 加密 SMTP 连接
* `reminders_only`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否仅在持续故障提醒时发送邮件

**[notify.twilio]**

* `to`（类型：_array[string]_，可选值：手机号列表，无默认值）— 接收短信通知的手机号码列表
* `service_sid`（类型：_string_，无默认值）— Twilio 服务标识（`Service Sid`）
* `account_sid`（类型：_string_，无默认值）— Twilio 账号标识（`Account Sid`）
* `auth_token`（类型：_string_，无默认值）— Twilio 认证令牌（`Auth Token`）
* `reminders_only`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否仅在持续故障提醒时发送短信

**[notify.slack]**

* `hook_url`（类型：_string_，可选值：URL，无默认值）— Slack Incoming Webhook 地址（例如 `https://hooks.slack.com/[..]`）
* `mention_channel`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 发送消息时是否 `@channel` 提醒全体成员
* `reminders_only`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否仅在持续故障提醒时发送 Slack 消息

**[notify.zulip]**

* `bot_email`（类型：_string_，无默认值）— Zulip 机器人邮箱地址
* `bot_api_key`（类型：_string_，无默认值）— Zulip 机器人 API Key
* `channel`（类型：_string_，无默认值）— 接收通知的频道（Stream）名称
* `api_url`（类型：_string_，可选值：URL，无默认值）— Zulip API 端点地址（例如 `https://domain.zulipchat.com/api/v1/`）
* `reminders_only`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否仅在持续故障提醒时发送消息

**[notify.telegram]**

* `bot_token`（类型：_string_，无默认值）— [Telegram 机器人 Token](https://core.telegram.org/bots/api#authorizing-your-bot)
* `chat_id`（类型：_string_，无默认值）— 接收消息的会话 ID，可为群组标识（如 `"@foo"`）或用户 ID（如 `"123456789"`）
* `message_thread_id`（类型：_integer_，无默认值）— 话题群组中的子话题线程 ID（可选）

**[notify.pushover]**

* `app_token`（类型：_string_，无默认值）— Pushover 应用 Token
* `user_keys`（类型：_array[string]_，无默认值）— 接收通知的 Pushover 用户 Key 列表
* `reminders_only`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否仅在持续故障提醒时发送通知

**[notify.gotify]**

* `app_url`（类型：_string_，可选值：URL，无默认值）— Gotify 服务地址，末尾不带斜杠（例如 `https://push.gotify.net`）
* `app_token`（类型：_string_，无默认值）— Gotify 应用 Token
* `reminders_only`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否仅在持续故障提醒时发送通知

**[notify.xmpp]**

**注意：使用 XMPP 通知需要在编译 Vigil 时安装 `libstrophe`（Debian 上为 `libstrophe-dev` 包），并在 Cargo 构建时启用 `notifier-xmpp` 特性。**

* `to`（类型：_string_，可选值：Jabber ID，无默认值）— 接收方 Jabber ID（JID）
* `from`（类型：_string_，可选值：Jabber ID，无默认值）— 发送方 Jabber ID（JID）
* `xmpp_password`（类型：_string_，无默认值）— XMPP 账号认证密码
* `reminders_only`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否仅在持续故障提醒时发送消息

**[notify.matrix]**

* `homeserver_url`（类型：_string_，可选值：URL，无默认值）— Matrix 服务器地址（例如 `https://matrix.org`）
* `access_token`（类型：_string_，无默认值）— Matrix 会话访问令牌（如 Element Web 的 Access Token）
* `room_id`（类型：_string_，无默认值）— 接收消息的 Matrix 房间 ID（例如 `!abc123:matrix.org`）
* `reminders_only`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否仅在持续故障提醒时发送消息

**[notify.webex]**

* `endpoint_url`（类型：_string_，可选值：URL，无默认值）— Webex API 端点地址（例如 `https://webexapis.com/v1/messages`）
* `token`（类型：_string_，无默认值）— Webex 访问令牌
* `room_id`（类型：_string_，无默认值）— 接收消息的 Webex 房间 ID（例如 `Y2lzY29zcGFyazovL3VzL1JPT00vMmJmOD`）
* `reminders_only`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否仅在持续故障提醒时发送消息

**[notify.webhook]**

* `hook_url`（类型：_string_，可选值：URL，无默认值）— Webhook 接收地址（例如 `https://domain.com/webhooks/[..]`）

**[probe]**

**[[probe.service]]**

* `id`（类型：_string_，可选值：唯一小写字符串，无默认值）— 被监控服务的唯一标识（不直接显示在状态页上）
* `label`（类型：_string_，可选值：任意字符串，无默认值）— 被监控服务的显示名称

**[[probe.service.node]]**

* `id`（类型：_string_，可选值：唯一小写字符串，无默认值）— 节点的唯一标识（不直接显示在状态页上）
* `label`（类型：_string_，可选值：任意字符串，无默认值）— 节点的显示名称
* `mode`（类型：_string_，可选值：`poll`、`push`、`script`、`local`，无默认值）— 节点探测模式：`poll` 为直接轮询 HTTP/TCP/SSH/ICMP；`push` 用于 Vigil Reporter 主动上报；`script` 用于执行自定义 Shell 脚本；`local` 用于 Vigil Local 从属节点上报
* `replicas`（类型：_array[string]_，可选值：TCP/SSH/ICMP/HTTP URL 列表，默认为空）— 需要探测的副本地址列表（仅 `mode = "poll"` 时生效）
* `scripts`（类型：_array[string]_，可选值：Shell 脚本源码列表，默认为空）— 由 Vigil 子进程执行的自定义探测脚本（仅 `mode = "script"` 时生效）
* `http_headers`（类型：_map[string, string]_，默认为空）— HTTP 探测请求附带的自定义请求头（例如 `http_headers = { "Authorization" = "Bearer xxxx" }`）
* `http_method`（类型：_string_，可选值：`GET`、`HEAD`、`POST`、`PUT`、`PATCH`，无默认值）— HTTP 轮询使用的请求方法（省略时根据是否配置 `http_body_healthy_match` 自动选择 `GET` 或 `HEAD`）
* `http_body`（类型：_string_，无默认值）— HTTP 请求体内容（仅在 `http_method` 为 `POST`、`PUT` 或 `PATCH` 时生效）
* `http_body_healthy_match`（类型：_string_，可选值：正则表达式，无默认值）— 用于校验 HTTP 响应体的正则表达式；若响应体不匹配，即使状态码正常也会判定为 `dead`（设置此项后默认改用 `GET` 请求）
* `reveal_replica_name`（类型：_boolean_，可选值：`true`、`false`，默认值：`false`）— 是否在公开状态页的提示框中展示副本名称/地址（若副本 URL 包含敏感信息请保持关闭）
* `min_replicas_available`（类型：_integer_，可选值：整数，无默认值）— 当部分副本宕机时，维持节点处于 `partial`（部分降级）而非 `dead` 所需的最小可用副本数；未配置时任意副本宕机即导致整体标记为 `dead`
* `link_url`（类型：_string_，可选值：URL，无默认值）— 显示在节点状态旁的外部详情链接地址
* `link_label`（类型：_string_，无默认值）— 节点旁外部链接的显示文字
* `rabbitmq_queue`（类型：_string_，无默认值）— 与节点关联的 RabbitMQ 队列名，用于通过 RabbitMQ API 监控队列积压
* `rabbitmq_queue_nack_healthy_below`（类型：_integer_，无默认值）— 覆盖全局 `plugins.rabbitmq.queue_nack_healthy_below` 的节点级阈值
* `rabbitmq_queue_nack_dead_above`（类型：_integer_，无默认值）— 覆盖全局 `plugins.rabbitmq.queue_nack_dead_above` 的节点级阈值

### 启动 Vigil

通过以下方式启动 Vigil：

```bash
./vigil -c /path/to/config.cfg
```

如需通过环境变量临时指定时区（当 `config.cfg` 中 `timezone_offset = "auto"` 时生效）：

```bash
TZ=Asia/Shanghai ./vigil -c /path/to/config.cfg
```

## 部署建议

**使用 Vigil 时建议遵循以下最佳实践：**

* **将 Vigil 部署在独立且安全的服务器上。** 该服务器应与被监控的生产基础设施位于不同的物理机与网络环境。
* **将 Vigil 服务器的公网 IP（IPv4 与 IPv6）加入白名单。** 如果您的 HTTP 服务前方部署了人机验证或防爬虫防护（如 Cloudflare、Distil Networks 等），未加白名单可能导致 Vigil 探测触发验证而被误判为宕机。

## 状态页面样式示例

Vigil 包含 3 种主要状态：`healthy`（正常）、`sick`（高负载/响应慢）与 `dead`（故障中断）：

### 正常状态（Healthy）

![Status Healthy](https://valeriansaliou.github.io/vigil/images/status-healthy.png)

### 高负载状态（Sick）

![Status Sick](https://valeriansaliou.github.io/vigil/images/status-sick.png)

### 故障状态（Dead）

![Status Dead](https://valeriansaliou.github.io/vigil/images/status-dead.png)

### 特殊状态（Partial）

此外还有第 4 种状态：`partial`（部分降级）。当某个节点有部分副本处于 `dead`，但剩余可用副本数仍满足 `probe.service.node.min_replicas_available` 阈值时，节点将显示为部分降级而非完全中断。

## 公告展示效果

您可以发布公告向用户告知计划维护安排或故障处理进展：

![Announcement](https://valeriansaliou.github.io/vigil/images/announcement.png)

## 告警通知效果

当基础设施中的后端或应用出现故障时，Vigil 会通过 Slack、Twilio 短信、邮件、XMPP 等渠道及时通知您：

![Vigil alert in Slack](https://valeriansaliou.github.io/vigil/images/alert-slack.png)

您也可以在 iPhone 与 Apple Watch 上实时接收故障与恢复推送：

<p align="center">
  <img src="https://valeriansaliou.github.io/vigil/images/alert-slack-iphone.png" width="210" alt="iPhone 上的 Vigil 故障告警（Slack）" />
  <img src="https://valeriansaliou.github.io/vigil/images/alert-slack-watch.jpg" width="398" alt="Apple Watch 上的 Vigil 恢复告警（Slack）" />
  <img src="https://valeriansaliou.github.io/vigil/images/alert-twilio-iphone.png" width="210" alt="iPhone 上的 Vigil 短信告警（Twilio）" />
<p>

## Webhook 载荷格式

启用 Webhook 通知后，每当状态发生变化（以及配置了 `notify.reminder_interval` 后的持续故障提醒），Vigil 会向目标地址发送 JSON 格式的告警载荷：

```json
{
  "type": "changed",
  "status": "dead",
  "time": "2026-12-22 16:00:00 UTC+08:00",

  "replicas": [
    "web:core:tcp://edge-3.pool.net.crisp.chat:80"
  ],

  "page": {
    "title": "Crisp Status",
    "url": "https://status.crisp.chat/"
  }
}
```

在接入自有系统前，可先使用 [Webhook.site](https://webhook.site/) 测试 Webhook 通知。

_您可以利用 Webhook 载荷对接任意自定义通知渠道（如企业微信、钉钉、飞书或 Microsoft Teams）：只需编写一个轻量级转发脚本接收 Vigil 的 Webhook 请求，再转发至目标群机器人即可。_

## 如何编写脚本探针（Script Probes）？

Vigil 允许通过 Shell 脚本实现自定义探测，适用于 `push` 与 `poll` 模式无法满足的进阶监控场景。

脚本通过退出状态码（return code）向 Vigil 返回副本健康状态：

* **`rc=0`**：`healthy`（健康）
* **`rc=1`**：`sick`（异常/高负载）
* **`rc=2` 及以上**：`dead`（故障）

多行脚本可使用 TOML 多行字面量字符串（`'''`）包裹，例如以下脚本将始终返回 `sick`：

```toml
scripts = [
  '''
  # 执行自定义检测逻辑...
  exit 1
  '''
]
```

_注意：脚本由 Vigil 创建的系统 Shell 子进程执行，请务必以低权限普通用户运行 Vigil，切勿使用 `root` 用户运行，以免配置脚本拥有过高的系统权限。_

## 如何在代码中集成 Vigil Reporter？

Vigil Reporter 用于从您的应用程序内部主动向 Vigil 上报健康状态以及 CPU、内存负载等系统指标，从而在宿主机过载时及时在状态页上体现。

### Vigil Reporter 客户端库

* **NodeJS**：**[node-vigil-reporter](https://www.npmjs.com/package/vigil-reporter)**
* **TypeScript**：**[ts-vigil-reporter](https://github.com/NikoGrano/ts-vigil-reporter)**
* **Python**：**[py-vigil-reporter](https://pypi.org/project/py-vigil-reporter/)**
* **Golang**：**[go-vigil-reporter](https://github.com/valeriansaliou/go-vigil-reporter)**
* **Rust**：**[rs-vigil-reporter](https://crates.io/crates/vigil-reporter)**
* **Dart**：**[dart-vigil-reporter](https://github.com/jonasroussel/dart_vigil_reporter)**
* **C#**：**[cs-vigil-reporter](https://github.com/R3-IoT/cs-vigil-reporter)**

👉 没有找到您使用的编程语言客户端库？欢迎自行实现并[联系作者](https://valeriansaliou.name/)收录！

### Vigil Reporter HTTP API

如需直接通过 HTTP 接口手动上报节点指标，请查阅协议文档：

👉 阅读 [Vigil Reporter HTTP API](./PROTOCOL.md#vigil-reporter-http-api) 协议规范。

## 如何通过 Vigil Manager 管理实例？

Vigil Manager 用于对运行中的 Vigil 实例执行管理操作，例如动态发布或撤回公开公告。

### Vigil Manager HTTP API

Vigil Manager 提供专用 HTTP 管理接口：

👉 阅读 [Vigil Manager HTTP API](./PROTOCOL.md#vigil-manager-http-api) 协议规范。

## 如何使用 Vigil Local 监控跨局域网内网服务？

Vigil Local 是一个可选的从属守护进程，专为部署在防火墙之后、监控本地回环或内网服务而设计，可将主 Vigil 节点无法直连的内网服务健康状态定期上报至主状态页。

Vigil Local 支持本地 `poll` 与 `script` 探测。更多安装与配置详情请访问 [Vigil Local 仓库](https://github.com/valeriansaliou/vigil-local)。

## :children_crossing: 常见问题排查

### ICMP 探测副本始终报告为 `dead`

在 Linux 系统中，非特权用户默认无法创建原始套接字（Raw Socket），而 Vigil 的 ICMP 探测依赖该能力，导致所有 ICMP 探测静默失败并被判定为宕机。

可通过授予二进制文件 `cap_net_raw` 权限轻松解决：

```bash
setcap 'cap_net_raw+ep' /bin/vigil
```

_注意：HTTP、TCP 与 SSH 探测不需要该权限。_

## :fire: 安全漏洞报告

如果您在 Vigil 中发现安全漏洞，请勿在公开的 GitHub Issue 中披露，以免被恶意利用并危及生产环境。请发送加密邮件直接联系 [@valeriansaliou](https://github.com/valeriansaliou)：[valerian@valeriansaliou.name](mailto:valerian@valeriansaliou.name)。

**:warning: 请务必使用 [@valeriansaliou](https://github.com/valeriansaliou) 的 GPG 公钥加密邮件：[:key:valeriansaliou.gpg.pub.asc](https://valeriansaliou.name/files/keys/valeriansaliou.gpg.pub.asc)。**
