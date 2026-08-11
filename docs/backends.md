# 后端路线

| 后端 | 适用对象 | 优点 | 代价 / 风险 | 状态 |
|------|----------|------|-------------|------|
| `wine` | 2005 年后的 32/64 位 Windows 作品(主力) | 轻量、接近原生窗口体验、免费 | DirectShow 解码坑、macOS 年度升级税、32 位靠 WoW64 | 主力,待打样 |
| `utm-x86` | Win95/98/XP 时代作品、16 位安装程序 | 唯一能跑最老一批的现实路径 | 解释执行级性能(2D AVG 够用)、设置繁琐 | planned |
| `win11-arm-vm` | DRM 重、Wine 实在跑不动的作品 | 社区共识最稳(TheMoeWay 指南) | 重;Parallels 付费订阅 + Windows 授权;16GB 内存起步 | planned |
| `krkrsdl2` | Kirikiri 系、无 DRM 的合法拷贝 | 原生性能、免 Wine | 官方明确不支持未修改商业游戏;覆盖单一引擎 | planned |
| `onscripter` | NScripter 系 | 原生、成熟(ONScripter-EN) | 只覆盖 NScripter | planned |

## 已知 Wine 坑(打样矩阵必须覆盖)

1. **Windows Media 编码(WVC1/WMA)**:Wine 把 DirectShow 桥接到 macOS 的 GStreamer,而 macOS 没有这些解码器,arm64 系统插件也无法服务 32 位程序 → 必须在 bottle 内安装原生 DirectShow Filters 或 LAV Filters (x86)。证据:《常轨脱离》崩溃案例,见 `recipes/games/hamidashi-creative.yaml`。
2. **日区 locale**:大量作品在非日区 locale 下乱码或拒绝启动,bottle 级 locale 是默认配置。
3. **macOS 大版本升级**:Whisky 停更后其打包的 Wine 不再修复;CrossOver 27 起移除 32 位 bottle,老 32 位作品必须走 WoW64,兼容率未经实测。
4. **8GB 内存机型**:VM 路线基本不可用,只能依赖 Wine 路线,配方需标注内存压力。

## 选型原则

- 能用 `wine` 就不用 VM:用户体验和资源占用差距是数量级的;
- `utm-x86` 只服务"现代手段全部无解"的老作品,不试图把它做成通用路径;
- 原生后端(`krkrsdl2` / `onscripter`)是体验最优解,但永远受法律边界约束,默认让位于 `wine`。
