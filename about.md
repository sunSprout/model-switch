AI Gateway 桌面工具 - UI/UX 原型提示词 (v3 - 完整版)
1. 项目概述 (Project Overview)
项目名称: Local AI Gateway
目标: 创建一个为开发者设计的直观桌面GUI应用程序。它允许用户拦截本地AI应用的API请求，并根据预设规则将其动态路由到不同的第三方LLM供应商。核心是提供一个可视化的配置界面，用于管理路由规则、供应商、凭证，并监控服务状态。
设计风格: 简洁、现代、功能导向。采用经典的侧边栏导航和主内容区域布局，整体感觉应如一个专业开发者工具（参考 Postman, Docker Desktop, VS Code）。
商业模式: 应用分为免费版和专业版。
免费版: 功能齐全，但核心的模型路由规则数量被限制为3条。
专业版: 通过输入许可证密钥激活，解除所有功能限制。
2. 整体布局 (Overall Layout)
窗口类型: 单窗口桌面应用程序。
主布局结构:
左侧 (固定宽度 ~220px): 垂直的侧边导航栏，包含清晰的图标和文本标签。
右侧 (可变宽度): 主内容显示区，根据左侧导航的选择动态渲染相应的配置页面。
3. 侧边导航栏 (Side Navigation Bar)
一个垂直排列的列表，包含以下可点击的菜单项，当前选中的项有高亮背景。

Dashboard (仪表盘)
图标: 速度表 仪表盘图标 (Tachometer/Dashboard)
Model Routing (模型路由)
图标: 分支/流程图 图标 (Git Branch/Flowchart)
Providers (供应商)
图标: 云/服务器集群 图标 (Cloud/Server Cluster)
Authorization (授权)
图标: 钥匙/许可证 图标 (Key/License)
Settings (系统设置)
图标: 齿轮 图标 (Gear)
4. 页面详细设计 (Page-by-Page Breakdown)
4.1. Dashboard (仪表盘)
页面目的: 服务的总开关和状态监控中心。
UI 组件:
大标题: AI Gateway Status
服务控制与状态:
一个巨大的切换开关 (Toggle Switch)，位于页面中心，作为核心交互元素。
开关旁边有清晰的文本状态指示，随开关状态改变颜色和内容：
关闭时: 显示 SERVICE STOPPED (红色文本)。
开启时: 显示 SERVICE RUNNING (绿色文本)。
监听详情 (仅在服务运行时显示):
Listening On: http://127.0.0.1:8080 (此处的IP和端口根据【系统设置】动态生成)。
Network Access: Localhost Only (根据【系统设置】动态显示 "Localhost Only" 或 "All Network Interfaces")。
(可选) 实时统计卡片: 页面下方可以放置几个简洁的信息卡片。
Requests (24h): 1,428
Errors (24h): 12
Avg. Latency: 350ms
4.2. Authorization (授权)
页面目的: 管理软件许可证，区分免费版和专业版。

UI 根据授权状态动态显示:

场景 A: 免费版 (Unlicensed)

大标题: License & Activation
状态卡片: 一个信息框，顶部突出显示。
标题: Current Status: Free Version
描述: The free version is fully functional but limited to a maximum of 3 custom model routing rules. Upgrade to Pro for unlimited rules.
激活区域:
副标题: Upgrade to Pro
输入框: 一个标签为 Enter License Key 的文本输入框。
按钮: Activate 按钮。点击后会进行验证，成功则切换到场景B，失败则提示 "Invalid License Key"。
链接: 一行小字 Don't have a license? Purchase one here. (超链接到你的产品购买页面)。
场景 B: 专业版 (Licensed)

大标题: License Information
状态卡片: 一个带有成功标识 (如绿色勾选图标 ✅) 的信息框。
标题: Current Status: Pro Version
描述: Thank you for your support! All feature limitations have been removed.
许可证详情 (只读):
Licensed To: zzy2210
License Key: PRO-XXXX-XXXX-XXXX-ABCD (密钥应部分遮蔽)
Status: Active
4.3. Model Routing (模型路由)
页面目的: 核心功能，配置入口模型到目标模型的映射规则。
UI 组件:
大标题: Model Routing Rules
功能限制提示 (仅免费版显示):
在标题下方显示一个信息栏: You are using the Free Version. You can add up to 3 routing rules. (2/3 used) (括号内的数字动态更新)。
协议选项卡 (Tabs):
OpenAI Protocol (默认选中)
Anthropic Protocol (可先置灰，表示未来支持)
规则列表 (Table):
列 1: Virtual Model Name: 文本输入框。这是你的AI Agent请求时使用的模型名。
列 2: Target Provider: 下拉菜单，选项来自【供应商】页面配置的供应商列表。
列 3: Provider's Model: 下拉菜单，内容根据前一列选择的供应商动态加载。
列 4: Actions: "删除"按钮 (垃圾桶图标)。
操作按钮:
+ Add New Rule 按钮。
核心限制逻辑: 在免费版下，如果规则数量达到3条，此按钮变为**禁用(disabled)**状态。鼠标悬停在禁用的按钮上时，显示提示: Upgrade to Pro to add unlimited rules.
4.4. Providers (供应商)
页面目的: 统一管理所有上游供应商及其模型和凭证。
UI 结构: 使用二级选项卡 (Sub-tabs) 来组织信息。
大标题: Provider Management
子选项卡:
Tab 1: Provider List
功能: 添加、编辑和删除供应商，并指定默认透传供应商。
表格列:
Default Fallback (单选按钮列): 整张表中只能有一个供应商被选中。当一个请求的模型在【模型路由】中未配置时，将透传给这个默认供应商。
Provider Name (e.g., "DeepSeek")
API Base URL
Actions ("编辑", "删除" 按钮)。
底部有 + Add New Provider 按钮。
Tab 2: Provider Models
功能: 管理每个供应商下可用的具体模型。
UI: 先是一个 Select Provider: 下拉菜单，选择后下方出现该供应商的模型列表表格。
表格列: Native Model Name (e.g., deepseek-chat), Actions ("删除")。
底部有 + Add Model 按钮。
Tab 3: Provider Tokens
功能: 管理访问每个供应商所需的API密钥。
UI: 同样先选择供应商，再显示对应的凭证列表。
表格列: Token Alias (给凭证起个别名), API Key (内容用 **** 遮蔽的输入框), Actions ("删除")。
底部有 + Add Token 按钮。
4.5. Settings (系统设置)
页面目的: 配置网关服务的底层网络行为。
UI 组件:
大标题: System Settings
表单:
Listen IP Address: 下拉菜单，选项:
127.0.0.1 (Localhost Only) - 默认
0.0.0.0 (All Network Interfaces)
Listen Port: 数字输入框，默认值 8080。
保存按钮: Save Settings 按钮。点击后可能会提示需要重启服务才能生效。