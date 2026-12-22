/* 枪火军团 · GATEFRONT v7 — 100% Original Offline WebGL2 + 2D FX + Layered Web Audio Engine */
(() => {
  "use strict";

  const params = new URLSearchParams(location.search);
  const SCENE_PARAM = params.get("scene");
  const IS_CAPTURE = params.get("capture") === "1";
  const SAVE_KEY = "gatefront_offline_v1";

  const bgCoast = document.getElementById("bgCoast");
  const vig = document.getElementById("vignette");
  const glCanvas = document.getElementById("scene");
  const fxCanvas = document.getElementById("fx2d");
  const sceneMirror = document.getElementById("sceneMirror");
  const fxMirror = document.getElementById("fxMirror");
  const ocAura = document.getElementById("ocAura");
  const dodgeFlash = document.getElementById("dodgeFlash");
  const hurtFlash = document.getElementById("hurtFlash");
  const hud = document.getElementById("hud");

  // ========== DATA TABLES ==========
  const UPGRADES = [
    { id: "ammo",  name: "起始弹量", icon: "uAmmo", max: 6, baseCost: 175, stepCost: 165, fmt: lv => `${1 + lv} 发` },
    { id: "hp",    name: "队长生命", icon: "uHp",   max: 6, baseCost: 55,  stepCost: 55,  fmt: lv => `${100 + lv * 12} 点` },
    { id: "atk",   name: "基础火力", icon: "uAtk",  max: 6, baseCost: 55,  stepCost: 55,  fmt: lv => `${100 + lv * 8}%` },
    { id: "armor", name: "初始装甲", icon: "uArm",  max: 6, baseCost: 80,  stepCost: 90,  fmt: lv => `${lv} 层` },
    { id: "air",   name: "支援储能", icon: "uAir",  max: 6, baseCost: 55,  stepCost: 55,  fmt: lv => `${15 + lv * 12}%` },
  ];

  const WEAPONS = {
    falcon:  { id: "falcon",  name: "蓝隼步枪", ammoLbl: "标准弹", baseRate: 4.6, dmgMul: 1.0,  spread: 0.14, range: 17, pierce: 1, chain: 0, color: [1.0, 0.92, 0.42], em: [1.0, 0.72, 0.16] },
    shotgun: { id: "shotgun", name: "裂空霰弹", ammoLbl: "散射弹", baseRate: 2.9, dmgMul: 0.94, spread: 0.34, range: 15, pierce: 1, chain: 0, color: [0.45, 0.94, 1.0], em: [0.22, 0.76, 1.0] },
    arc:     { id: "arc",     name: "电弧射线", ammoLbl: "电弧弹", baseRate: 4.0, dmgMul: 1.16, spread: 0.16, range: 22, pierce: 2, chain: 3, color: [0.68, 0.92, 1.0], em: [0.35, 0.85, 1.0] },
    vulcan:  { id: "vulcan",  name: "重型火神", ammoLbl: "穿甲弹", baseRate: 6.6, dmgMul: 0.88, spread: 0.12, range: 22, pierce: 2, chain: 0, color: [1.0, 0.72, 0.30], em: [1.0, 0.45, 0.08] },
  };

  const CARDS = [
    { id: "split",    title: "分裂散弹",   rarity: "稀有", acc: "#22d3ee", acc2: "#a5f3fc", pill: "#0e4f8a", pillFg: "#e0f2fe", icon: "fan",    stats: ["弹道 +2", "扇形 +40%", "近战 ×1.5"],   desc: "主武器每次射击额外分裂两道激光，<br/>高速翻转红门并压制两侧敌潮。",     apply: r => { r.bullets = Math.min(9, r.bullets + 2); r.dmgMul += 0.12; } },
    { id: "chain",    title: "连锁电弧",   rarity: "传说", acc: "#fbbf24", acc2: "#fef08a", pill: "#f59e0b", pillFg: "#241002", icon: "bolt",   stats: ["弹射 ×4", "暴击 +20%", "肩炮破甲"],   desc: "命中目标后自动跳跃 4 次高压电弧，<br/>对重装机械兽与 Boss 弱点伤害爆炸。", apply: r => { r.chain += 4; r.dmgMul += 0.25; r.critChance = Math.min(0.85, r.critChance + 0.20); } },
    { id: "drones",   title: "浮游僚机 ×2", rarity: "史诗", acc: "#a855f7", acc2: "#e9d5ff", pill: "#6b21a8", pillFg: "#f3e8ff", icon: "drones", stats: ["僚机 +2", "自动集火", "抵伤 1次"],    desc: "增派两架球形护盾盾机环绕小队，<br/>自动发射激光补射并抵挡一次致命伤害。", apply: r => { r.drones = Math.min(4, r.drones + 2); r.armor = Math.min(5, r.armor + 1); } },
    { id: "pierce",   title: "贯穿弹匣",   rarity: "稀有", acc: "#22d3ee", acc2: "#a5f3fc", pill: "#0e4f8a", pillFg: "#e0f2fe", icon: "uAmmo",  stats: ["穿透 +2", "射程 +4m", "破盾"],        desc: "高能合金弹芯可直线贯穿多名敌人，<br/>大幅提升纵队清线效率。",           apply: r => { r.pierce += 2; r.rangeBonus += 4; } },
    { id: "oc",       title: "超频核心",   rarity: "史诗", acc: "#a855f7", acc2: "#e9d5ff", pill: "#6b21a8", pillFg: "#f3e8ff", icon: "uAtk",   stats: ["射速 +30%", "超频 +3秒", "弹速提升"], desc: "优化枪管散热回路，常态射速提升 30%，<br/>并延长每次超频持续时间。",       apply: r => { r.rateMul += 0.30; r.ocBonus += 3; } },
    { id: "armor",    title: "重装护盾",   rarity: "稀有", acc: "#22d3ee", acc2: "#a5f3fc", pill: "#0e4f8a", pillFg: "#e0f2fe", icon: "uArm",   stats: ["护甲 +2", "生命 +30", "回满血"],      desc: "立即加装两层复合护盾并提高生命上限，<br/>大幅提升高难首领战容错。",     apply: r => { r.armor = Math.min(5, r.armor + 2); r.maxHp += 30; r.hp = r.maxHp; } },
    { id: "airUp",    title: "空袭扩编",   rarity: "史诗", acc: "#a855f7", acc2: "#e9d5ff", pill: "#6b21a8", pillFg: "#f3e8ff", icon: "uAir",   stats: ["充能 +45%", "伤害 +35%", "立即 +50%"], desc: "缩短火力支援冷却并增强航弹当量，<br/>立即为战机编队补充 50% 能量。",   apply: r => { r.airChargeMul += 0.45; r.airDmgMul += 0.35; r.airPct = Math.min(100, r.airPct + 50); } },
    { id: "crimson",  title: "红莲暴走",   rarity: "传说", acc: "#fbbf24", acc2: "#fef08a", pill: "#f59e0b", pillFg: "#241002", icon: "uAtk",   stats: ["威力 +45%", "射速 +20%", "小队 +4"],  desc: "队长与小队全员过载推进，爆发极限火力，<br/>快速融化铁轨首领。",         apply: r => { r.dmgMul += 0.45; r.rateMul += 0.20; r.squad += 4; } },
    { id: "wShot",    title: "裂空霰弹枪", rarity: "稀有", acc: "#22d3ee", acc2: "#a5f3fc", pill: "#0e4f8a", pillFg: "#e0f2fe", icon: "fan",    stats: ["新武器", "弹道 +2", "扇形爆发"],      desc: "换装宽幅扇形霰弹枪，近中距离横扫敌潮，<br/>翻转双侧红门速度极快。",     apply: r => { r.weapon = "shotgun"; r.bullets = Math.min(9, Math.max(r.bullets + 2, 4)); } },
    { id: "wArc",     title: "电弧射线炮", rarity: "传说", acc: "#fbbf24", acc2: "#fef08a", pill: "#f59e0b", pillFg: "#241002", icon: "bolt",   stats: ["新武器", "电弧 ×3", "贯穿 +1"],       desc: "换装高压电弧射线炮，射程远且自动弹射，<br/>同时打击首领与护卫群。",     apply: r => { r.weapon = "arc"; r.chain = Math.max(r.chain, 3); r.pierce = Math.max(r.pierce, 2); } },
    { id: "wVulc",    title: "重型火神炮", rarity: "史诗", acc: "#a855f7", acc2: "#e9d5ff", pill: "#6b21a8", pillFg: "#f3e8ff", icon: "uAmmo",  stats: ["新武器", "旋转三管", "贯穿 +1"],      desc: "换装旋转火神机炮，金属弹幕倾泻不停，<br/>超频期间火力震撼。",           apply: r => { r.weapon = "vulcan"; r.rateMul += 0.22; r.pierce = Math.max(r.pierce, 2); } },
    { id: "repair",   title: "紧急维修",   rarity: "稀有", acc: "#22d3ee", acc2: "#a5f3fc", pill: "#0e4f8a", pillFg: "#e0f2fe", icon: "uHp",    stats: ["生命全满", "上限 +25", "护甲 +1"],    desc: "呼叫战场工程机器人紧急修复装甲，<br/>并补充一层能量护盾。",               apply: r => { r.maxHp += 25; r.hp = r.maxHp; r.armor = Math.min(5, r.armor + 1); } },
    { id: "railgun",  title: "星环轨道炮", rarity: "传说", acc: "#fbbf24", acc2: "#fef08a", pill: "#f59e0b", pillFg: "#241002", icon: "uAmmo",  stats: ["威力 +55%", "穿透 +4", "射程 +6m"],   desc: "加装超导轨道加速段，子弹化作重型穿甲光束，<br/>直线清穿敌阵与重盾。",   apply: r => { r.dmgMul += 0.55; r.pierce += 4; r.rangeBonus += 6; } },
    { id: "blast",    title: "爆破弹头",   rarity: "史诗", acc: "#a855f7", acc2: "#e9d5ff", pill: "#6b21a8", pillFg: "#f3e8ff", icon: "uAtk",   stats: ["范围爆炸", "溅射 55%", "震荡环"],     desc: "每次命中都会引爆微型高爆破片，<br/>对密集蜘蛛机甲群造成连锁范围杀伤。",   apply: r => { r.aoeRadius += 2.6; r.dmgMul += 0.14; } },
    { id: "magnet",   title: "磁能吸附",   rarity: "稀有", acc: "#22d3ee", acc2: "#a5f3fc", pill: "#0e4f8a", pillFg: "#e0f2fe", icon: "drones", stats: ["宽幅过门", "积分 +30%", "射程 +2m"],  desc: "扩宽正向科技门磁吸判定范围，<br/>并额外提高每次击破与过门战功积分。",     apply: r => { r.magnetBonus += 0.30; r.rangeBonus += 2; } },
    { id: "shock",    title: "护盾反击",   rarity: "史诗", acc: "#a855f7", acc2: "#e9d5ff", pill: "#6b21a8", pillFg: "#f3e8ff", icon: "uArm",   stats: ["破盾爆破", "护甲 +1", "清场脉冲"],    desc: "护甲碎裂时向外释放高压EMP震荡波，<br/>击破近身敌群并短暂震退突击犬。",   apply: r => { r.shieldBurst = true; r.armor = Math.min(5, r.armor + 1); } },
    { id: "crit",     title: "致命暴击",   rarity: "稀有", acc: "#22d3ee", acc2: "#a5f3fc", pill: "#0e4f8a", pillFg: "#e0f2fe", icon: "bolt",   stats: ["暴击 +25%", "爆伤 1.8×", "金光特效"], desc: "火控芯片自动锁定装甲弱点缝隙，<br/>触发金色致命暴击造成 1.8 倍伤害。",   apply: r => { r.critChance = Math.min(0.85, r.critChance + 0.25); } },
    { id: "reload",   title: "极速换弹",   rarity: "稀有", acc: "#22d3ee", acc2: "#a5f3fc", pill: "#0e4f8a", pillFg: "#e0f2fe", icon: "uAir",   stats: ["射速 +24%", "弹速 +20%", "充能 +15%"], desc: "双轨供弹系统全面提速，射速提高 24%，<br/>弹丸更快命中远端目标与红门。", apply: r => { r.rateMul += 0.24; r.bulletSpeedMul += 0.20; r.airChargeMul += 0.15; } },
  ];

  const DEFAULT_BOARD = [
    { name: "离线先锋一号", score: 415118 },
    { name: "蓝隼指挥官",   score: 338785 },
    { name: "铁轨爆破手",   score: 322404 },
    { name: "雷霆机炮手",   score: 196416 },
    { name: "破甲先遣兵",   score: 166899 },
    { name: "苍港突击队",   score: 163053 },
    { name: "无尽守夜人",   score: 161740 },
    { name: "星环猎手",     score: 158935 },
    { name: "浮游盾机",     score: 154768 },
    { name: "红莲披风",     score: 137486 },
  ];

  // ========== PERSISTENCE ==========
  const DEFAULT_SAVE = () => ({
    nick: "", merits: 360, totalMerits: 360, runs: 0,
    bestScore: 0, bestBosses: 0, bestDist: 0, bestTime: 0,
    upgrades: { ammo: 0, hp: 0, atk: 0, armor: 0, air: 0 },
    settings: { sens: 100, camFollow: 100, fxShake: 100, quality: 1, autoAim: true, sfx: true, bgm: true, gunVol: 75, hitVol: 85, bgmVol: 30 },
    localScores: [], pausedRun: null,
  });

  function loadSave() {
    try {
      const raw = localStorage.getItem(SAVE_KEY);
      if (!raw) return DEFAULT_SAVE();
      const d = JSON.parse(raw), base = DEFAULT_SAVE();
      return {
        ...base, ...d,
        upgrades: { ...base.upgrades, ...(d.upgrades || {}) },
        settings: { ...base.settings, ...(d.settings || {}) },
        localScores: Array.isArray(d.localScores) ? d.localScores.slice(0, 10) : [],
      };
    } catch { return DEFAULT_SAVE(); }
  }
  let save = loadSave();
  function persist() { try { localStorage.setItem(SAVE_KEY, JSON.stringify(save)); } catch {} }
  const isShowcase = Boolean(SCENE_PARAM && IS_CAPTURE);

  // ========== ICONS ==========
  const SVG = {
    avatar: `<svg width="38" height="38" viewBox="0 0 64 64"><path d="M12 52c2-12 10-18 20-18s18 6 20 18z" fill="#1e3a8a" stroke="#fbbf24" stroke-width="2.5"/><circle cx="32" cy="27" r="17" fill="#2563eb" stroke="#93c5fd" stroke-width="2"/><rect x="28" y="8" width="8" height="20" rx="3" fill="#fbbf24"/><rect x="17" y="23" width="30" height="10" rx="5" fill="#0c2340" stroke="#38d6ff" stroke-width="2"/><rect x="20" y="25.5" width="11" height="5" rx="2.5" fill="#67e8f9"/><rect x="33" y="25.5" width="11" height="5" rx="2.5" fill="#67e8f9"/></svg>`,
    edit: `<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#93c5fd" stroke-width="2.4"><path d="M12 20h9M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z"/></svg>`,
    shield: `<svg width="15" height="16" viewBox="0 0 24 24"><path d="M12 2L4 5v6c0 5 3.4 9.7 8 11 4.6-1.3 8-6 8-11V5l-8-3z" fill="#7dd3fc" stroke="#0c4a6e" stroke-width="1.5"/></svg>`,
    globe: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3.5 3 14.5 0 18M12 3c-3 3.5-3 14.5 0 18"/></svg>`,
    book: `<svg width="18" height="18" viewBox="0 0 24 24" fill="#fff"><path d="M3 5.5l6-2v15l-6 2v-15zm7-2l4 1.3v15l-4-1.3v-15zm5 1.3l6-1.3v15l-6 1.3v-15z"/></svg>`,
    sound: `<svg width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5" fill="#fff"/><path d="M15.5 8.5a5 5 0 0 1 0 7M19 5a10 10 0 0 1 0 14"/></svg>`,
    muted: `<svg width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="#fca5a5" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5" fill="#fca5a5"/><path d="M22 9l-6 6M16 9l6 6"/></svg>`,
    gear: `<svg width="20" height="20" viewBox="0 0 24 24" fill="#fff"><path d="M19.4 13a7.7 7.7 0 0 0 .1-2l2-1.5-2-3.5-2.4 1a7.4 7.4 0 0 0-1.7-1L15 3.5h-4L10.6 6a7.4 7.4 0 0 0-1.7 1l-2.4-1-2 3.5 2 1.5a7.7 7.7 0 0 0 .1 2l-2 1.5 2 3.5 2.4-1c.5.4 1.1.7 1.7 1l.4 2.5h4l.4-2.5c.6-.3 1.2-.6 1.7-1l2.4 1 2-3.5-2-1.5zM13 15.5a3.5 3.5 0 1 1 0-7 3.5 3.5 0 0 1 0 7z"/></svg>`,
    pause: `<svg width="19" height="19" viewBox="0 0 24 24"><rect x="6" y="4" width="4.5" height="16" rx="1" fill="#fff"/><rect x="13.5" y="4" width="4.5" height="16" rx="1" fill="#fff"/></svg>`,
    star: `<svg width="18" height="18" viewBox="0 0 24 24"><path d="M12 2l2.9 6.26L22 9.27l-5 4.87L18.18 21 12 17.77 5.82 21 7 14.14l-5-4.87 7.1-1.01z" fill="#fde047" stroke="#92400e" stroke-width="1.2"/></svg>`,
    trophy: `<svg width="20" height="20" viewBox="0 0 24 24"><path d="M7 4h10v4a5 5 0 0 1-10 0V4z" fill="#fbbf24" stroke="#92400e" stroke-width="1.2"/><path d="M7 6H4a2 2 0 0 0 2 3.5M17 6h3a2 2 0 0 1-2 3.5" fill="none" stroke="#fde047" stroke-width="2"/><rect x="10" y="13" width="4" height="4" fill="#d97706"/><rect x="7" y="17" width="10" height="3" rx="1" fill="#fbbf24"/></svg>`,
    cores: `<svg width="24" height="24" viewBox="0 0 36 36"><rect x="4" y="12" width="8" height="18" rx="3" fill="#22d3ee" stroke="#e0f2fe" stroke-width="1.5" transform="rotate(-8 8 21)"/><rect x="14" y="7" width="8" height="22" rx="3" fill="#c084fc" stroke="#f3e8ff" stroke-width="1.5"/><rect x="24" y="12" width="8" height="18" rx="3" fill="#38bdf8" stroke="#e0f2fe" stroke-width="1.5" transform="rotate(8 28 21)"/></svg>`,
    rifle: `<svg width="58" height="30" viewBox="0 0 80 44"><rect x="8" y="18" width="44" height="11" rx="3" fill="#334155" stroke="#94a3b8" stroke-width="2"/><rect x="48" y="20" width="24" height="5" rx="2" fill="#e2e8f0"/><rect x="18" y="12" width="18" height="6" rx="2" fill="#fbbf24"/><rect x="52" y="16" width="12" height="3" rx="1" fill="#38d6ff"/><path d="M22 29l-4 11h8l3-11z" fill="#0f172a" stroke="#475569" stroke-width="1.5"/><path d="M36 29l2 9h8l-2-9z" fill="#fbbf24"/></svg>`,
    rifleBig: `<svg width="112" height="58" viewBox="0 0 110 56"><g transform="rotate(-10 55 28)"><rect x="12" y="22" width="58" height="15" rx="3" fill="#1e293b" stroke="#64748b" stroke-width="2.2"/><rect x="18" y="18" width="36" height="8" rx="2" fill="#2563eb"/><rect x="26" y="12" width="18" height="7" rx="2" fill="#fbbf24"/><rect x="66" y="24" width="28" height="8" rx="2" fill="#94a3b8"/><rect x="88" y="22" width="10" height="12" rx="2" fill="#67e8f9"/><path d="M28 37l-5 14h10l4-14z" fill="#0f172a" stroke="#475569" stroke-width="2"/><path d="M47 36l3 13h10l-3-13z" fill="#fbbf24"/><rect x="52" y="19" width="14" height="3.5" rx="1" fill="#38d6ff"/></g></svg>`,
    jet: `<svg width="38" height="38" viewBox="0 0 64 64" style="transform:rotate(-22deg)"><path d="M32 6l6 18 20 12v6l-20-6v12l7 6v4l-13-4-13 4v-4l7-6V36L6 42v-6l20-12z" fill="#f8fafc" stroke="#0c2a4a" stroke-width="2.5"/><path d="M32 10l3 14h-6z" fill="#38d6ff"/></svg>`,
    bullets: `<svg width="16" height="14" viewBox="0 0 24 18"><path d="M2 16V6l2.5-4L7 6v10zM9.5 16V6l2.5-4 2.5 4v10zM17 16V6l2.5-4L22 6v10z" fill="#fbbf24"/></svg>`,
    uAmmo: `<svg width="32" height="32" viewBox="0 0 36 36"><path d="M6 28V12l4-6 4 6v16zM14 28V9l4-6 4 6v19zM22 28V12l4-6 4 6v16z" fill="#fde047" stroke="#92400e" stroke-width="1.5"/></svg>`,
    uHp: `<svg width="32" height="32" viewBox="0 0 36 36"><path d="M18 31s-11-6.8-11-15.5C7 10.2 11 7 15 7c2.4 0 3 1.5 3 1.5S18.6 7 21 7c4 0 8 3.2 8 8.5C29 24.2 18 31 18 31z" fill="#4ade80" stroke="#14532d" stroke-width="1.8"/><path d="M16 14h4v8h-4zM14 16h8v4h-8z" fill="#ecfdf5"/></svg>`,
    uAtk: `<svg width="32" height="32" viewBox="0 0 36 36"><path d="M20 4L8 20h9l-3 12 14-17h-9z" fill="#fb923c" stroke="#7c2d12" stroke-width="1.6" stroke-linejoin="round"/></svg>`,
    uArm: `<svg width="32" height="32" viewBox="0 0 36 36"><path d="M18 4L6 9v9c0 7.2 5.2 13.6 12 15 6.8-1.4 12-7.8 12-15V9L18 4z" fill="#38bdf8" stroke="#0c4a6e" stroke-width="1.8"/><path d="M18 9v19c4.5-1.2 7.5-5.5 7.5-10v-6L18 9z" fill="#bae6fd" opacity="0.55"/></svg>`,
    uAir: `<svg width="32" height="32" viewBox="0 0 36 36"><path d="M18 5l3.5 9.5L32 21v3.5L21.5 21v6.5L25 31v2.2L18 31l-7 2.2V31l3.5-3.5V21L4 24.5V21l10.5-6.5z" fill="#f8fafc" stroke="#1e3a8a" stroke-width="1.6"/></svg>`,
    fan: `<svg width="70" height="70" viewBox="0 0 80 80"><g stroke="#67e8f9" stroke-width="4" stroke-linecap="round"><line x1="40" y1="62" x2="10" y2="24"/><line x1="40" y1="62" x2="24" y2="14"/><line x1="40" y1="62" x2="40" y2="10"/><line x1="40" y1="62" x2="56" y2="14"/><line x1="40" y1="62" x2="70" y2="24"/></g><rect x="26" y="54" width="28" height="14" rx="5" fill="#1d4ed8" stroke="#bae6fd" stroke-width="2.5"/><circle cx="40" cy="61" r="4" fill="#e0f2fe"/></svg>`,
    bolt: `<svg width="68" height="68" viewBox="0 0 80 80"><path d="M46 6L18 44h20l-6 30 30-38H42z" fill="#fde047" stroke="#f59e0b" stroke-width="3" stroke-linejoin="round"/></svg>`,
    drones: `<svg width="74" height="74" viewBox="0 0 80 80"><ellipse cx="40" cy="40" rx="30" ry="18" fill="none" stroke="#c084fc" stroke-width="2.5" stroke-dasharray="6 4"/><g transform="translate(22,32)"><rect x="-15" y="-3" width="30" height="6" rx="3" fill="#fbbf24"/><circle r="11" fill="#1d4ed8" stroke="#fef08a" stroke-width="2.5"/><circle r="5" fill="#08203e" stroke="#67e8f9" stroke-width="2.5"/></g><g transform="translate(58,46)"><rect x="-15" y="-3" width="30" height="6" rx="3" fill="#fbbf24"/><circle r="11" fill="#1d4ed8" stroke="#fef08a" stroke-width="2.5"/><circle r="5" fill="#08203e" stroke="#67e8f9" stroke-width="2.5"/></g></svg>`,
  };

  // ========== MULTI-LAYER OFFLINE WEB AUDIO SYNTHESIZER ==========
  let audioCtx = null, noiseBuf = null, bgmTimer = null, bgmStep = 0;
  function ensureAudio() {
    if (!audioCtx) {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (AC) {
        audioCtx = new AC();
        const len = Math.floor(audioCtx.sampleRate * 0.5);
        noiseBuf = audioCtx.createBuffer(1, len, audioCtx.sampleRate);
        const d = noiseBuf.getChannelData(0);
        for (let i = 0; i < len; i++) d[i] = Math.random() * 2 - 1;
      }
    }
    if (audioCtx && audioCtx.state === "suspended") audioCtx.resume().catch(() => {});
    return audioCtx;
  }
  function noiseBurst(cutoff, dur, vol, q = 1.0) {
    if (!save.settings.sfx || vol <= 0.002) return;
    const ac = ensureAudio(); if (!ac || !noiseBuf) return;
    const t = ac.currentTime;
    const src = ac.createBufferSource(); src.buffer = noiseBuf;
    const flt = ac.createBiquadFilter(); flt.type = "lowpass"; flt.frequency.setValueAtTime(cutoff, t); flt.Q.value = q;
    const g = ac.createGain(); g.gain.setValueAtTime(vol, t); g.gain.exponentialRampToValueAtTime(0.001, t + dur);
    src.connect(flt); flt.connect(g); g.connect(ac.destination);
    src.start(t); src.stop(t + dur + 0.02);
  }
  function tone(freq, endFreq, dur, type, vol, delay = 0) {
    if (!save.settings.sfx || vol <= 0.002) return;
    const ac = ensureAudio(); if (!ac) return;
    const t = ac.currentTime + delay;
    const osc = ac.createOscillator(), g = ac.createGain();
    osc.type = type || "triangle";
    osc.frequency.setValueAtTime(freq, t);
    if (endFreq && endFreq !== freq) osc.frequency.exponentialRampToValueAtTime(Math.max(36, endFreq), t + dur);
    g.gain.setValueAtTime(vol, t); g.gain.exponentialRampToValueAtTime(0.001, t + dur);
    osc.connect(g); g.connect(ac.destination);
    osc.start(t); osc.stop(t + dur + 0.015);
  }
  const sfx = {
    shot: (wId = "falcon") => {
      const v = save.settings.gunVol / 100;
      if (wId === "shotgun") { noiseBurst(1800, 0.11, 0.09 * v, 0.7); tone(190, 55, 0.11, "sawtooth", 0.06 * v); }
      else if (wId === "arc") { tone(980, 280, 0.075, "square", 0.032 * v); tone(1480, 620, 0.055, "sine", 0.022 * v); }
      else if (wId === "vulcan") { noiseBurst(2400, 0.045, 0.05 * v, 1.2); tone(260, 110, 0.045, "triangle", 0.04 * v); }
      else { noiseBurst(2600, 0.055, 0.045 * v, 1.1); tone(540, 150, 0.055, "sawtooth", 0.03 * v); }
    },
    hit: () => { const v = save.settings.hitVol / 100; tone(320, 140, 0.045, "square", 0.022 * v); },
    clang: () => { const v = save.settings.hitVol / 100; tone(860, 520, 0.08, "triangle", 0.055 * v); noiseBurst(3200, 0.05, 0.03 * v, 2.2); },
    kill: () => { const v = save.settings.hitVol / 100; noiseBurst(900, 0.22, 0.11 * v, 0.8); tone(135, 44, 0.20, "sawtooth", 0.08 * v); tone(523, 880, 0.08, "triangle", 0.035 * v); },
    flip: () => { tone(523, 659, 0.11, "triangle", 0.075, 0); tone(659, 784, 0.11, "triangle", 0.075, 0.06); tone(784, 1318, 0.18, "sine", 0.085, 0.12); },
    gate: () => { tone(587, 880, 0.12, "triangle", 0.068); tone(880, 1175, 0.12, "sine", 0.045, 0.05); },
    bad:  () => { tone(240, 100, 0.20, "sawtooth", 0.08); noiseBurst(600, 0.14, 0.06); },
    dodge:() => { tone(740, 1480, 0.15, "sine", 0.08); tone(1108, 1760, 0.16, "triangle", 0.05, 0.06); },
    air:  () => { const v = save.settings.hitVol / 100; noiseBurst(1200, 0.45, 0.16 * v, 0.6); tone(190, 42, 0.44, "sawtooth", 0.12 * v); },
    click:() => tone(680, 520, 0.04, "sine", 0.04),
    card: () => { tone(523, 659, 0.12, "triangle", 0.08, 0); tone(659, 784, 0.12, "triangle", 0.08, 0.07); tone(784, 1046, 0.22, "triangle", 0.09, 0.14); },
    boss: () => { tone(165, 98, 0.36, "sawtooth", 0.11, 0); tone(147, 88, 0.42, "sawtooth", 0.11, 0.28); noiseBurst(500, 0.35, 0.08); },
    previewCombat: () => { sfx.shot("falcon"); setTimeout(() => sfx.shot("shotgun"), 140); setTimeout(() => sfx.kill(), 300); },
    previewBgm: () => { [220, 261.6, 329.6, 293.6, 329.6, 440].forEach((f, i) => tone(f, f * 1.01, 0.14, "triangle", 0.065 * (save.settings.bgmVol / 100 + 0.3), i * 0.12)); },
  };
  function syncBgm() {
    if (bgmTimer) { clearInterval(bgmTimer); bgmTimer = null; }
    if (!save.settings.bgm || save.settings.bgmVol <= 0 || isShowcase) return;
    const bass = [55,55,65.4,55, 73.4,55,82.4,65.4, 55,55,65.4,55, 87.3,82.4,73.4,65.4];
    const arp  = [220,261.6,329.6,440, 293.6,329.6,440,523.3, 220,261.6,329.6,392, 349.2,329.6,293.6,261.6];
    const stepMs = state.mode === "boss" ? 135 : 165;
    bgmTimer = setInterval(() => {
      if (!audioCtx || audioCtx.state !== "running" || !save.settings.bgm) return;
      if (state.mode !== "battle" && state.mode !== "boss") return;
      const i = bgmStep % 16; bgmStep++;
      const t = audioCtx.currentTime;
      const mv = save.settings.bgmVol / 100;
      const mul = state.mode === "boss" ? 1.12 : 1.0;
      // Bassline
      const bOsc = audioCtx.createOscillator(), bG = audioCtx.createGain();
      bOsc.type = "sawtooth"; bOsc.frequency.setValueAtTime(bass[i] * mul, t);
      const bFlt = audioCtx.createBiquadFilter(); bFlt.type = "lowpass"; bFlt.frequency.value = state.mode === "boss" ? 480 : 320;
      bG.gain.setValueAtTime(0.038 * mv, t); bG.gain.exponentialRampToValueAtTime(0.001, t + 0.13);
      bOsc.connect(bFlt); bFlt.connect(bG); bG.connect(audioCtx.destination); bOsc.start(t); bOsc.stop(t + 0.14);
      // Kick on 0, 4, 8, 12
      if (i % 4 === 0) {
        const kO = audioCtx.createOscillator(), kG = audioCtx.createGain();
        kO.frequency.setValueAtTime(125, t); kO.frequency.exponentialRampToValueAtTime(38, t + 0.09);
        kG.gain.setValueAtTime(0.075 * mv, t); kG.gain.exponentialRampToValueAtTime(0.001, t + 0.11);
        kO.connect(kG); kG.connect(audioCtx.destination); kO.start(t); kO.stop(t + 0.12);
      }
      // Subtle arpeggio lead
      if (i % 2 === 0 || state.mode === "boss") {
        const aO = audioCtx.createOscillator(), aG = audioCtx.createGain();
        aO.type = "triangle"; aO.frequency.setValueAtTime(arp[i] * mul, t);
        aG.gain.setValueAtTime(0.018 * mv, t); aG.gain.exponentialRampToValueAtTime(0.001, t + 0.12);
        aO.connect(aG); aG.connect(audioCtx.destination); aO.start(t); aO.stop(t + 0.13);
      }
      // Crisp hi-hat on off-beats
      if (i % 2 === 1 && noiseBuf) {
        const hS = audioCtx.createBufferSource(); hS.buffer = noiseBuf;
        const hF = audioCtx.createBiquadFilter(); hF.type = "highpass"; hF.frequency.value = 6500;
        const hG = audioCtx.createGain(); hG.gain.setValueAtTime(0.015 * mv, t); hG.gain.exponentialRampToValueAtTime(0.001, t + 0.03);
        hS.connect(hF); hF.connect(hG); hG.connect(audioCtx.destination); hS.start(t); hS.stop(t + 0.04);
      }
    }, stepMs);
  }

  // ========== GAME STATE ==========
  const BRIDGE_HALF_W = 4.95;
  const HERO_Z = 1.65;
  const BOSS_Z = -15.8;

  const state = {
    mode: "hangar", modal: null, accordionOpen: false,
    time: 0, runPhase: 0.45, scrollDist: 0, shake: 0, slowMo: 0,
    hurtAlpha: 0, dodgeAlpha: 0, muzzleFlash: 0, recoilKick: 0,
    keys: {}, dragging: false, lastPtrX: 0,
    run: null, enemies: [], enemyOrbs: [], mortars: [], gates: [],
    bullets: [], fx: [], arcs: [], particles: [], shockwaves: [],
    popups: [], jets: [], draftCards: [],
    freeReroll: true, rerollCost: 20, lastResult: null,
    hintText: "每击破 30 个敌人，超频并获得 1 积分", hintTimer: 0,
    nextGateDist: 28, nextWaveZ: -17, nextBossDist: 170, gateToggle: 0,
    boss: null, hudRefs: null, hudAccum: 0, droneLaserAccum: 0,
  };

  function makeNewRun() {
    const u = save.upgrades;
    const maxHp = 100 + u.hp * 12;
    return {
      hp: maxHp, maxHp, armor: u.armor, score: 0, dist: 0, elapsed: 0,
      kills: 0, ocKills: 0, ocTimer: 0, ocBonus: 0, combo: 0, comboTimer: 0,
      leftLeak: 0, rightLeak: 0, bosses: 0, squad: 1, drones: 0,
      bullets: 1 + u.ammo, dmgMul: 1.0 + u.atk * 0.08, rateMul: 1.0,
      pierce: 0, chain: 0, rangeBonus: 0, aoeRadius: 0, critChance: 0.05,
      magnetBonus: 0, shieldBurst: false, bulletSpeedMul: 1.0,
      weapon: "falcon", airPct: Math.min(100, 15 + u.air * 12),
      airChargeMul: 1.0, airDmgMul: 1.0, pendingMerits: 0, spentReroll: 0,
      heroX: 0, targetX: 0, sector: 1, cardsTaken: [], cardLevels: {},
    };
  }

  function applyPreviewState(sc) {
    const r = makeNewRun();
    if (sc === "boss" || sc === "cards") {
      r.hp = 124; r.maxHp = 124; r.armor = 2; r.score = 18420; r.dist = 216;
      r.kills = 74; r.squad = 32; r.drones = 2; r.bullets = 2; r.dmgMul = 1.45;
      r.rateMul = 1.25; r.rangeBonus = 5; r.airPct = 38; r.heroX = -1.35; r.targetX = -1.35;
      r.cardLevels = { chain: 2, split: 1, drones: 1 };
      state.run = r; state.mode = "boss";
      state.boss = {
        variant: 0, name: "铁轨重装首领 · 巨蟹号",
        hp: 6400, maxHp: 10000, turretL: 1600, turretR: 1600, turretMax: 2200,
        laserTimer: 1.4, laserLane: 0, laserActive: true, mortarTimer: 2.5, escortTimer: 5.0,
        z: BOSS_Z, flash: 0,
      };
      state.bullets = [
        { x: -1.05, z: -1.2, vx: 0.08, vz: -26, dmg: 12 },
        { x: -0.72, z: -4.8, vx: 0.08, vz: -26, dmg: 12 },
        { x: -0.42, z: -8.6, vx: 0.08, vz: -26, dmg: 12 },
        { x: -0.14, z: -12.2, vx: 0.08, vz: -26, dmg: 12 },
      ];
      state.jets = [{ x: -2.4, z: -6.5, t: 0 }, { x: 2.5, z: -4.8, t: 0 }];
      state.fx = [{ x: 4.15, y: 4.3, z: -15.4, r: 2.35, life: 1, maxLife: 1, big: true }];
      state.shockwaves = [{ x: 3.6, y: 3.8, z: -15.0, r: 2.8, color: [1, 0.85, 0.3], life: 0.8, maxLife: 1.0 }];
      state.arcs = [{ x1: -1.9, z1: -1.0, x2: -0.4, z2: -14.2, life: 0.2 }];
      state.particles = [
        { x: 3.4, y: 4.2, z: -15.0, vx: 2.2, vy: 3.0, vz: 1.0, sz: 0.28, col: [1,0.65,0.12], life: 0.8, maxLife: 1.0 },
        { x: 4.2, y: 4.5, z: -15.1, vx: -1.8, vy: 2.4, vz: 0.8, sz: 0.24, col: [0.95,0.3,0.1], life: 0.8, maxLife: 1.0 },
      ];
      state.hintText = "避开中央红色激光轨道 · 集火巨蟹号胸核";
      state.modal = sc === "cards" ? "cards" : null;
      state.draftCards = [CARDS[0], CARDS[1], CARDS[2]];
      state.freeReroll = true;
    } else if (sc === "floorgate") {
      r.hp = 124; r.maxHp = 124; r.armor = 2; r.score = 6240; r.dist = 148;
      r.elapsed = 24; r.kills = 42; r.ocKills = 30; r.ocTimer = 3.5; r.combo = 22;
      r.comboTimer = 3.0; r.bullets = 3; r.rateMul = 1.28; r.airPct = 44; r.heroX = 0.65; r.targetX = 0.65;
      r.drones = 2; r.weapon = "vulcan";
      state.run = r; state.mode = "battle"; state.boss = null; state.muzzleFlash = 0.08;
      state.gates = [
        { z: -5.8, style: "floor", side: -1, x0: -4.65, x1: -0.18, stat: "hp",  val: 20, label: "生命上限", color: "blue",  hits: 5, maxHits: 8, negative: false, passed: false },
        { z: -5.8, style: "floor", side: 1,  x0: 0.18,  x1: 4.65,  stat: "dmg", val: 35, label: "威力",     color: "green", hits: 7, maxHits: 8, negative: false, passed: false },
      ];
      state.enemies = [
        { x: -1.6, z: -13.0, kind: "heavy",   hp: 40, maxHp: 60, flash: 0 },
        { x:  0.0, z: -12.6, kind: "charger", hp: 20, maxHp: 20, flash: 0 },
        { x:  1.7, z: -13.4, kind: "spider",  hp: 20, maxHp: 20, flash: 0 },
        { x: -0.9, z: -15.4, kind: "spider",  hp: 20, maxHp: 20, flash: 0 },
        { x:  1.0, z: -15.2, kind: "box",     hp: 20, maxHp: 20, flash: 0 },
        { x:  0.0, z: -14.2, kind: "drone_e", hp: 25, maxHp: 25, flash: 0 },
      ];
      state.bullets = [{ x: 0.45, z: -2.2, vx: 0, vz: -28, dmg: 10 }, { x: 0.72, z: -5.5, vx: 0, vz: -28, dmg: 10 }, { x: 0.62, z: -9.8, vx: 0, vz: -28, dmg: 10 }];
      state.fx = [{ x: 0.0, y: 0.9, z: -12.2, r: 1.15, life: 1, maxLife: 1, big: false }];
      state.shockwaves = [{ x: 0.0, y: 0.12, z: -12.2, r: 1.9, color: [1, 0.8, 0.25], life: 0.7, maxLife: 1.0 }];
      state.hintText = "开场贯穿 · 射速提高 · 桥面光门实时切换";
      state.modal = null;
    } else if (sc === "battle" || sc === "pause") {
      r.hp = 124; r.maxHp = 124; r.armor = 2; r.score = 3875; r.dist = 116;
      r.elapsed = 18; r.kills = 26; r.ocKills = 30; r.ocTimer = 4.2; r.combo = 22;
      r.comboTimer = 3.0; r.bullets = 2; r.rateMul = 1.28; r.airPct = 44; r.heroX = -0.15; r.targetX = -0.15;
      state.run = r; state.mode = "battle"; state.boss = null; state.muzzleFlash = 0.06;
      state.gates = [
        { z: -6.2, style: "upright", side: -1, x0: -4.65, x1: -0.18, stat: "squad",  val: 4, label: "士兵", color: "blue",  hits: 6, maxHits: 8, negative: false, passed: false },
        { z: -6.2, style: "upright", side: 1,  x0: 0.18,  x1: 4.65,  stat: "bullet", val: 1, label: "子弹", color: "green", hits: 7, maxHits: 8, negative: false, passed: false },
      ];
      state.enemies = [
        { x: -1.1, z: -15.6, kind: "spider", hp: 20, maxHp: 20, flash: 0 },
        { x:  0.95, z: -15.6, kind: "box",   hp: 20, maxHp: 20, flash: 0 },
        { x: -1.75, z: -17.4, kind: "heavy", hp: 48, maxHp: 50, flash: 0 },
        { x: -0.55, z: -17.4, kind: "spider", hp: 20, maxHp: 20, flash: 0 },
        { x:  0.55, z: -17.4, kind: "charger", hp: 20, maxHp: 20, flash: 0 },
        { x:  1.75, z: -17.4, kind: "spider", hp: 20, maxHp: 20, flash: 0 },
        { x:  0.0,  z: -16.8, kind: "drone_e", hp: 25, maxHp: 25, flash: 0 },
        { x: -0.95, z: -19.2, kind: "spider", hp: 20, maxHp: 20, flash: 0 },
        { x:  1.05, z: -19.2, kind: "spider", hp: 20, maxHp: 20, flash: 0 },
      ];
      state.bullets = [
        { x: -0.22, z: -2.0, vx: 0, vz: -28, dmg: 10 }, { x: 0.16, z: -2.35, vx: 0, vz: -28, dmg: 10 },
        { x: -0.18, z: -6.4, vx: 0, vz: -28, dmg: 10 }, { x: 0.20, z: -6.9, vx: 0, vz: -28, dmg: 10 },
        { x: -0.14, z: -11.8, vx: 0, vz: -28, dmg: 10 }, { x: 0.16, z: -12.3, vx: 0, vz: -28, dmg: 10 },
      ];
      state.fx = [{ x: -0.12, y: 0.85, z: -15.0, r: 1.05, life: 1, maxLife: 1, big: false }];
      state.particles = [
        { x: 0.45, y: 0.9, z: 1.4, vx: 1.8, vy: 1.5, vz: 0.6, sz: 0.10, col: [1,0.82,0.28], life: 0.6, maxLife: 0.6 },
        { x: -0.2, y: 1.0, z: -14.8, vx: -1.4, vy: 2.2, vz: 0.5, sz: 0.18, col: [1,0.55,0.12], life: 0.6, maxLife: 0.6 },
      ];
      state.shockwaves = [{ x: -0.12, y: 0.12, z: -15.0, r: 1.75, color: [1,0.82,0.28], life: 0.7, maxLife: 1.0 }];
      state.hintText = "每击破 30 个敌人，超频并获得 1 积分";
      state.modal = sc === "pause" ? "pause" : null;
    } else {
      state.mode = "hangar"; state.run = r;
      state.modal = (sc === "hangar" || sc === "home") ? null : sc;
    }
    if (isShowcase) {
      save.merits = 3480; save.totalMerits = 3480; save.runs = 3;
      save.bestScore = 33305; save.bestBosses = 3; save.bestTime = 98;
      save.upgrades = { ammo: 1, hp: 2, atk: 2, armor: 5, air: 1 };
    }
  }

  // ========== FX & SIMULATION HELPERS ==========
  function showHint(text, dur = 2.6) { state.hintText = text; state.hintTimer = dur; }
  function addPopup(text, x, y, z, color = "#fde047", big = false) {
    state.popups.push({ text, x, y, z, color, life: 0.95, maxLife: 0.95, big });
  }
  function spawnExplosion(x, y, z, r = 1.0, big = false) {
    state.fx.push({ x, y, z, r, life: big ? 0.55 : 0.34, maxLife: big ? 0.55 : 0.34, big });
    state.shockwaves.push({ x, y: Math.max(0.10, y * 0.25), z, r: r * 1.9, color: big ? [1, 0.80, 0.28] : [1, 0.62, 0.22], life: big ? 0.48 : 0.30, maxLife: big ? 0.48 : 0.30 });
    const count = big ? 12 : 6;
    for (let i = 0; i < count; i++) {
      if (state.particles.length > 90) break;
      const a = Math.random() * Math.PI * 2, spd = (big ? 4.5 : 2.6) * (0.4 + Math.random() * 0.8);
      state.particles.push({
        x, y: y + 0.1, z,
        vx: Math.cos(a) * spd, vy: 1.8 + Math.random() * (big ? 4.2 : 2.4), vz: Math.sin(a) * spd * 0.5,
        sz: (big ? 0.22 : 0.14) * (0.7 + Math.random() * 0.7),
        col: i % 3 === 0 ? [1, 0.84, 0.28] : (i % 3 === 1 ? [0.95, 0.24, 0.14] : [0.24, 0.26, 0.32]),
        life: 0.42 + Math.random() * 0.32, maxLife: 0.74, grav: 11,
      });
    }
  }
  function spawnSparks(x, y, z, col = [1, 0.88, 0.36], n = 3) {
    for (let i = 0; i < n; i++) {
      if (state.particles.length > 90) break;
      state.particles.push({
        x, y, z, vx: (Math.random() - 0.5) * 4.2, vy: 1.2 + Math.random() * 2.5, vz: 1.0 + Math.random() * 2.2,
        sz: 0.10, col, life: 0.22 + Math.random() * 0.12, maxLife: 0.34, grav: 9,
      });
    }
  }
  function spawnShellCasing(x, z) {
    if (state.particles.length > 90) return;
    state.particles.push({
      x: x + 0.65, y: 1.02, z: z - 0.25,
      vx: 2.2 + Math.random() * 1.1, vy: 2.4 + Math.random() * 0.8, vz: 0.8 + Math.random() * 0.6,
      sz: 0.08, col: [0.98, 0.82, 0.26], life: 0.46, maxLife: 0.46, grav: 12,
    });
  }

  function startRun(fromResume = false) {
    ensureAudio(); sfx.click();
    if (fromResume && save.pausedRun) {
      state.run = { ...makeNewRun(), ...save.pausedRun };
      save.pausedRun = null; persist();
    } else {
      state.run = makeNewRun(); save.pausedRun = null; persist();
    }
    state.mode = "battle"; state.modal = null;
    state.enemies = []; state.enemyOrbs = []; state.mortars = []; state.gates = [];
    state.bullets = []; state.fx = []; state.arcs = []; state.particles = [];
    state.shockwaves = []; state.popups = []; state.jets = [];
    state.boss = null; state.gateToggle = 0;
    state.nextGateDist = state.run.dist + 22;
    state.nextWaveZ = -18;
    state.nextBossDist = Math.max(state.run.dist + 120, 170 * state.run.sector);
    showHint("左右拖动或 A / D 横移 · 射击红门可翻绿", 4.0);
    spawnGatePair(-20);
    spawnEnemyWave(-29);
    syncBgm(); rebuildHUD();
  }

  function spawnGatePair(z) {
    const style = (state.gateToggle++ % 2 === 0) ? "upright" : "floor";
    const roll = Math.random();
    const posPool = [
      { stat: "squad",  val: 3 + Math.floor(Math.random() * 4), label: "士兵" },
      { stat: "bullet", val: 1, label: "子弹" },
      { stat: "rate",   val: 20, label: "射速" },
      { stat: "dmg",    val: 25, label: "威力" },
      { stat: "hp",     val: 25, label: "生命上限" },
      { stat: "armor",  val: 1, label: "护甲" },
      { stat: "air",    val: 28, label: "火力充能" },
    ];
    const negPool = [
      { stat: "squad", val: -4, flipVal: 4, label: "士兵" },
      { stat: "rate",  val: -15, flipVal: 20, label: "射速" },
      { stat: "dmg",   val: -15, flipVal: 25, label: "威力" },
    ];
    const pickPos = () => posPool[Math.floor(Math.random() * posPool.length)];
    const makeGate = (side, spec, isNeg) => ({
      z, style, side,
      x0: side < 0 ? -4.65 : 0.18, x1: side < 0 ? -0.18 : 4.65,
      stat: spec.stat, val: spec.val, flipVal: spec.flipVal || Math.abs(spec.val),
      label: spec.label, color: isNeg ? "red" : (side < 0 ? "blue" : "green"),
      hits: isNeg ? 0 : 4, maxHits: 8, negative: isNeg, passed: false,
    });
    const leftNeg = style === "upright" && roll < 0.34;
    const rightNeg = style === "upright" && roll >= 0.34 && roll < 0.62;
    state.gates.push(makeGate(-1, leftNeg ? negPool[Math.floor(Math.random() * negPool.length)] : pickPos(), leftNeg));
    state.gates.push(makeGate(1,  rightNeg ? negPool[Math.floor(Math.random() * negPool.length)] : pickPos(), rightNeg));
  }

  function spawnEnemyWave(z) {
    const sec = state.run ? state.run.sector : 1;
    const baseHp = 18 + (sec - 1) * 14 + Math.floor((state.run?.dist || 0) / 80) * 6;
    const cols = 3 + Math.min(3, Math.floor(Math.random() * 2 + (sec > 1 ? 1 : 0)));
    const rows = 2 + Math.min(2, Math.floor(sec / 2));
    for (let ri = 0; ri < rows; ri++) {
      for (let ci = 0; ci < cols; ci++) {
        const span = Math.min(3.7, 1.0 + cols * 0.62);
        const x = cols === 1 ? 0 : -span + (span * 2 * ci) / (cols - 1) + (Math.random() - 0.5) * 0.35;
        const rz = z - ri * 2.1 + (Math.random() - 0.5) * 0.3;
        const p = Math.random();
        let kind = "spider", hp = baseHp;
        if (p < 0.14) { kind = "box"; hp = baseHp * 1.4; }
        else if (p < 0.28 && ri === rows - 1) { kind = "drone_e"; hp = baseHp * 1.25; }
        else if (p < 0.42 && ri === 0) { kind = "charger"; hp = baseHp * 0.9; }
        else if (p < 0.56 && (sec >= 2 || ri === rows - 1)) { kind = "heavy"; hp = baseHp * 2.6; }
        state.enemies.push({ x, z: rz, kind, hp, maxHp: hp, flash: 0, fireTimer: 1.5 + Math.random() * 1.5, dashLane: x });
      }
    }
  }

  function spawnBoss() {
    const r = state.run;
    const tier = r.bosses + 1;
    const variant = (tier - 1) % 3;
    const maxHp = Math.round(9000 * Math.pow(1.48, tier - 1));
    const names = ["铁轨重装首领 · 巨蟹号", "苍港炮台主舰 · 铁砧号", "赤穹机甲皇 · 断浪号"];
    state.mode = "boss"; state.gates = []; state.enemies = []; state.enemyOrbs = []; state.mortars = [];
    state.boss = {
      variant, name: names[variant], hp: maxHp, maxHp,
      turretL: Math.round(maxHp * 0.22), turretR: Math.round(maxHp * 0.22), turretMax: Math.round(maxHp * 0.22),
      laserTimer: 2.1, laserLane: 0, laserActive: false,
      mortarTimer: variant >= 1 ? 2.6 : 99, escortTimer: 5.5,
      z: BOSS_Z, flash: 0,
    };
    sfx.boss();
    showHint(`首领【${names[variant]}】降临！避开红色激光与落点圈`, 4.5);
    bgCoast.className = "boss";
    syncBgm(); rebuildHUD();
  }

  function triggerAirstrike() {
    const r = state.run;
    if (!r || r.airPct < 100 || state.modal) return;
    r.airPct = 0; state.shake = Math.max(state.shake, 0.52); sfx.air();
    state.jets.push({ x: -2.1, z: 12, t: 0 }, { x: 2.1, z: 14, t: 0 });
    const dmg = Math.round(2400 * r.airDmgMul);
    if (state.boss) {
      damageBoss(dmg, true);
      addPopup(`火力支援命中 -${dmg.toLocaleString()}!`, 2.0, 4.6, BOSS_Z, "#fbbf24", true);
      spawnExplosion(0, 3.8, BOSS_Z + 1.0, 2.5, true);
      spawnExplosion(-2.8, 4.2, BOSS_Z, 1.9, true);
      spawnExplosion(2.8, 4.0, BOSS_Z, 1.9, true);
    }
    state.enemyOrbs = []; state.mortars = [];
    state.enemies.forEach(e => { spawnExplosion(e.x, 0.9, e.z, 1.2, false); onEnemyKilled(e); });
    state.enemies = [];
    showHint("火力支援编队完成地毯式轰炸！", 2.4);
  }

  function onEnemyKilled(e) {
    const r = state.run;
    const pts = e.kind === "heavy" ? 280 : (e.kind === "box" ? 180 : (e.kind === "drone_e" ? 220 : 100));
    r.kills++; r.combo++; r.comboTimer = 3.0;
    const mul = 1 + Math.min(r.combo, 40) * 0.02 + r.magnetBonus;
    r.score += Math.round(pts * mul);
    r.airPct = Math.min(100, r.airPct + (e.kind === "heavy" ? 5.5 : 2.3) * r.airChargeMul);
    r.ocKills++;
    if (r.ocKills >= 30) {
      r.ocKills -= 30;
      r.ocTimer = Math.max(r.ocTimer, 5.0 + r.ocBonus);
      r.pendingMerits += 1;
      addPopup("超频! +1积分", r.heroX, 2.6, HERO_Z - 1.2, "#fde047", true);
      showHint("超频启动！射速大幅提升 · +1 积分", 2.8);
      sfx.flip();
    }
    if (e.kind === "box") {
      if (Math.random() < 0.65) { r.armor = Math.min(5, r.armor + 1); addPopup("补给 +1护甲", e.x, 1.3, e.z, "#67e8f9"); }
      else { r.hp = Math.min(r.maxHp, r.hp + 20); addPopup("补给 +20生命", e.x, 1.3, e.z, "#4ade80"); }
    }
    spawnExplosion(e.x, 0.75, e.z, e.kind === "heavy" ? 1.5 : 0.95, e.kind === "heavy");
    sfx.kill();
  }

  function applyGate(g) {
    const r = state.run; if (g.passed) return; g.passed = true;
    const val = g.val;
    if (g.negative) {
      sfx.bad(); showHint(`触碰减益门：${g.label} ${val}`, 2.0);
      if (g.stat === "squad") r.squad = Math.max(1, r.squad + val);
      else if (g.stat === "rate") r.rateMul = Math.max(0.65, r.rateMul + val / 100);
      else if (g.stat === "dmg") r.dmgMul = Math.max(0.7, r.dmgMul + val / 100);
      return;
    }
    sfx.gate(); r.score += Math.round(120 * (1 + r.magnetBonus));
    r.pendingMerits += 1; r.combo++; r.comboTimer = 3.0;
    state.shockwaves.push({ x: r.heroX, y: 0.14, z: HERO_Z, r: 2.2, color: [0.18, 0.96, 0.62], life: 0.35, maxLife: 0.35 });
    if (g.stat === "squad") { r.squad += val; addPopup(`士兵 +${val}`, r.heroX, 2.3, HERO_Z - 0.5, "#67e8f9"); }
    else if (g.stat === "bullet") { r.bullets = Math.min(9, r.bullets + val); addPopup(`子弹 +${val}`, r.heroX, 2.3, HERO_Z - 0.5, "#4ade80"); }
    else if (g.stat === "rate") { r.rateMul += val / 100; addPopup(`射速 +${val}%`, r.heroX, 2.3, HERO_Z - 0.5, "#fde047"); }
    else if (g.stat === "dmg") { r.dmgMul += val / 100; addPopup(`威力 +${val}%`, r.heroX, 2.3, HERO_Z - 0.5, "#fb923c"); }
    else if (g.stat === "hp") { r.maxHp += val; r.hp = Math.min(r.maxHp, r.hp + val); addPopup(`生命 +${val}`, r.heroX, 2.3, HERO_Z - 0.5, "#4ade80"); }
    else if (g.stat === "armor") { r.armor = Math.min(5, r.armor + val); addPopup(`护甲 +${val}`, r.heroX, 2.3, HERO_Z - 0.5, "#67e8f9"); }
    else if (g.stat === "air") { r.airPct = Math.min(100, r.airPct + val); addPopup(`充能 +${val}%`, r.heroX, 2.3, HERO_Z - 0.5, "#fde047"); }
    showHint(`精准过门：${g.label} +${val} · 积分 +1`, 1.8);
  }

  function triggerExtremeDodge(label = "极限闪避 +250") {
    state.run.score += 250; state.slowMo = 0.25; state.dodgeAlpha = 0.65;
    addPopup(label, state.run.heroX, 2.4, HERO_Z, "#67e8f9", true);
    showHint("极限闪避！获得 +250 分", 1.8); sfx.dodge();
  }

  function damagePlayer(amount) {
    const r = state.run; if (!r || state.modal) return;
    if (r.armor > 0) {
      r.armor--; state.shake = 0.28; state.hurtAlpha = 0.52;
      addPopup("护盾抵伤!", r.heroX, 2.2, HERO_Z, "#67e8f9"); sfx.clang();
      if (r.shieldBurst) {
        state.shockwaves.push({ x: r.heroX, y: 0.2, z: HERO_Z, r: 5.8, color: [0.38, 0.90, 1.0], life: 0.45, maxLife: 0.45 });
        state.enemies = state.enemies.filter(e => {
          if (e.z > HERO_Z - 5.5) { onEnemyKilled(e); return false; }
          return true;
        });
      }
      return;
    }
    r.hp = Math.max(0, r.hp - amount); state.shake = 0.38; state.hurtAlpha = 0.85; sfx.bad();
    if (r.hp <= 0) settleRun();
  }

  function damageBoss(dmg, isAir = false) {
    const b = state.boss; if (!b) return;
    b.hp = Math.max(0, b.hp - dmg); b.flash = 0.12;
    state.run.score += Math.round(dmg * (isAir ? 0.6 : 0.25));
    if (b.hp <= 0) {
      const r = state.run; r.bosses++; r.sector++;
      r.pendingMerits += 15 + r.bosses * 5; r.score += 2500 * r.bosses;
      spawnExplosion(0, 3.6, BOSS_Z, 3.2, true);
      spawnExplosion(-3, 4.8, BOSS_Z + 1, 2.2, true);
      spawnExplosion(3, 4.5, BOSS_Z + 1, 2.2, true);
      state.shake = 0.72; state.boss = null; state.enemyOrbs = []; state.mortars = [];
      sfx.card(); openCardDraft();
    }
  }

  function openCardDraft() {
    state.draftCards = [...CARDS].sort(() => Math.random() - 0.5).slice(0, 3);
    state.freeReroll = true; state.modal = "cards";
    if (state.run) { save.pausedRun = { ...state.run }; persist(); }
    rebuildHUD();
  }

  function settleRun() {
    const r = state.run, banked = r.pendingMerits;
    save.merits += banked; save.totalMerits += banked; save.runs++;
    const isNewBest = r.score > save.bestScore;
    if (isNewBest) save.bestScore = r.score;
    if (r.bosses > save.bestBosses) save.bestBosses = r.bosses;
    if (r.dist > save.bestDist) save.bestDist = Math.floor(r.dist);
    if (r.elapsed > save.bestTime) save.bestTime = Math.floor(r.elapsed);
    if (r.score > 0) {
      save.localScores.push({ name: save.nick || "我", score: r.score, me: true });
      save.localScores.sort((a, b) => b.score - a.score);
      save.localScores = save.localScores.slice(0, 10);
    }
    save.pausedRun = null; persist();
    state.lastResult = { score: r.score, dist: Math.floor(r.dist), kills: r.kills, bosses: r.bosses, banked, isNewBest, elapsed: Math.floor(r.elapsed) };
    state.modal = "gameover"; rebuildHUD();
  }

  let fireAccum = 0;
  function stepSim(dt) {
    if ((state.mode !== "battle" && state.mode !== "boss") || state.modal) return;
    const r = state.run; if (!r) return;
    const effDt = state.slowMo > 0 ? dt * 0.42 : dt;
    state.slowMo = Math.max(0, state.slowMo - dt);
    state.time += effDt; r.elapsed += dt;
    state.runPhase += effDt * (state.mode === "boss" ? 1.0 : 1.38);
    state.shake = Math.max(0, state.shake - dt * 1.7);
    state.hurtAlpha = Math.max(0, state.hurtAlpha - dt * 2.4);
    state.dodgeAlpha = Math.max(0, state.dodgeAlpha - dt * 2.6);
    state.muzzleFlash = Math.max(0, state.muzzleFlash - dt);
    state.recoilKick = Math.max(0, state.recoilKick - dt * 6.5);
    if (r.comboTimer > 0) { r.comboTimer -= dt; if (r.comboTimer <= 0) r.combo = 0; }
    if (r.ocTimer > 0) r.ocTimer = Math.max(0, r.ocTimer - dt);
    if (state.hintTimer > 0) {
      state.hintTimer -= dt;
      if (state.hintTimer <= 0) state.hintText = state.boss ? "避开红色激光轨与落点圈 · 集火首领弱点" : "每击破 30 个敌人，超频并获得 1 积分";
    }

    let steer = 0;
    if (state.keys["ArrowLeft"] || state.keys["KeyA"]) steer -= 1;
    if (state.keys["ArrowRight"] || state.keys["KeyD"]) steer += 1;
    const sens = save.settings.sens / 100;
    if (steer !== 0) r.targetX = Math.max(-3.9, Math.min(3.9, r.targetX + steer * 7.8 * sens * dt));
    r.heroX += (r.targetX - r.heroX) * Math.min(1, effDt * 14);

    // Horizontal parallax handled inside opaque WebGL2 backdrop pass (zero CSS layer thrashing)

    const fwdSpeed = state.mode === "boss" ? 1.6 : 6.4;
    state.scrollDist += fwdSpeed * effDt;
    r.dist += fwdSpeed * effDt * 1.15;
    r.airPct = Math.min(100, r.airPct + 1.8 * r.airChargeMul * effDt);

    // Auto-fire
    const wep = WEAPONS[r.weapon] || WEAPONS.falcon;
    const ocMul = r.ocTimer > 0 ? 1.38 : 1.0;
    const rate = wep.baseRate * r.rateMul * ocMul;
    fireAccum += effDt;
    if (fireAccum >= 1 / rate) {
      fireAccum -= 1 / rate;
      state.muzzleFlash = 0.055; state.recoilKick = 0.16;
      spawnShellCasing(r.heroX, state.mode === "boss" ? 2.15 : HERO_Z);
      const n = r.bullets;
      const baseDmg = 10 * wep.dmgMul * r.dmgMul * (1 + Math.min(r.squad, 30) * 0.045);
      let aimVx = 0;
      if (save.settings.autoAim) {
        if (state.boss) aimVx = (0 - r.heroX) * 1.6;
        else if (state.enemies.length) {
          let best = state.enemies[0];
          for (const e of state.enemies) if (e.z > best.z) best = e;
          aimVx = Math.max(-3.6, Math.min(3.6, (best.x - r.heroX) * 1.4));
        }
      }
      for (let i = 0; i < n; i++) {
        const off = n === 1 ? 0 : (i / (n - 1) - 0.5) * Math.min(1.6, 0.28 * n);
        state.bullets.push({
          x: r.heroX + off * 0.55, z: (state.mode === "boss" ? 2.15 : HERO_Z) - 1.0,
          vx: off * wep.spread * 8 + aimVx, vz: -30 * r.bulletSpeedMul,
          dmg: baseDmg, pierce: wep.pierce + r.pierce, color: wep.color, em: wep.em,
        });
      }
      sfx.shot(r.weapon);
    }

    // Orbiting drones homing laser assist
    if (r.drones > 0) {
      state.droneLaserAccum += effDt;
      if (state.droneLaserAccum >= 0.85) {
        state.droneLaserAccum = 0;
        const dDmg = 16 * r.dmgMul * r.drones;
        if (state.boss) {
          damageBoss(dDmg, false);
          state.arcs.push({ x1: r.heroX - 1.9, z1: 2.15, x2: 0, z2: BOSS_Z + 1.0, life: 0.14 });
        } else if (state.enemies.length) {
          const e = state.enemies[0];
          e.hp -= dDmg; e.flash = 0.08;
          state.arcs.push({ x1: r.heroX + 1.9, z1: HERO_Z, x2: e.x, z2: e.z, life: 0.14 });
          if (e.hp <= 0) { onEnemyKilled(e); state.enemies.shift(); }
        }
      }
    }

    // Move bullets & collisions
    const maxRangeZ = HERO_Z - (wep.range + r.rangeBonus) * 1.4;
    for (let i = state.bullets.length - 1; i >= 0; i--) {
      const b = state.bullets[i];
      b.x += b.vx * effDt; b.z += b.vz * effDt;
      let hit = false;

      for (const g of state.gates) {
        if (!g.passed && Math.abs(b.z - g.z) < 0.7 && b.x >= g.x0 && b.x <= g.x1) {
          if (g.negative) {
            g.hits++; spawnSparks(b.x, 1.3, g.z, [1, 0.45, 0.5], 2); sfx.hit();
            if (g.hits >= g.maxHits) {
              g.negative = false; g.val = g.flipVal; g.color = "green"; g.hits = g.maxHits;
              state.shockwaves.push({ x: (g.x0+g.x1)*0.5, y: 0.16, z: g.z, r: 2.8, color: [0.18, 0.96, 0.62], life: 0.36, maxLife: 0.36 });
              addPopup(`翻转成功 +${g.val}!`, (g.x0 + g.x1) * 0.5, 2.7, g.z, "#22f59e", true);
              showHint(`红门翻转成功！${g.label} +${g.val}`, 2.0); sfx.flip();
            }
            hit = true; break;
          } else if (g.hits < g.maxHits) g.hits = Math.min(g.maxHits, g.hits + 0.35);
        }
      }

      if (!hit) {
        for (let ei = state.enemies.length - 1; ei >= 0; ei--) {
          const e = state.enemies[ei];
          if (Math.abs(b.z - e.z) < 0.95 && Math.abs(b.x - e.x) < (e.kind === "heavy" ? 0.95 : 0.78)) {
            const isCrit = Math.random() < r.critChance;
            const dmg = isCrit ? b.dmg * 1.8 : b.dmg;
            e.hp -= dmg; e.flash = 0.08;
            spawnSparks(b.x, 0.85, e.z, isCrit ? [1, 0.92, 0.2] : [1, 0.68, 0.2], isCrit ? 4 : 2);
            if (e.kind === "heavy" && e.hp > e.maxHp * 0.5) sfx.clang(); else sfx.hit();
            if (isCrit && Math.random() < 0.4) addPopup(`暴击 ${Math.round(dmg)}`, e.x, 1.5, e.z, "#fde047");
            if (r.aoeRadius > 0) {
              state.shockwaves.push({ x: e.x, y: 0.14, z: e.z, r: r.aoeRadius, color: [1, 0.55, 0.18], life: 0.22, maxLife: 0.22 });
              for (const o of state.enemies) if (o !== e && Math.hypot(o.x - e.x, o.z - e.z) < r.aoeRadius) o.hp -= dmg * 0.55;
            }
            if (r.chain > 0 && state.enemies.length > 1) {
              const tgt = state.enemies.find(o => o !== e && Math.hypot(o.x - e.x, o.z - e.z) < 4.5);
              if (tgt) { tgt.hp -= dmg * 0.55; state.arcs.push({ x1: e.x, z1: e.z, x2: tgt.x, z2: tgt.z, life: 0.14 }); }
            }
            if (e.hp <= 0) { onEnemyKilled(e); state.enemies.splice(ei, 1); }
            b.pierce--; if (b.pierce <= 0) { hit = true; break; }
          }
        }
      }

      if (!hit && state.boss && b.z <= BOSS_Z + 2.1 && b.z >= BOSS_Z - 2.1 && Math.abs(b.x) <= 4.35) {
        const bs = state.boss, isCrit = Math.random() < r.critChance;
        let dmg = isCrit ? b.dmg * 1.8 : b.dmg;
        if (b.x < -1.5 && bs.turretL > 0) { bs.turretL = Math.max(0, bs.turretL - dmg); dmg *= 1.35; if (bs.turretL === 0) { addPopup("左炮台摧毁!", -2.3, 6.2, BOSS_Z, "#fde047", true); spawnExplosion(-2.3, 5.8, BOSS_Z, 1.8, true); } }
        else if (b.x > 1.5 && bs.turretR > 0) { bs.turretR = Math.max(0, bs.turretR - dmg); dmg *= 1.35; if (bs.turretR === 0) { addPopup("右炮台摧毁!", 2.3, 6.2, BOSS_Z, "#fde047", true); spawnExplosion(2.3, 5.8, BOSS_Z, 1.8, true); } }
        spawnSparks(b.x, 3.3, BOSS_Z + 1.2, isCrit ? [1, 0.92, 0.2] : [0.45, 0.92, 1], 3);
        damageBoss(dmg, false);
        hit = true;
      }

      if (hit || b.z < maxRangeZ || b.z > 10 || Math.abs(b.x) > 7) state.bullets.splice(i, 1);
    }

    // Spawning
    if (state.mode === "battle") {
      if (r.dist >= state.nextBossDist) { spawnBoss(); return; }
      if (r.dist >= state.nextGateDist) { spawnGatePair(-36); state.nextGateDist = r.dist + 26; }
      state.nextWaveZ += fwdSpeed * effDt;
      if (state.nextWaveZ >= -11) { spawnEnemyWave(-34); state.nextWaveZ = -21; }
    }

    // Advance gates (magnet bonus widens pickup edge slightly)
    const magPad = r.magnetBonus > 0 ? 0.55 : 0.0;
    for (let i = state.gates.length - 1; i >= 0; i--) {
      const g = state.gates[i]; g.z += fwdSpeed * effDt;
      if (!g.passed && g.z >= HERO_Z - 0.15) {
        const inLane = (g.side < 0 && r.heroX < magPad) || (g.side > 0 && r.heroX >= -magPad);
        if (inLane) applyGate(g); else g.passed = true;
      }
      if (g.z > 9) state.gates.splice(i, 1);
    }

    // Advance enemies + drone_e plasma orbs
    for (let i = state.enemies.length - 1; i >= 0; i--) {
      const e = state.enemies[i];
      const spd = e.kind === "charger" ? fwdSpeed + 5.2 : (e.kind === "drone_e" ? fwdSpeed * 0.72 : fwdSpeed + 2.1);
      e.z += spd * effDt;
      e.flash = Math.max(0, e.flash - dt);
      if (e.kind === "drone_e" && e.z > -24 && e.z < -4) {
        e.fireTimer -= effDt;
        if (e.fireTimer <= 0) {
          e.fireTimer = 2.6;
          state.enemyOrbs.push({ x: e.x, z: e.z + 0.6, vx: (r.heroX - e.x) * 0.15, vz: 10.5 });
        }
      }
      if (e.z >= HERO_Z - 0.35 && Math.abs(e.x - r.heroX) < 0.85) {
        damagePlayer(e.kind === "heavy" ? 28 : 16);
        spawnExplosion(e.x, 0.7, e.z, 0.9, false); state.enemies.splice(i, 1);
      } else if (e.kind === "charger" && e.z >= HERO_Z - 0.25 && e.z <= HERO_Z + 0.45 && Math.abs(e.x - r.heroX) < 1.8 && !e.dodged) {
        e.dodged = true; triggerExtremeDodge();
      } else if (e.z > HERO_Z + 1.6) {
        if (e.x < 0) { r.leftLeak++; if (r.leftLeak >= 10) { r.leftLeak = 0; damagePlayer(22); showHint("左路突破！承受防线冲击", 2.0); } }
        else { r.rightLeak++; if (r.rightLeak >= 10) { r.rightLeak = 0; damagePlayer(22); showHint("右路突破！承受防线冲击", 2.0); } }
        state.enemies.splice(i, 1);
      }
    }

    // Enemy plasma orbs
    for (let i = state.enemyOrbs.length - 1; i >= 0; i--) {
      const o = state.enemyOrbs[i];
      o.x += o.vx * effDt; o.z += o.vz * effDt;
      if (Math.abs(o.z - HERO_Z) < 0.5 && Math.abs(o.x - r.heroX) < 0.75) {
        damagePlayer(14); state.enemyOrbs.splice(i, 1);
      } else if (o.z > HERO_Z + 2.0) state.enemyOrbs.splice(i, 1);
    }

    // Boss laser, mortar & smoke from destroyed turrets
    if (state.boss) {
      const bs = state.boss;
      bs.flash = Math.max(0, bs.flash - dt);
      const enrage = bs.hp / bs.maxHp < 0.4 ? 1.35 : 1.0;
      if ((bs.turretL <= 0 || bs.turretR <= 0) && Math.random() < 0.14 && state.particles.length < 90) {
        const sx = bs.turretL <= 0 ? -2.28 : 2.28;
        state.particles.push({ x: sx + (Math.random()-0.5)*0.4, y: 6.1, z: BOSS_Z, vx: (Math.random()-0.5)*0.6, vy: 2.2, vz: 0, sz: 0.34, col: [0.22,0.24,0.28], life: 0.75, maxLife: 0.75, grav: -1.5 });
      }
      bs.laserTimer -= effDt * enrage;
      if (bs.laserTimer <= 0) {
        if (!bs.laserActive) {
          bs.laserActive = true; bs.laserTimer = 1.55;
          const lc = bs.laserLane * 2.2;
          if (Math.abs(r.heroX - lc) < 1.15) damagePlayer(26);
          else if (Math.abs(r.heroX - lc) < 2.25) triggerExtremeDodge();
        } else {
          bs.laserActive = false; bs.laserLane = [-1, 0, 1][Math.floor(Math.random() * 3)]; bs.laserTimer = 2.3;
        }
      }
      if (bs.variant >= 1) {
        bs.mortarTimer -= effDt * enrage;
        if (bs.mortarTimer <= 0) {
          bs.mortarTimer = bs.variant >= 2 ? 2.4 : 3.2;
          state.mortars.push({ x: Math.max(-3.6, Math.min(3.6, r.heroX + (Math.random()-0.5)*1.4)), z: 2.15, life: 1.55, maxLife: 1.55 });
        }
      }
      bs.escortTimer -= effDt;
      if (bs.escortTimer <= 0) {
        bs.escortTimer = 7.5;
        state.enemies.push({ x: -2.4, z: BOSS_Z + 2.8, kind: "spider", hp: 28, maxHp: 28, flash: 0 });
        state.enemies.push({ x:  2.4, z: BOSS_Z + 2.8, kind: "spider", hp: 28, maxHp: 28, flash: 0 });
      }
    }

    // Mortars
    for (let i = state.mortars.length - 1; i >= 0; i--) {
      const m = state.mortars[i]; m.life -= effDt;
      if (m.life <= 0) {
        spawnExplosion(m.x, 0.6, m.z, 1.8, true);
        if (Math.abs(r.heroX - m.x) < 1.45) damagePlayer(22);
        else if (Math.abs(r.heroX - m.x) < 2.5) triggerExtremeDodge();
        state.mortars.splice(i, 1);
      }
    }

    // Particles / FX / shockwaves / arcs / popups / jets
    for (let i = state.particles.length - 1; i >= 0; i--) {
      const p = state.particles[i]; p.life -= dt;
      p.x += p.vx * dt; p.y += p.vy * dt; p.z += p.vz * dt;
      p.vy -= (p.grav ?? 10) * dt;
      if (p.y < 0.08 && p.vy < 0) { p.y = 0.08; p.vy *= -0.35; }
      if (p.life <= 0) state.particles.splice(i, 1);
    }
    for (let i = state.shockwaves.length - 1; i >= 0; i--) { state.shockwaves[i].life -= dt; if (state.shockwaves[i].life <= 0) state.shockwaves.splice(i, 1); }
    for (let i = state.fx.length - 1; i >= 0; i--) { state.fx[i].life -= dt; if (state.fx[i].life <= 0) state.fx.splice(i, 1); }
    for (let i = state.arcs.length - 1; i >= 0; i--) { state.arcs[i].life -= dt; if (state.arcs[i].life <= 0) state.arcs.splice(i, 1); }
    for (let i = state.popups.length - 1; i >= 0; i--) { const p = state.popups[i]; p.life -= dt; p.y += dt * 1.4; if (p.life <= 0) state.popups.splice(i, 1); }
    for (let i = state.jets.length - 1; i >= 0; i--) { state.jets[i].z -= effDt * 42; if (state.jets[i].z < -40) state.jets.splice(i, 1); }
  }

  // ========== HUD BUILDERS (Preserves approved v6 layouts 1:1) ==========
  function buildMergedBoard() {
    const combined = [...DEFAULT_BOARD, ...(save.localScores || [])];
    if (isShowcase) return DEFAULT_BOARD.map((x, i) => ({ ...x, score: [41511832,33878540,32240434,19641612,16689972,16305361,16174050,15893538,15476893,13748612][i] }));
    combined.sort((a, b) => b.score - a.score); return combined.slice(0, 10);
  }
  function renderHomeHTML() {
    const ranks = buildMergedBoard();
    const hasResume = !isShowcase && Boolean(save.pausedRun);
    return `
      <div class="home-top-left">
        <div class="home-profile steel-box" id="btnNick">
          <div class="avatar-sq" style="width:42px;height:42px">${SVG.avatar}</div>
          <div><div class="home-prof-name">${escapeHtml(save.nick || "输入昵称")} ${SVG.edit}</div><div class="home-prof-pts">${SVG.star} ${save.merits.toLocaleString()} 积分</div></div>
        </div>
        ${!isShowcase && window.GatefrontHost ? `<button class="home-back-lib" id="btnExitLib">← 游戏库</button>` : ""}
      </div>
      <div class="home-top-right">
        <button class="sq-btn">${SVG.globe} <span>Auto · 简体中文</span></button>
        <button class="sq-btn" id="btnHelp">${SVG.book} <span>玩法</span></button>
        <button class="sq-btn ${save.settings.sfx ? "" : "muted"}" id="btnMute" title="开关声音">${save.settings.sfx ? SVG.sound : SVG.muted}</button>
        <button class="sq-btn" id="btnSettings" title="设置">${SVG.gear}</button>
      </div>
      <div class="home-left-col">
        <div class="logo-eyebrow-row"><div class="logo-rule"></div><div class="logo-en">GATEFRONT</div><div class="logo-rule r"></div></div>
        <div class="logo-cn"><span class="logo-blue">枪火</span><span class="logo-gold">军团</span></div>
        <div class="home-author-pill">离线重构版 · 自由作战</div>
        <div class="mode-tab-cap">无尽战线 · 单人出发</div>
        <button class="gf-btn-gold home-start-btn" id="btnStart">开始游戏 »</button>
        ${hasResume ? `<button class="gf-btn-steel home-resume-btn" id="btnResume">继续上次战局（${Math.floor(save.pausedRun.dist)} m · ${save.pausedRun.score.toLocaleString()} 分）</button>` : ""}
        <div class="sub-btns-row">
          <button class="gf-btn-steel" id="btnRecords">${SVG.rifle} <span>战斗记录</span></button>
          <button class="gf-btn-steel cyan-foot" id="btnUpgrades">${SVG.cores} <span>基地强化</span></button>
        </div>
        <div class="home-hint">↔ 左右拖动或 A / D 横移 · 自动射击</div>
      </div>
      <div class="rank-card-tall">
        <div class="rank-head"><div class="rank-title">${SVG.trophy} 排行榜</div><div class="rank-top-tag">TOP 10</div></div>
        <div class="rank-list">${ranks.map((rk, i) => {
          const n = i + 1, bc = n === 1 ? "r1" : n === 2 ? "r2" : n === 3 ? "r3" : "", rc = n === 1 ? "top1" : n === 2 ? "top2" : n === 3 ? "top3" : "";
          return `<div class="rk-row ${rc} ${rk.me ? "me" : ""}"><span class="rk-badge ${bc}">${n}</span><span class="rk-name">${escapeHtml(rk.name)}</span><span class="rk-val">${rk.score.toLocaleString()}</span></div>`;
        }).join("")}</div>
        <div class="rank-foot" id="btnRankFoot">离线本地存档 · 完整榜单与我的排名 »</div>
      </div>`;
  }
  function renderBattleHTML() {
    const r = state.run, isBoss = state.mode === "boss", circ = 2 * Math.PI * 44;
    const pct = Math.max(0, Math.min(100, Math.round(r.airPct))), wep = WEAPONS[r.weapon] || WEAPONS.falcon;
    return `
      <div class="top-full">
        <div class="hud-left-stack" ${isBoss ? 'style="width:316px"' : ""}>
          <div class="hud-hp-card steel-box">
            <div class="avatar-sq" ${isBoss ? 'style="width:42px;height:42px"' : ""}>${SVG.avatar}</div>
            <div class="hp-right">
              <div class="hp-track" ${isBoss ? 'style="height:20px"' : ""}><div class="hp-green" id="hudHpBar" style="width:${(r.hp/r.maxHp)*100}%"></div><div class="hp-num" id="hudHpTxt">${Math.ceil(r.hp)} / ${r.maxHp}</div></div>
              <div class="hp-mode-lbl" id="hudSquadLbl">${isBoss ? `小队 ×${r.squad} · 火力过载` : (r.squad > 1 ? `小队 ×${r.squad}` : "单人作战")}</div>
            </div>
          </div>
          ${!isBoss ? `<div class="shield-trap" id="hudShield">${SVG.shield}${[0,1,2,3,4].map(i => `<div class="s-pip ${i < r.armor ? "on" : ""}"></div>`).join("")}</div>` : ""}
        </div>
        ${isBoss ? `
          <div class="boss-top-card steel-box">
            <div class="boss-hdr"><span class="boss-ttl" id="hudBossName">${state.boss ? state.boss.name : "铁轨重装首领 · 巨蟹号"}</span><span class="boss-badge">BOSS 决战</span></div>
            <div class="boss-hp-bg"><div class="boss-hp-fg" id="hudBossBar" style="width:${state.boss ? (state.boss.hp/state.boss.maxHp)*100 : 0}%"></div><div class="hp-num" id="hudBossPct" style="font-size:13px">${state.boss ? Math.ceil((state.boss.hp/state.boss.maxHp)*100) : 0}%</div></div>
          </div>
        ` : `
          <div class="hud-center-stack">
            <div class="hud-center-plate steel-box">
              <div class="dist-grp">
                <div class="dist-col"><span class="dist-m" id="hudDist">${Math.floor(r.dist)} m</span><span class="dist-boss" id="hudBossCnt">首领 ×${r.bosses}</span></div>
                <div style="width:1.5px;height:30px;background:rgba(255,255,255,0.16)"></div>
                <span style="font-size:13px;font-weight:800;color:#93c5fd" id="hudSector">苍港高架 · 第 ${r.sector} 段</span>
              </div>
              <div class="score-main">${SVG.star} <span id="hudScore">${r.score.toLocaleString()}</span></div>
            </div>
            <div class="lane-strip-tight">
              <div class="ls-cell" id="hudLeftLeak">左路 ${r.leftLeak}/10</div>
              <div class="ls-cell ${r.ocTimer > 0 ? "mid" : "mid-blue"}" id="hudMidOc">${r.ocTimer > 0 ? "超频 +1积分" : `击破 ${r.ocKills}/30`}</div>
              <div class="ls-cell right" id="hudRightLeak">右路 ${r.rightLeak}/10</div>
            </div>
          </div>`}
        <div class="hud-right-btns" ${isBoss ? 'style="width:316px"' : ""}>
          <button class="sq-btn ${save.settings.sfx ? "" : "muted"}" id="btnMute" title="声音">${save.settings.sfx ? SVG.sound : SVG.muted}</button>
          <button class="sq-btn" id="btnPause" title="暂停">${SVG.pause}</button>
        </div>
      </div>
      ${!isBoss ? `<div class="combo-float" id="hudComboBox" style="opacity:${r.combo > 1 ? 1 : 0}"><span class="combo-big" id="hudComboVal">${r.combo}</span><span class="combo-txt">连击</span></div>` : ""}
      <div class="bot-left">
        <div class="stat-bar-mini" id="hudWepStats"><span>威力 <strong>${Math.round(r.dmgMul*100)}%</strong></span><span>射速 <strong>${Math.round(r.rateMul*100)}% · ${(wep.baseRate*r.rateMul).toFixed(1)}/s</strong></span><span>射程 <strong>${wep.range + r.rangeBonus}m</strong></span></div>
        <div class="wep-card">${SVG.rifle}<div><div class="wep-name" id="hudWepName">${wep.name}</div><div class="wep-sub" id="hudWepSub">${SVG.bullets} ×${r.bullets} ${wep.ammoLbl}</div></div></div>
      </div>
      <div class="bot-center-pill"><div class="diamond-sq"><div class="diamond-in"></div></div><span id="hudHint">${state.hintText}</span></div>
      <div class="air-group">
        <button class="air-circle ${pct >= 100 ? "ready" : ""}" id="btnAir">
          <svg class="air-arc" viewBox="0 0 94 94">
            <circle cx="47" cy="47" r="44" fill="none" stroke="rgba(255,255,255,0.18)" stroke-width="5"/>
            <circle id="hudAirArc" cx="47" cy="47" r="44" fill="none" stroke="#fbbf24" stroke-width="5" stroke-dasharray="${circ}" stroke-dashoffset="${circ*(1-pct/100)}" stroke-linecap="round"/>
          </svg>
          ${SVG.jet}<div class="air-pct" id="hudAirPct">${pct}%</div>
        </button>
        <div class="air-ribbon" id="hudAirLbl">${pct >= 100 ? "点击释放!" : "火力支援"}</div>
      </div>`;
  }
  let hudCache = {};
  function updateBattleHUD() {
    const r = state.run; if (!r || !state.hudRefs) return;
    const ref = state.hudRefs, hpPct = Math.max(0, Math.min(100, (r.hp / r.maxHp) * 100));
    const hpW = `${hpPct.toFixed(1)}%`;
    if (ref.hpBar && hudCache.hpW !== hpW) { hudCache.hpW = hpW; ref.hpBar.style.width = hpW; ref.hpBar.classList.toggle("low", hpPct < 30); }
    const hpTxt = `${Math.ceil(r.hp)} / ${r.maxHp}`;
    if (ref.hpTxt && hudCache.hpTxt !== hpTxt) { hudCache.hpTxt = hpTxt; ref.hpTxt.textContent = hpTxt; }
    const sqLbl = state.mode === "boss" ? `小队 ×${r.squad} · 火力过载` : (r.squad > 1 ? `小队 ×${r.squad}` : "单人作战");
    if (ref.squadLbl && hudCache.sqLbl !== sqLbl) { hudCache.sqLbl = sqLbl; ref.squadLbl.textContent = sqLbl; }
    if (ref.shield && hudCache.armor !== r.armor) {
      hudCache.armor = r.armor;
      ref.shield.innerHTML = `${SVG.shield}${[0,1,2,3,4].map(i => `<div class="s-pip ${i < r.armor ? "on" : ""}"></div>`).join("")}`;
    }
    const distTxt = `${Math.floor(r.dist)} m`;
    if (ref.dist && hudCache.distTxt !== distTxt) { hudCache.distTxt = distTxt; ref.dist.textContent = distTxt; }
    const bCnt = `首领 ×${r.bosses}`;
    if (ref.bossCnt && hudCache.bCnt !== bCnt) { hudCache.bCnt = bCnt; ref.bossCnt.textContent = bCnt; }
    const secTxt = `苍港高架 · 第 ${r.sector} 段`;
    if (ref.sector && hudCache.secTxt !== secTxt) { hudCache.secTxt = secTxt; ref.sector.textContent = secTxt; }
    const scTxt = r.score.toLocaleString();
    if (ref.score && hudCache.scTxt !== scTxt) { hudCache.scTxt = scTxt; ref.score.textContent = scTxt; }
    if (ref.leftLeak && hudCache.lLeak !== r.leftLeak) { hudCache.lLeak = r.leftLeak; ref.leftLeak.textContent = `左路 ${r.leftLeak}/10`; ref.leftLeak.classList.toggle("warn", r.leftLeak >= 7); }
    if (ref.rightLeak && hudCache.rLeak !== r.rightLeak) { hudCache.rLeak = r.rightLeak; ref.rightLeak.textContent = `右路 ${r.rightLeak}/10`; ref.rightLeak.classList.toggle("warn", r.rightLeak >= 7); }
    const ocKey = r.ocTimer > 0 ? "OC" : `K${r.ocKills}`;
    if (ref.midOc && hudCache.ocKey !== ocKey) {
      hudCache.ocKey = ocKey;
      ref.midOc.className = r.ocTimer > 0 ? "ls-cell mid" : "ls-cell mid-blue";
      ref.midOc.textContent = r.ocTimer > 0 ? "超频 +1积分" : `击破 ${r.ocKills}/30`;
    }
    const cbKey = `${r.combo}`;
    if (ref.comboBox && ref.comboVal && hudCache.cbKey !== cbKey) {
      hudCache.cbKey = cbKey;
      ref.comboBox.style.opacity = r.combo > 1 ? "1" : "0"; ref.comboVal.textContent = r.combo;
    }
    if (state.boss && ref.bossBar && ref.bossPct) {
      const bp = Math.max(0, Math.min(100, Math.ceil((state.boss.hp / state.boss.maxHp) * 100)));
      if (hudCache.bp !== bp) { hudCache.bp = bp; ref.bossBar.style.width = `${bp}%`; ref.bossPct.textContent = `${bp}%`; }
    }
    const wep = WEAPONS[r.weapon] || WEAPONS.falcon, ocMul = r.ocTimer > 0 ? 1.38 : 1.0;
    const wsKey = `${Math.round(r.dmgMul*100)}_${Math.round(r.rateMul*ocMul*100)}_${wep.range+r.rangeBonus}`;
    if (ref.wepStats && hudCache.wsKey !== wsKey) {
      hudCache.wsKey = wsKey;
      ref.wepStats.innerHTML = `<span>威力 <strong>${Math.round(r.dmgMul*100)}%</strong></span><span>射速 <strong>${Math.round(r.rateMul*ocMul*100)}% · ${(wep.baseRate*r.rateMul*ocMul).toFixed(1)}/s</strong></span><span>射程 <strong>${wep.range+r.rangeBonus}m</strong></span>`;
    }
    if (ref.wepName && hudCache.wName !== wep.name) { hudCache.wName = wep.name; ref.wepName.textContent = wep.name; }
    const subKey = `${r.bullets}_${wep.ammoLbl}`;
    if (ref.wepSub && hudCache.subKey !== subKey) { hudCache.subKey = subKey; ref.wepSub.innerHTML = `${SVG.bullets} ×${r.bullets} ${wep.ammoLbl}`; }
    if (ref.hint && hudCache.hint !== state.hintText) { hudCache.hint = state.hintText; ref.hint.textContent = state.hintText; }
    const pct = Math.max(0, Math.min(100, Math.round(r.airPct))), circ = 2 * Math.PI * 44;
    if (hudCache.airPct !== pct) {
      hudCache.airPct = pct;
      if (ref.airArc) ref.airArc.setAttribute("stroke-dashoffset", `${circ * (1 - pct / 100)}`);
      if (ref.airPct) ref.airPct.textContent = `${pct}%`;
      if (ref.airBtn) ref.airBtn.classList.toggle("ready", pct >= 100);
      if (ref.airLbl) ref.airLbl.textContent = pct >= 100 ? "点击释放!" : "火力支援";
    }
    const ocOp = r.ocTimer > 0 ? "1" : "0";
    if (hudCache.ocOp !== ocOp) { hudCache.ocOp = ocOp; ocAura.style.opacity = ocOp; }
    const dOp = state.dodgeAlpha.toFixed(2);
    if (hudCache.dOp !== dOp) { hudCache.dOp = dOp; dodgeFlash.style.opacity = dOp; }
  }
  function renderModalHTML() {
    const m = state.modal; if (!m) return "";
    if (m === "upgrades") return `
      <div class="modal-scrim"><div class="gf-modal" style="width:590px">
        <div class="gf-modal-hdr"><div><div class="gf-eyebrow">永久生效 / 已结算 ${save.runs} 局</div><div class="gf-title">基地强化</div></div><button class="gf-close" data-close="1">×</button></div>
        <div class="gf-pts-bar"><div class="gf-pts-l">${SVG.star} ${save.merits.toLocaleString()} 积分</div><div class="gf-pts-r">累计获得 ${save.totalMerits.toLocaleString()} · 从下一局开始生效</div></div>
        <div class="upg-list gf-scroll">${UPGRADES.map(u => {
          const lv = save.upgrades[u.id] || 0, isMax = lv >= u.max, cost = isShowcase && u.id === "armor" ? 4200 : (u.baseCost + lv * u.stepCost), can = !isMax && save.merits >= cost;
          return `<div class="upg-row"><div class="upg-icon">${SVG[u.icon]}</div><div class="upg-mid"><div class="upg-top"><span class="upg-name">${u.name}</span><span class="upg-delta">${isMax ? `<span>已满级</span> ${u.fmt(lv)}` : `${u.fmt(lv)} → <span>${u.fmt(lv+1)}</span>`}</span></div><div class="upg-pips">${Array.from({length:u.max},(_,i)=>`<span class="upg-pip ${i<lv?"on":""}"></span>`).join("")}</div></div>${isMax ? `<button class="gf-btn-disabled upg-cta">已满级</button>` : can ? `<button class="gf-btn-gold upg-cta" data-upg="${u.id}">${SVG.star} ${cost.toLocaleString()} 升级</button>` : `<button class="gf-btn-disabled upg-cta">${SVG.star} ${cost.toLocaleString()} 升级</button>`}</div>`;
        }).join("")}</div>
        <div class="gf-modal-note">精准过门、击破敌人和击败首领都能获得积分。积分也可用于换一批突破卡。</div>
        <div class="gf-modal-foot-center"><button class="gf-btn-gold" style="width:240px;height:46px" data-close="1">返回首页 »</button></div>
      </div></div>`;
    if (m === "pause") {
      const r = state.run || makeNewRun(), mm = Math.floor(r.elapsed / 60), ss = Math.floor(r.elapsed % 60);
      return `<div class="modal-scrim"><div class="gf-modal" style="width:560px">
        <div class="gf-modal-hdr"><div><div class="gf-eyebrow">${Math.floor(r.dist)} m · 苍港高架</div><div class="gf-title">作战暂停</div></div><button class="gf-close" data-close="1">×</button></div>
        <div class="hero-stat-card"><div><div class="hs-lbl">当前分数</div><div class="hs-big">${r.score.toLocaleString()}</div><div class="hs-sub">${mm} 分 ${ss} 秒</div></div><div>${SVG.rifleBig}</div></div>
        <div class="stat-4col"><div class="s4-cell"><div class="s4-val">${Math.ceil(r.hp)} / ${r.maxHp}</div><div class="s4-lbl">生命</div></div><div class="s4-cell"><div class="s4-val">${r.armor}</div><div class="s4-lbl">护甲</div></div><div class="s4-cell"><div class="s4-val">${r.kills}</div><div class="s4-lbl">击破</div></div><div class="s4-cell"><div class="s4-val">${r.bosses}</div><div class="s4-lbl">首领</div></div></div>
        <div class="pause-save-note">离线本地自动存档，随时可从原处继续作战。</div>
        <button class="gf-btn-gold" style="width:100%;height:50px" data-close="1">继续战斗 »</button>
        <button class="gf-btn-steel" style="width:100%;height:46px" id="btnSaveExit">保存并返回首页</button>
        <div class="pause-row2"><button class="gf-btn-steel" id="btnToggleAcc">本局成长</button><button class="gf-btn-steel" id="btnOpenSettings">设置</button></div>
        <button class="pause-accordion" id="btnAcc"><span>${state.accordionOpen ? "▼" : "▶"} 战斗详情与成长记录</span><span>小队 ×${r.squad}</span></button>
        ${state.accordionOpen ? `<div class="pause-acc-body">武器：${WEAPONS[r.weapon].name} · 弹道 ×${r.bullets} · 威力 ${Math.round(r.dmgMul*100)}% · 射速 ${Math.round(r.rateMul*100)}% · 暴击 ${Math.round(r.critChance*100)}%<br/>突破卡：${r.cardsTaken.length ? r.cardsTaken.join(" / ") : "尚未获取"}</div>` : ""}
        <div class="gf-pts-bar"><div class="gf-pts-l">${SVG.star} ${save.merits.toLocaleString()} 积分</div><div class="gf-pts-r">本局 +${r.pendingMerits} &nbsp;&nbsp; 刷新 −${r.spentReroll} &nbsp;&nbsp; 待入账 ${r.pendingMerits}</div></div>
        <button class="danger-link" id="btnEndSettle">结束本局并结算</button>
      </div></div>`;
    }
    if (m === "records") {
      const mm = Math.floor(save.bestTime / 60), ss = Math.floor(save.bestTime % 60);
      return `<div class="modal-scrim"><div class="gf-modal" style="width:560px">
        <div class="gf-modal-hdr"><div><div class="gf-eyebrow">本机存档</div><div class="gf-title">战斗记录</div></div><button class="gf-close" data-close="1">×</button></div>
        <div class="hero-stat-card"><div><div class="hs-lbl">最高战斗分 · 首领纪录 ×${save.bestBosses}</div><div class="hs-big">${save.bestScore.toLocaleString()}</div><div class="hs-sub">已结算 ${save.runs} 局 · 累计积分 ${save.totalMerits.toLocaleString()} · ${mm} 分 ${ss} 秒</div></div><div class="avatar-sq" style="width:68px;height:68px;border-radius:12px">${SVG.avatar}</div></div>
        <div class="gf-modal-note" style="text-align:left">拾取首领宝箱时自动存档，选完卡也能从原处继续。所有数据保存在本机，无需联网。</div>
        <div class="pause-row2" style="margin-top:6px"><button class="gf-btn-steel" id="btnCodex">装备图鉴（${CARDS.length}张）</button><button class="gf-btn-gold" data-close="1">返回 »</button></div>
      </div></div>`;
    }
    if (m === "settings") {
      const s = save.settings;
      return `<div class="modal-scrim"><div class="gf-modal" style="width:780px">
        <div class="gf-modal-hdr"><div><div class="gf-eyebrow">OPTIONS</div><div class="gf-title">作战设置</div></div><button class="gf-close" data-close="1">×</button></div>
        <div class="set-grid">
          <div class="set-box">
            <div class="set-row"><div class="set-lbl-row"><span>Language</span></div><div class="set-select"><span>Auto · 简体中文</span><span>▾</span></div></div>
            <div class="set-row"><div class="set-lbl-row"><span>横移灵敏度</span><span class="v" id="svSens">${s.sens}%</span></div><input class="gf-range" type="range" min="60" max="160" value="${s.sens}" data-set="sens" /></div>
            <div class="set-row"><div class="set-lbl-row"><span>镜头跟随</span><span class="v" id="svCam">${s.camFollow}%</span></div><input class="gf-range" type="range" min="0" max="150" value="${s.camFollow}" data-set="camFollow" /></div>
            <div class="set-row"><div class="set-lbl-row"><span>特效与震动</span><span class="v" id="svFx">${s.fxShake}%</span></div><input class="gf-range" type="range" min="0" max="150" value="${s.fxShake}" data-set="fxShake" /></div>
            <div class="set-row"><div class="set-lbl-row"><span>画面质量</span></div><div class="set-seg">${["流畅","标准","精细"].map((lbl, idx) => `<button class="set-seg-btn ${s.quality===idx?"on":""}" data-q="${idx}">${lbl}</button>`).join("")}</div></div>
          </div>
          <div class="set-box">
            <button class="set-tgl-row" data-tgl="autoAim"><span>自动瞄准辅助</span><span class="set-on-pill ${s.autoAim?"":"off"}">${s.autoAim?"开":"关"}</span></button>
            <button class="set-tgl-row" data-tgl="sfx"><span>战斗音效</span><span class="set-on-pill ${s.sfx?"":"off"}">${s.sfx?"开":"关"}</span></button>
            <button class="set-tgl-row" data-tgl="bgm"><span>背景音乐</span><span class="set-on-pill ${s.bgm?"":"off"}">${s.bgm?"开":"关"}</span></button>
            <div class="set-row"><div class="set-lbl-row"><span>主枪音量</span><span class="vc" id="svGun">${s.gunVol}%</span></div><input class="gf-range cyan" type="range" min="0" max="100" value="${s.gunVol}" data-set="gunVol" /></div>
            <div class="set-row"><div class="set-lbl-row"><span>命中与击破</span><span class="vc" id="svHit">${s.hitVol}%</span></div><input class="gf-range cyan" type="range" min="0" max="100" value="${s.hitVol}" data-set="hitVol" /></div>
            <div class="set-row"><div class="set-lbl-row"><span>音乐音量</span><span class="vc" id="svBgm">${s.bgmVol}%</span></div><input class="gf-range cyan" type="range" min="0" max="100" value="${s.bgmVol}" data-set="bgmVol" /></div>
            <div class="pause-row2" style="margin-top:2px"><button class="gf-btn-steel" style="height:36px;font-size:13px" id="btnTestSfx">试听战斗</button><button class="gf-btn-steel" style="height:36px;font-size:13px" id="btnTestBgm">试听配乐</button></div>
          </div>
        </div>
        <div class="gf-modal-note">听不到提示音时，请调高媒体音量；全部枪声、爆炸与配乐均由本机离线实时合成。</div>
        <div class="gf-modal-foot-center"><button class="gf-btn-steel" style="width:180px;height:44px" id="btnHelpFromSet">玩法说明</button><button class="gf-btn-gold" style="width:220px;height:44px" data-close="1">保存返回 »</button></div>
      </div></div>`;
    }
    if (m === "cards") {
      const r = state.run || makeNewRun(), rerollLbl = state.freeReroll ? "↻ 免费刷新一次 (1/1)" : `↻ 花费 ${state.rerollCost} 积分换一批`;
      return `<div class="modal-scrim"><div class="gf-modal cards-shell">
        <div class="cards-top-hdr"><div style="width:38px"></div><div class="cards-hdr-center"><div class="cards-hdr-pill">击破首领宝箱 · 战地三选一强化</div><div class="cards-sub">第 ${Math.max(1, r.bosses || 1)} 关 · 苍港跨海大桥首领已击破　·　选择 1 项强化立刻装配进入下一波</div></div><div style="width:38px"></div></div>
        <div class="cards-grid">${state.draftCards.map((c, idx) => {
          const stk = Math.min(3, (r.cardLevels?.[c.id] || 0) + 1);
          return `<div class="tech-card ${c.rarity==="传说"?"legend":""}" style="--acc:${c.acc};--acc2:${c.acc2};--pill:${c.pill};--pillFg:${c.pillFg}">
            <div class="tc-tag">${c.rarity}</div><div class="tc-title">${c.title}</div><div class="tc-emblem">${SVG[c.icon]}</div>
            <div class="tc-pips">${[0,1,2].map(p=>`<span class="tc-pip ${p<stk?"on":""}"></span>`).join("")}</div>
            <div class="tc-stats">${c.stats.map(st=>`<span class="tc-stat">${st}</span>`).join("")}</div>
            <div class="tc-desc">${c.desc}</div>
            <button class="${c.rarity==="传说"?"gf-btn-gold":"gf-btn-steel"}" style="margin-top:auto;width:100%;height:44px" data-card="${idx}">${c.rarity==="传说"?"推荐 · 立即装备":"点击装备"}</button>
          </div>`;
        }).join("")}</div>
        <div class="cards-cta-row"><button class="gf-btn-steel" style="height:40px;font-size:13px" id="btnReroll">${rerollLbl}</button><div class="sum-bar">当前编制：兵团 ×${r.squad} &nbsp;|&nbsp; 主武器：${WEAPONS[r.weapon].name} &nbsp;|&nbsp; 护盾 ${r.armor} &nbsp;|&nbsp; 暴击 ${Math.round(r.critChance*100)}% &nbsp;|&nbsp; 战功积分：${save.merits.toLocaleString()}</div></div>
      </div></div>`;
    }
    if (m === "help") return `<div class="modal-scrim"><div class="gf-modal" style="width:660px">
      <div class="gf-modal-hdr"><div><div class="gf-eyebrow">GUIDE</div><div class="gf-title">玩法说明</div></div><button class="gf-close" data-close="1">×</button></div>
      <div class="codex-grid" style="grid-template-columns:1fr 1fr">
        <div class="codex-item"><div class="ci-t"><span>横移与自动火力</span><span>双态光门</span></div><div class="ci-d">左右拖动屏幕或 A/D 横移。交替出现「竖立科技门」与「桥面平铺门」，射红门 8 次可翻转成翠绿增益门！</div></div>
        <div class="codex-item"><div class="ci-t"><span>五类敌兵</span><span>注意预警</span></div><div class="ci-d">红甲蜘蛛、黄金补给塔、紫钢重盾步行机、高速烈焰突击犬与悬空截击机（发射红色等离子球）。</div></div>
        <div class="codex-item"><div class="ci-t"><span>超频与极限闪避</span><span>奖励积分</span></div><div class="ci-d">每 30 击破触发金色超频（射速 +38%、+1 积分）。贴边闪开激光轨、迫击炮圈或突击犬触发极限闪避 +250！</div></div>
        <div class="codex-item"><div class="ci-t"><span>三大首领与 18 张卡</span><span>无尽进化</span></div><div class="ci-d">依次挑战巨蟹号、铁砧号、断浪号。击败后自动存档并开启宝箱三选一，可叠加强化与换装 4 种武器。</div></div>
      </div>
      <div class="gf-modal-foot-center"><button class="gf-btn-gold" style="width:220px;height:46px" data-close="1">明白了 »</button></div>
    </div></div>`;
    if (m === "codex") return `<div class="modal-scrim"><div class="gf-modal" style="width:820px">
      <div class="gf-modal-hdr"><div><div class="gf-eyebrow">ARMORY</div><div class="gf-title">装备与突破卡图鉴（${CARDS.length} 张）</div></div><button class="gf-close" data-close="1">×</button></div>
      <div class="codex-grid gf-scroll" style="max-height:460px">${CARDS.map(c => `<div class="codex-item"><div class="ci-t"><span>${c.title}</span><span style="color:${c.acc2}">${c.rarity}</span></div><div class="ci-d">${c.desc.replace("<br/>","")}</div></div>`).join("")}</div>
      <div class="gf-modal-foot-center"><button class="gf-btn-gold" style="width:220px;height:44px" data-close="1">返回 »</button></div>
    </div></div>`;
    if (m === "gameover") {
      const res = state.lastResult || { score: 0, dist: 0, kills: 0, bosses: 0, banked: 0, isNewBest: false, elapsed: 0 };
      return `<div class="modal-scrim"><div class="gf-modal" style="width:540px">
        <div class="gf-modal-hdr"><div><div class="gf-eyebrow">${res.isNewBest ? "刷新个人最高纪录!" : "战局已结算"}</div><div class="gf-title">本局结算</div></div><button class="gf-close" id="btnGoHome">×</button></div>
        <div class="hero-stat-card"><div><div class="hs-lbl">最终战斗分</div><div class="hs-big">${res.score.toLocaleString()}</div><div class="hs-sub">用时 ${Math.floor(res.elapsed/60)} 分 ${res.elapsed%60} 秒 · 入账 +${res.banked} 积分</div></div><div>${SVG.trophy}</div></div>
        <div class="stat-4col"><div class="s4-cell"><div class="s4-val">${res.dist} m</div><div class="s4-lbl">前进距离</div></div><div class="s4-cell"><div class="s4-val">${res.kills}</div><div class="s4-lbl">击破数</div></div><div class="s4-cell"><div class="s4-val">${res.bosses}</div><div class="s4-lbl">首领</div></div><div class="s4-cell"><div class="s4-val">+${res.banked}</div><div class="s4-lbl">获得积分</div></div></div>
        <div class="pause-row2" style="margin-top:6px"><button class="gf-btn-steel" id="btnGoHome2">返回首页</button><button class="gf-btn-gold" id="btnRestart">再来一局 »</button></div>
      </div></div>`;
    }
    if (m === "nick") return `<div class="modal-scrim"><div class="gf-modal" style="width:420px">
      <div class="gf-modal-hdr"><div><div class="gf-eyebrow">PROFILE</div><div class="gf-title">设置指挥官昵称</div></div><button class="gf-close" data-close="1">×</button></div>
      <input class="nick-input" id="nickField" maxlength="12" placeholder="输入 1-12 个字" value="${escapeHtml(save.nick)}" />
      <div class="pause-row2"><button class="gf-btn-steel" data-close="1">取消</button><button class="gf-btn-gold" id="btnSaveNick">保存 »</button></div>
    </div></div>`;
    return "";
  }
  function escapeHtml(s) { return String(s).replace(/[&<>"']/g, ch => ({ "&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;" }[ch])); }

  let uiScale = 1.0, virtW = 1568, virtH = 720;
  function syncLayoutScale() {
    const ww = Math.max(320, window.innerWidth), wh = Math.max(200, window.innerHeight);
    uiScale = Math.max(0.35, Math.min(1.5, Math.min(ww / 1568, wh / 720)));
    virtW = ww / uiScale;
    virtH = wh / uiScale;
    hud.style.width = `${virtW}px`;
    hud.style.height = `${virtH}px`;
    hud.style.transform = `scale(${uiScale})`;
  }
  window.addEventListener("resize", () => { syncLayoutScale(); renderFrame(); });

  function rebuildHUD() {
    syncLayoutScale();
    hudCache = {};
    const isCover = state.mode === "hangar", hasModal = Boolean(state.modal);
    bgCoast.className = isCover ? "cover" : (state.mode === "boss" ? "boss" : "day");
    // Hide DOM backdrop during battle/boss: opaque WebGL2 pass renders it directly with zero flicker!
    bgCoast.style.display = isCover ? "block" : "none";
    vig.className = isCover ? "cover-vig" : "";
    vig.style.display = isCover ? "block" : "none";
    glCanvas.style.display = isCover ? "none" : "block";
    fxCanvas.style.display = isCover ? "none" : "block";
    sceneMirror.style.display = (!isCover && IS_CAPTURE) ? "block" : "none";
    fxMirror.style.display = (!isCover && IS_CAPTURE) ? "block" : "none";
    [bgCoast, sceneMirror, fxMirror, glCanvas, fxCanvas].forEach(el => el.classList.toggle("blurred", hasModal));
    hud.innerHTML = (isCover ? renderHomeHTML() : renderBattleHTML()) + renderModalHTML();
    state.hudRefs = isCover ? null : {
      hpBar: hud.querySelector("#hudHpBar"), hpTxt: hud.querySelector("#hudHpTxt"), squadLbl: hud.querySelector("#hudSquadLbl"),
      shield: hud.querySelector("#hudShield"), dist: hud.querySelector("#hudDist"), bossCnt: hud.querySelector("#hudBossCnt"),
      sector: hud.querySelector("#hudSector"), score: hud.querySelector("#hudScore"), leftLeak: hud.querySelector("#hudLeftLeak"),
      rightLeak: hud.querySelector("#hudRightLeak"), midOc: hud.querySelector("#hudMidOc"), comboBox: hud.querySelector("#hudComboBox"),
      comboVal: hud.querySelector("#hudComboVal"), bossBar: hud.querySelector("#hudBossBar"), bossPct: hud.querySelector("#hudBossPct"),
      wepStats: hud.querySelector("#hudWepStats"), wepName: hud.querySelector("#hudWepName"), wepSub: hud.querySelector("#hudWepSub"),
      hint: hud.querySelector("#hudHint"), airArc: hud.querySelector("#hudAirArc"), airPct: hud.querySelector("#hudAirPct"),
      airBtn: hud.querySelector("#btnAir"), airLbl: hud.querySelector("#hudAirLbl"),
    };
    bindHUDEvents();
  }
  function bindHUDEvents() {
    const on = (sel, fn) => { const el = hud.querySelector(sel); if (el) el.addEventListener("click", () => { ensureAudio(); fn(); }); };
    on("#btnStart", () => startRun(false));
    on("#btnResume", () => startRun(true));
    on("#btnExitLib", () => { if (window.GatefrontHost?.exitToLibrary) window.GatefrontHost.exitToLibrary(); });
    on("#btnNick", () => { state.modal = "nick"; rebuildHUD(); });
    on("#btnSaveNick", () => { save.nick = (hud.querySelector("#nickField")?.value || "").trim().slice(0, 12); persist(); sfx.click(); state.modal = null; rebuildHUD(); });
    on("#btnUpgrades", () => { sfx.click(); state.modal = "upgrades"; rebuildHUD(); });
    on("#btnRecords", () => { sfx.click(); state.modal = "records"; rebuildHUD(); });
    on("#btnRankFoot", () => { sfx.click(); state.modal = "records"; rebuildHUD(); });
    on("#btnSettings", () => { sfx.click(); state.modal = "settings"; rebuildHUD(); });
    on("#btnOpenSettings", () => { sfx.click(); state.modal = "settings"; rebuildHUD(); });
    on("#btnHelp", () => { sfx.click(); state.modal = "help"; rebuildHUD(); });
    on("#btnHelpFromSet", () => { sfx.click(); state.modal = "help"; rebuildHUD(); });
    on("#btnCodex", () => { sfx.click(); state.modal = "codex"; rebuildHUD(); });
    on("#btnMute", () => { save.settings.sfx = !save.settings.sfx; save.settings.bgm = save.settings.sfx; persist(); syncBgm(); rebuildHUD(); });
    on("#btnPause", () => { sfx.click(); state.modal = "pause"; state.accordionOpen = false; rebuildHUD(); });
    on("#btnAir", () => triggerAirstrike());
    on("#btnAcc", () => { sfx.click(); state.accordionOpen = !state.accordionOpen; rebuildHUD(); });
    on("#btnToggleAcc", () => { sfx.click(); state.accordionOpen = !state.accordionOpen; rebuildHUD(); });
    on("#btnSaveExit", () => { sfx.click(); save.pausedRun = state.run ? { ...state.run } : null; persist(); state.mode = "hangar"; state.modal = null; rebuildHUD(); });
    on("#btnEndSettle", () => { sfx.click(); settleRun(); });
    on("#btnGoHome", () => { sfx.click(); state.mode = "hangar"; state.modal = null; rebuildHUD(); });
    on("#btnGoHome2", () => { sfx.click(); state.mode = "hangar"; state.modal = null; rebuildHUD(); });
    on("#btnRestart", () => startRun(false));
    on("#btnTestSfx", () => sfx.previewCombat());
    on("#btnTestBgm", () => sfx.previewBgm());
    hud.querySelectorAll("[data-close]").forEach(el => el.addEventListener("click", () => { sfx.click(); state.modal = null; rebuildHUD(); }));
    hud.querySelectorAll("[data-upg]").forEach(el => el.addEventListener("click", () => {
      const id = el.getAttribute("data-upg"), u = UPGRADES.find(x => x.id === id); if (!u) return;
      const lv = save.upgrades[id] || 0, cost = u.baseCost + lv * u.stepCost;
      if (lv < u.max && save.merits >= cost) { save.merits -= cost; save.upgrades[id] = lv + 1; persist(); sfx.flip(); rebuildHUD(); }
    }));
    hud.querySelectorAll("[data-card]").forEach(el => el.addEventListener("click", () => applyCardIndex(Number(el.getAttribute("data-card")))));
    on("#btnReroll", () => {
      if (!state.run) return;
      if (state.freeReroll) state.freeReroll = false;
      else if (save.merits >= state.rerollCost) { save.merits -= state.rerollCost; state.run.spentReroll += state.rerollCost; persist(); }
      else return;
      sfx.click(); state.draftCards = [...CARDS].sort(() => Math.random() - 0.5).slice(0, 3); rebuildHUD();
    });
    hud.querySelectorAll("[data-q]").forEach(el => el.addEventListener("click", () => { save.settings.quality = Number(el.getAttribute("data-q")); persist(); sfx.click(); rebuildHUD(); }));
    hud.querySelectorAll("[data-tgl]").forEach(el => el.addEventListener("click", () => { const k = el.getAttribute("data-tgl"); save.settings[k] = !save.settings[k]; persist(); sfx.click(); syncBgm(); rebuildHUD(); }));
    hud.querySelectorAll("[data-set]").forEach(el => el.addEventListener("input", () => {
      const k = el.getAttribute("data-set"), v = Number(el.value); save.settings[k] = v;
      const map = { sens:"#svSens", camFollow:"#svCam", fxShake:"#svFx", gunVol:"#svGun", hitVol:"#svHit", bgmVol:"#svBgm" };
      const lbl = hud.querySelector(map[k]); if (lbl) lbl.textContent = `${v}%`; persist();
    }));
  }

  function applyCardIndex(idx) {
    const card = state.draftCards[idx]; if (!card || !state.run) return;
    card.apply(state.run);
    state.run.cardsTaken.push(card.title);
    state.run.cardLevels[card.id] = (state.run.cardLevels[card.id] || 0) + 1;
    sfx.card();
    state.mode = "battle"; state.modal = null;
    state.nextGateDist = state.run.dist + 20;
    state.nextBossDist = state.run.dist + 170 + state.run.bosses * 40;
    save.pausedRun = { ...state.run }; persist();
    bgCoast.className = "day";
    showHint(`已装备【${card.title}】· 进入第 ${state.run.sector} 段战线`, 3.2);
    spawnGatePair(-24); spawnEnemyWave(-33);
    syncBgm(); rebuildHUD();
  }

  // ========== INPUT ==========
  glCanvas.addEventListener("pointerdown", e => { if (state.modal || (state.mode !== "battle" && state.mode !== "boss")) return; ensureAudio(); state.dragging = true; state.lastPtrX = e.clientX; });
  window.addEventListener("pointermove", e => {
    if (!state.dragging || !state.run || state.modal) return;
    const dx = e.clientX - state.lastPtrX; state.lastPtrX = e.clientX;
    state.run.targetX = Math.max(-3.9, Math.min(3.9, state.run.targetX + dx * (8.8 / Math.max(360, window.innerWidth)) * (save.settings.sens / 100)));
  });
  window.addEventListener("pointerup", () => { state.dragging = false; });
  window.addEventListener("pointercancel", () => { state.dragging = false; });
  window.addEventListener("keydown", e => {
    state.keys[e.code] = true;
    if (e.code === "Space" && !state.modal && (state.mode === "battle" || state.mode === "boss")) { e.preventDefault(); triggerAirstrike(); }
    if ((e.code === "Escape" || e.code === "KeyP") && (state.mode === "battle" || state.mode === "boss")) { state.modal = state.modal === "pause" ? null : "pause"; rebuildHUD(); }
  });
  window.addEventListener("keyup", e => { state.keys[e.code] = false; });
  window.__gatefrontBack = () => {
    if (state.modal) { if (state.modal === "cards") return "handled"; state.modal = null; rebuildHUD(); return "handled"; }
    if (state.mode === "battle" || state.mode === "boss") { state.modal = "pause"; rebuildHUD(); return "handled"; }
    return "exit";
  };

  // ========== ENHANCED OPAQUE WEBGL2 3D RENDERER (Zero-Flicker Single Pass + Alloy PBR + Floor Gates) ==========
  const gl = glCanvas.getContext("webgl2", { alpha: false, antialias: true, powerPreference: "high-performance", preserveDrawingBuffer: IS_CAPTURE });
  const fxCtx = fxCanvas.getContext("2d");

  // Fullscreen opaque backdrop shader (eliminates transparent WebGL over CSS layer-fighting flicker!)
  const BG_VS = `#version 300 es
    precision highp float;
    out vec2 vUV;
    void main() {
      vec2 p = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);
      vUV = vec2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
      gl_Position = vec4(p, 0.999, 1.0);
    }`;
  const BG_FS = `#version 300 es
    precision highp float;
    in vec2 vUV;
    uniform sampler2D uBgTex;
    uniform float uViewAsp, uImgAsp, uParallax;
    uniform int uHasBg;
    out vec4 outColor;
    void main() {
      vec3 col = vec3(0.03, 0.08, 0.16);
      if (uHasBg == 1) {
        vec2 uv = vUV;
        if (uViewAsp > uImgAsp) {
          float sy = uImgAsp / uViewAsp;
          uv.y = (uv.y - 0.42) * sy + 0.42;
        } else {
          float sx = uViewAsp / uImgAsp;
          uv.x = (uv.x - 0.5) * sx + 0.5;
        }
        uv.x = clamp(uv.x + uParallax, 0.0, 1.0);
        uv.y = clamp(uv.y, 0.0, 1.0);
        col = texture(uBgTex, uv).rgb;
      }
      // Subtle top/bottom vignette baked directly into opaque WebGL pass
      float vigTop = smoothstep(0.0, 0.18, vUV.y);
      float vigBot = smoothstep(1.0, 0.78, vUV.y);
      col *= mix(0.58, 1.0, vigTop) * mix(0.52, 1.0, vigBot);
      outColor = vec4(col, 1.0);
    }`;
  const bgComp = (t, s) => { const sh = gl.createShader(t); gl.shaderSource(sh, s); gl.compileShader(sh); return sh; };
  const bgProg = gl.createProgram();
  gl.attachShader(bgProg, bgComp(gl.VERTEX_SHADER, BG_VS));
  gl.attachShader(bgProg, bgComp(gl.FRAGMENT_SHADER, BG_FS));
  gl.linkProgram(bgProg);
  const bgU = {
    tex: gl.getUniformLocation(bgProg, "uBgTex"),
    viewAsp: gl.getUniformLocation(bgProg, "uViewAsp"),
    imgAsp: gl.getUniformLocation(bgProg, "uImgAsp"),
    par: gl.getUniformLocation(bgProg, "uParallax"),
    has: gl.getUniformLocation(bgProg, "uHasBg"),
  };
  const bgVao = gl.createVertexArray();
  function loadBgTex(src) {
    const entry = { tex: gl.createTexture(), ready: false, asp: 1568 / 720 };
    const img = new Image();
    img.onload = () => {
      entry.asp = img.width / Math.max(1, img.height);
      gl.bindTexture(gl.TEXTURE_2D, entry.tex);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      entry.ready = true;
      if (IS_CAPTURE) renderFrame();
    };
    img.src = src;
    return entry;
  }
  const BG_DAY = loadBgTex("./coast_day.webp");
  const BG_BOSS = loadBgTex("./coast_boss.webp");

  const VS = `#version 300 es
    precision highp float;
    layout(location=0) in vec3 aPos; layout(location=1) in vec3 aNorm; layout(location=2) in vec2 aUV;
    uniform mat4 uVP, uModel; uniform mat3 uNormalMat;
    out vec3 vWorldPos, vNorm; out vec2 vUV;
    void main() {
      vec4 wp = uModel * vec4(aPos, 1.0); vWorldPos = wp.xyz;
      vNorm = normalize(uNormalMat * aNorm); vUV = aUV; gl_Position = uVP * wp;
    }`;
  const FS = `#version 300 es
    precision highp float;
    in vec3 vWorldPos, vNorm; in vec2 vUV;
    uniform vec3 uColor, uEmissive, uLightDir, uLightColor, uSkyColor, uGroundColor, uCamPos, uFogColor;
    uniform float uMetal, uShininess, uAlpha, uFogStart, uFogEnd;
    uniform int uUseTex; uniform sampler2D uTex; uniform vec2 uUVScale, uUVOffset;
    out vec4 outColor;
    void main() {
      vec3 base = uColor;
      if (uUseTex == 1) base *= texture(uTex, vUV * uUVScale + uUVOffset).rgb;
      vec3 N = normalize(vNorm), L = normalize(uLightDir), V = normalize(uCamPos - vWorldPos), H = normalize(L + V);
      float ndl = max(dot(N, L), 0.0), hemi = N.y * 0.5 + 0.5;
      float occ = mix(0.76, 1.0, hemi);
      float spec1 = pow(max(dot(N, H), 0.0), uShininess) * (0.28 + uMetal * 0.72);
      float spec2 = pow(max(dot(N, H), 0.0), uShininess * 0.22) * (0.14 + uMetal * 0.28);
      float fres = pow(1.0 - max(dot(N, V), 0.0), 2.8) * (0.20 + uMetal * 0.42);
      vec3 rimCol = mix(vec3(0.50, 0.86, 1.0), uLightColor, 0.30);
      vec3 lit = base * occ * (mix(uGroundColor, uSkyColor, hemi) * 0.72 + uLightColor * ndl * 0.98)
               + mix(uLightColor, vec3(1.0), 0.35) * (spec1 + spec2) + rimCol * fres + uEmissive;
      float fog = clamp((length(uCamPos - vWorldPos) - uFogStart) / max(1.0, uFogEnd - uFogStart), 0.0, 1.0);
      outColor = vec4(mix(lit, uFogColor, fog * 0.54), uAlpha);
    }`;
  const comp = (t, s) => { const sh = gl.createShader(t); gl.shaderSource(sh, s); gl.compileShader(sh); return sh; };
  const prog = gl.createProgram();
  gl.attachShader(prog, comp(gl.VERTEX_SHADER, VS)); gl.attachShader(prog, comp(gl.FRAGMENT_SHADER, FS));
  gl.linkProgram(prog); gl.useProgram(prog);
  const U = {};
  ["uVP","uModel","uNormalMat","uColor","uEmissive","uMetal","uShininess","uAlpha","uLightDir","uLightColor","uSkyColor","uGroundColor","uCamPos","uFogColor","uFogStart","uFogEnd","uUseTex","uTex","uUVScale","uUVOffset"].forEach(k => U[k] = gl.getUniformLocation(prog, k));

  const M4 = {
    mul(a, b) { const o = new Float32Array(16); for (let c=0;c<4;c++) for (let r=0;r<4;r++) o[c*4+r]=a[r]*b[c*4]+a[4+r]*b[c*4+1]+a[8+r]*b[c*4+2]+a[12+r]*b[c*4+3]; return o; },
    persp(fov, asp, n, f) { const t=1/Math.tan(fov*0.5), d=1/(n-f); return new Float32Array([t/asp,0,0,0, 0,t,0,0, 0,0,(f+n)*d,-1, 0,0,2*f*n*d,0]); },
    lookAt(e, tgt, up) {
      const zx=e[0]-tgt[0],zy=e[1]-tgt[1],zz=e[2]-tgt[2],zl=Math.hypot(zx,zy,zz)||1,z0=zx/zl,z1=zy/zl,z2=zz/zl;
      const xx=up[1]*z2-up[2]*z1,xy=up[2]*z0-up[0]*z2,xz=up[0]*z1-up[1]*z0,xl=Math.hypot(xx,xy,xz)||1,x0=xx/xl,x1=xy/xl,x2=xz/xl;
      const y0=z1*x2-z2*x1,y1=z2*x0-z0*x2,y2=z0*x1-z1*x0;
      return new Float32Array([x0,y0,z0,0, x1,y1,z1,0, x2,y2,z2,0, -(x0*e[0]+x1*e[1]+x2*e[2]), -(y0*e[0]+y1*e[1]+y2*e[2]), -(z0*e[0]+z1*e[1]+z2*e[2]), 1]);
    },
    trs(t, r, s) {
      const cx=Math.cos(r[0]),sx=Math.sin(r[0]),cy=Math.cos(r[1]),sy=Math.sin(r[1]),cz=Math.cos(r[2]),sz=Math.sin(r[2]);
      return new Float32Array([cy*cz*s[0],cy*sz*s[0],-sy*s[0],0, (sx*sy*cz-cx*sz)*s[1],(sx*sy*sz+cx*cz)*s[1],sx*cy*s[1],0, (cx*sy*cz+sx*sz)*s[2],(cx*sy*sz-sx*cz)*s[2],cx*cy*s[2],0, t[0],t[1],t[2],1]);
    },
    normalMat: m => new Float32Array([m[0],m[1],m[2], m[4],m[5],m[6], m[8],m[9],m[10]]),
    project(vp, p, w, h) {
      const cx=vp[0]*p[0]+vp[4]*p[1]+vp[8]*p[2]+vp[12], cy=vp[1]*p[0]+vp[5]*p[1]+vp[9]*p[2]+vp[13], cw=vp[3]*p[0]+vp[7]*p[1]+vp[11]*p[2]+vp[15];
      if (cw <= 0.05) return null; return [(cx/cw*0.5+0.5)*w, (0.5-cy/cw*0.5)*h];
    },
  };

  function makeVAO(pos, norm, uv, idx) {
    const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
    const bind = (l, d, sz) => { const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(d), gl.STATIC_DRAW); gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, sz, gl.FLOAT, false, 0, 0); };
    bind(0, pos, 3); bind(1, norm, 3); bind(2, uv, 2);
    const ib = gl.createBuffer(); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(idx), gl.STATIC_DRAW);
    gl.bindVertexArray(null); return { vao, count: idx.length };
  }
  function makeFacetMesh(tris) {
    const p=[],n=[],u=[],idx=[];
    tris.forEach((tri, ti) => {
      const [a,b,c]=tri, ux=b[0]-a[0],uy=b[1]-a[1],uz=b[2]-a[2], vx=c[0]-a[0],vy=c[1]-a[1],vz=c[2]-a[2];
      let nx=uy*vz-uz*vy, ny=uz*vx-ux*vz, nz=ux*vy-uy*vx; const l=Math.hypot(nx,ny,nz)||1; nx/=l; ny/=l; nz/=l;
      const base=ti*3; p.push(...a,...b,...c); n.push(nx,ny,nz,nx,ny,nz,nx,ny,nz); u.push(0,0,1,0,0.5,1); idx.push(base,base+1,base+2);
    });
    return makeVAO(p,n,u,idx);
  }
  const buildBox = () => {
    const p=[],n=[],u=[],i=[];
    [[[0,0,1],[[-.5,-.5,.5],[.5,-.5,.5],[.5,.5,.5],[-.5,.5,.5]]],[[0,0,-1],[[.5,-.5,-.5],[-.5,-.5,-.5],[-.5,.5,-.5],[.5,.5,-.5]]],[[1,0,0],[[.5,-.5,.5],[.5,-.5,-.5],[.5,.5,-.5],[.5,.5,.5]]],[[-1,0,0],[[-.5,-.5,-.5],[-.5,-.5,.5],[-.5,.5,.5],[-.5,.5,-.5]]],[[0,1,0],[[-.5,.5,.5],[.5,.5,.5],[.5,.5,-.5],[-.5,.5,-.5]]],[[0,-1,0],[[-.5,-.5,-.5],[.5,-.5,-.5],[.5,-.5,.5],[-.5,-.5,.5]]]].forEach((f,fi)=>{const b=fi*4;f[1].forEach((v,vi)=>{p.push(...v);n.push(...f[0]);u.push(vi===1||vi===2?1:0,vi>=2?1:0);});i.push(b,b+1,b+2,b,b+2,b+3);});
    return makeVAO(p,n,u,i);
  };
  // Sculpted chamfered 3D armor block (beveled edges catch crisp rim specular!)
  const buildBevelBox = (bv = 0.12) => {
    const a = 0.5, c = 0.5 - bv, p = [], n = [], u = [], idx = [];
    const quad = (v0, v1, v2, v3, nrm) => {
      const base = p.length / 3;
      const len = Math.hypot(nrm[0], nrm[1], nrm[2]) || 1, nx = nrm[0]/len, ny = nrm[1]/len, nz = nrm[2]/len;
      p.push(...v0, ...v1, ...v2, ...v3);
      n.push(nx,ny,nz, nx,ny,nz, nx,ny,nz, nx,ny,nz);
      u.push(0,0, 1,0, 1,1, 0,1);
      idx.push(base, base+1, base+2, base, base+2, base+3);
    };
    // 6 main inset faces
    quad([-c,-c,a],[c,-c,a],[c,c,a],[-c,c,a],[0,0,1]);
    quad([c,-c,-a],[-c,-c,-a],[-c,c,-a],[c,c,-a],[0,0,-1]);
    quad([a,-c,c],[a,-c,-c],[a,c,-c],[a,c,c],[1,0,0]);
    quad([-a,-c,-c],[-a,-c,c],[-a,c,c],[-a,c,-c],[-1,0,0]);
    quad([-c,a,c],[c,a,c],[c,a,-c],[-c,a,-c],[0,1,0]);
    quad([-c,-a,-c],[c,-a,-c],[c,-a,c],[-c,-a,c],[0,-1,0]);
    // 12 beveled chamfer edge strips
    quad([-c,c,a],[c,c,a],[c,a,c],[-c,a,c],[0,1,1]);
    quad([c,c,-a],[-c,c,-a],[-c,a,-c],[c,a,-c],[0,1,-1]);
    quad([c,-c,a],[-c,-c,a],[-c,-a,c],[c,-a,c],[0,-1,1]);
    quad([-c,-c,-a],[c,-c,-a],[c,-a,-c],[-c,-a,-c],[0,-1,-1]);
    quad([a,c,c],[a,c,-c],[c,a,-c],[c,a,c],[1,1,0]);
    quad([-a,c,-c],[-a,c,c],[-c,a,c],[-c,a,-c],[-1,1,0]);
    quad([a,-c,-c],[a,-c,c],[c,-a,c],[c,-a,-c],[1,-1,0]);
    quad([-a,-c,c],[-a,-c,-c],[-c,-a,-c],[-c,-a,c],[-1,-1,0]);
    quad([c,-c,a],[a,-c,c],[a,c,c],[c,c,a],[1,0,1]);
    quad([-a,-c,c],[-c,-c,a],[-c,c,a],[-a,c,c],[-1,0,1]);
    quad([a,-c,-c],[c,-c,-a],[c,c,-a],[a,c,-c],[1,0,-1]);
    quad([-c,-c,-a],[-a,-c,-c],[-a,c,-c],[-c,c,-a],[-1,0,-1]);
    return makeVAO(p,n,u,idx);
  };
  const buildSphere = (seg=18,ring=12) => {
    const p=[],n=[],u=[],i=[];
    for(let y=0;y<=ring;y++){const v=y/ring,ph=v*Math.PI;for(let x=0;x<=seg;x++){const uu=x/seg,th=uu*Math.PI*2;const sx=Math.sin(ph)*Math.cos(th),sy=Math.cos(ph),sz=Math.sin(ph)*Math.sin(th);p.push(sx*.5,sy*.5,sz*.5);n.push(sx,sy,sz);u.push(uu,v);}}
    for(let y=0;y<ring;y++)for(let x=0;x<seg;x++){const a=y*(seg+1)+x,b=a+seg+1;i.push(a,a+1,b,a+1,b+1,b);}
    return makeVAO(p,n,u,i);
  };
  const buildDome = (seg=20,ring=9) => {
    const p=[],n=[],u=[],i=[];
    for(let y=0;y<=ring;y++){const v=y/ring,ph=v*Math.PI*0.5;for(let x=0;x<=seg;x++){const uu=x/seg,th=uu*Math.PI*2;const sx=Math.sin(ph)*Math.cos(th),sy=Math.cos(ph),sz=Math.sin(ph)*Math.sin(th);p.push(sx*.5,sy*.5,sz*.5);n.push(sx,sy,sz);u.push(uu,v);}}
    for(let y=0;y<ring;y++)for(let x=0;x<seg;x++){const a=y*(seg+1)+x,b=a+seg+1;i.push(a,a+1,b,a+1,b+1,b);}
    return makeVAO(p,n,u,i);
  };
  const buildCone = (seg=14) => {
    const p=[],n=[],u=[],i=[];
    for(let s=0;s<=seg;s++){const a=s/seg*Math.PI*2,c=Math.cos(a),sn=Math.sin(a);p.push(c*.5,-.5,sn*.5);n.push(c,.4,sn);u.push(s/seg,0);p.push(0,.5,0);n.push(c,.4,sn);u.push(s/seg,1);}
    for(let s=0;s<seg;s++){const a=s*2;i.push(a,a+2,a+1);}
    return makeVAO(p,n,u,i);
  };
  const buildCyl = (seg=14) => {
    const p=[],n=[],u=[],i=[];
    for(let y=0;y<=1;y++){const py=y-.5;for(let s=0;s<=seg;s++){const a=s/seg*Math.PI*2,c=Math.cos(a),sn=Math.sin(a);p.push(c*.5,py,sn*.5);n.push(c,0,sn);u.push(s/seg,y);}}
    for(let s=0;s<seg;s++){const a=s,b=s+seg+1;i.push(a,a+1,b,a+1,b+1,b);}
    const bt=p.length/3;p.push(0,.5,0);n.push(0,1,0);u.push(.5,.5);for(let s=0;s<=seg;s++){const a=s/seg*Math.PI*2;p.push(Math.cos(a)*.5,.5,Math.sin(a)*.5);n.push(0,1,0);u.push(.5,.5);}for(let s=1;s<=seg;s++)i.push(bt,bt+s+1,bt+s);
    const bb=p.length/3;p.push(0,-.5,0);n.push(0,-1,0);u.push(.5,.5);for(let s=0;s<=seg;s++){const a=s/seg*Math.PI*2;p.push(Math.cos(a)*.5,-.5,Math.sin(a)*.5);n.push(0,-1,0);u.push(.5,.5);}for(let s=1;s<=seg;s++)i.push(bb,bb+s,bb+s+1);
    return makeVAO(p,n,u,i);
  };
  const buildDisc = (seg=22) => {
    const p=[0,0,0],n=[0,1,0],u=[.5,.5],i=[];for(let s=0;s<=seg;s++){const a=s/seg*Math.PI*2;p.push(Math.cos(a)*.5,0,Math.sin(a)*.5);n.push(0,1,0);u.push(.5,.5);}for(let s=1;s<=seg;s++)i.push(0,s+1,s);return makeVAO(p,n,u,i);
  };
  const buildRing = (inn=0.76,out=1,seg=32) => {
    const p=[],n=[],u=[],i=[];for(let s=0;s<=seg;s++){const a=s/seg*Math.PI*2,c=Math.cos(a),sn=Math.sin(a);p.push(c*inn,0,sn*inn);n.push(0,1,0);u.push(s/seg,0);p.push(c*out,0,sn*out);n.push(0,1,0);u.push(s/seg,1);}for(let s=0;s<seg;s++){const a=s*2;i.push(a,a+2,a+1,a+1,a+2,a+3);}return makeVAO(p,n,u,i);
  };
  const buildJetWing = () => makeFacetMesh([
    [[0, 0.08, -1.6], [-2.1, -0.02, 0.9], [0, 0.02, 0.7]],
    [[0, 0.08, -1.6], [0, 0.02, 0.7], [2.1, -0.02, 0.9]],
    [[0, -0.04, -1.6], [0, -0.04, 0.7], [-2.1, -0.02, 0.9]],
    [[0, -0.04, -1.6], [2.1, -0.02, 0.9], [0, -0.04, 0.7]],
  ]);

  const bridgeY = z => z >= -2.5 ? 0 : Math.min(6.4, Math.pow((-z - 2.5) / 23.0, 1.45) * 1.85);
  const bridgeSlopePitch = z => Math.atan2(bridgeY(z - 0.5) - bridgeY(z + 0.5), 1.0);
  const buildBridgeDeck = () => {
    const p=[],n=[],u=[],idx=[],segs=48,z0=12,z1=-62;
    for(let s=0;s<=segs;s++){const t=s/segs,z=z0+(z1-z0)*t,y=bridgeY(z),pi=bridgeSlopePitch(z);p.push(-BRIDGE_HALF_W,y,z,BRIDGE_HALF_W,y,z);n.push(0,Math.cos(pi),Math.sin(pi),0,Math.cos(pi),Math.sin(pi));u.push(0,t*5.5,1,t*5.5);}
    for(let s=0;s<segs;s++){const a=s*2;idx.push(a,a+1,a+2,a+1,a+3,a+2);}return makeVAO(p,n,u,idx);
  };
  const buildCurbWall = side => {
    const p=[],n=[],u=[],idx=[],segs=48,z0=12,z1=-62,xIn=side*(BRIDGE_HALF_W+.01),xOut=side*(BRIDGE_HALF_W+.52),h=.52;
    for(let s=0;s<=segs;s++){const t=s/segs,z=z0+(z1-z0)*t,y=bridgeY(z),b=s*4;p.push(xIn,y,z,xIn,y+h,z,xIn,y+h,z,xOut,y+h,z);n.push(-side,0,0,-side,0,0,0,1,0,0,1,0);u.push(0,t*14,1,t*14,0,t*14,1,t*14);if(s<segs){const nb=(s+1)*4;if(side>0)idx.push(b,b+1,nb,b+1,nb+1,nb,b+2,b+3,nb+2,b+3,nb+3,nb+2);else idx.push(b,nb,b+1,b+1,nb,nb+1,b+2,nb+2,b+3,b+3,nb+2,nb+3);}}
    return makeVAO(p,n,u,idx);
  };
  const buildCurbCap = side => {
    const p=[],n=[],u=[],idx=[],segs=48,z0=12,z1=-62,xIn=side*(BRIDGE_HALF_W-.02),xOut=side*(BRIDGE_HALF_W+.30),yb=.52,h=.14;
    for(let s=0;s<=segs;s++){const t=s/segs,z=z0+(z1-z0)*t,y=bridgeY(z)+yb,b=s*4;p.push(xIn,y,z,xIn,y+h,z,xIn,y+h,z,xOut,y+h,z);n.push(-side,0,0,-side,0,0,0,1,0,0,1,0);u.push(0,t*28,.35,t*28,.35,t*28,1,t*28);if(s<segs){const nb=(s+1)*4;if(side>0)idx.push(b,b+1,nb,b+1,nb+1,nb,b+2,b+3,nb+2,b+3,nb+3,nb+2);else idx.push(b,nb,b+1,b+1,nb,nb+1,b+2,nb+2,b+3,b+3,nb+2,nb+3);}}
    return makeVAO(p,n,u,idx);
  };

  const MESH = {
    box: buildBox(), bevel: buildBevelBox(0.13), sphere: buildSphere(), dome: buildDome(),
    cone: buildCone(), cyl: buildCyl(), disc: buildDisc(), ring: buildRing(0.76, 1.0, 32),
    jetWing: buildJetWing(), deck: buildBridgeDeck(),
    curbL: buildCurbWall(-1), curbR: buildCurbWall(1), capL: buildCurbCap(-1), capR: buildCurbCap(1),
    capeTop: makeFacetMesh([[[.08,.12,0],[-.72,.08,.34],[-.14,-.06,.14]],[[-.72,.08,.34],[-1.58,-.06,.58],[-.94,-.22,.48]],[[.08,.12,0],[-.46,.16,.20],[-.72,.08,.34]]]),
    capeUnder: makeFacetMesh([[[-.14,-.06,.14],[-.72,.08,.34],[-.94,-.22,.48]],[[-.94,-.22,.48],[-1.58,-.06,.58],[-1.18,-.34,.54]],[[.02,-.03,.06],[-.94,-.22,.48],[-.46,-.28,.28]]]),
    capeTail: makeFacetMesh([[[-.08,-.04,.10],[-.94,-.22,.48],[-.38,-.26,.24]],[[-.94,-.22,.48],[-1.32,-.36,.52],[-.56,-.34,.30]]]),
  };

  function makeTex(w, h, fn) {
    const c = document.createElement("canvas"); c.width = w; c.height = h; fn(c.getContext("2d"), w, h);
    const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, c);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.generateMipmap(gl.TEXTURE_2D); return t;
  }
  // Procedural brushed metallic alloy texture with beveled panel seams & corner rivets!
  const TEX_ALLOY = makeTex(256, 256, (ctx, w, h) => {
    ctx.fillStyle = "#e4eaf2"; ctx.fillRect(0, 0, w, h);
    for (let y = 0; y < h; y += 2) {
      const a = 0.03 + Math.random() * 0.06;
      ctx.fillStyle = Math.random() > 0.5 ? `rgba(255,255,255,${a})` : `rgba(30,45,70,${a})`;
      ctx.fillRect(0, y, w, 1.5);
    }
    ctx.strokeStyle = "rgba(18, 28, 44, 0.42)"; ctx.lineWidth = 4;
    ctx.strokeRect(4, 4, w - 8, h - 8);
    ctx.beginPath(); ctx.moveTo(0, h * 0.5); ctx.lineTo(w, h * 0.5); ctx.stroke();
    ctx.strokeStyle = "rgba(255,255,255,0.45)"; ctx.lineWidth = 2;
    ctx.strokeRect(8, 8, w - 16, h - 16);
    // Corner rivets
    for (const [rx, ry] of [[18,18],[w-18,18],[18,h-18],[w-18,h-18],[18,h/2-12],[w-18,h/2-12],[18,h/2+12],[w-18,h/2+12]]) {
      ctx.fillStyle = "rgba(20,30,48,0.45)"; ctx.beginPath(); ctx.arc(rx, ry, 4.5, 0, Math.PI * 2); ctx.fill();
      ctx.fillStyle = "rgba(255,255,255,0.65)"; ctx.beginPath(); ctx.arc(rx - 1, ry - 1, 2, 0, Math.PI * 2); ctx.fill();
    }
  });
  const TEX_ASPHALT = makeTex(512, 512, (ctx, w, h) => {
    const g = ctx.createLinearGradient(0,0,w,0); g.addColorStop(0,"#2d333d"); g.addColorStop(0.5,"#3a414d"); g.addColorStop(1,"#2d333d");
    ctx.fillStyle = g; ctx.fillRect(0,0,w,h);
    ctx.fillStyle="rgba(18,22,29,0.28)"; ctx.fillRect(w*.16,0,w*.10,h); ctx.fillRect(w*.30,0,w*.08,h); ctx.fillRect(w*.62,0,w*.08,h); ctx.fillRect(w*.74,0,w*.10,h);
    for (let i=0;i<8000;i++) { const v=34+Math.random()*48; ctx.fillStyle=`rgba(${v},${v+3},${v+8},0.22)`; ctx.fillRect(Math.random()*w,Math.random()*h,2,2); }
    ctx.fillStyle="rgba(226,232,240,0.66)"; ctx.fillRect(14,0,5,h); ctx.fillRect(w-19,0,5,h);
    ctx.fillStyle="rgba(241,245,249,0.88)"; for(let y=16;y<h;y+=128) ctx.fillRect(w*.5-8,y,16,60);
  });
  const TEX_HAZARD = makeTex(128, 128, (ctx, w, h) => {
    ctx.fillStyle="#eab308"; ctx.fillRect(0,0,w,h); ctx.fillStyle="#171c24";
    for(let i=-h;i<w+h;i+=44){ctx.beginPath();ctx.moveTo(i,0);ctx.lineTo(i+22,0);ctx.lineTo(i-22,h);ctx.lineTo(i-44,h);ctx.closePath();ctx.fill();}
  });

  function drawMesh(mesh, pos, rot, scale, color, o={}) {
    const m = M4.trs(pos, rot, scale);
    gl.uniformMatrix4fv(U.uModel, false, m); gl.uniformMatrix3fv(U.uNormalMat, false, M4.normalMat(m));
    gl.uniform3fv(U.uColor, color); gl.uniform3fv(U.uEmissive, o.em || [0,0,0]);
    gl.uniform1f(U.uMetal, o.metal ?? 0.35); gl.uniform1f(U.uShininess, o.shine ?? 36); gl.uniform1f(U.uAlpha, o.alpha ?? 1);
    if (o.tex) {
      gl.uniform1i(U.uUseTex, 1); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, o.tex);
      gl.uniform1i(U.uTex, 0); gl.uniform2fv(U.uUVScale, o.uvScale || [1,1]); gl.uniform2fv(U.uUVOffset, o.uvOff || [0,0]);
    } else gl.uniform1i(U.uUseTex, 0);
    gl.bindVertexArray(mesh.vao); gl.drawElements(gl.TRIANGLES, mesh.count, gl.UNSIGNED_SHORT, 0);
  }

  function drawWeaponModel(wx, wy, wz, sc, wId, kick, spin) {
    const DARK=[.15,.19,.26], COB=[.14,.38,.82], GOLD=[.96,.76,.18], SILV=[.80,.86,.94], CYAN=[.35,.94,1];
    const z = wz + kick;
    if (wId === "shotgun") {
      drawMesh(MESH.bevel, [wx, wy, z], [.04,0,0], [.36*sc,.30*sc,1.18*sc], DARK, { tex: TEX_ALLOY, metal:.82, shine:78 });
      drawMesh(MESH.cyl, [wx-.09*sc, wy+.04*sc, z-.72*sc], [Math.PI*.5,0,0], [.14*sc,.52*sc,.14*sc], SILV, { metal:.92, shine:96 });
      drawMesh(MESH.cyl, [wx+.09*sc, wy+.04*sc, z-.72*sc], [Math.PI*.5,0,0], [.14*sc,.52*sc,.14*sc], SILV, { metal:.92, shine:96 });
      drawMesh(MESH.bevel, [wx, wy+.16*sc, z-.22*sc], [.04,0,0], [.34*sc,.09*sc,.62*sc], CYAN, { em:[.25,.85,1], metal:0 });
    } else if (wId === "arc") {
      drawMesh(MESH.bevel, [wx, wy, z], [.04,0,0], [.28*sc,.30*sc,1.22*sc], COB, { tex: TEX_ALLOY, metal:.84, shine:86 });
      drawMesh(MESH.box, [wx-.12*sc, wy, z-.68*sc], [0,0,0], [.06*sc,.16*sc,.58*sc], SILV, { metal:.90 });
      drawMesh(MESH.box, [wx+.12*sc, wy, z-.68*sc], [0,0,0], [.06*sc,.16*sc,.58*sc], SILV, { metal:.90 });
      drawMesh(MESH.sphere, [wx, wy+.02*sc, z-.74*sc], [0,0,0], [.20*sc,.20*sc,.24*sc], CYAN, { em:[.42,.95,1], metal:0 });
    } else if (wId === "vulcan") {
      drawMesh(MESH.bevel, [wx, wy, z+.08*sc], [.04,0,0], [.36*sc,.36*sc,1.02*sc], DARK, { tex: TEX_ALLOY, metal:.82, shine:78 });
      drawMesh(MESH.bevel, [wx, wy+.16*sc, z+.02*sc], [.04,0,0], [.38*sc,.12*sc,.72*sc], GOLD, { tex: TEX_ALLOY, metal:.88, shine:90 });
      for (let k = 0; k < 3; k++) {
        const a = spin + k * (Math.PI * 2 / 3);
        drawMesh(MESH.cyl, [wx + Math.cos(a)*0.11*sc, wy + Math.sin(a)*0.11*sc, z-.74*sc], [Math.PI*.5,0,0], [.09*sc,.72*sc,.09*sc], SILV, { metal:.92, shine:96 });
      }
      drawMesh(MESH.cyl, [wx, wy, z-.92*sc], [Math.PI*.5,0,0], [.30*sc,.10*sc,.30*sc], GOLD, { metal:.88 });
    } else {
      drawMesh(MESH.bevel, [wx, wy, z], [.05,0,0], [.28*sc,.32*sc,1.38*sc], DARK, { tex: TEX_ALLOY, metal:.80, shine:78 });
      drawMesh(MESH.bevel, [wx, wy+.11*sc, z-.06*sc], [.05,0,0], [.30*sc,.14*sc,.88*sc], COB, { tex: TEX_ALLOY, metal:.84, shine:88 });
      drawMesh(MESH.bevel, [wx, wy-.18*sc, z+.10*sc], [.05,0,0], [.18*sc,.24*sc,.24*sc], GOLD, { metal:.88, shine:84 });
      drawMesh(MESH.box, [wx, wy+.21*sc, z+.02*sc], [.05,0,0], [.14*sc,.08*sc,.74*sc], CYAN, { em:[.24,.82,1], metal:0 });
      drawMesh(MESH.cyl, [wx, wy+.02*sc, z-.74*sc], [Math.PI*.5,0,0], [.20*sc,.28*sc,.20*sc], GOLD, { metal:.88, shine:90 });
      drawMesh(MESH.cyl, [wx, wy+.02*sc, z-.90*sc], [Math.PI*.5,0,0], [.14*sc,.18*sc,.14*sc], SILV, { metal:.92, shine:96 });
    }
    // Crisp 3D muzzle flash star on shot
    if (state.muzzleFlash > 0) {
      const msz = (0.36 + state.muzzleFlash * 3.5) * sc;
      drawMesh(MESH.sphere, [wx, wy + 0.02*sc, z - 1.12*sc], [0,0,0], [msz, msz, msz*1.6], [1, 0.94, 0.56], { em:[1,0.78,0.22], metal:0 });
    }
  }

  function drawHero(x, z, phase, scale=1.0, showRing=true, isLeader=false) {
    const y0 = bridgeY(z), pitch = bridgeSlopePitch(z);
    const bob = Math.abs(Math.sin(phase * 6.5)) * 0.07 * scale;
    const stride = Math.sin(phase * 6.5) * 0.42;
    drawMesh(MESH.disc, [x, y0+.028, z], [pitch,0,0], [1.28*scale,1,1.15*scale], [.02,.04,.08], { alpha:.48, metal:0 });
    drawMesh(MESH.disc, [x+.42*scale, y0+.024, z+.34*scale], [pitch,-.35,0], [1.55*scale,1,2.05*scale], [.01,.03,.07], { alpha:.36, metal:0 });
    if (showRing) drawMesh(MESH.ring, [x, y0+.05, z], [pitch,0,0], [1.08*scale,1,1.08*scale], [1,.85,.14], { em:[.68,.48,.02], alpha:.96, metal:0 });
    const COB=[.14,.38,.82], DARK=[.16,.20,.28], GOLD=[.96,.76,.18], SILV=[.80,.86,.94], CYAN=[.35,.94,1];
    // Sculpted beveled legs & knee plates
    drawMesh(MESH.bevel, [x-.22*scale, y0+.35*scale+bob, z+stride*.18*scale], [stride,0,0], [.28*scale,.56*scale,.31*scale], COB, { tex: TEX_ALLOY, metal:.74, shine:68 });
    drawMesh(MESH.bevel, [x+.22*scale, y0+.35*scale+bob, z-stride*.18*scale], [-stride,0,0], [.28*scale,.56*scale,.31*scale], COB, { tex: TEX_ALLOY, metal:.74, shine:68 });
    drawMesh(MESH.bevel, [x-.22*scale, y0+.42*scale+bob, z+stride*.18*scale], [stride,0,0], [.31*scale,.15*scale,.34*scale], DARK, { metal:.80 });
    drawMesh(MESH.bevel, [x+.22*scale, y0+.42*scale+bob, z-stride*.18*scale], [-stride,0,0], [.31*scale,.15*scale,.34*scale], DARK, { metal:.80 });
    drawMesh(MESH.bevel, [x-.22*scale, y0+.12*scale+bob, z+stride*.26*scale], [0,0,0], [.32*scale,.21*scale,.44*scale], GOLD, { tex: TEX_ALLOY, metal:.86, shine:82 });
    drawMesh(MESH.bevel, [x+.22*scale, y0+.12*scale+bob, z-stride*.26*scale], [0,0,0], [.32*scale,.21*scale,.44*scale], GOLD, { tex: TEX_ALLOY, metal:.86, shine:82 });
    // Sculpted alloy torso & waist belt
    drawMesh(MESH.bevel, [x, y0+.88*scale+bob, z], [0,0,0], [.80*scale,.69*scale,.55*scale], COB, { tex: TEX_ALLOY, metal:.78, shine:78 });
    drawMesh(MESH.bevel, [x, y0+.63*scale+bob, z], [0,0,0], [.84*scale,.15*scale,.58*scale], GOLD, { metal:.88, shine:86 });
    drawMesh(MESH.bevel, [x, y0+.70*scale+bob, z], [0,0,0], [.75*scale,.12*scale,.52*scale], DARK, { metal:.72 });
    // Domed beveled pauldrons
    drawMesh(MESH.dome, [x-.47*scale, y0+1.00*scale+bob, z], [0,0,.22], [.46*scale,.42*scale,.46*scale], GOLD, { tex: TEX_ALLOY, metal:.88, shine:86 });
    drawMesh(MESH.dome, [x+.47*scale, y0+1.00*scale+bob, z], [0,0,-.22], [.46*scale,.42*scale,.46*scale], GOLD, { tex: TEX_ALLOY, metal:.88, shine:86 });
    // Recessed backpack with glowing emerald +
    drawMesh(MESH.bevel, [x, y0+.90*scale+bob, z+.36*scale], [0,0,0], [.60*scale,.62*scale,.32*scale], COB, { tex: TEX_ALLOY, metal:.74, shine:68 });
    drawMesh(MESH.box, [x, y0+.90*scale+bob, z+.49*scale], [0,0,0], [.44*scale,.46*scale,.10*scale], DARK, { metal:.62, shine:50 });
    drawMesh(MESH.box, [x, y0+.90*scale+bob, z+.55*scale], [0,0,0], [.10*scale,.30*scale,.05*scale], [.18,.96,.54], { em:[.14,.86,.40], metal:0 });
    drawMesh(MESH.box, [x, y0+.90*scale+bob, z+.55*scale], [0,0,0], [.30*scale,.10*scale,.05*scale], [.18,.96,.54], { em:[.14,.86,.40], metal:0 });
    // Sculpted helmet
    drawMesh(MESH.sphere, [x, y0+1.56*scale+bob, z], [0,0,0], [.99*scale,.90*scale,.95*scale], COB, { tex: TEX_ALLOY, metal:.82, shine:94 });
    drawMesh(MESH.bevel, [x, y0+1.96*scale+bob, z-.02*scale], [0,0,0], [.19*scale,.18*scale,.78*scale], GOLD, { metal:.90, shine:98 });
    drawMesh(MESH.bevel, [x, y0+1.62*scale+bob, z+.42*scale], [0,0,0], [.22*scale,.32*scale,.14*scale], GOLD, { metal:.88, shine:88 });
    drawMesh(MESH.box, [x, y0+1.50*scale+bob, z-.44*scale], [0,0,0], [.64*scale,.18*scale,.10*scale], CYAN, { em:[.32,.88,1], metal:0 });
    drawMesh(MESH.cyl, [x-.50*scale, y0+1.54*scale+bob, z], [0,0,Math.PI*.5], [.31*scale,.18*scale,.31*scale], SILV, { metal:.90, shine:94 });
    drawMesh(MESH.cyl, [x+.50*scale, y0+1.54*scale+bob, z], [0,0,Math.PI*.5], [.31*scale,.18*scale,.31*scale], SILV, { metal:.90, shine:94 });
    drawMesh(MESH.cyl, [x-.59*scale, y0+1.54*scale+bob, z], [0,0,Math.PI*.5], [.16*scale,.08*scale,.16*scale], GOLD, { metal:.92 });
    drawMesh(MESH.cyl, [x+.59*scale, y0+1.54*scale+bob, z], [0,0,Math.PI*.5], [.16*scale,.08*scale,.16*scale], GOLD, { metal:.92 });
    const wId = state.run ? state.run.weapon : "falcon";
    drawWeaponModel(x + 0.60*scale, y0 + 0.94*scale + bob, z - 0.44*scale, scale, wId, isLeader ? state.recoilKick : 0, state.time * 18);
    // 3D multi-facet origami crimson scarf
    const wv = Math.sin(phase * 5.6) * 0.07;
    const cp = [x - 0.08*scale, y0 + 1.24*scale + bob, z + 0.28*scale], cr = [wv, 0.05, -0.03];
    drawMesh(MESH.capeTop, cp, cr, [1.06*scale, scale, scale], [.95,.24,.24], { em:[.10,.01,.01], metal:.10, shine:22 });
    drawMesh(MESH.capeUnder, cp, cr, [1.06*scale, scale, scale], [.58,.08,.11], { em:[.03,0,0], metal:.08, shine:12 });
    drawMesh(MESH.capeTail, cp, [-wv*.8,.10,.06], [.96*scale,.96*scale,scale], [.72,.12,.14], { em:[.05,0,0], metal:.08, shine:14 });
  }

  function drawDrone(x, y, z) {
    drawMesh(MESH.bevel, [x,y,z], [0,0,0], [.88,.14,.24], [.96,.76,.20], { tex: TEX_ALLOY, metal:.88, shine:92 });
    drawMesh(MESH.sphere, [x,y,z], [0,0,0], [.54,.54,.54], [.14,.38,.86], { tex: TEX_ALLOY, metal:.82, shine:90 });
    drawMesh(MESH.sphere, [x,y,z+.23], [0,0,0], [.24,.24,.12], [.42,.96,1], { em:[.32,.90,1], metal:0 });
  }

  function drawEnemy(e, t) {
    const y0 = bridgeY(e.z), pitch = bridgeSlopePitch(e.z), fl = e.flash > 0 ? [.65,.45,.25] : [0,0,0];
    drawMesh(MESH.disc, [e.x, y0+.03, e.z], [pitch,0,0], [1.14,1,.96], [.02,.04,.08], { alpha:.44, metal:0 });
    if (e.kind === "box") {
      drawMesh(MESH.bevel, [e.x, y0+.44, e.z], [0,0,0], [.78,.64,.66], [.96,.68,.14], { tex: TEX_ALLOY, em:fl, metal:.74, shine:72 });
      drawMesh(MESH.box, [e.x, y0+.54, e.z+.34], [0,0,0], [.44,.16,.06], [.24,.94,1], { em:[.22,.85,1], metal:0 });
      drawMesh(MESH.bevel, [e.x, y0+.16, e.z], [0,0,0], [.82,.14,.72], [.18,.20,.26], { metal:.78 });
      return;
    }
    if (e.kind === "drone_e") {
      const hy = y0 + 2.05 + Math.sin(t * 4.2 + e.x) * 0.22;
      drawMesh(MESH.jetWing, [e.x, hy, e.z], [0, Math.PI, 0], [.62, .62, .62], [.22,.20,.30], { tex: TEX_ALLOY, em:fl, metal:.84, shine:86 });
      drawMesh(MESH.sphere, [e.x, hy+.04, e.z+.25], [0,0,0], [.30,.24,.34], [1,.22,.28], { em:[.95,.18,.22], metal:0 });
      return;
    }
    if (e.kind === "charger") {
      const wg = Math.abs(Math.sin(t * 14 + e.x * 2)) * 0.14;
      drawMesh(MESH.bevel, [e.x, y0+.42+wg, e.z], [0.18,0,0], [.52,.42,1.15], [.94,.34,.14], { tex: TEX_ALLOY, em:fl, metal:.72, shine:84 });
      drawMesh(MESH.cone, [e.x, y0+.52+wg, e.z+.62], [Math.PI*.5,0,0], [.36,.42,.36], [1,.78,.22], { em:[.95,.42,.08], metal:.6 });
      drawMesh(MESH.box, [e.x-.12, y0+.58+wg, e.z+.46], [0,0,0], [.12,.08,.06], [1,.95,.45], { em:[1,.88,.25], metal:0 });
      drawMesh(MESH.box, [e.x+.12, y0+.58+wg, e.z+.46], [0,0,0], [.12,.08,.06], [1,.95,.45], { em:[1,.88,.25], metal:0 });
      for (const s of [-1, 1]) for (const zo of [-.34, .34]) drawMesh(MESH.box, [e.x+s*.30, y0+.20, e.z+zo], [Math.sin(t*16+zo)*0.6,0,0], [.12,.38,.12], [.2,.22,.28], { metal:.8 });
      return;
    }
    if (e.kind === "heavy") {
      const wg = Math.sin(t*6+e.x*2)*.03;
      drawMesh(MESH.bevel, [e.x, y0+.72+wg, e.z], [0,0,0], [1.10,.96,.84], [.44,.16,.52], { tex: TEX_ALLOY, em:fl, metal:.78, shine:82 });
      drawMesh(MESH.bevel, [e.x, y0+.24, e.z-.1], [0,0,0], [.96,.36,.72], [.18,.20,.28], { metal:.82 });
      drawMesh(MESH.dome, [e.x, y0+1.16+wg, e.z], [0,0,0], [.78,.42,.72], [.62,.20,.68], { tex: TEX_ALLOY, metal:.84, shine:90 });
      if (e.hp > e.maxHp * 0.5) {
        drawMesh(MESH.bevel, [e.x, y0+.68+wg, e.z+.54], [0,0,0], [1.26,.86,.10], [.22,.82,1], { em:[.18,.68,.95], alpha:.76, metal:.2 });
      }
      return;
    }
    // Spider-bot with glossy alloy dome carapace + 6 articulated 2-segment legs
    const wg = Math.sin(t*9+e.x*3)*.04;
    drawMesh(MESH.cyl, [e.x, y0+.34+wg, e.z], [0,0,0], [.94,.18,.80], [.14,.16,.22], { metal:.84, shine:70 });
    drawMesh(MESH.dome, [e.x, y0+.38+wg, e.z], [0,0,0], [1.02,.76,.88], [.90,.16,.16], { tex: TEX_ALLOY, em:fl, metal:.68, shine:96 });
    drawMesh(MESH.box, [e.x-.17, y0+.46+wg, e.z+.39], [0,0,0], [.19,.10,.08], [.38,.96,1], { em:[.28,.92,1], metal:0 });
    drawMesh(MESH.box, [e.x+.17, y0+.46+wg, e.z+.39], [0,0,0], [.19,.10,.08], [.38,.96,1], { em:[.28,.92,1], metal:0 });
    for (const s of [-1, 1]) for (const zo of [-.26, 0, .26]) {
      const pump = Math.sin(t * 10 + zo * 5 + e.x) * 0.14;
      drawMesh(MESH.box, [e.x+s*.52, y0+.30+pump*0.2, e.z+zo], [0,0,-s*.85], [.12,.36,.12], [.22,.24,.30], { metal:.82 });
      drawMesh(MESH.box, [e.x+s*.66, y0+.14, e.z+zo], [0,0,s*.22], [.10,.30,.10], [.14,.16,.22], { metal:.82 });
    }
  }

  function drawIronCrabBoss(b, t) {
    const z = b.z, y0 = bridgeY(z), fl = b.flash > 0 ? [.35,.22,.14] : [0,0,0];
    const palettes = [
      { gun:[.21,.25,.32], hull:[.76,.15,.16], accent:[.94,.68,.16], core:[.42,.96,1] },
      { gun:[.16,.24,.38], hull:[.18,.44,.84], accent:[.98,.80,.20], core:[.45,.96,1] },
      { gun:[.14,.15,.20], hull:[.62,.10,.14], accent:[1,.72,.16],  core:[1,.35,.22] },
    ];
    const pal = palettes[b.variant % 3];
    drawMesh(MESH.disc, [0, y0+.04, z+.6], [bridgeSlopePitch(z),0,0], [8.6,1,5.4], [.04,.02,.05], { alpha:.48, metal:0 });
    for (const s of [-2.5, 2.5]) {
      drawMesh(MESH.bevel, [s, y0+.80, z], [0,0,0], [1.54,1.50,3.70], [.12,.15,.20], { tex: TEX_ALLOY, metal:.80 });
      drawMesh(MESH.bevel, [s, y0+1.58, z+.3], [0,0,0], [1.62,.26,2.45], pal.accent, { metal:.88 });
      drawMesh(MESH.bevel, [s*.72, y0+2.00, z], [0,0,s>0?.42:-.42], [1.20,2.08,1.34], pal.gun, { tex: TEX_ALLOY, metal:.82 });
    }
    drawMesh(MESH.bevel, [0, y0+3.55, z], [0,0,0], [4.15,2.58,2.58], pal.gun, { tex: TEX_ALLOY, em:fl, metal:.84, shine:80 });
    drawMesh(MESH.bevel, [0, y0+4.44, z+.34], [0,0,0], [4.65,.98,2.42], pal.hull, { tex: TEX_ALLOY, em:fl, metal:.78, shine:82 });
    const p = 1 + Math.sin(t*4.5)*.07;
    drawMesh(MESH.cyl, [0, y0+3.58, z+1.26], [Math.PI*.5,0,0], [1.70,.34,1.70], [.12,.15,.20], { metal:.90 });
    drawMesh(MESH.sphere, [0, y0+3.58, z+1.34], [0,0,0], [1.20*p,1.20*p,.72], pal.core, { em:pal.core, metal:0 });
    drawMesh(MESH.bevel, [0, y0+5.18, z+.20], [0,0,0], [1.72,1.10,1.54], pal.gun, { tex: TEX_ALLOY, metal:.86 });
    drawMesh(MESH.box, [0, y0+5.20, z+.99], [0,0,0], [1.06,.22,.12], pal.core, { em:pal.core, metal:0 });
    for (const s of [-1, 1]) {
      const alive = s < 0 ? b.turretL > 0 : b.turretR > 0;
      drawMesh(MESH.bevel, [s*3.06, y0+3.88, z+.40], [0,0,s*.32], [1.62,1.40,1.54], pal.hull, { tex: TEX_ALLOY, metal:.78 });
      drawMesh(MESH.bevel, [s*3.76, y0+2.52, z+1.12], [-.3,0,0], [1.34,1.90,1.44], pal.gun, { tex: TEX_ALLOY, metal:.82 });
      if (alive) {
        drawMesh(MESH.cyl, [s*2.05, y0+5.88, z-.10], [.85,0,-s*.18], [1.10,2.52,1.10], [.12,.15,.20], { metal:.88 });
        drawMesh(MESH.sphere, [s*2.28, y0+6.58, z+.94], [0,0,0], [.76,.76,.76], [1,.52,.12], { em:[1,.48,.08], metal:0 });
      }
    }
  }

  function drawFighterJet(j) {
    drawMesh(MESH.jetWing, [j.x, 8.25, j.z], [0,0,0], [1.15,1.0,1.35], [.86,.90,.96], { tex: TEX_ALLOY, metal:.88, shine:92 });
    drawMesh(MESH.bevel, [j.x, 8.30, j.z-.15], [0,0,0], [.42,.36,3.4], [.22,.36,.64], { metal:.86 });
    drawMesh(MESH.cone, [j.x, 8.30, j.z-2.1], [-Math.PI*.5,0,0], [.36,.85,.36], [.94,.96,1], { metal:.90 });
    drawMesh(MESH.cone, [j.x, 8.30, j.z+2.05], [Math.PI*.5,0,0], [.32,.95,.32], [1,.58,.14], { em:[1,.55,.10], metal:0 });
  }

  function drawStreetLamp(side, z) {
    const y0 = bridgeY(z), xb = side * (BRIDGE_HALF_W + 0.42), POLE = [.14,.18,.24];
    drawMesh(MESH.cyl, [xb, y0+2.1, z], [0,0,0], [.16,4.2,.16], POLE, { metal:.78, shine:56 });
    drawMesh(MESH.box, [xb-side*.42, y0+4.18, z], [0,0,side*.26], [.95,.13,.13], POLE, { metal:.78 });
    drawMesh(MESH.box, [xb-side*.86, y0+4.30, z], [0,0,0], [.36,.12,.22], [1,.94,.74], { em:[.95,.84,.52], metal:0 });
  }

  // Upright glowing bevel-framed holographic tech gate
  function drawUprightGate(P, g, activeLane) {
    const gy = bridgeY(g.z), h = 2.75;
    const tl = P([g.x0, gy+h, g.z]), tr = P([g.x1, gy+h, g.z]), br = P([g.x1, gy+.08, g.z]), bl = P([g.x0, gy+.08, g.z]);
    if (!tl || !tr || !br || !bl) return;
    const gx = tl[0], gyTop = tl[1], gw = tr[0] - tl[0], gh = bl[1] - tl[1];
    if (gw < 24 || gh < 24) return;
    const pal = g.color === "red"
      ? { hex: "#fb7185", top: "rgba(136,19,55,0.72)", bot: "rgba(76,5,25,0.82)", spill: "rgba(251,113,133,0.30)" }
      : g.color === "green"
        ? { hex: "#22f59e", top: "rgba(14,108,86,0.70)", bot: "rgba(8,52,46,0.80)", spill: "rgba(24,240,152,0.36)" }
        : { hex: "#38d6ff", top: "rgba(18,72,128,0.68)", bot: "rgba(10,36,72,0.78)", spill: "rgba(56,214,255,0.28)" };
    if (activeLane) {
      const fTL = P([g.x0, gy+.05, g.z]), fTR = P([g.x1, gy+.05, g.z]), fBR = P([g.x1, bridgeY(g.z+3.2)+.05, g.z+3.2]), fBL = P([g.x0, bridgeY(g.z+3.2)+.05, g.z+3.2]);
      if (fTL && fTR && fBR && fBL) {
        fxCtx.save(); fxCtx.beginPath(); fxCtx.moveTo(fTL[0],fTL[1]); fxCtx.lineTo(fTR[0],fTR[1]); fxCtx.lineTo(fBR[0],fBR[1]); fxCtx.lineTo(fBL[0],fBL[1]); fxCtx.closePath();
        const fg = fxCtx.createLinearGradient(0, fTL[1], 0, fBL[1]); fg.addColorStop(0, pal.spill); fg.addColorStop(1, "rgba(16,240,152,0.04)");
        fxCtx.fillStyle = fg; fxCtx.fill(); fxCtx.restore();
      }
    }
    const ch = Math.min(12, gw * 0.12);
    fxCtx.save();
    fxCtx.beginPath(); fxCtx.moveTo(gx+ch,gyTop); fxCtx.lineTo(gx+gw-ch,gyTop); fxCtx.lineTo(gx+gw,gyTop+ch); fxCtx.lineTo(gx+gw,gyTop+gh-ch); fxCtx.lineTo(gx+gw-ch,gyTop+gh); fxCtx.lineTo(gx+ch,gyTop+gh); fxCtx.lineTo(gx,gyTop+gh-ch); fxCtx.lineTo(gx,gyTop+ch); fxCtx.closePath();
    const bg = fxCtx.createLinearGradient(0, gyTop, 0, gyTop + gh); bg.addColorStop(0, pal.top); bg.addColorStop(1, pal.bot);
    fxCtx.fillStyle = bg; fxCtx.fill(); fxCtx.strokeStyle = pal.hex; fxCtx.lineWidth = 3; fxCtx.shadowColor = pal.hex; fxCtx.shadowBlur = 14; fxCtx.stroke(); fxCtx.shadowBlur = 0;
    fxCtx.save(); fxCtx.clip(); fxCtx.fillStyle = "rgba(255,255,255,0.035)"; for (let sy = gyTop; sy < gyTop + gh; sy += 6) fxCtx.fillRect(gx, sy, gw, 2); fxCtx.restore();
    const blen = Math.min(18, gw * 0.16); fxCtx.strokeStyle = "#f8fafc"; fxCtx.lineWidth = 3.5;
    fxCtx.beginPath(); fxCtx.moveTo(gx+4,gyTop+blen); fxCtx.lineTo(gx+4,gyTop+ch); fxCtx.lineTo(gx+ch,gyTop+4); fxCtx.lineTo(gx+blen,gyTop+4); fxCtx.stroke();
    fxCtx.beginPath(); fxCtx.moveTo(gx+gw-blen,gyTop+4); fxCtx.lineTo(gx+gw-ch,gyTop+4); fxCtx.lineTo(gx+gw-4,gyTop+ch); fxCtx.lineTo(gx+gw-4,gyTop+blen); fxCtx.stroke();
    fxCtx.beginPath(); fxCtx.moveTo(gx+4,gyTop+gh-blen); fxCtx.lineTo(gx+4,gyTop+gh-ch); fxCtx.lineTo(gx+ch,gyTop+gh-4); fxCtx.lineTo(gx+blen,gyTop+gh-4); fxCtx.stroke();
    fxCtx.beginPath(); fxCtx.moveTo(gx+gw-blen,gyTop+gh-4); fxCtx.lineTo(gx+gw-ch,gyTop+gh-4); fxCtx.lineTo(gx+gw-4,gyTop+gh-ch); fxCtx.lineTo(gx+gw-4,gyTop+gh-blen); fxCtx.stroke();
    const sc = Math.max(0.55, Math.min(1.15, gw / 190)), pw = 86 * sc, ph = 24 * sc, px = gx + gw*0.5 - pw*0.5, py = gyTop + 7 * sc;
    fxCtx.fillStyle = "rgba(8,20,38,0.90)"; fxCtx.strokeStyle = pal.hex; fxCtx.lineWidth = 1.5; fxCtx.beginPath(); fxCtx.roundRect(px, py, pw, ph, 6); fxCtx.fill(); fxCtx.stroke();
    fxCtx.fillStyle = "#e0f2fe"; fxCtx.font = `900 ${Math.round(14*sc)}px 'PingFang SC', sans-serif`; fxCtx.textAlign = "center"; fxCtx.textBaseline = "middle"; fxCtx.fillText(g.label, gx+gw*0.5, py+ph*0.5+0.5);
    const bigTxt = g.negative ? `${g.val}${g.stat==="rate"||g.stat==="dmg"?"%":""}` : `+${g.val}${g.stat==="rate"||g.stat==="dmg"||g.stat==="air"?"%":""}`;
    const cy = gyTop + gh * 0.52;
    fxCtx.fillStyle = "rgba(255,255,255,0.24)"; fxCtx.font = `900 ${Math.round(26*sc)}px 'PingFang SC', sans-serif`; fxCtx.fillText("‹", gx+20*sc, cy); fxCtx.fillText("›", gx+gw-20*sc, cy);
    fxCtx.font = `900 ${Math.round(52*sc)}px 'PingFang SC', sans-serif`; fxCtx.strokeStyle = "rgba(6,18,36,0.78)"; fxCtx.lineWidth = 5; fxCtx.fillStyle = "#fff"; fxCtx.strokeText(bigTxt, gx+gw*0.5, cy); fxCtx.fillText(bigTxt, gx+gw*0.5, cy);
    const nPips = 8, pipW = 11 * sc, pipGap = 4 * sc, totW = nPips*pipW + (nPips-1)*pipGap, pStart = gx + gw*0.5 - totW*0.5, pY = gyTop + gh - 15*sc, pipsOn = Math.round((g.hits / g.maxHits) * nPips);
    for (let i = 0; i < nPips; i++) { fxCtx.fillStyle = i < pipsOn ? (g.negative ? "#fecdd3" : "#e0f2fe") : "rgba(255,255,255,0.22)"; fxCtx.fillRect(pStart + i*(pipW+pipGap), pY, pipW, 6*sc); }
    fxCtx.restore();
  }

  // Bridge floor-projected translucent gate (exact style from final_step_10.png!)
  function drawFloorGate(P, g, activeLane) {
    const zNear = g.z + 3.6, zFar = g.z - 2.6;
    const nL = P([g.x0, bridgeY(zNear)+.06, zNear]), nR = P([g.x1, bridgeY(zNear)+.06, zNear]);
    const fR = P([g.x1, bridgeY(zFar)+.06, zFar]),   fL = P([g.x0, bridgeY(zFar)+.06, zFar]);
    if (!nL || !nR || !fR || !fL) return;
    fxCtx.save();
    fxCtx.beginPath(); fxCtx.moveTo(nL[0], nL[1]); fxCtx.lineTo(nR[0], nR[1]); fxCtx.lineTo(fR[0], fR[1]); fxCtx.lineTo(fL[0], fL[1]); fxCtx.closePath();
    const grad = fxCtx.createLinearGradient(0, fL[1], 0, nL[1]);
    if (activeLane) {
      grad.addColorStop(0, "rgba(18, 224, 148, 0.22)"); grad.addColorStop(1, "rgba(18, 240, 152, 0.56)");
    } else {
      grad.addColorStop(0, "rgba(56, 189, 248, 0.14)"); grad.addColorStop(1, "rgba(12, 34, 62, 0.34)");
    }
    fxCtx.fillStyle = grad; fxCtx.fill();
    fxCtx.strokeStyle = activeLane ? "#34f5a8" : "rgba(148, 206, 248, 0.65)"; fxCtx.lineWidth = activeLane ? 3.5 : 2; fxCtx.stroke();

    // Glowing leading edge carpet bar
    fxCtx.strokeStyle = activeLane ? "#fde047" : "#38d6ff"; fxCtx.lineWidth = 6;
    fxCtx.beginPath(); fxCtx.moveTo(nL[0], nL[1]); fxCtx.lineTo(nR[0], nR[1]); fxCtx.stroke();

    const cx = (nL[0] + nR[0] + fL[0] + fR[0]) * 0.25, cy = (nL[1] + nR[1] + fL[1] + fR[1]) * 0.25;
    const width = Math.abs(nR[0] - nL[0]);
    const bigTxt = `+${g.val}${g.stat==="rate"||g.stat==="dmg"||g.stat==="air"?"%":""}`;
    fxCtx.fillStyle = "rgba(8,20,38,0.82)"; fxCtx.strokeStyle = activeLane ? "#34f5a8" : "#67e8f9"; fxCtx.lineWidth = 1.5;
    const pw = Math.min(130, width * 0.52), ph = 28;
    fxCtx.beginPath(); fxCtx.roundRect(cx - pw/2, cy - 52, pw, ph, 6); fxCtx.fill(); fxCtx.stroke();
    fxCtx.fillStyle = "#e0f2fe"; fxCtx.font = "900 16px 'PingFang SC', sans-serif"; fxCtx.textAlign = "center"; fxCtx.textBaseline = "middle";
    fxCtx.fillText(g.label, cx, cy - 38);
    fxCtx.font = `900 ${Math.round(Math.max(38, Math.min(76, width * 0.24)))}px 'PingFang SC', sans-serif`;
    fxCtx.fillStyle = activeLane ? "rgba(255,255,255,0.88)" : "rgba(226,232,240,0.62)";
    fxCtx.strokeStyle = "rgba(6,18,36,0.62)"; fxCtx.lineWidth = 5;
    fxCtx.strokeText(bigTxt, cx, cy + 4); fxCtx.fillText(bigTxt, cx, cy + 4);
    fxCtx.restore();
  }

  function renderFrame() {
    if (state.mode === "hangar") return;
    const qDpr = save.settings.quality === 0 ? 1.0 : (save.settings.quality === 2 ? 2.0 : 1.5);
    const dpr = Math.min(window.devicePixelRatio || 1, qDpr);
    const w = Math.max(320, window.innerWidth), h = Math.max(200, window.innerHeight);
    const rw = Math.round(w*dpr), rh = Math.round(h*dpr);
    if (glCanvas.width !== rw || glCanvas.height !== rh) { glCanvas.width = rw; glCanvas.height = rh; fxCanvas.width = rw; fxCanvas.height = rh; }
    const r = state.run || makeNewRun(), bossMood = state.mode === "boss";
    gl.viewport(0, 0, rw, rh);
    gl.clearColor(0.03, 0.08, 0.16, 1.0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);

    // Draw opaque harbor backdrop FIRST inside WebGL2 (zero compositor flicker!)
    const bgEntry = bossMood ? BG_BOSS : BG_DAY;
    gl.disable(gl.DEPTH_TEST); gl.depthMask(false); gl.disable(gl.BLEND);
    gl.useProgram(bgProg); gl.bindVertexArray(bgVao);
    gl.uniform1f(bgU.viewAsp, w / h);
    gl.uniform1f(bgU.imgAsp, bgEntry.asp);
    gl.uniform1f(bgU.par, Math.max(-0.04, Math.min(0.04, r.heroX * 0.008)));
    if (bgEntry.ready) {
      gl.uniform1i(bgU.has, 1);
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, bgEntry.tex);
      gl.uniform1i(bgU.tex, 0);
    } else gl.uniform1i(bgU.has, 0);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.depthMask(true); gl.enable(gl.DEPTH_TEST); gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(prog);

    const shk = state.shake * (save.settings.fxShake / 100);
    const sx = shk > 0 ? (Math.random() - 0.5) * shk * 0.65 : 0, sy = shk > 0 ? (Math.random() - 0.5) * shk * 0.45 : 0;
    const follow = (save.settings.camFollow / 100) * 0.22;
    const eye = bossMood ? [sx, 5.25+sy, 13.8] : [r.heroX*follow+sx, 5.10+sy, 12.1];
    const tgt = bossMood ? [0, 2.35, -13.5] : [r.heroX*follow*.45, 0.72, -13.5];
    const vp = M4.mul(M4.persp((bossMood?48:46)*Math.PI/180, w/h, 0.2, 160), M4.lookAt(eye, tgt, [0,1,0]));

    gl.uniformMatrix4fv(U.uVP, false, vp); gl.uniform3fv(U.uCamPos, eye);
    if (bossMood) {
      gl.uniform3fv(U.uLightDir, [.55,.52,.45]); gl.uniform3fv(U.uLightColor, [1,.72,.44]);
      gl.uniform3fv(U.uSkyColor, [.85,.48,.42]); gl.uniform3fv(U.uGroundColor, [.22,.16,.22]);
      gl.uniform3fv(U.uFogColor, [.76,.36,.24]); gl.uniform1f(U.uFogStart, 36); gl.uniform1f(U.uFogEnd, 108);
    } else {
      gl.uniform3fv(U.uLightDir, [.50,.78,.42]); gl.uniform3fv(U.uLightColor, [1,.96,.88]);
      gl.uniform3fv(U.uSkyColor, [.56,.78,1]); gl.uniform3fv(U.uGroundColor, [.26,.30,.36]);
      gl.uniform3fv(U.uFogColor, [.58,.78,.95]); gl.uniform1f(U.uFogStart, 38); gl.uniform1f(U.uFogEnd, 112);
    }

    const uvScroll = isShowcase ? 0 : -(state.scrollDist * 0.08) % 1;
    drawMesh(MESH.deck, [0,0,0], [0,0,0], [1,1,1], [1,1,1], { tex: TEX_ASPHALT, uvOff:[0,uvScroll], metal:.22, shine:38 });
    drawMesh(MESH.curbL, [0,0,0], [0,0,0], [1,1,1], [.46,.50,.56], { metal:.14, shine:16 });
    drawMesh(MESH.curbR, [0,0,0], [0,0,0], [1,1,1], [.46,.50,.56], { metal:.14, shine:16 });
    drawMesh(MESH.capL, [0,0,0], [0,0,0], [1,1,1], [1,1,1], { tex: TEX_HAZARD, uvOff:[0,uvScroll*4], metal:.18, shine:22 });
    drawMesh(MESH.capR, [0,0,0], [0,0,0], [1,1,1], [1,1,1], { tex: TEX_HAZARD, uvOff:[0,uvScroll*4], metal:.18, shine:22 });

    for (const s of [-1, 1]) {
      const bx = s * (BRIDGE_HALF_W + 0.16);
      drawMesh(MESH.bevel, [bx, .72, 1.6], [0,0,0], [.26,.38,.26], [.16,.22,.30], { metal:.75 });
      drawMesh(MESH.box, [bx, .94, 1.6], [0,0,0], [.28,.12,.28], [.38,.94,1], { em:[.32,.90,1], metal:0 });
    }
    const lampOff = isShowcase ? 0 : (state.scrollDist % 10);
    for (const lz of [-4,-14,-24,-34]) { drawStreetLamp(-1, lz+lampOff); drawStreetLamp(1, lz+lampOff); }
    const towOff = isShowcase ? 0 : (state.scrollDist % 15);
    for (const tz of [-11.5,-26.5,-42.5]) {
      const az = tz + towOff; if (az > 5) continue; const y = bridgeY(az);
      for (const s of [-1, 1]) {
        const x = s * (BRIDGE_HALF_W + 0.62);
        drawMesh(MESH.bevel, [x,y+3.6,az], [0,0,0], [.62,7.6,.62], [.80,.84,.88], { tex: TEX_ALLOY, metal:.45, shine:42 });
        drawMesh(MESH.bevel, [x,y+7.55,az], [0,0,0], [.80,.46,.80], [.90,.63,.11], { metal:.76, shine:68 });
        drawMesh(MESH.cyl, [x,y+3.9,az+5.1], [1.05,0,0], [.055,11.4,.055], [.76,.82,.88], { metal:.85, shine:72 });
      }
    }

    if (!bossMood) {
      drawMesh(MESH.box, [-2.45, bridgeY(1.6)+.042, 1.6], [0,0,0], [4.90,.04,.16], [.30,.88,1], { em:[.28,.86,1], metal:0 });
      drawMesh(MESH.box, [ 2.45, bridgeY(1.6)+.042, 1.6], [0,0,0], [4.90,.04,.16], [1,.86,.22], { em:[.90,.72,.12], metal:0 });
    } else if (state.boss) {
      const lx = state.boss.laserLane * 2.2, glow = state.boss.laserActive ? 1.0 : 0.42;
      for (const z of [-1,-7,-13,-19]) {
        const y = bridgeY(z) + 0.04, p = bridgeSlopePitch(z);
        drawMesh(MESH.box, [lx-.95, y, z], [p,0,0], [.16,.05,6.4], [1,.2,.2], { em:[.95*glow,.14*glow,.10*glow], metal:0 });
        drawMesh(MESH.box, [lx+.95, y, z], [p,0,0], [.16,.05,6.4], [1,.2,.2], { em:[.95*glow,.14*glow,.10*glow], metal:0 });
      }
    }

    state.mortars.forEach(m => {
      const prog = 1 - m.life / m.maxLife;
      drawMesh(MESH.ring, [m.x, .06, m.z], [0,0,0], [1.45,1,1.45], [1,.22,.22], { em:[.95,.15,.1], alpha:.85, metal:0 });
      drawMesh(MESH.disc, [m.x, .05, m.z], [0,0,0], [1.45*prog,1,1.45*prog], [1,.35,.15], { em:[.85,.2,.05], alpha:.45, metal:0 });
      drawMesh(MESH.cone, [m.x, (1-prog)*9 + 0.5, m.z], [Math.PI,0,0], [.36,.82,.36], [1,.45,.12], { em:[1,.4,.05], metal:0 });
    });

    const hz = bossMood ? 2.15 : HERO_Z;
    drawHero(r.heroX, hz, state.runPhase, 0.99, !bossMood, true);
    const flankers = bossMood ? 2 : Math.min(4, Math.floor((r.squad - 1) / 3));
    const flankPos = [[-1.18,.85],[1.08,.90],[-1.95,1.35],[1.88,1.40]];
    for (let i = 0; i < flankers; i++) drawHero(r.heroX + flankPos[i][0], hz + flankPos[i][1], state.runPhase + (i+1)*0.6, 0.78, false, false);
    const droneN = bossMood ? Math.max(2, r.drones) : r.drones;
    for (let i = 0; i < Math.min(4, droneN); i++) {
      const side = i % 2 === 0 ? -1 : 1, rad = 1.95 + Math.floor(i/2) * 0.55;
      drawDrone(r.heroX + side * rad, bridgeY(hz) + 1.78 + Math.sin(state.time*4+i)*0.14, hz + 0.15);
    }

    if (state.boss) drawIronCrabBoss(state.boss, state.time);
    else state.enemies.forEach(e => drawEnemy(e, state.time));

    state.enemyOrbs.forEach(o => drawMesh(MESH.sphere, [o.x, bridgeY(o.z)+0.95, o.z], [0,0,0], [.42,.42,.42], [1,.25,.28], { em:[1,.18,.15], metal:0 }));
    state.bullets.forEach(b => {
      const y = bridgeY(b.z) + (bossMood ? 1.45 + ((-b.z)/16)*1.4 : 0.92);
      drawMesh(MESH.cyl, [b.x,y,b.z], [Math.PI*.5, bossMood ? -.09 : 0, 0], [.12, bossMood ? 2.8 : 1.65, .12], b.color || (bossMood?[.55,.96,1]:[1,.92,.42]), { em: b.em || (bossMood?[.32,.88,1]:[1,.74,.16]), metal:0 });
    });
    state.jets.forEach(j => drawFighterJet(j));
    state.shockwaves.forEach(sw => {
      const t = 1 - sw.life / sw.maxLife, sc = sw.r * (0.4 + t * 1.1);
      drawMesh(MESH.ring, [sw.x, bridgeY(sw.z)+sw.y, sw.z], [0,0,0], [sc,1,sc], sw.color, { em:sw.color, alpha: Math.max(0, (1-t)*0.85), metal:0 });
    });
    state.particles.forEach(p => {
      drawMesh(MESH.box, [p.x, bridgeY(p.z)+p.y, p.z], [p.life*8, p.life*6, 0], [p.sz, p.sz, p.sz], p.col, { em:p.col.map(c=>c*0.55), metal:.2 });
    });
    state.fx.forEach(f => {
      const by = bridgeY(f.z)+f.y, sc = f.r * (0.7 + 0.5*(1 - f.life/f.maxLife));
      drawMesh(MESH.sphere, [f.x,by,f.z], [0,0,0], [sc*.9,sc*.82,sc*.9], [1,.86,.32], { em:[1,.64,.08], metal:0 });
      drawMesh(MESH.sphere, [f.x-sc*.42,by+sc*.24,f.z+.1], [0,0,0], [sc*.64,sc*.6,sc*.64], [1,.46,.1], { em:[.95,.32,.04], metal:0 });
      drawMesh(MESH.sphere, [f.x+sc*.48,by+sc*.18,f.z-.1], [0,0,0], [sc*.7,sc*.64,sc*.7], [1,.58,.12], { em:[1,.44,.06], metal:0 });
      if (f.big) drawMesh(MESH.ring, [f.x,by,f.z], [.22,0,-.15], [sc*2.1,1,sc*2.1], [1,.82,.32], { em:[1,.65,.12], alpha:.88, metal:0 });
    });

    // Layer 2: Virtual-scaled coordinate space (1568x720+ matched identically to #hud!)
    fxCtx.setTransform(dpr * uiScale, 0, 0, dpr * uiScale, 0, 0);
    fxCtx.clearRect(0, 0, virtW, virtH);
    const P = pt => M4.project(vp, pt, virtW, virtH);

    // Wingtip contrail streaks for airstrike fighter jets
    state.jets.forEach(j => {
      const l1 = P([j.x-2.0, 8.25, j.z+0.9]), l2 = P([j.x-2.0, 8.25, j.z+9.0]);
      const r1 = P([j.x+2.0, 8.25, j.z+0.9]), r2 = P([j.x+2.0, 8.25, j.z+9.0]);
      fxCtx.save(); fxCtx.strokeStyle = "rgba(255,255,255,0.58)"; fxCtx.lineWidth = 3;
      if (l1 && l2) { fxCtx.beginPath(); fxCtx.moveTo(l1[0],l1[1]); fxCtx.lineTo(l2[0],l2[1]); fxCtx.stroke(); }
      if (r1 && r2) { fxCtx.beginPath(); fxCtx.moveTo(r1[0],r1[1]); fxCtx.lineTo(r2[0],r2[1]); fxCtx.stroke(); }
      fxCtx.restore();
    });

    if (!bossMood) {
      for (const g of state.gates) {
        if (g.passed || g.z > 4.2) continue;
        const activeLane = (g.side < 0 && r.heroX < 0) || (g.side > 0 && r.heroX >= 0);
        if (g.style === "floor") drawFloorGate(P, g, activeLane);
        else drawUprightGate(P, g, activeLane);
      }
    } else if (state.boss && state.modal !== "cards") {
      const coreP = P([0, bridgeY(BOSS_Z)+3.58, BOSS_Z+1.34]);
      if (coreP) {
        fxCtx.save(); fxCtx.strokeStyle="#7ceeff"; fxCtx.lineWidth=3.5; fxCtx.shadowColor="#38d6ff"; fxCtx.shadowBlur=14;
        for (const [sa,ea] of [[.2,1.3],[1.75,2.9],[3.35,4.45],[4.95,6.05]]) { fxCtx.beginPath(); fxCtx.arc(coreP[0],coreP[1],40,sa,ea); fxCtx.stroke(); }
        fxCtx.restore();
      }
      if (state.boss.turretL > 0) {
        const gp = P([-2.28, bridgeY(BOSS_Z)+6.58, BOSS_Z+0.94]);
        if (gp) {
          const bx = gp[0]-128, by = gp[1]-8;
          fxCtx.save(); fxCtx.strokeStyle="#ffcf7a"; fxCtx.lineWidth=2.5;
          fxCtx.beginPath(); fxCtx.moveTo(bx+56,by); fxCtx.lineTo(gp[0]-12,gp[1]); fxCtx.stroke();
          fxCtx.fillStyle="rgba(194,52,14,0.94)"; fxCtx.strokeStyle="#ffcf7a";
          fxCtx.beginPath(); fxCtx.roundRect(bx-56,by-15,112,30,6); fxCtx.fill(); fxCtx.stroke();
          fxCtx.font="900 13px 'PingFang SC', sans-serif"; fxCtx.fillStyle="#fff8de";
          fxCtx.textAlign="center"; fxCtx.textBaseline="middle"; fxCtx.fillText("左炮台弱点",bx,by); fxCtx.restore();
        }
      }
      if (isShowcase && state.mode === "boss") {
        const fp = P([5.2, bridgeY(-15.4)+1.9, -15.4]);
        if (fp) {
          fxCtx.save(); fxCtx.fillStyle="#f59e0b"; fxCtx.strokeStyle="#fff8ca"; fxCtx.lineWidth=2;
          fxCtx.beginPath(); fxCtx.roundRect(fp[0]-92,fp[1]-17,184,34,6); fxCtx.fill(); fxCtx.stroke();
          fxCtx.fillStyle="#221002"; fxCtx.font="900 15px 'PingFang SC', sans-serif";
          fxCtx.textAlign="center"; fxCtx.textBaseline="middle"; fxCtx.fillText("火力支援命中 -2,400!",fp[0],fp[1]); fxCtx.restore();
        }
      }
    }

    state.arcs.forEach(a => {
      const p1 = P([a.x1, bridgeY(a.z1)+1.2, a.z1]), p2 = P([a.x2, bridgeY(a.z2)+1.4, a.z2]); if (!p1 || !p2) return;
      fxCtx.save(); fxCtx.strokeStyle="#67e8f9"; fxCtx.lineWidth=3.2; fxCtx.shadowColor="#38bdf8"; fxCtx.shadowBlur=10;
      fxCtx.beginPath(); fxCtx.moveTo(p1[0],p1[1]); fxCtx.lineTo((p1[0]+p2[0])*0.5+(Math.random()-0.5)*16, (p1[1]+p2[1])*0.5+(Math.random()-0.5)*12); fxCtx.lineTo(p2[0],p2[1]); fxCtx.stroke(); fxCtx.restore();
    });
    state.popups.forEach(p => {
      const sp = P([p.x, bridgeY(p.z)+p.y, p.z]); if (!sp) return;
      fxCtx.save(); fxCtx.globalAlpha = Math.min(1, p.life/p.maxLife*1.4);
      fxCtx.font = `900 ${p.big?20:16}px 'PingFang SC', sans-serif`; fxCtx.textAlign="center"; fxCtx.textBaseline="middle";
      fxCtx.strokeStyle="rgba(6,16,32,0.88)"; fxCtx.lineWidth=4; fxCtx.strokeText(p.text,sp[0],sp[1]); fxCtx.fillStyle=p.color; fxCtx.fillText(p.text,sp[0],sp[1]); fxCtx.restore();
    });

    hurtFlash.style.opacity = String(state.hurtAlpha);
    if (IS_CAPTURE) {
      try {
        sceneMirror.src = glCanvas.toDataURL("image/png"); sceneMirror.style.display = "block"; glCanvas.style.visibility = "hidden";
        fxMirror.src = fxCanvas.toDataURL("image/png"); fxMirror.style.display = "block"; fxCanvas.style.visibility = "hidden";
      } catch (e) { console.error(e); }
    }
  }

  // ========== BOOT & MAIN LOOP ==========
  if (SCENE_PARAM) applyPreviewState(SCENE_PARAM === "home" ? "hangar" : SCENE_PARAM);
  else state.run = makeNewRun();
  rebuildHUD(); renderFrame();

  let lastTs = performance.now();
  function loop(ts) {
    const dt = Math.min(0.05, Math.max(0.001, (ts - lastTs) / 1000)); lastTs = ts;
    if (!IS_CAPTURE) {
      stepSim(dt);
      state.hudAccum += dt;
      if (state.hudAccum >= 0.05) { state.hudAccum = 0; updateBattleHUD(); }
      renderFrame();
    }
    requestAnimationFrame(loop);
  }
  if (!IS_CAPTURE) requestAnimationFrame(loop);

  window.__gfDebug = {
    getState: () => ({
      mode: state.mode, modal: state.modal, dist: state.run?.dist || 0, score: state.run?.score || 0,
      kills: state.run?.kills || 0, bullets: state.bullets.length, enemies: state.enemies.length,
      gates: state.gates.length, particles: state.particles.length, weapon: state.run?.weapon,
      bossHp: state.boss?.hp ?? null, sector: state.run?.sector || 1,
    }),
    startBattle: () => startRun(false),
    forceBoss: () => { spawnBoss(); return window.__gfDebug.getState(); },
    airstrike: () => { if (state.run) state.run.airPct = 100; triggerAirstrike(); return window.__gfDebug.getState(); },
    killBoss: () => { if (state.boss) damageBoss(state.boss.hp + 100, true); return window.__gfDebug.getState(); },
    pickCard: (idx = 0) => { applyCardIndex(idx); return window.__gfDebug.getState(); },
    step: (sec = 1) => { for (let t = 0; t < sec; t += 1/60) stepSim(1/60); updateBattleHUD(); renderFrame(); return window.__gfDebug.getState(); },
  };
})();
