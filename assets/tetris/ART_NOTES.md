# 方块消消乐美术记录

## `midnight-forest-v1.png`

- 尺寸：1672×941，RGB 背景，不含游戏板、文字或控件。
- 参考：`designs/game-overhaul-v2/effects/03.png` 右上《方块消消乐》效果图。
- 构图：午夜深蓝天空、右上弦月、稀疏星点、远山和底边松林剪影；中央保持暗而简洁，给方块棋盘和信息卡留出对比度。
- 旧版接入记录：`src/app.rs` 曾由 `tetris_backdrop` 在两方向共用；现保留此图供历史方案使用，v9 使用下方两张方向专用街机背景。
- 生成方式：内置 imagegen；保留原星云背景资产供其它游戏继续使用。

## v9 街机背景

- `retro-arcade-landscape-v1.png`：1672×941 横屏纯背景；两侧收纳低亮街机柜与像素装饰，中间留暗色棋盘区。
- `retro-arcade-portrait-v1.png`：941×1672 竖屏独立构图；上下状态/操作带附近保持低细节，街机柜压至下方两侧。
- 两图来自用户已确认的 v9《方块消消乐》效果方向，经内置 imagegen 制作；不包含棋盘、方块、文字或控件。横屏和竖屏独立加载，并按原始宽高比等比放大、居中裁边，不把背景拉伸变形。
- 接入：`src/app.rs` 的 `tetris_landscape_backdrop` / `tetris_portrait_backdrop`；实时游戏状态仍绘制棋盘、活动块、ghost 和 HUD。
