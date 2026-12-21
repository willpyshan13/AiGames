# 中秋博饼会美术说明

- 手机横屏场景底图：`moon-festival-backdrop-v2.png`，保留月夜灯市与漆红桌面，并以醒目的立体朱红金边骰碗作为主视觉；骰子与界面由程序绘制。
- 手机竖屏仍使用 `moon-festival-backdrop-v1.png`，不接入尚待确认的竖屏补充设计。
- 运行时依据视口宽高对对应方向底图等比覆盖并居中裁切；不拉伸画面。
- 依据：`designs/game-overhaul-v2/effects/08.png` 中左上效果图及 `designs/game-overhaul-v2/art.txt` 对应配色 `#4d272b #ffca9d #f3e5a9`。
- 构图：左侧福礼规则、中央实时骰盘、右侧本轮结果/收藏计数，底部主摇骰按钮。界面不烘焙文字或游戏数据。
- 玩法机制按项目当前六骰规则及本地虚拟收藏实现。
