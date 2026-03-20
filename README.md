# Token 用量仪表盘

一款基于 Tauri 2 的桌面应用，用于追踪和可视化 **Claude Code** 与 **Codex** 的 Token 用量和费用。自动读取本地数据文件，通过 20+ 交互式图表呈现使用趋势、成本分析和工作模式洞察。

## 功能特性

- **总览面板** — 总 Token 数、总费用、Claude/Codex 用量占比、平台分项卡片、关键统计指标（日均 Token、单日峰值、活跃天数等）
- **每日 Token 趋势** — 合并日用量图、Claude/Codex 分平台日用量图，支持时间范围筛选（全部/180天/90天/30天）
- **Token 构成分析** — 输入/输出/缓存 Token 饼图、月度 Token 柱状图、I/O 比例堆叠图、会话效率散点图
- **费用分析** — 日费用趋势、模型费用条形图、月费用柱状图、累计费用折线图
- **模型分布与活动模式** — Claude/Codex 模型分布饼图、小时分布图、每周 Token 趋势
- **洞察与模式** — 热力日历（按星期/小时的活动强度）、工作节律雷达图
- **自定义定价** — 支持为每个模型设置自定义单价，持久化到本地 JSON
- **暗色/亮色主题** — Aurora 玻璃拟态设计，平滑切换
- **实时更新** — 文件监听自动检测数据变化并刷新
- **警告系统** — 数据异常时展示警告横幅

## 技术栈

| 层级 | 技术 |
|------|------|
| 桌面框架 | [Tauri 2](https://v2.tauri.app/) (Rust) |
| 前端 | React 19 + TypeScript 5.9 |
| 构建工具 | Vite 8 |
| 图表 | Chart.js 4 + react-chartjs-2 |
| 图标 | Lucide React |
| 数据库读取 | rusqlite (SQLite，用于 Codex 数据) |
| 文件监听 | notify + notify-debouncer-mini |
| 类型生成 | ts-rs (Rust → TypeScript 自动绑定) |

## 前置要求

- [Node.js](https://nodejs.org/) >= 18
- [Rust](https://www.rust-lang.org/tools/install) (stable)
- [Tauri 2 CLI](https://v2.tauri.app/start/prerequisites/) 及其系统依赖

## 快速开始

```bash
# 克隆仓库
git clone <repo-url>
cd usage-dashboard

# 安装前端依赖
npm install

# 启动开发模式（前端热更新 + Tauri 窗口）
npm run tauri dev
```

开发服务器启动在 `http://localhost:1420`，Tauri 窗口会自动打开。

## 构建生产版本

```bash
npm run tauri build
```

构建产物位于 `src-tauri/target/release/bundle/`。

## 数据来源

应用自动读取以下本地路径的数据：

| 平台 | 路径 | 文件类型 |
|------|------|----------|
| Claude Code | `~/.claude/stats-cache.json` | 聚合统计 |
| Claude Code | `~/.claude/.sessions/*.json` | 会话详情 |
| Claude Code | `~/.claude/projects/*.jsonl` | 项目级 Token 明细 |
| Codex | `~/.codex/state_*.sqlite` | SQLite 数据库 |
| Codex | `~/.codex/sessions/**/*.jsonl` | 会话 JSONL |

> 无需手动配置——只要你使用过 Claude Code 或 Codex，数据文件已自动生成。

## 项目结构

```
usage-dashboard/
├── src/                            # 前端 (React + TypeScript)
│   ├── App.tsx                     # 根组件，布局与状态管理
│   ├── components/
│   │   ├── Dashboard.tsx           # 仪表盘主体，编排 5 个图表区段
│   │   ├── HeroSection.tsx         # 顶部总览面板
│   │   ├── StickyNav.tsx           # 粘性导航栏
│   │   ├── PricingModal.tsx        # 自定义定价弹窗
│   │   ├── WarningsBanner.tsx      # 警告横幅
│   │   ├── AuroraBackground.tsx    # 极光背景动画
│   │   └── charts/                 # 17 个图表组件
│   ├── hooks/                      # 自定义 Hooks
│   │   ├── useDashboardData.ts     # 数据获取与缓存
│   │   ├── useDashboardDerivedData.ts  # 派生计算
│   │   └── useTheme.ts            # 主题切换
│   ├── lib/                        # 工具函数
│   │   ├── format.ts              # 数字/货币格式化
│   │   ├── chartDefaults.ts       # Chart.js 全局配置
│   │   ├── chartUtils.ts          # 图表辅助函数
│   │   └── colors.ts             # 调色板
│   ├── styles/                     # CSS 样式
│   └── types/                      # 类型定义 + Rust 自动绑定
│
├── src-tauri/                      # 后端 (Rust)
│   └── src/
│       ├── lib.rs                  # Tauri 应用入口，注册命令与状态
│       ├── commands.rs             # Tauri 命令：数据查询、定价 CRUD
│       ├── cache.rs                # 内存缓存 (Arc<Mutex>)
│       ├── types.rs                # 数据结构（自动生成 TS 绑定）
│       ├── pricing.rs              # 定价表 + 自定义定价持久化
│       ├── watcher.rs              # 文件监听 → 缓存失效 → 事件通知
│       ├── claude_reader.rs        # Claude 数据解析
│       ├── codex_reader.rs         # Codex SQLite/JSONL 解析
│       └── aggregator/             # 数据聚合管线
│           ├── mod.rs              # 编排入口
│           ├── claude.rs           # Claude 聚合
│           ├── codex.rs            # Codex 聚合
│           ├── stats.rs            # 最终指标计算
│           ├── helpers.rs          # 合并工具
│           ├── filtering.rs        # 去重与过滤
│           └── tests.rs            # 单元测试
│
├── package.json
├── tsconfig.json
├── vite.config.ts
└── index.html
```

## 数据处理管线

```
文件监听器 (watcher.rs)
    ↓ 检测到 ~/.claude 或 ~/.codex 变化
Claude Reader ──→ 解析 JSON/JSONL
Codex Reader  ──→ 读取 SQLite + JSONL
    ↓
Aggregator 聚合管线
  ├── Claude 聚合 (合并 stats + sessions + projects)
  ├── Codex 聚合 (线程聚合 + 费用估算)
  ├── 去重 & 过滤
  ├── 费用计算 (默认定价 + 自定义定价)
  └── 最终指标组装 → DashboardData
    ↓
内存缓存 (Arc<Mutex<DashboardData>>)
    ↓ Tauri IPC
前端 React 状态 → Chart.js 渲染
```

## 测试

```bash
# 运行后端测试（78 个测试）
cd src-tauri && cargo test

# 前端类型检查
npx tsc --noEmit

# 前端构建检查
npx vite build
```

## 自定义定价

点击导航栏的设置图标可打开定价弹窗，为 Claude 或 Codex 的每个模型设置自定义输入/输出单价。自定义定价保存在本地 JSON 文件中，重启应用后仍然生效。支持重置为默认定价。

## License

ISC
