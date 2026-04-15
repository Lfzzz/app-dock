# App-Dock - Windows 应用停靠栏

App-Dock 是一款基于 **Tauri 2.0 + Vue 3** 打造的轻量化 Windows 应用停靠栏，凭借简洁现代的界面、流畅的交互，让常用应用一键触达，打造纯净高效的桌面使用体验。

![应用主界面](sc1.png)

![编辑模式界面](sc2.png)

## ✨ 核心功能

### 🚀 便捷应用管理

- **编辑模式进入**：右键点击停靠栏中的图标，即可进入编辑模式，可以删除图标以及拖拽修改窗口位置

- **拖拽极速添加**：编辑模式下，直接拖拽桌面图标到应用，一键添加到停靠栏

- **一键启动应用**：点击图标即可快速启动对应程序

- **自由排序布局**：拖拽图标即可自定义排序，打造专属快捷栏

### 🎨 现代化视觉设计

- **自适应宽度布局**：根据应用数量自动调整停靠栏尺寸，紧凑不冗余

- **全流程流畅动画**：添加、删除、拖拽等操作搭载平滑动画，交互更舒适

- **沉浸式暗色主题**：低视觉疲劳设计，长期使用更护眼

### ⚡ 高效桌面操控

- **全局快捷键**：`Alt+L` 一键显示/隐藏桌面图标，`Alt+Q` 快速唤出/隐藏停靠栏

- **智能窗口逻辑**：编辑模式置顶、正常模式自动隐藏，失焦即收起不遮挡桌面

- **系统托盘集成**：常驻托盘，不占用任务栏空间

- **开机自启**：开机自动运行

- **多屏幕适配**：自动适配多显示器环境，窗口始终在屏幕可视范围内

## 📁 项目结构

```bash
app-dock/
├── src/                  # Vue 前端源码
│   ├── components/       # 业务组件
│   ├── composables/      # 组合式 API 逻辑
│   └── App.vue           # 主组件
├── src-tauri/            # Tauri Rust 后端
│   ├── src/
│   │   ├── desk_icons.rs # 桌面图标控制
│   │   ├── read_link.rs  # .lnk 快捷方式相关处理
│   │   ├── tray_manage.rs# 系统托盘管理
│   │   └── main.rs       # 程序入口
│   ├── Cargo.toml        # Rust 依赖配置
│   └── tauri.conf.json   # Tauri 应用配置
├── public/               # 静态资源
├── package.json          # Node 依赖
├── vite.config.js        # 构建配置
└── README.md
```

## 🛠️ 技术栈

- **前端**：Vue 3 (Composition API) + Vite 6.0

- **拖拽交互**：@dnd-kit/vue

- **后端**：Rust + Tauri 2.0

- **包管理器**：pnpm

## 🚀 安装与使用

### 环境要求

- Node.js ≥ v20

- pnpm ≥ v10

- Rust 最新稳定版

- Tauri CLI：`npm install -g @tauri-apps/cli`

### 开发环境

```bash
# 安装依赖
pnpm install
# 启动开发模式
pnpm tauri dev
```

### 生产构建

```bash
# 编译打包
pnpm tauri build
# 构建产物路径
# src-tauri/target/release/app-dock.exe (Windows)
```

⭐ 若本项目对你有帮助，欢迎 Star 支持！
