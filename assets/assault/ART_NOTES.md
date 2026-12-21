# 像素突击队：青灰工业前哨

## 目标

用青灰工业基地替换旧森林底图，贴合《game-overhaul-v2/effects/05.png》的工业关卡构图和 `art.txt` 的「青灰像素掩体、浅黄信标」说明。角色、敌人、射击、平台和补给仍由游戏实时绘制。

## 资产

- `industrial-outpost-v1.png`：1672×941 横向场景底图。包含远景行星、工厂剪影、钢制天桥、管线、青色灯光和浅黄色中继信标；下方留出低对比战斗空间，并在最底部保留金属地面带。
- 运行时按舞台实际宽高等比覆盖，整体放大至132%并裁切多余边缘；横向视差只移动背景，不改变像素图的长宽比例。竖屏极端宽高比会裁去全景左右两侧。
- `combat-atlas-v1.png`：1254×1254 透明四格图集，左上为红钢巡逻机器人，右上为紫钢重型炮塔，左下为黄黑补给箱，右下为青色中继灯塔与琥珀旗。代码按透明对象边界裁切；机器人种类仍由既有轻型/重型状态决定，补给和信标仍由既有位置/进度状态绘制。
- 由 OpenAI 内置图像生成工具生成。最终提示词：

  > Use case: stylized-concept. Wide 16:9 panoramic side-view environment in polished 16-bit pixel art for a side-scrolling pixel action game. Create a richly detailed industrial moon-base outpost at night: distant dark teal planet, layered factory roofs and antenna silhouettes, steel gantries and catwalks, ventilation pipes, crates, riveted wall panels, cyan lamps, and a small pale yellow beacon near center. Leave the middle and lower gameplay lanes uncluttered and low contrast so sprites remain legible. Use blue-gray steel, deep teal shadows, muted cyan lights, restrained amber highlights, crisp hard-edged chunky pixels and layered parallax depth. Put the horizon in the upper third and a metal floor strip near the bottom. No characters, enemies, bullets, HUD, title, buttons, UI, logos, lettering, watermark, or frame.

## 游戏内叠层

主角、机械敌人、弹道、补给箱和可移动平台为运行状态驱动的前景；敌人与补给使用四格透明图集，钢台以青色顶边、暗色腹梁和螺栓点缀。到达检查点后显示对应的青色中继灯塔。背景图片不承载玩法碰撞。

图集生成提示词：

> Create a clean 2-by-2 game sprite atlas on a fully transparent background for an existing polished 16-bit pixel-art side-scrolling game. Every quadrant is its own isolated sprite, centered, full object visible, consistent scale and crisp hard-edged pixels, palette of blue-gray steel, deep teal, cyan glow and restrained amber. Top-left: compact red-and-steel patrol robot facing left, two legs, single cyan eye. Top-right: larger heavy purple-blue turret robot facing left with a short cannon and two legs. Bottom-left: small amber-striped metal supply crate, closed, front three-quarter side view. Bottom-right: tall cyan checkpoint beacon with three stacked glowing segments and small amber flag. No ground, no shadows, no scenery, no outlines between quadrants, no text, no UI, no labels, no border, no watermark. Keep wide transparent padding around each object so each quadrant can be cropped independently.
