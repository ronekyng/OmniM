---
title: "OmniM phase-8 可访问性一致性报告（ACR/VPAT 草稿）"
status: design
last_updated: 2026-12-24
applies_to: "web/"
evidence: "A11Y-01..08 证据；axe 关键路径 0 严重违规；人工读屏 2026-12-23 签收 10/10"
---
# OmniM phase-8 ACR/VPAT 草稿

> **状态：草稿（Draft）。** 本文件按 VPAT 2.5 / WCAG 2.2 AA 的结构整理已有自动化与人工证据，供产品/法务及外部评审签核；**不是已完成的法律合规声明**。正式 ACR 签字前请完成 [RELEASE_CHECKLIST](RELEASE_CHECKLIST.zh-CN.md) §7 与外部评审（ROADMAP Q2）。

## 1. 产品与评估范围

| 项 | 取值 |
|---|---|
| 产品 | OmniM Web 工作台（本地 React + Rust 服务） |
| 版本 / 构建 | phase-8 / `b0bfb5f`（tag `phase-8`） |
| 评估日期 | 2026-12-24 |
| 评估方法 | Playwright + axe-core 自动审计、键盘/读屏人工套件、对比度令牌审计、高对比/减弱动效测试 |
| 支持语言 | zh-CN、en-US |
| 目标标准 | WCAG 2.2 Level AA |

## 2. 测试环境

| 环境 | 说明 |
|---|---|
| 自动规则 | Chromium（Playwright），`e2e/axe.spec.ts` 关键路径 0 serious/critical 违规 |
| 键盘/语义 | `e2e/a11y.spec.ts`、`e2e/focus.spec.ts`、`e2e/dialogs.spec.ts` |
| 视觉/主题 | 深色/浅色双主题 AA、高对比主题 `data-theme="hc"`、`e2e/theme.spec.ts`、`e2e/highContrast.spec.ts` |
| 动效 | `e2e/reducedMotion.spec.ts`（`prefers-reduced-motion` 降级） |
| 响应式/DPI | `e2e/dpiMatrix.spec.ts`、`e2e/narrow.spec.ts` |
| 人工读屏 | 2026-12-23 评审人 ronekyng 按 10 场景套件签收 10/10（NVDA/VoiceOver 可用环境） |
| 浏览器矩阵 | Chromium 156 / Firefox 157 / WebKit 27.2（`e2e/compatMatrix.spec.ts` 3/3） |

## 3. WCAG 2.2 AA 逐条摘要

| 原则 / 准则 | 符合情况 | 证据 / 备注 |
|---|---|---|
| 1.1.1 非文本内容（A） | 支持 | 视口 `#viewport-description` 提供对象数/相机/楼层；命令面板 Describe scene、图标按钮 aria-label、装饰图标 `aria-hidden` |
| 1.3.1 信息与关系（A） | 支持 | tree/treeitem、table/row/cell、tablist/tab/tabpanel、dialog/alertdialog、menu/menuitem、role=status/alert |
| 1.3.2 有意义顺序（A） | 支持 | 对象树层级 `aria-level`、焦点顺序、面板/对话框顺序；枚举测试 |
| 1.3.4 方向（AA） | 支持 | 主题/布局不依赖方向；逻辑 CSS 属性扫描 `rtl_physical=0` |
| 1.3.5 识别输入目的（AA） | 部分支持 | 表单字段有可访问名称与单位；个人数据自动填充属性未全部标注（本地工具无账号） |
| 1.4.1 颜色使用（A） | 支持 | 状态不仅靠颜色：图标/文本/aria-selected/aria-checked 并存 |
| 1.4.3 / 1.4.6 对比度（AA/AAA） | 支持（AA） | 双主题关键表面 ≥4.5:1/3:1；高对比主题 ≥3:1/4.5:1；`theme.spec.ts`/`highContrast.spec.ts` |
| 1.4.4 文本缩放（AA） | 支持 | 字号令牌与 DPI 矩阵 100–200%、缩放 80–200% 无裁剪 |
| 1.4.10 重排（AA） | 支持 | 1024×768 至 1440×900 与窄屏抽屉布局无横向溢出（`dpiMatrix.spec.ts`、`narrow.spec.ts`） |
| 1.4.12 文本间距（AA） | 支持 | 4px 间距刻度与可伸缩布局；无固定高度截断正文 |
| 2.1.1 键盘（A） | 支持 | 全部关键路径键盘可达；F6 区域循环、树方向键、对话框焦点陷阱/Esc |
| 2.1.2 无键盘陷阱（A） | 支持 | 对话框 Esc 关闭并归还焦点；输入框 Tab 正常离开（`dialogs.spec.ts`、`focus.spec.ts`） |
| 2.1.4 字符键快捷键（A） | 部分支持 | 视口有单键快捷键（W/E/F/H/G/O/X 等）且输入框内不触发；暂无用户自定义重映射（记录为已知改进项） |
| 2.2.1 计时可调（A） | 支持 | 无强制限时操作；toast 自动消失不承载唯一信息（错误常驻可展开） |
| 2.3.1 闪烁（A） | 支持 | 无闪烁内容；高对比/减弱动效禁用动画 |
| 2.4.1 绕过区块（A） | 支持 | 跳转/区域焦点（F6）与地标 role；页面标题同步 |
| 2.4.3 焦点顺序（A） | 支持 | 焦点顺序与视觉顺序一致；路由切换聚焦标题 |
| 2.4.4 链接目的（A） | 支持 | 链接文案明确（发布说明/诊断等）；外部链接 `rel=noopener noreferrer` |
| 2.4.6 标题与标签（AA） | 支持 | 页面 h1、对话框 aria-labelledby、控件可访问名称经词典本地化 |
| 2.4.7 可见焦点（AA） | 支持 | 2px `:focus-visible` 环；`focus.spec.ts` 校验 outline 2px/offset 2px |
| 2.4.11 焦点不被遮挡（AA） | 支持 | 弹出层定位在视口内并聚焦，焦点不入背景（`useDialogFocus` inert） |
| 2.5.1 指针手势（A） | 支持 | 选择/拖拽有键盘或菜单替代；右键拖拽作为视口手势有文档与键盘替代操作 |
| 2.5.3 标签名称（A） | 支持 | 可见标签与可访问名称一致（评审套件场景 6/7） |
| 2.5.7 拖拽操作（AA） | 部分支持 | 对象树拖拽重挂有键盘/菜单替代？当前拖拽重挂主要指针操作；记录为改进项（见 §4） |
| 2.5.8 目标尺寸（AA） | 支持 | 紧凑图标/面板按钮最小 24×24 命中区；axe target-size 通过 |
| 3.1.1 页面语言（A） | 支持 | `<html lang>` 随 zh-CN/en-US 同步更新 |
| 3.1.2 语言部件（AA） | 支持 | 语言切换器用各语言自命名；伪本地化仅诊断 |
| 3.2.1 获得焦点（A） | 支持 | 无意外上下文切换；对话框焦点管理明确 |
| 3.2.2 输入（A） | 支持 | 表单不因输入自动跳转；校验错误内联可读 |
| 3.3.1 错误识别（A） | 支持 | 带码四段式错误（标题/原因/恢复/详情）；字段校验内联 |
| 3.3.2 标签与说明（A） | 支持 | 字段可见标签+单位；对话框说明与上次保存时间 |
| 3.3.4 错误预防（AA） | 支持 | 破坏性操作确认/撤销/快照；保存失败不清脏状态 |
| 4.1.2 名称角色值（A） | 支持 | axe 关键路径 0 serious；语义角色与 aria 状态由 e2e 断言 |
| 4.1.3 状态消息（AA） | 支持 | 独立 polite/assertive 实时区域（不依赖 toast）、进度节流 2s；人工读屏 10/10 签收 |

## 4. 已知限制与后续项

1. **正式签核待完成**：本稿未附法务/产品签字，也未经过独立第三方审计；需按 ROADMAP Q2 完成评审。
2. **2.1.4 / 2.5.7**：单键快捷键无自定义重映射、对象树拖拽重挂的完整键盘替代仍可作为下一阶段增强项。
3. **屏幕阅读器矩阵**：人工签收覆盖评审人环境（2026-12-23）；不同 NVDA/VoiceOver 版本仍需抽样回归。
4. **3D 视口**：纯 3D 画布内容通过视口摘要与属性面板文本替代；空间操作本身不面向视觉障碍用户完全等价。

## 5. 参考证据

- 需求登记：`docs/product/REQUIREMENTS_REGISTER(.zh-CN).md` G1/G2/G3 全部 A11Y 条目
- 人工套件：`docs/guides/A11Y_MANUAL_REVIEW(.zh-CN).md`（含签收记录）
- 自动用例：`web/e2e/{axe,a11y,a11ySnapshot,focus,dialogs,theme,highContrast,reducedMotion,dpiMatrix,compatMatrix,liveAnnouncements}.spec.ts`
- 规格：[A11Y](../specification/ui/A11Y.zh-CN.md)、[COMPATIBILITY](../specification/ui/COMPATIBILITY.zh-CN.md)
