# 水果忍者美术说明

- 场景沿用 `fruit-ninja-board-v1.png`：深红木质切割台、纸纹和两侧灯笼/花枝。
- 该背景原图为1672×941横向全景；竖屏按视口等比覆盖并居中裁切，避免灯笼、桌沿和花枝被拉伸，极窄竖屏会裁去两侧部分装饰。
- 完整水果来自 `fruit-sprites-v1.png` 与 `fruit-extras-v1.png`。
- 切开状态使用 `fruit-sliced-atlas-v1.png` 与 `fruit-sliced-extras-v1.png`。两张透明 2×2 图集分别提供西瓜/柠檬/猕猴桃/葡萄，以及草莓/香蕉/橙子/杨桃的切面、刀光和果汁飞溅。
- 游戏运行时按水果种类选择图集格；切开反馈淡出前保留分数与连击状态。`MAGNET_CAPTURE_FRUIT_DEMO=1` 只用于稳定截图预览，不改正式玩法。
- 最近的连击运行截图：[round35 combo showcase](../../output/redesign-qa-final-round35/fruit/combo-showcase.png)；炸弹和结算截图见 [round35 专项记录](../../output/redesign-qa-final-round35/runtime/capture-notes.md)。
