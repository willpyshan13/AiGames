# 小小动物餐厅顾客角色

## `restaurant-floor-v1.png`

- 尺寸：1664×928，16:9 横向木地板背景。
- 用途：铺在 11×9 可交互餐厅格盘底层，暖木纹与花朵角饰增加空间感；格线和当前家具仍由程序覆盖绘制。
- 绘制约束：不包含桌椅、顾客、墙体、格线或文字，避免与实际可放置物件和状态反馈重复。
- QA：`output/redesign-qa-restaurant-floor-v1/restaurant/initial.png`、`business-open.png`；窗口回归覆盖营业初态、排队中和四位顾客全部服务完成。

## `restaurant-guests-v1.png`

- 尺寸：1254×1254，透明背景的 2×2 角色图集；单格为 627×627。
- 内容：兔子、橘猫、棕熊和浣熊四名动物客人，统一暖纸本质感、深棕描边和柔和腮红。
- 用途：试营业时沿入口到厨房的实际路线逐格移动；按已服务人数轮换角色，队列变化同步更新顶部进度与状态牌。
- 绘制方式：复用图集的四个透明象限，在餐厅格盘中按单格尺寸裁切显示，不影响家具放置命中区。
- 参考：`designs/game-overhaul-v2/effects/01.png` 中的小小动物餐厅场景与 `designs/game-overhaul-v2/art.txt` 的蜂蜜木/奶油/砖红规格。
- QA：`output/redesign-qa-restaurant-guests-full/restaurant/business-open.png`、`business-queue.png`；餐厅窗口回归覆盖营业初态、排队中和四位顾客全部服务完成。

## 等距海岛餐厅中心区

- `restaurant-island-iso-v1.png`：等距空岛底板、11×9 绿色可建造格、石边步道、花箱、栏杆和瀑布。
- `restaurant-cafe-building-v1.png`：透明温室餐厅主体，带玻璃屋顶、木门、砖红/绿白雨棚和亮窗。
- `restaurant-stone-path-v1.png`：透明菱形浅石板，按等距投影铺成入口至厨房的动线。
- `restaurant-table-setting-v1.png`：透明四人桌、红色软垫椅、遮阳伞和花瓶。两套桌椅是新档中真实可移动的 Wood 家具格块，不是静态背景贴图。
- 参考：`designs/game-overhaul-v2/restaurant-center-proposal-v1.png`。
- 最新实机验证：`output/redesign-qa-round62-full/restaurant/initial.png`、`business-queue.png`、`business-finished.png`；窗口 QA 10/10。
