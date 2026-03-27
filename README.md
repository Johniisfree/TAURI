# 爱瑟菲室内设计事务所 - 桌面客户端

专为 [Lovart.ai](https://lovart.ai) 打造的一体化原生桌面客户端包装方案。基于 Tauri 构建，具有极小的打包体积与无缝的渲染体验。

## 特性 (Features)

1. **绝对原生体验**
   - 彻底隐藏了浏览器的地址栏、导航栏。
   - 配置了自定义的高级原生系统菜单栏 (File/Edit/View/Help)。
2. **多层渲染架构 (Splash Screen + Headless Load)**
   - 在应用启动时弹出一个轻量的原生启动加载屏 (Splash Screen)。
   - 后台默默加载庞大复杂的外部 SPA (Lovart.ai)。
   - 等待几秒钟加载准备完毕后，自动平滑隐去启动屏切入主界面，杜绝白屏现象。
3. **环境深度净化**
   - 默认禁用了 F12 与鼠标右键审查元素功能以提高安全性。
   - 赋予独立快捷键实现专属重载刷新 (`Ctrl+R` / `Cmd+R`)。
4. **全平台云端打包发布**
   - 配置好开箱即用的 GitHub Actions 工作流，直接 push 代码至 main 即可触发在 GitHub 云端打包，输出 Windows(`.exe`)、Mac(`.dmg`) 和 Linux(`.AppImage`) 安装包。

## 本地开发指南

由于环境基于 Tauri，请确保您系统中安装有 NodeJS (>= 18) 和 Rust 工具链。

```bash
# 安装前端依赖
npm install

# 本地调试启动应用
npm run tauri dev
```

## 发布与部署

本仓库已经包含了 `.github/workflows/release.yml` 自动化云编译部署流水线。只要您将本代码推送到 GitHub，并发布一个名称形如 `v1.0.0` 的 Release Tag，GitHub 云端就会自动帮您把代码转换为跨平台安装包，并为您挂载到 Release Assets 区域。

## 其他说明

应用运行期间所有身份认证信息（包含 Google Auth 等 OAuth 回调 Cookies）都会受到操作系统沙盒机制独立保护，无需强制每次重新登录。
