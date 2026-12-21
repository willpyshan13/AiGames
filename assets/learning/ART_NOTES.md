# Learning game art notes

## Chemistry lab background

- `../elements/chemistry-lab-backdrop-v1.png` is a 1672×941 wide laboratory scene used behind the live element task. Both orientations scale it to cover the viewport at its original aspect ratio and crop the excess edges; the periodic table, molecule workspace, and element cards stay in the foreground.

## Fire rescue scene v1

- File: `fire-rescue-scene-v1.png` (1672 × 941, RGB)
- Purpose: the playfield background for the approved Little Firefighters redesign.
- Reference: `designs/game-overhaul-v2/effects/04.png`, upper-left game panel; palette and motifs from `designs/game-overhaul-v2/art.txt` (row 13).
- Composition: pale gray city blocks and a brick-red burning house; kitten visible at the upper window; firefighter and truck staged in the left foreground; clear roadway retained through the center for route markers; gate and directional marker on the right indicate the safe exit.
- The image contains no interface text or controls. Objective, route grid, tool selection, custom ladder/net/balloon/hose/first-aid silhouettes and wrong-choice feedback are rendered by `src/play_ui.rs` so they remain interactive and legible at different display sizes.
- Runtime verification: pending; this environment's prior screenshot attempt failed before scene capture because Bevy could not find a GPU. Do not treat an old baseline image as evidence for this asset.

## `detective-gallery-evidence-v1.png`

- 尺寸：1672×941，16:9 紫灰自然史展厅背景，无 UI 文字。
- 构图：左侧恐龙骨架和展柜，中部放大镜侦探与地面脚印，右侧黄铜边证据板和空白纸卡。
- 运行界面在该背景上动态绘制案件标题/进度、当前线索卡、三个选项及可点击证据卡；已找到线索和钉入关系随游戏状态更新。
- 参考：确认效果图 `designs/game-overhaul-v2/effects/04.png` 右上《神秘博物馆侦探》及 `art.txt` 的紫灰展厅、黄铜边框、旧纸证物、细金线/虚线。

## 太空种植园温室状态组 v1

- `farm-greenhouse-seedlings-v1.png`：1672×941，初始幼苗状态；番茄、草莓与生菜均未成熟。
- `farm-greenhouse-growing-v1.png`：1672×941，中期生长状态；番茄为青果，草莓有花和青果，生菜叶片扩展。
- `farm-greenhouse-beds-v1.png`：1672×941，成熟温室状态；番茄转红，草莓成熟，三块种植床清晰分开。
- 三图保持相同温室、机器人、行星、镜头和种植床位置。`src/play_ui.rs` 按任务阶段与光照/水分/温度条件切换，不烘焙交互文字和按钮。
- 界面布局参考 `designs/game-overhaul-v2/effects/04.png` 左下《太空种植园》：左侧种植目标、中央作物床、右侧环境仪表、底部操作卡。
- 运行证据：`output/redesign-qa-farm-growth-v1/farm/`，包含初始幼苗、环境达标、并种、完成和暂停截图；13 项窗口交互检查通过。
