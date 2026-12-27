# BrowserCraft

<a href="https://www.buymeacoffee.com/Un1que0ff"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-violet.png" alt="Buy me a coffee" height="50"></a>

[English](README.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · **中文**

*原名 **Suppa Browser**：在 0.15 版中更名为 BrowserCraft。更新时一切都会保留——设置、标签页、密码、已保存的标签页和扩展会自动迁移。*

**一款小巧、快速、注重隐私的 Windows（现在也支持 Linux）网页浏览器——单个 3 MB 的 `.exe`，内置广告拦截、Chrome 扩展、标签页分组，界面可完全自定义。**

使用 Rust 基于 Microsoft **WebView2**（Windows 10/11 自带的 Chromium 引擎）编写——网页显示效果与 Chrome/Edge 完全一致，而 BrowserCraft 本身非常小巧。

![BrowserCraft - 深色主题](docs/screenshots/main-dark.png)

---

## 亮点

- **小巧**——一个约 **3 MB** 的 `BrowserCraft.exe`。没有 DLL，没有后台服务。可以用小巧的可选安装程序，也可以直接运行 exe。
- **快速**——窗口和工具栏约 **0.2 秒**就绪；广告拦截 **25 毫秒**就绪。
- **节省 CPU 和内存**——后台标签页会自动休眠和卸载；空闲时约占**一个 CPU 核心的 0.1%**。
- **注重隐私**——无需账户，没有遥测和分析。BrowserCraft 本身从不向任何地方发送关于你的任何信息（详见下文）。
- **内置广告和跟踪器拦截**——Brave 的广告拦截引擎，包含 EasyList、EasyPrivacy、uBlock 过滤器和快速修复、Cookie 横幅列表，以及你自己的规则。
- **没有 YouTube 的广告拦截器墙**——播放器按 YouTube 在频道页面上播放视频的方式请求视频，频道页面没有广告，所以 YouTube 不会发送广告，也就无从察觉：不会出现“广告拦截器违反了 YouTube 服务条款”，而广告拦截器保持开启。如果墙仍然出现（它可能随页面一起到来），BrowserCraft 会重新加载视频，并清除墙的残留部分。
- **跳过 YouTube 广告**——漏网的广告会被静音、快进到结尾，并替你点击**跳过**按钮（使用 YouTube 认可的真实点击）；信息流和视频旁边的广告位会被隐藏。
- **自动处理 Cookie 弹窗**——默认**只接受必要的 Cookie**（“全部拒绝”），也可选择“全部接受”（设置 → 隐私；可关闭）。
- **地址、银行卡和 PayPal**——保存多个地址、银行卡和 PayPal 账户（在设置中输入，或从提交的表单保存），一键填写；填写银行卡前需通过 Windows Hello，安全码从不保存。
- **强密码**——注册表单会获得一个类似 `A%$3G&8^ga12Kq` 的生成密码，BrowserCraft 会填写并为该网站保存。
- **通过 Dropbox 或 Google Drive 同步和共享**（可选）——密码、地址、银行卡和已保存标签页（书签）保存在一个用你的密码短语加密的文件中，通过 Dropbox 或 Google Drive 应用同步；每台电脑、装有 AndroidCraft 的手机，以及拥有同一文件和密码短语的每个人都能获得它们。
- **播放器和每个标签页的音量**——下载按钮旁的播放器按钮显示正在播放的内容（来自 Spotify / Tidal 的专辑封面、来自 YouTube 的小视频预览），可播放 / 暂停、下一首，并为每个标签页提供独立于 Windows 音量的音量滑块。标签页上会显示扬声器图标，点击即可静音。
- **保存视频 / MP3**——右键单击视频（或 YouTube 页面）即可保存，或只把声音保存为 MP3。
- **保持标签页唤醒**——你选择的标签页在后台永不休眠。
- **Chrome 扩展**——在 Chrome 网上应用店通过 **Add to BrowserCraft** 安装，扩展按钮和弹窗显示在地址栏旁。
- **标签页分组**——把一个标签页拖到另一个上并按住：它们会组成一个可折叠的彩色分组。
- **已保存标签栏**，支持文件夹和拖放，☆ 一键保存网站。
- **你的布局**——标签页、地址栏和已保存标签页可分别放在任意位置：顶部、底部或左/右侧一栏（例如地址栏在顶部，标签页和已保存标签页在左侧）。
- **你的语言**——英语、俄语、德语、西班牙语或中文（默认使用 Windows 语言；设置 → 外观 → 语言）。
- **你的外观**——OLED（纯黑）/ 更深 / 深色 / 浅色 / 更浅主题，覆盖整个界面的色调，任意强调色（或 Windows 强调色），任意界面颜色，圆角或超椭圆角，选择标签页哪些角为圆角，五种图标样式，界面缩放，填充 / 轮廓 / 下划线标签页及其宽度，光晕和阴影，动画开或关。
- **无痕标签页**、标签页排序、把标签页拖出成为新窗口、崩溃恢复、备份与恢复、导入书签。
- **密码管理器**——查看、搜索、复制和删除已保存的密码（会先要求 Windows Hello 或 Windows 密码）；从 Firefox、Chrome、Edge 或 Brave 导入，并导出为 `.csv` 文件。
- **历史记录、下载和快捷方式**——可搜索的历史记录页面；地址栏旁的下载按钮会在下载时以强调色填充；起始页以你的主题显示最常访问的网站及其图标。
- **与主题相配的网站图标**——在标签页、已保存标签页、历史记录和起始页中；白色图标在浅色主题中变深，黑色图标在深色主题中变浅。
- **自动更新**——每天检查一次 GitHub；通过安装程序安装后，一键即可更新并显示新功能。
- **翻译**——右键单击所选文本 → *翻译*，或 ≡ → **翻译页面**：文字直接在页面中替换，不会重新加载，网站保持原样（GitHub 和 YouTube 也一样）；再按一次即可恢复原文。
- **更安全、更顺手**——打开没有 HTTPS 的网站前会提醒（BrowserCraft 会先尝试安全地址），网站通知和下载完成通知，以及可自选的界面字体和文字大小。
- **也支持 Linux**——基于 GTK + WebKitGTK 的同一款浏览器，带历史记录、下载、播放器、保存视频、翻译和自动更新（[Linux](#linux)）。
- **PDF 和 Flash**——PDF 直接在标签页中打开（Windows：引擎自带的查看器；Linux：[PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0)），旧的 Flash 游戏和动画借助 [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0) 重新可以播放。
- **网站权限**——摄像头、麦克风、位置、通知和弹出窗口按网站询问并记住（允许 / 阻止）；设置 → 隐私 → 网站权限 可查看和更改。视频通话（Meet、Discord、Zoom）现在在 Linux 上也能用。页面自行打开的弹出窗口会被阻止，直到你允许该网站。
- **阅读模式和标签页搜索**——`F9` 把文章变成符合你主题和字体的干净文本（也可配合翻译页面）；`Ctrl+Shift+A` 在你输入时找到任何打开的标签页、最近关闭的标签页或历史记录中的页面。
- **可随意修改**——整个界面都是 exe 旁文件夹里的普通 HTML/CSS/JS；修改后按 **Update** 即可。

---

## 截图

| | |
|---|---|
| ![深色主题](docs/screenshots/main-dark.png) | ![浅色主题](docs/screenshots/main-light.png) |
| **深色主题**（蓝色强调色）——“Reading”标签页分组、已保存标签页栏、地址栏旁的下载按钮 | **浅色主题**（靛蓝强调色）——网站图标会适应主题 |
| ![菜单](docs/screenshots/menu.png) | ![播放器](docs/screenshots/player.png) |
| **≡ 菜单**（橙色强调色）——每个选项都有图标，翻译页面、检查更新、帮助和反馈 | **播放器**（蓝色强调色）——实时视频预览、进度条、保存视频 / MP3，以及仅属于此标签页的音量 |
| ![下载](docs/screenshots/downloads.png) | ![设置](docs/screenshots/settings.png) |
| **下载**（绿色强调色）——带有停止按钮的下载弹窗，以及下载页面 | **设置**（黄色强调色）——每个页面都有图标；外观中的字体和文字大小 |
| ![不安全网站提醒](docs/screenshots/https-warning.png) | ![侧边栏](docs/screenshots/side-tabs.png) |
| **没有 HTTPS 的网站**（红色强调色）——BrowserCraft 先尝试安全地址，打开不安全的网站前会询问 | **左侧工具栏**（青柠强调色）——竖排标签页、地址栏和已保存标签页在同一列 |
| ![已保存标签页文件夹](docs/screenshots/saved-folder.png) | ![密码管理器](docs/screenshots/passwords.png) |
| **已保存标签页**（粉色强调色）——文件夹以菜单形式打开；拖动排序 | **密码管理器**（红色强调色，演示条目）——搜索、显示、复制、删除；导入和导出 `.csv` |
| ![历史记录](docs/screenshots/history.png) | ![起始页和下载](docs/screenshots/downloads-start.png) |
| **历史记录**（`Ctrl+H`，紫色强调色）——按天分组，带网站图标和搜索 | **起始页**（青色强调色）——你最常访问的网站及其图标，以及正在填充下载按钮的下载 |
| ![左侧标签页，红色色调](docs/screenshots/layout-tint.png) | ![自定义颜色](docs/screenshots/settings-colors.png) |
| **你的布局和外观**（玫瑰色强调色）——标签页在左侧、地址栏在顶部，深色主题加 20% 红色色调 | **自定义颜色**（青蓝强调色）——修改界面的每一种颜色，浅色和深色主题分别设置 |

*菜单、播放器、下载、设置和 HTTPS 提醒的截图来自 BrowserCraft 0.14（Linux 版界面相同），使用本地演示页面。*

---

## 速度和内存

在 Windows 10（WebView2 157）、BrowserCraft 0.4、打开一个网页、启动 60 秒后测得：

| | |
|---|---|
| 程序大小 | **3.0 MB**（`BrowserCraft.exe`，包含全部内容） |
| 窗口 + 工具栏就绪 | 启动后 **~0.19 秒** |
| 广告拦截就绪 | 启动后 **25 毫秒**（缓存的过滤引擎，在 UI 线程上 1-2 毫秒） |
| 空闲时 CPU | 所有 BrowserCraft 进程合计**每分钟 63 毫秒 CPU 时间**（≈ 一个核心的 **0.1%**） |
| `BrowserCraft.exe` 本身的内存 | **13 MB** |
| 整个浏览器（所有引擎进程，1 个页面） | **~270 MB** 私有内存，8 个进程 |

它为何轻量：

- **休眠标签页**——5 分钟没看的标签页会被冻结（0% CPU）；30 分钟后会被卸载并释放内存。点击标签页会重新加载。正在播放声音的标签页和保持唤醒的标签页永不休眠。（时间可在设置中更改。）
- **延迟恢复**——上次会话的标签页只在你点击时才加载。
- **快速启动**——启动时界面线程只做第一个页面需要的事：“干净链接”的规则和广告拦截器的过滤引擎在后台线程中加载，浏览器引擎最先启动，菜单窗口在第一个页面之后才创建。BrowserCraft 0.17.8 的启动速度比 0.17.7 快约 25%（在 Linux 上开启广告拦截器测得：工具栏在 264 毫秒而不是 349 毫秒后就绪，第一个页面在 279 毫秒而不是 394 毫秒后加载完成）。
- **快速的广告拦截器**——检查一个请求约需 2.5 微秒（Brave 的 adblock-rust 引擎，以完全优化编译，比 0.17.8 之前快约 30%）；在 Linux 上，网络规则由 WebKit 自己执行。
- **共享进程**——同一网站的标签页共用一个渲染进程；工具栏和菜单共用另一个。
- **后台不运行任何东西**——通过系统的变更通知（Windows；Linux 上为 inotify）而不是轮询来发现文件变化；最小化的窗口不进行任何绘制。
- **快速绘制**——页面由 4 个光栅线程在显卡上绘制；大文件下载使用多个连接。

大部分内存属于 Chromium 引擎本身（页面渲染、GPU 进程、网络）。BrowserCraft 额外只占约 13 MB。

---

## 隐私

**BrowserCraft 不收集任何数据。** BrowserCraft 的代码中没有账户、遥测、分析、崩溃报告，也不会“回传”任何信息。所有内容都保存在你电脑上的 `%LOCALAPPDATA%\BrowserCraft` 中。

BrowserCraft 自身发起的连接只有这些：

| 何时 | 连接到 | 用途 |
|---|---|---|
| 首次启动，之后每 4 天一次 | easylist.to、ublockorigin.github.io、secure.fanboy.co.nz、raw.githubusercontent.com（以及你启用的列表：filters.adtidy.org、pgl.yoyo.org、malware-filter.gitlab.io、easylist-downloads.adblockplus.org） | 下载广告过滤列表 |
| 首次启动，之后每 4 天一次；仅当 uBlock Origin 有新版本时才下载文件 | api.github.com（或 data.jsdelivr.com）、raw.githubusercontent.com | 读取 uBlock Origin 的最新版本号，并下载 uBlock 列表使用的脚本和重定向文件（例如用于对付 YouTube 的广告拦截器墙） |
| 仅在你点击 **Add to BrowserCraft** 时 | clients2.google.com | 从 Chrome 网上应用店下载该扩展 |
| 每天一次（可在 设置 → 更新和文件 中关闭），以及你点击**检查更新**时 | api.github.com、github.com | 读取最新的 BrowserCraft 版本号及其发行说明；在你点击**立即更新**时下载更新 |
| 你在地址栏中输入的内容 | 你选择的搜索引擎（Google、DuckDuckGo、Bing、Brave） | 你的搜索 |
| 仅在开启 **输入时显示搜索建议**（设置 → 启动和搜索，默认开启）且你在地址栏中输入时 | 你的搜索引擎的建议服务（suggestqueries.google.com、duckduckgo.com、api.bing.com、search.brave.com） | 你已输入的内容，用于建议搜索（标签页和历史记录只在你的电脑上建议） |
| 首次启动，之后每 4 天一次，开启 **干净链接** 时 | raw.githubusercontent.com | 下载 ClearURLs 规则（网址中哪些部分用于跟踪） |
| 仅在你使用 **翻译** 或 **翻译页面** 时 | translate.googleapis.com、translate.google.com | 所选文本或页面文本会发送给 Google 翻译进行翻译 |
| 仅在含有 Flash 内容的页面上，且开启了 **播放 Flash 内容** | cdn.jsdelivr.net | 加载 Ruffle（Flash 模拟器，固定版本，用哈希校验） |
| 仅在第一次使用**保存视频 / MP3** 时（会先询问你），之后保存内容时最多每周一次检查 yt-dlp 更新 | github.com | 将 yt-dlp 和 FFmpeg 下载到 BrowserCraft 的数据文件夹（`tools\`） |

**Dropbox / Google Drive 同步**（默认关闭）本身不发起任何连接：BrowserCraft 把一个文件写入你的 Dropbox 或 Google Drive 文件夹，由 Dropbox 或 Google Drive 应用同步。文件用你的密码短语加密（PBKDF2-SHA256 + AES-256-GCM），Dropbox 和 Google 都无法读取。

额外的隐私保护：拦截广告和跟踪器，关闭 `<a ping>` 跟踪请求，禁用 Edge 的购物/翻译/SmartScreen 附加功能，无痕标签页关闭后不保留任何内容。

*网页由 Microsoft 的 WebView2 运行时（Windows 的一部分）显示。与任何 Windows 组件一样，它遵循 Windows 自己的诊断数据设置（设置 → 隐私 → 诊断和反馈）——这是 Windows 与 Microsoft 之间的事，与 BrowserCraft 无关。*

---

## 功能

### 标签页
- **新建 / 关闭 / 重新打开**：`Ctrl+T`（或 `Ctrl+N`）、`Ctrl+W` 或鼠标中键，`Ctrl+Shift+T` 在原位置重新打开最后关闭的标签页。
- **排序**：向左/右拖动标签页——其他标签页会让开。平滑的打开/关闭动画；只有在一行放满时标签页才会变窄。
- **标签页分组**：拖动一个标签页并**停在另一个标签页的中间**→ 它们组成一个分组（或加入那个标签页的分组）。每个分组有一个彩色标签：点击折叠/展开，右键可重命名、更改颜色、取消分组或关闭分组。分组中的标签页带有分组颜色。右键单击标签页 → *添加到新组 / 从组中移除 / 取消分组*。分组随会话一起保存。
- **新窗口**：把标签页拖出窗口后松开——它会在新窗口中打开（登录状态和扩展相同）。
- **所有窗口都会恢复**：每个窗口（拖出成独立窗口的标签页，包括其他显示器上的）都会记住自己的标签页、位置和大小。关闭主窗口会关闭 BrowserCraft 及其所有窗口，下次启动（或更新后）每个窗口都会在原来的位置重新打开。单独关闭的额外窗口则会被忘记。
- **无痕**：`Ctrl+Shift+N`——独立的私密配置文件；不保存任何内容。
- **标签页搜索**：`Ctrl+Shift+A`（≡ → 搜索标签页和历史记录）——输入几个字母即可找到打开的标签页、最近关闭的标签页和历史记录中的页面；方向键和 Enter（或单击）切换到该标签页或打开页面。不输入时已选中上一个标签页，因此 `Ctrl+Shift+A`、`Enter` 可来回切换。
- **地址栏建议**：输入时 `git` 会自动补全为 `github.com`（来自你最常访问的网站；继续输入即可替换），地址栏下方会以 BrowserCraft 的主题显示一个列表，包含打开的标签页（*切换到标签页*）、历史记录中的页面以及搜索引擎的搜索建议。↑/↓ 选择，Enter 打开，Esc 关闭。起始页的搜索框也会这样建议（在那里输入网址会直接打开网站）。搜索建议可以关闭：设置 → 启动和搜索。
- **崩溃恢复**：每次更改 2 秒后保存打开的标签页和分组，崩溃后总能恢复。如果 WebView2 引擎本身停止（电脑闲置数小时后出现过：整个窗口变黑），BrowserCraft 会自动用相同的标签页重新启动。
- **卡住的页面会自行恢复**：页面进程停止响应时（一直在加载，刷新也没用），会自动换成新的进程；若页面 3 秒内没有响应，刷新、后退和前进也会这样做——无需关闭再重新打开标签页。在后台休眠的标签页在你切换过去时总会被唤醒。
- **防止 OLED 烧屏的像素位移**（设置 → 外观 → 屏幕保护，适用于所有主题）：从不移动的文字和图标会慢慢损耗 OLED 屏幕上它们下方的像素。开启像素位移后，它们会在一个小方框内每次移动一个像素（每 30 秒到 1 小时一次，默认 1 分钟；1–4 px，默认 2），幅度小到察觉不到，就像 OLED 显示器和电视一样。网页也可以一起移动。

### 已保存标签页（书签）
- 地址栏末尾的 ☆ 保存当前网站（★ = 已保存，再次点击移除），或右键单击标签页 → *保存*。
- 拖动排序。把一项拖到另一项的中间 → 生成包含两者的文件夹。拖到文件夹上 → 移入其中。把链接从打开的文件夹拖到栏上即可移出。
- 右键可选择*在新标签页 / 无痕中打开、重命名、删除、新建文件夹*。
- 开启 **Dropbox / Google Drive 同步**（设置 → 密码）后，它们在每台电脑上都相同，与密码保存在同一个加密文件中。

### 广告拦截和 Cookie 弹窗
- 网络拦截、外观隐藏和反广告脚本（Brave 的 `adblock-rust` 引擎）。
- ≡ → *广告拦截*：查看拦截了多少请求、允许某网站显示广告、更新列表，以及加载了哪个版本的 uBlock Origin 脚本（uBlock 列表在其他网站上使用它们）。
- 你自己的规则：`scripts\filters\*.txt`（uBlock / AdBlock 语法）。
- **干净链接**（设置 → 隐私，默认开启）：在页面打开前从网址中去掉跟踪部分（`utm_…`、`fbclid`、`gclid`、Google 的 `ei` / `ved` / `sca_esv`…），像 `google.com/url?q=…` 这样的跟踪跳转会直接前往目标，因此地址栏显示干净的网址。使用 [ClearURLs](https://github.com/ClearURLs/Rules) 的规则。
- 自动处理 Cookie 横幅（支持多种语言）：默认**仅必要** Cookie（“全部拒绝”/“仅必要”，若无此按钮则点横幅的 ×），或**全部接受**——设置 → 隐私。也可在那里关闭。
- YouTube：当 YouTube 的播放器发现缺了什么时，就会显示“广告拦截器违反了 YouTube 服务条款”的墙。因此在 YouTube 上，过滤列表（以及你自己的规则）不拦截、不隐藏任何东西，也不运行脚本；那里只运行 BrowserCraft 自己的脚本（`youtube.js`）。它按 YouTube 在频道页面上播放的方式请求每个视频（没有广告）；如果 YouTube 仍然以墙回应（它可能随页面一起到来），就重新加载视频：先按原样，再依次用其他方式，每个视频每种方式一次，并清除播放器上方墙的残留部分。它还会丢弃播放器的“异常”报告（正是它显示墙）、缩短 YouTube 为广告拦截用户在视频前加入的 17 秒等待、去掉仍然出现在播放器数据中的广告、跳过嵌入视频流中的广告，并隐藏信息流中的广告位。
- YouTube：仍然出现的视频广告会被静音、快进到结尾，并用真实（受信任）的鼠标点击按下**跳过**按钮，你无需自己点击。
- **更多过滤列表**：设置 → 隐私 → *过滤列表* 可按组启用更多列表：广告和跟踪器（uBlock Privacy 和 Unbreak、AdGuard Base 和 Tracking Protection、Peter Lowe 列表）、烦扰元素（Fanboy Annoyance 和 Social、AdGuard Annoyances）、安全（uBlock Badware 和 Resource abuse、Malicious URL Blocklist）以及地区列表（德语、俄语、西班牙语、中文）。YouTube：*跳过漏网的 YouTube 广告* 和 *隐藏 YouTube Shorts*。
- **Spotify**（网页播放器，默认开启）：拦截其广告请求，仍在播放的广告会被静音并跳过，隐藏广告横幅和“升级”框（设置 → 隐私 → *拦截 Spotify 广告*）。这违反 Spotify 使用条款；不影响应用程序。

### 地址、付款和密码
- **设置 → 地址和付款**：添加任意数量的地址（家、公司……）、银行卡和 PayPal 账户，或让 BrowserCraft 在你提交表单时提示保存。所有内容都为你的 Windows 账户加密（`vault.dat`）。
- 网页表单的地址、银行卡、PayPal 和密码字段中会出现一个小**钥匙按钮**。它打开 BrowserCraft 自己的菜单——网页永远看不到你保存的内容——只填写你选择的项目。银行卡在通过 Windows Hello 后填写；安全码（CVC）从不保存。如果商店同时支持 PayPal，菜单中会有**改用 PayPal 支付**；在 PayPal 登录页会填写你的 PayPal 邮箱。
- **强密码**：在注册表单中，钥匙按钮会提供一个生成的密码（大小写字母、数字、符号）。BrowserCraft 会把它填入两个密码框，为该网站保存，并在下次启动时放入浏览器自己的密码库。设置 → 密码 中也有生成器（`Ctrl+Shift+G` 复制一个）。
- **通过 Dropbox 或 Google Drive 同步和共享**（设置 → 密码，默认关闭）：一个文件 `suppa-vault.json`，位于 `Dropbox\Apps\BrowserCraft` 或 Google Drive 的 `我的云端硬盘\BrowserCraft`（BrowserCraft 会自动找到 Dropbox 或 Google 云端硬盘桌面版的文件夹），用你的密码短语加密。使用相同密码短语的每台电脑、装有 AndroidCraft 的手机（在那里选择该文件一次）以及与你共享该文件夹的人，都会获得相同的密码、地址、银行卡和已保存标签页（书签，包括文件夹和顺序）；更改按条目合并，删除也会同步，因此在一台电脑上保存或移除的网站，在其他电脑上也会被保存或移除。文件格式见 [docs/sync-file.md](docs/sync-file.md)。也可以改选任何其他同步文件夹（OneDrive、U 盘）。

### 媒体
- 当标签页在播放时，下载按钮旁会出现**播放器按钮**（≡ → 外观和工具栏 → 显示播放器按钮）：专辑封面（Spotify、Tidal、SoundCloud、YouTube Music……）或视频的小型实时预览（YouTube 和大多数视频网站），播放 / 暂停、上一首 / 下一首、静音，以及**仅针对该标签页的音量滑块**——Windows 音量保持不变。点击标题可转到该标签页。`Ctrl+Shift+M` 打开播放器。
- 正在播放的标签页显示**动态音量条**（在后台时为强调色；静音时为带叉的扬声器）。点击它们或右键单击标签页，即可在弹出菜单中直接**静音并用滑块调整**该标签页的音量；`Ctrl+M` 静音。正在播放的标签页永不休眠，在最后一次发声后的 3 分钟内也不会（歌曲之间的停顿）。
- **保存视频 / MP3**：右键单击视频或音频（或 YouTube、Vimeo、SoundCloud 等页面上的任意位置）、播放器弹窗，或 ≡ → 此页面。普通视频文件直接下载；流媒体网站和 MP3 使用免费工具 yt-dlp 和 FFmpeg，BrowserCraft 会在询问后下载一次。文件保存到你的“下载”文件夹。（请只保存你有权保存的内容。）
- **保持唤醒**：右键单击标签页 → *保持唤醒*（或 ≡ → 此页面）：它在后台永不冻结或卸载（标签页上会显示一个小太阳）。
- **直播** 显示 *LIVE* 标志而不是进度条，并且不能保存；视频预览按视频本身的帧率运行（最高 30 fps）。
- **PDF 文件** 在标签页中打开。Windows 使用引擎自带的 PDF 查看器；Linux 内置基于 [PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0) 的查看器，支持缩放、页码、选择文字、保存和打印（PDF.js 文件已包含，不需要下载）。
- **Flash 内容**（旧的 `.swf` 游戏和动画）由开源 Flash 模拟器 [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0) 播放——Adobe Flash Player 已于 2020 年停止。Ruffle 仅在含有 Flash 内容的页面上加载（设置 → 启动和搜索 → 播放 Flash 内容，默认开启）。

### 扩展
- 在 Chrome 网上应用店打开一个扩展并点击 **Add to BrowserCraft**（BrowserCraft 会自行下载并安装）。
- 扩展按钮显示在地址栏右侧：点击 = 在按钮下方打开扩展弹窗，右键 = 选项 / 隐藏 / 移除。
- ≡ → *扩展* 列出所有扩展（启用/停用、选项、在工具栏显示、移除），并可加载已解压的文件夹。

### 外观和布局（设置）
- **语言**：English、Русский、Deutsch、Español 或 中文——菜单、设置、工具栏和 BrowserCraft 的页面。*自动*（默认）使用 Windows 显示语言，若 BrowserCraft 没有该语言则使用英语。翻译位于 `scripts\lang.json`。
- **主题**：**系统**（与 Windows 一样的浅色或深色——默认）、更深（黑色）、深色、浅色、更浅（白色）；**色调**：覆盖整个界面的任意颜色，0-60%（例如深色加 20% 红色）。强调色：每个标签页不同颜色、8 种预设、任意颜色或 **Windows 强调色**（默认）；强调色上的文字：自动 / 黑色 / 白色。
- **界面缩放** 75–150%（网页保留各自的缩放），**圆角程度** 0–20 px，**圆角样式**为圆形或**超椭圆**（处处使用平滑的超椭圆角，包括菜单）。
- **标签页圆角**：选择标签页四个角中哪些为圆角（或自动）。
- **图标样式**：线条、粗体、锐利、填充或双色（工具栏、已保存标签页、窗口按钮）。
- **设置 → 自定义颜色**：界面的每种颜色，按主题分别设置。
- **布局**：每一行（标签页、地址栏、已保存标签页）都可放在**顶部、底部、左侧或右侧**，也可一次全部设置；左/右侧的行与竖排标签页共用一栏（拖动其边缘调整宽度）。同一边缘的行按所选**顺序**排列。顶部没有任何行时，窗口按钮会浮在页面右上角。
- 拖动行下方的细线可调整其高度；≡ → *锁定栏大小* 可防止误操作。
- 窗口没有 Windows 标题栏——标签页行*就是*标题栏（拖动可移动，双击可最大化）。

### 密码、备份和导入
- 保存并填写密码和表单数据（可关闭）。
- **密码管理器**：设置 → 密码 列出所有已保存的密码，支持搜索、显示、复制、打开和删除（删除在 BrowserCraft 重启时生效；引擎运行时会锁定其密码库）。**导出**将它们全部写入其他浏览器可导入的 `.csv` 文件。显示、复制和导出前会先让 Windows 确认你的身份（**Windows Hello** PIN、指纹或面部，或你的 Windows 密码）；一次验证一分钟内有效。
- **备份**：一个 `.zip`，包含设置、栏大小、已保存和打开的标签页、脚本、扩展、已保存的密码、表单数据和网站登录信息。**恢复**在下次启动时应用。（密码由 Windows 为你的账户加密，因此只能在同一 Windows 账户上恢复。）
- **导入书签**：从 Chrome、Edge、Brave、Vivaldi、Opera 或 Firefox（自动查找）或导出的书签 `.html` 文件导入。
- **导入密码**：从 Firefox、Chrome、Edge 或 Brave 的密码导出文件（`.csv`）导入：设置 → 密码 → 导入，或 ≡ → 备份和导入 → 从文件导入密码。在 Brave 中：brave://password-manager/settings → Export passwords。在 Firefox 中：about:logins → ⋯ → 导出登录信息。密码会立即为你的 Windows 账户加密，并在重启时进入 BrowserCraft 的密码库；之后 BrowserCraft 会提示删除导出文件（其中的密码是明文）。

### 翻译、安全和通知
- **翻译页面**（≡）：BrowserCraft 收集页面上的文字，自己向 Google 翻译获取译文，并替换到原来的位置——不会重新加载，布局、链接和登录状态都保持不变，在禁止外部脚本的网站上（GitHub、YouTube）也能用。之后出现的文字也会被翻译；再按一次 **翻译页面** 即可切回原文。译为界面语言。
- **翻译所选内容**：右键单击所选文本 → *翻译*，在 Google 翻译中打开。
- **没有 HTTPS 的网站**：`http://` 地址会先尝试 `https://`；如果网站没有安全版本，BrowserCraft 会在打开前询问（*继续* / *关闭*）。本地网络中的地址（路由器、NAS）不会提醒。设置 → 隐私。
- **通知**：网站可以请求显示通知（以 Windows 或桌面通知的形式），BrowserCraft 在后台时也会在下载完成时通知你。可在 设置 → 隐私 中关闭。
- **字体和文字大小**：工具栏、菜单、设置和 BrowserCraft 页面的字体与文字大小，在 设置 → 外观 → 文字 中设置（可选电脑上已安装的任意字体）。
- Google 的 **仅网页**（设置 → 启动和搜索）：Google 搜索框旁的按钮（使用你的强调色，悬停时有说明）切换为纯网页结果，没有 AI 概览，也没有广告。BrowserCraft 会记住这个选择：开启期间，每次 Google 搜索都只显示网页结果，直到你关闭它。按钮的想法来自 [momenbasel](https://github.com/momenbasel) 的 [New Google Unlocked](https://github.com/momenbasel/new-google-unlocked)；BrowserCraft 使用自己的代码。
- **阅读模式**（`F9`，≡ → 阅读模式）：以你的主题将页面文章显示为干净的文本，没有菜单、广告和侧栏，并显示阅读时间；可选衬线或无衬线字体及 A− / A+（也在 设置 → 启动和搜索 → 阅读模式）。`Esc` 或 `F9` 返回页面。翻译页面在这里同样可用。文章由 [Mozilla](https://github.com/mozilla) 的 [Readability](https://github.com/mozilla/readability) 找出，与 Firefox 的阅读视图相同。
- **网站权限**：当网站想使用你的摄像头、麦克风、位置或通知，或自行（非点击后）打开弹出窗口时，BrowserCraft 会询问——**允许** 或 **阻止**，并为该网站记住。**设置 → 隐私 → 网站权限** 列出每个网站及每项权限的 询问 / 允许 / 阻止，可添加网站、删除网站或全部忘记。无痕标签页的回答保留到 BrowserCraft 关闭。

### 历史记录和下载
- **历史记录**（`Ctrl+H`，≡ → 历史记录）：在普通标签页中打开过的每个页面，按天分组，可搜索；可删除单个页面、最近一小时或全部。首次启动时会复制引擎已有的历史记录。无痕标签页从不记录。
- **起始页快捷方式**：BrowserCraft 起始页显示你最近 90 天最常访问的 8 个网站及其标签页图标（没有图标的网站显示彩色字母）；× 可移除。起始页使用你的主题和强调色，并显示 BrowserCraft 版本。已保存标签页和历史记录页面显示相同的网站图标，因此导入的书签在你访问网站后就会获得图标。
- **下载**：不再有 Edge 的下载框。下载开始时会弹出显示进度的窗口，地址栏旁的下载按钮会随下载进度按顺时针方向以强调色填充（可在 ≡ → 显示下载按钮 中关闭）。点击 = 打开 / 暂停 / 继续，右键 = 在文件夹中显示、取消、重新下载、移除。**下载页面**（`Ctrl+J`）列出所有下载，支持搜索、打开、在文件夹中显示、暂停 / 继续和取消。
- 下载弹窗中每个正在进行的下载都有 **暂停 / 继续和停止按钮**（Linux：停止）。

### 更新
- BrowserCraft 每天向 GitHub 查询一次最新版本（只读取版本号；可在 设置 → 更新和文件 中关闭）。≡ → **检查更新** 会立即查询。
- 通过安装程序安装时：**立即更新** 会下载新的 `BrowserCraftSetup.exe` 并静默运行；BrowserCraft 关闭、更新后带着你的标签页重新打开。便携版则会打开下载页面。
- 更新后，**新功能** 会显示该版本在 GitHub 上的发行说明（也可在 设置 → 更新和文件 中查看）。
- **Linux**：BrowserCraft 同样会检查 GitHub，并一键自动更新（程序及其 `scripts` 文件夹；你的过滤规则和用户脚本会保留）。

### 其他
- 所有地方（≡、标签页、已保存标签页、网页右键菜单）都使用主题化的菜单和对话框。右键单击网页 → **检查元素** 会在该元素上打开开发者工具。
- 将 BrowserCraft 设为**默认浏览器**（在设置中或首次启动时的提示中）。
- 记住窗口大小和位置；全屏（`F11`）、打印、开发者工具、任务管理器。
- 你自己的用户脚本：`scripts\userscripts\*.js`（支持 `// @match` 规则）。
- **帮助和反馈**（≡）：键盘快捷键、新功能、**想要新功能？写信给我** 和 **报告错误**（打开预先填好的 GitHub 表单）、关于。≡ 菜单末尾有 **Buy me a coffee**（可在 设置 → 外观 → 菜单 中隐藏）。
- 提示信息（标签页的完整名称、按钮名称）使用 BrowserCraft 自己的颜色和字体。

---

## 键盘快捷键

与 Chrome、Edge 和 Firefox 相同的按键。`F1`（≡ → 帮助和反馈 → 键盘快捷键）可在 BrowserCraft 中查看全部。

| 按键 | 操作 |
|---|---|
| `Ctrl+T` / `Ctrl+N` | 新标签页 |
| `Ctrl+Shift+N` | 新建无痕标签页 |
| `Ctrl+W`、`Ctrl+F4` / `Ctrl+Shift+W` | 关闭标签页 / 关闭窗口 |
| `Ctrl+Shift+T` | 重新打开关闭的标签页 |
| `Ctrl+Tab`、`Ctrl+PgDn` / `Ctrl+Shift+Tab`、`Ctrl+PgUp` | 下一个 / 上一个标签页 |
| `Ctrl+Shift+PgUp` / `Ctrl+Shift+PgDn` | 向左 / 向右移动标签页 |
| `Ctrl+1` … `Ctrl+9` | 转到第 1…8 个 / 最后一个标签页 |
| `Ctrl+M` | 静音 / 取消静音标签页 |
| `Ctrl+L`、`Alt+D`、`F6`、`Ctrl+E`、`Ctrl+K` | 地址栏（`Ctrl+Enter` 把 `name` 变成 `www.name.com`） |
| `F5`、`Ctrl+R` / `Ctrl+F5`、`Ctrl+Shift+R` | 重新加载 / 不使用缓存重新加载 |
| `Alt+Left` / `Alt+Right` / `Alt+Home` | 后退 / 前进 / 主页 |
| `Ctrl+D` / `Ctrl+Shift+B` | 将页面保存到已保存标签栏 / 显示或隐藏该栏 |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | 放大 / 缩小 / 重置缩放 |
| `Alt+S`、`Ctrl+,` | 设置 |
| `Alt+F`、`Alt+E`、`F10` | 打开 ≡ 菜单 |
| `F11` | 全屏 |
| `Ctrl+H` / `Ctrl+J` / `Shift+Esc` | 历史记录 / 下载 / 任务管理器 |
| `Ctrl+Shift+A` / `F9` | 搜索打开和关闭的标签页及历史记录 / 阅读模式 |
| `Ctrl+Shift+M` / `Ctrl+Shift+G` | 播放器 / 复制一个新的强密码 |
| `Ctrl+O` / `Ctrl+U` | 打开文件 / 页面源代码 |
| `Ctrl+Shift+Delete` | 清除浏览数据 |
| `Ctrl+P`、`Ctrl+F`、`F12`、`Ctrl+Shift+I` | 打印、查找、开发者工具 |
| `F1` | 快捷键列表 |

`Ctrl+D`、`Ctrl+E`、`Ctrl+K`、`Ctrl+M` 和 `Ctrl+U` 会先交给网页处理，与 Chrome 相同：自己使用这些按键的编辑器（`Ctrl+K` 插入链接、`Ctrl+U` 下划线）可以保留它们。

---

## 安装

**系统要求：** Windows 10 或 11（64 位），并安装 Microsoft Edge WebView2 Runtime（已更新的 Windows 10/11 中已包含）。

**安装程序（推荐）：** 从 [Releases](../../releases) 页面下载 **`BrowserCraftSetup.exe`** 并运行。
- 只为你的 Windows 账户安装，无需管理员权限，安装到 `%LOCALAPPDATA%\Programs\BrowserCraft`。
- 添加开始菜单和桌面快捷方式，并在 **Windows 设置 → 应用** 中添加条目，可在那里卸载。
- 如果缺少 WebView2 Runtime，会提示从 Microsoft 下载并安装。
- BrowserCraft 会自动更新（设置 → 更新和文件），也可运行更新的 `BrowserCraftSetup.exe`：你的标签页、设置、自定义过滤规则和用户脚本都会保留。
- 安装窗口跟随你的 BrowserCraft 主题、强调色和圆角程度。
- 静默使用：`BrowserCraftSetup.exe /S` 安装，`BrowserCraftSetup.exe --uninstall /S` 卸载（保留你的数据）。

**便携版：** 从 [Releases](../../releases) 页面获取 `.zip`，解压到任意位置并运行 `BrowserCraft.exe`。

**自行构建：** 双击 **`build.bat`**。它会安装缺少的组件（Rust、Microsoft C++ Build Tools、WebView2 运行时），然后构建 `dist\BrowserCraft.exe`（旁边带有 `scripts` 文件夹）和 `dist\BrowserCraftSetup.exe`。


### 测试

每次 push 都会在 GitHub 上运行 [Tests](.github/workflows/tests.yml)：Windows 和 Linux 上的单元测试、程序在真实 Windows（界面和页面在 WebView2 中加载，卡住的页面在刷新后恢复）及 Linux 上的自检、安装程序更新 Suppa Browser 安装和卸载（`tests/windows/setup-test.ps1`），以及在 Chromium 中测试界面页面（`tests/pages/run.js`）。

### Linux

Linux 版 BrowserCraft 是同一款浏览器，基于 **GTK + WebKitGTK**（GNOME Web 的引擎）而不是 WebView2。它使用同一个 `scripts` 文件夹，因此工具栏、菜单、设置、主题、布局、已保存标签页、标签页分组、广告拦截、Cookie 弹窗处理、无痕标签页、崩溃恢复和 Update 按钮的工作方式都相同。

**系统要求：** 带有 WebKitGTK 4.1 的 64 位 Linux 桌面（大多数 GNOME 桌面已预装；否则使用 `sudo apt install libwebkit2gtk-4.1-0`、`sudo dnf install webkit2gtk4.1` 或 `sudo pacman -S webkit2gtk-4.1`）。

**下载：** 从 [Releases](../../releases) 页面获取 `BrowserCraft-<version>-linux-x64.tar.gz`，解压后运行：

```sh
sh install.sh
```

它只为你的用户安装（无需 root）：程序在 `~/.local/share/browsercraft`，`browsercraft` 命令在 `~/.local/bin`，并添加带图标的菜单项。`sh install.sh --uninstall` 可将其移除；你的设置和标签页保留在 `~/.local/share/BrowserCraft`。

**自行构建：** `sh linux/build.sh` 会安装缺少的组件（Rust、WebKitGTK 开发文件），然后构建包含 `browsercraft`、`scripts/` 和 `install.sh` 的 `dist/linux/`。

Linux 版（暂时）没有：Chrome 扩展（WebKitGTK 不支持扩展）、Dropbox / Google Drive 同步、备份和书签导入、安装程序（`install.sh` 负责安装，之后 BrowserCraft 会自动更新）、冻结后台标签页（改为在设定时间后卸载）以及界面色调。它已经有历史记录、带进度和停止按钮的下载、每个标签页独立音量的播放器、保存视频 / MP3、在标签页中查看 PDF、Flash、翻译、**密码、地址和银行卡**（登录时保存，用钥匙按钮填写；加密保存，密钥在桌面密钥环 GNOME Keyring / KWallet 中，或在只有你能读取的文件中）、HTTPS 提醒、通知、全部五种语言、字体和文字大小，以及来自 GitHub 的更新。在 Wayland 桌面上，BrowserCraft 通过 XWayland 运行，以便精确定位菜单。

---

## 无需重新编译即可自定义

`BrowserCraft.exe` 旁边 `scripts\` 中的所有内容都可以编辑：

| 文件 | 控制内容 |
|---|---|
| `ui.html`、`ui.css`、`ui.js` | 工具栏：标签页、窗口按钮、地址栏、已保存标签页、颜色 |
| `menu.html` | 所有菜单、对话框和播放器弹窗 |
| `settings.html` | 设置标签页（左侧分组） |
| `lang.json`、`i18n.js` | 界面翻译（俄语、德语、西班牙语、中文） |
| `cookies.js` | 点击哪些 Cookie 按钮 |
| `youtube.js` | YouTube 上唯一的广告拦截器：去除广告数据、跳过广告并隐藏信息流中的广告位（在 youtube.com 上广告拦截开启时运行） |
| `forms.js` | 表单中的钥匙按钮：地址、银行卡、PayPal、密码 |
| `media.js` | 播放器所需的数据和每个标签页的音量 |
| `text.js` | 界面字体和文字大小 |
| `webonly.js` | Google 上的“仅网页”按钮 |
| `flash.js` | 通过 Ruffle 播放 Flash 内容 |
| `pdf.html`、`pdfjs\` | Linux 上的 PDF 查看器（Mozilla 的 PDF.js） |
| `reader.js`、`readability\` | 阅读模式（由 Mozilla 的 Readability 找出文章） |
| `webstore.js` | Chrome 网上应用店的“Add to BrowserCraft”助手 |
| `newtab.html` | 可选的 BrowserCraft 起始页（搜索和最常访问的网站） |
| `history.html`、`downloads.html` | 历史记录和下载页面 |
| `userscripts\*.js` | 你自己的网页脚本 |
| `filters\*.txt` | 你自己的广告拦截规则 |

文件更改后，**≡** 按钮会变成 **Update ≡**——点击 Update，BrowserCraft 会带着你的更改重启（标签页会恢复）。如果你更改了项目文件夹中的 Rust 代码，Update 会先重新构建 `BrowserCraft.exe`。

---

## 代码结构

| 文件 | 作用 |
|---|---|
| `src/main.rs` | 入口点和模块列表 |
| `src/app.rs` | 共享状态、标签页、分组、命令 ID |
| `src/window.rs` | 主窗口、消息循环、命令、窗口框架、更新/重启、崩溃恢复 |
| `src/ui.rs` | HTML 工具栏、工具栏与页面布局（每行可在顶部/底部/左侧/右侧）、缩放、主题颜色和色调、窗口图标 |
| `src/pixel_shift.rs` | 像素位移（与 Linux 共用）：在小方框内每步一个像素的路径，有测试 |
| `src/winbtn.rs` | 顶部没有任何行时浮在页面上的窗口按钮 |
| `src/tabs.rs` / `src/groups.rs` | 标签页（打开、关闭、排序、拆分）/ 标签页分组 |
| `src/webview.rs` | WebView2 设置、页面事件、请求拦截、页面右键菜单 |
| `src/adblock.rs` | 过滤列表、网络拦截、外观 CSS、脚本 |
| `src/extensions.rs` / `src/extpopup.rs` | Chrome 扩展 / 扩展弹窗 |
| `src/popup.rs` | 主题化的菜单和对话框 |
| `src/saved.rs` | 已保存标签栏、文件夹、星标按钮 |
| `src/settings.rs` / `src/settings_page.rs` | settings.ini、会话 / 设置标签页 |
| `src/backup.rs` / `src/import.rs` | 备份和恢复 / 书签导入 |
| `src/passwords.rs` / `src/auth.rs` | 密码管理器：列出、显示、复制、删除、导入和导出（`.csv`），使用引擎自己的加密存储 / Windows Hello 或账户密码验证 |
| `src/history.rs` / `src/downloads.rs` / `src/pages.rs` | 历史记录和起始页快捷方式 / 下载列表和弹窗 / 历史记录和下载页面 |
| `src/updater.rs` | 从 GitHub 发行版更新、新功能 |
| `src/sqlite.rs` | Windows 自带的 SQLite，用于引擎的密码和历史记录文件 |
| `src/sleeper.rs` | 休眠和卸载后台标签页（保持唤醒的除外） |
| `src/vault.rs` / `src/sync.rs` | 地址、银行卡、PayPal、生成的密码和表单填写（`scripts/forms.js`）/ 通过 Dropbox 或 Google Drive 同步和共享（已保存标签页由 `src/bookmark_sync.rs` 处理）|
| `src/i18n.rs` | 菜单和对话框的界面语言（`scripts/i18n.js` 翻译页面；两者都使用 `scripts/lang.json`） |
| `src/media.rs` / `src/savemedia.rs` | 播放器按钮和弹窗、每个标签页的音量（`scripts/media.js`）/ 保存视频和 MP3 |
| `src/scripts.rs` | scripts 文件夹、变更检测、重新构建 |
| `src/default_browser.rs`、`src/shortcuts.rs`、`src/menu.rs`、`src/util.rs` | 默认浏览器、快捷键、≡ 菜单、辅助函数 |
| `build.rs` | 嵌入清单，并根据 `assets/icon.svg` 绘制图标：深色 Windows 主题用透明背景上的白色图标，浅色主题用黑色图标（BrowserCraft 随 Windows 切换） |
| `installer/` | `BrowserCraftSetup.exe`：在 BrowserCraft 风格的窗口中安装、更新和卸载 |
| `linux/` | Linux 版 BrowserCraft（GTK + WebKitGTK）：相同的脚本、相同的设置代码（`src/settings.rs`），自己的窗口、标签页、菜单和广告拦截代码；`linux/build.sh`、`linux/install.sh` |
| `.github/workflows/release.yml` | 在 GitHub 上构建 `BrowserCraftSetup.exe`、zip 和 tar.gz 并发布版本 |

---

## 已知限制

- Linux 版的功能比 Windows 版少（见 [Linux](#linux)）。
- 大多数 Chrome 扩展可以使用；少数需要 Chrome 专有 API 的扩展可能无法加载。
- 密码从其他浏览器导出的 `.csv` 文件导入，而不是直接读取其文件（Chrome 和 Edge 会锁定这些文件供自己使用）。

## 致谢

BrowserCraft 由 [Un1que0ff](https://github.com/Un1que0ff) 制作。它基于、使用或借鉴了以下项目——感谢它们的作者：

- [adblock-rust](https://github.com/brave/adblock-rust) – 广告拦截引擎 – [Brave](https://github.com/brave) (MPL-2.0)
- [EasyList, EasyPrivacy](https://easylist.to/) ([easylist](https://github.com/easylist/easylist)), [uBlock Origin filters](https://github.com/uBlockOrigin/uAssets) ([Raymond Hill](https://github.com/gorhill) 及贡献者), [Fanboy's lists](https://www.fanboy.co.nz/) – 过滤列表
- [uBlock Origin](https://github.com/gorhill/uBlock) – [Raymond Hill](https://github.com/gorhill) 及贡献者（GPL-3.0，从其最新版本下载，不随附）– uBlock 列表使用的脚本和重定向文件（不用于 YouTube，那里只运行 `youtube.js`）
- [ReVanced](https://github.com/ReVanced) – 在播放器读取之前把广告从 YouTube 播放器数据中去掉的想法（BrowserCraft 使用自己的代码，在 `youtube.js` 中）
- [uBlock Origin 过滤器](https://github.com/uBlockOrigin/uAssets) – [Raymond Hill](https://github.com/gorhill) 及 uBlock 过滤器维护者（GPL-3.0）– `youtube.js` 中对付 YouTube 广告拦截器墙的想法：按频道页面的方式请求视频、可替换的其他方式、丢弃异常报告、缩短等待（来自他们的 YouTube 快速修复；BrowserCraft 使用自己的代码，没有复制任何内容）
- [ClearURLs Rules](https://github.com/ClearURLs/Rules) – [Kevin Röbert](https://github.com/KevinRoebert) and contributors (LGPL-3.0, downloaded, not bundled) – ClearURLs 规则，“干净链接”功能
- Optional filter lists: [AdGuard filters](https://github.com/AdguardTeam/AdguardFilters) ([AdGuard](https://adguard.com/)), [Peter Lowe's list](https://pgl.yoyo.org/adservers/), [Malicious URL Blocklist](https://gitlab.com/malware-filter/urlhaus-filter) ([curbengh](https://gitlab.com/curbengh), data from [URLhaus](https://urlhaus.abuse.ch/)), [EasyList Germany, EasyList Spanish, EasyList China](https://easylist.to/), [RU AdList](https://easylist-downloads.adblockplus.org/advblock+cssfixes.txt) – 可启用的额外列表
- [Spotify Ad Skipper](https://github.com/devycx/spotify-ad-skipper) by [devycx](https://github.com/devycx) (after [simonwep](https://github.com/simonwep)'s original) and [Spotify Ad Shield](https://github.com/YASMANTH-VEMALA/spotify-ad-blocker) by Yasmanth Vemula (MIT) – Spotify 网页播放器中哪些部分显示广告
- [Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) (Windows 上的引擎), [webview2-com](https://github.com/wravery/webview2-rs) – [Bill Avery](https://github.com/wravery), [windows-rs](https://github.com/microsoft/windows-rs) – [Microsoft](https://github.com/microsoft)
- [WebKitGTK](https://webkitgtk.org/) (Linux 上的引擎), [gtk-rs](https://github.com/gtk-rs/gtk3-rs), [webkit2gtk-rs](https://github.com/tauri-apps/webkit2gtk-rs) – [gtk-rs](https://gtk-rs.org/), [Tauri](https://github.com/tauri-apps)
- [serde_json](https://github.com/serde-rs/json) – [David Tolnay](https://github.com/dtolnay), [base64](https://github.com/marshallpierce/rust-base64) – [Marshall Pierce](https://github.com/marshallpierce), [png](https://github.com/image-rs/image-png) – [image-rs](https://github.com/image-rs)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) – [yt-dlp](https://github.com/yt-dlp), [FFmpeg](https://ffmpeg.org/) ([FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds)) – 保存视频 / MP3（首次使用时下载）
- [aes-gcm](https://github.com/RustCrypto/AEADs) – [RustCrypto](https://github.com/RustCrypto)（MIT / Apache-2.0），[libsecret](https://gitlab.gnome.org/GNOME/libsecret) `secret-tool` – [GNOME](https://www.gnome.org/) – Linux 上的密码
- [Playwright](https://github.com/microsoft/playwright) – [Microsoft](https://github.com/microsoft)（Apache-2.0）– 页面自动测试
- [PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0) – Linux 上的 PDF 查看器
- [Readability](https://github.com/mozilla/readability) – [Mozilla](https://github.com/mozilla) (Apache-2.0) – 阅读模式
- [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0) – Ruffle 贡献者 – Flash 内容
- [New Google Unlocked](https://github.com/momenbasel/new-google-unlocked) by [momenbasel](https://github.com/momenbasel) – Google 上 *仅网页* 按钮的想法（BrowserCraft 使用自己的代码）
- [Google Translate](https://translate.google.com/) – 用于翻译

## 许可证

[MIT](LICENSE)
