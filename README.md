# EasyVN

让 macOS 成为 galgame / 视觉小说的一等公民:一个开源的**统一入口**——游戏库 + 引擎识别 + 按作品配方的一键运行环境。

> English: EasyVN is an open-source launcher and recipe library that makes Japanese visual novels run on macOS with one click — per-game Wine/VM environments, engine detection, and community-maintained recipes. No game content, no DRM circumvention, ever.

## 为什么存在(2026-08 调研结论)

- 日系商业 galgame 几乎没有 macOS 原生版:Steam 的 Visual Novel 标签下 macOS 约 4,505 部 vs Windows 约 13,302 部,且 macOS 侧多为 Ren'Py/Unity 系同人与欧美作;
- 翻译层路线在收缩:Whisky 已于 2025-04 停更,CrossOver 27(2026-06)起移除 32 位 bottle、仅支持 Apple Silicon;
- 社区共识的最稳方案是 Parallels + Windows 11 ARM 虚拟机——稳定但付费、吃内存、配置繁琐;
- 市面上**没有** galgame 专用的 Mac 产品,只有通用工具的手工拼装。这就是 EasyVN 的位置。

完整调研与来源见 [docs/research/mac-vn-landscape-2026-08.md](docs/research/mac-vn-landscape-2026-08.md)。

## 三条红线(不可协商)

1. **不分发任何游戏内容**——配方库只有配置;
2. **不提供任何 DRM 绕过**——只服务用户合法持有的拷贝;
3. **配方只是配置**——locale、依赖组件、DLL override、存档路径、已知问题。

## 架构速览

```
游戏目录 → 引擎识别(easyvn-core,带证据与置信度)
        → 配方解析(game > engine > template > 默认)
        → 后端准备(wine bottle / UTM 老系统 / Win11 ARM VM / krkrsdl2 / ONScripter)
        → 启动 → 日志与崩溃回收
```

详见 [docs/architecture.md](docs/architecture.md) 与 [docs/backends.md](docs/backends.md)。

## 路线图

- **M0** 仓库骨架、设计文档、配方 schema、引擎识别核心库、首批配方、CI ← 已完成
- **M1** Tauri 桌面壳 + Wine 后端,真机跑通一部 Kirikiri 作品 ← 进行中(壳与配方解析已完成,后端待 macOS 环境)
- **M2** 游戏库 UI、配方应用、崩溃日志导出
- **M3** 五部代表作打样矩阵(Kirikiri Z / Siglus / YU-RIS / 32 位老作 / DMM DRM 作),公开发布

## 仓库结构

```
apps/desktop        Tauri 桌面壳(M1 进行中;识别 + 配方预览已可用)
crates/easyvn-core  引擎识别 + 配方模型 + 配方解析(纯 Rust,跨平台可测)
recipes/            配方库(engines/ games/ templates/)
schema/             配方 JSON Schema(编辑器提示用,权威校验在 easyvn-core)
docs/               架构、后端路线、市场调研
```

## 开发

```bash
cargo test --workspace            # 核心库测试 + 全部配方校验

cd apps/desktop
npm install
npm run build                     # 前端类型检查 + 构建
cd src-tauri && cargo check       # Tauri 壳编译检查(首次较慢)
```

当前开发机为 Windows;macOS 编译验证由 CI 的 macos runner 承担;Wine/VM 真机打样待补。

## License

MIT,见 [LICENSE](LICENSE)。配方库同样以 MIT 发布,仅含配置信息。
