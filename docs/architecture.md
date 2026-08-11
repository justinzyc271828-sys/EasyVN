# EasyVN 架构

## 分层

| 层 | 位置 | 职责 | 平台依赖 |
|----|------|------|----------|
| 桌面壳 | `apps/desktop`(Tauri 2,M1 起) | 游戏库 UI、环境准备向导、日志与崩溃导出、设置 | macOS(开发可在 Windows) |
| 核心库 | `crates/easyvn-core` | 引擎识别、配方模型、后端词汇表 | 无(纯 Rust,跨平台可单测) |
| 后端实现 | `apps/desktop` 内 | Wine bottle 管理、UTM/Parallels 控制、krkrsdl2/ONScripter 调用 | macOS |
| 配方库 | `recipes/` | 按作品 / 引擎 / 模板的 YAML 配置 | 无,CI 全量校验 |

核心设计取舍:**核心库不做任何 macOS 专有假设**。识别与配方逻辑可以在任何平台测试,只有"执行"层是 macOS 专有的。这样 Windows 开发机 + CI 就能覆盖绝大部分回归。

## 数据流

```
导入游戏目录
  → easyvn-core::detect() 识别引擎(返回候选 + 证据 + 置信度)
  → 配方解析(game > engine > template > 内置默认)
  → 后端准备(创建/修复 bottle,或引导 VM)
  → 启动游戏
  → 会话日志、崩溃报告本地归档(一键导出用于 issue)
```

## 配方解析顺序

1. `kind: game` 且 `match.exe` / `match.vndb` 命中 → 最高优先级
2. `kind: engine` 且 `match.engine` 命中探测结果(取置信度最高者)
3. `kind: template` —— 不自动匹配,用户手动选择(老系统兜底)
4. 内置默认:`wine + win64 + win10 + ja-JP locale`

## 稳定性设计(回应"长时间运行不稳定"的传闻)

传闻本身未有公开归因数据(见调研文档),EasyVN 的对策是工程化的:

- **每游戏独立 bottle**:一部作品的依赖修补不污染其他作品;
- **配方版本化**:配方库走 git 历史,升级可回滚;
- **启动前自检**:后端可用性、必需组件(quartz/devenum 等)、磁盘与内存余量;
- **崩溃证据链**:每次会话的 Wine 日志本地归档,issue 可附带;
- **状态分级**:`untested → community-reported → tested` 在 UI 明示,不假装可靠。

## 法律边界

krkrsdl2 / ONScripter / rlvm 等原生后端只用于用户合法持有、且无 DRM 的拷贝;EasyVN 不打包、不引导获取任何游戏内容,不提供任何 DRM 绕过。配方库只含配置。这条边界写在 README 三条红线里,所有贡献者必须遵守。
