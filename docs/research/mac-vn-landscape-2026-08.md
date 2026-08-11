# macOS 视觉小说适配现状调研(2026-08-11)

EasyVN 的立项依据。所有关键结论附来源;"未验证"部分如实标注。

## 结论摘要

1. 日系商业 galgame 在 macOS 上几乎没有原生土壤;
2. 翻译层(Wine 系)路线近两年持续恶化:Whisky 停更、CrossOver 收窄支持范围;
3. 虚拟机(Parallels + Win11 ARM)是社区共识的最稳方案,但贵、重、繁琐;
4. 市面上没有 galgame 专用的 Mac 一体化产品——空档真实存在;
5. 自研原生引擎运行时不可行:引擎碎片化 + 商业 DRM,官方移植项目也主动回避。

## 六条现有路线

### 1. 原生 macOS 版:量少且结构偏科

- Steam Visual Novel 标签(2026-08-11 实抓):macOS 约 **4,505** 部,Windows 约 **13,302** 部(约 34%)。macOS 侧绝大多数是 Ren'Py/Unity 系同人、欧美作与官方英化版。
- 日系商业 galgame(Kirikiri Z / Siglus / YU-RIS / CatSystem2 等引擎)几乎全部 Windows 独占,大头在 Steam 之外的 DMM / DLsite / 品牌自家渠道。
- 来源:[Steam 搜索 macOS](https://store.steampowered.com/search/?tags=3799&os=mac) / [Steam 搜索 Windows](https://store.steampowered.com/search/?tags=3799&os=win)

### 2. 翻译层(Wine 系):正在萎缩

- **Whisky 已于 2025-04 停更**,作者推荐用户转投 CrossOver。来源:[MacRumors](https://www.macrumors.com/2025/04/23/whisky-ends-mac-gaming-tool-crossover/)、[Ars Technica](https://arstechnica.com/gaming/2025/04/teen-coder-shuts-down-open-source-mac-app-whisky-citing-harm-to-paid-apps/)、[官方维护公告](https://docs.getwhisky.app/maintenance-notice)
- **CrossOver 27(2026-06)起仅支持 Apple Silicon + 仅 64 位 bottle**,32 位游戏必须迁往 64 位 bottle(WoW64)。来源:[AppleInsider](https://appleinsider.com/articles/26/06/11/crossover-a-windows-to-mac-gaming-tool-goes-apple-silicon-only)
- 典型崩溃案例:《常轨脱离》在 CrossOver 24 / M1 上启动播放 OP 即崩(c0000005),根因是 WVC1/WMA 解码——Wine 桥接 GStreamer 在 macOS 无解,需在 bottle 内安装原生 DirectShow Filters。来源:[lapis.cafe 排障记录](https://www.lapis.cafe/posts/technicaltutorials/crossover-hamidashi-debug/)(已转化为 `recipes/games/hamidashi-creative.yaml`)

### 3. 虚拟机:唯一"稳"的方案,但重

- TheMoeWay 指南明说:**唯一兼顾兼容性、易用性、准确性的方案是 Parallels Desktop 跑 Windows 11 ARM**;建议 16GB 内存起步(8GB 需 LTSC 精简版);文本 hook 在 VM 内跑 Agent/LunaHook,经 websocket 回传 mac 侧。来源:[TheMoeWay: Visual novels on macOS](https://learnjapanese.moe/vn-mac/)
- UTM 为免费替代。缺点:Parallels 付费订阅、Windows 授权、日区 locale 等手工配置。

### 4. iOS 曲线:PlayCover + XP3Player / ONSplayer

- [PlayCover](https://github.com/PlayCover/PlayCover) 在 Apple Silicon 上运行 iOS 应用;XP3Player(Kirikiri)/ ONSplayer(NScripter)可跑对应引擎作品。
- 局限:需要适配版资源、无外部插件、XP3Player 的 App Store 上架状态历史不稳定、带 DRM 的商业作不可行。

### 5. 引擎重实现(开源原生运行时):窄、老、回避商业游戏

- [rlvm](https://github.com/eglaysher/rlvm):RealLive/Key 系开源解释器,仅支持约十部老作品(Kanon / AIR / CLANNAD / Planetarian / Little Busters! 等),多年停更。
- [krkrsdl2](https://krkrsdl2.github.io/krkrsdl2/en/):Kirikiri Z 官方 SDL2 移植,可跑 macOS,但官方明示**"不支持运行未修改的商业游戏,请改用 Wine 或 Kirikiroid2"**——原生运行时路线的法律/工程死结的直接证据。

### 6. 串流 / 远程桌面

家里有 Windows 机时可用 Moonlight / 远程桌面作为补充,不构成产品方案。

## 对"Mac 无法长时间稳定运行 galgame"传闻的校准

- "适配差":**属实**,证据如上。
- "无法长时间稳定运行":**当前证据不支持这个具体说法**。公开可考的痛点是启动崩溃、视频解码崩溃、macOS 大版本升级后 bottle 失效、配置繁琐——集中在 Wine 路线;未找到"长时间会话后崩溃"的系统性报告或归因。此项列入 M3 打样矩阵的实测项,不拿传闻当需求。

## 未验证事项

1. CrossOver 27 的 WoW64 对 32 位老 galgame 的实际兼容率;
2. 日系商业作的 macOS 原生比例无现成统计(Steam 数据只覆盖 Steam 渠道);
3. 各引擎在 Wine 下的崩溃率长尾,只能靠打样矩阵逐步积累。
