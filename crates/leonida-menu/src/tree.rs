//! GHST Trainer's pages, laid out as VIper's trainer lays out its menu (viper-community/viper,
//! `mods/examples/trainer/src/lib.rs`): Spawn vehicle, Player, Vehicle, Weapons, World, in VIper's order and with
//! VIper's rows, then the pages GHST keeps from leonida-trainer (wanted level, time, teleports) and Settings. The
//! backend behind them: the menu's own size and settings, [`GameActions`] for what is done in the title.
//!
//! A row the game actions cannot do in this run stays on its page, dimmed, with the reason as its help (and in
//! `ghst-trainer.log`).
//!
//! Modified 2026-11-30 for GHST Trainer (from leonida-trainer): VIper's layout and rows; the vehicle and weapon
//! lists from [`crate::catalog`]. Original: ProjectLeonida/mandy 17d47959, d3d12/crates/leonida-menu/src/tree.rs
//! (GPL-3.0-or-later).

use std::sync::OnceLock;

use crate::actions::GameActions;
use crate::catalog::{VEHICLES, WEAPONS};
use crate::classes::{Class, Group, class_of, group_of};
use crate::kit::{
    BRAKE_LABELS, BUCKME_PRESETS, ENGINE_LABELS, NEON_LABELS, PAINT_1_LABELS, PAINT_2_LABELS,
    PAINT_3_LABELS, RIM_PREFIX, SUSPENSION_LABELS, TINT_LABELS, TRANSMISSION_LABELS, WHEEL_LABELS,
};
use crate::knobs;
use crate::model::{Backend, Id, Item, Kind, Page, Value};
use crate::peds::{self, PEDS, PINNED};

const PLAYER: usize = 0;
const CHARACTER: usize = 1;
const WEAPONS_PAGE: usize = 2;
const VEHICLES_PAGE: usize = 3;
const MOTORBIKES_PAGE: usize = 4;
const BOATS_PAGE: usize = 5;
const AIRCRAFT_PAGE: usize = 6;
const TELEPORT: usize = 7;
const WORLD: usize = 8;
const SETTINGS: usize = 9;
const WEATHER: usize = 10;
const TIME: usize = 11;
const CUSTOMIZE: usize = 12;
const INFO: usize = 13;
const ATTRIBUTES: usize = 14;
const MONEY: usize = 15;
const VEHICLE_MORE: usize = 16;
const RIMS_PAGE: usize = 17;
const PAGES: usize = RIMS_PAGE + 1;
const TABS: usize = SETTINGS + 1;

pub const SIDE_LABELS: [&str; 2] = ["右", "左"];
pub const MOTION_LABELS: [&str; 3] = ["完整", "精简", "关闭"];
pub const RELATIONSHIP_LABELS: [&str; 5] = [
    "剧情",
    "1/4 - 形同陌路",
    "2/4 - 关系冷淡",
    "3/4 - 热恋中",
    "4/4 - 如胶似漆",
];
pub const CRIMINAL_LABELS: [&str; 5] = [
    "剧情",
    "1/4 - 偏执狂",
    "2/4 - 暴戾",
    "3/4 - 冷酷",
    "4/4 - 惯犯",
];
pub const GIVE_TO: [&str; 2] = ["随身", "地面"];
/// Vehicles tab > Spawn mode (v0.5.3): index 0 in front of you, 1 inside (driver's seat, engine on).
pub const SPAWN_MODES: [&str; 2] = ["面前", "车内"];
/// World > Traffic level and Pedestrian level (v0.5.5): index 1, Medium, is the game's own density.
pub const LEVEL_LABELS: [&str; 3] = ["低", "中", "高"];
pub const GRAVITY_LABELS: [&str; 4] = ["正常", "低", "很低", "无"];
pub const LIGHT_LABELS: [&str; 3] = ["正常", "常亮", "关闭"];
/// Money amounts for Player > Money (ONLINE/RISKY).
/// Player > Money: the preset buttons (acedeeno, v0.5.0): (row id, label, amount). Each adds its amount at once.
pub const MONEY_PRESETS: [(&str, &str, i64); 8] = [
    ("money.add.10000", "+$10,000", 10_000),
    ("money.add.20000", "+$20,000", 20_000),
    ("money.add.30000", "+$30,000", 30_000),
    ("money.add.40000", "+$40,000", 40_000),
    ("money.add.100000", "+$100,000", 100_000),
    ("money.add.200000", "+$200,000", 200_000),
    ("money.add.500000", "+$500,000", 500_000),
    ("money.add.1000000", "+$1,000,000", 1_000_000),
];

pub const NEON_ZONE_HELP: &str = "开启后装上第一套霓虹并显示霓虹；关闭则请求游戏隐藏霓虹（SUPPRESS_NEONS_ON_VEHICLE）。本作霓虹是一套同时点亮所有区域，因此前、侧、后一起切换。未实测，可能无效。";
/// gta6master's attribute names (`src/app.cpp:528`), in its order.
pub const ATTRIBUTE_LABELS: [&str; 4] = ["生命", "体力", "近战", "专注"];
/// ViceMenu's cheat weapon sets (`menu/menu.cpp:110-112`): row id, label, the collection's name.
pub const WEAPON_SETS: [(&str, &str, &str); 4] = [
    (
        "more.weapons_basic",
        "武器套装：基础",
        "LOADOUT_CHEAT_BASIC_WEAPONS",
    ),
    (
        "more.weapons_gunslinger",
        "武器套装：枪手",
        "LOADOUT_CHEAT_GUNSLINGER_WEAPONS",
    ),
    (
        "more.weapons_heavy",
        "武器套装：重型",
        "LOADOUT_CHEAT_HEAVY_WEAPONS",
    ),
    (
        "more.weapons_stealth",
        "武器套装：潜行",
        "LOADOUT_CHEAT_STEALTH_WEAPONS",
    ),
];

/// The weather types VIper's World > Weather page offers: the names this game's code and weather data use, with the
/// joaat hash of each (VIper's `viper-layout` `WEATHER_NAMES`).
pub const WEATHERS: [(&str, u32); 19] = [
    ("晴朗", 0x614A_1F91),
    ("明净", 0x36A8_3D84),
    ("薄雾", 0x5974_E8E5),
    ("雾", 0xD61B_DE01),
    ("多云", 0x30FD_AF5C),
    ("阴天", 0xBB89_8D2D),
    ("阴沉", 0x19D4_F1D9),
    ("毛毛雨", 0x995C_7F44),
    ("阵雨", 0xE726_79D5),
    ("下雨", 0x54A6_9840),
    ("打雷", 0xB677_829F),
    ("雷暴", 0x7C1C_4A13),
    ("飓风", 0x320D_0951),
    ("冰雹", 0x75A9_E268),
    ("沙尘暴", 0xB17F_6111),
    // v0.4.0: the earlier games' names, offered only if this game's weather table has them (the row says so if not).
    ("格外晴朗", 0x97AA_0A79),
    ("有雾", 0xAE73_7644),
    ("烟霾", 0x10DC_F4B5),
    ("大风", 0x7877_710D),
];
const WEATHER_LABELS: [&str; 19] = {
    let mut out = [""; 19];
    let mut i = 0;
    while i < 19 {
        out[i] = WEATHERS[i].0;
        i += 1;
    }
    out
};

/// The prefix of a vehicle row's id; the rest is the model's name.
pub const MODEL_PREFIX: &str = "model.";
/// The prefix of a weapon row's id; the rest is its item hash in hex.
pub const WEAPON_PREFIX: &str = "weapon.";

/// VIper's times of day on the World page: label, hour.
pub const TIMES: [(&str, &str, i32); 4] = [
    ("world.morning", "早晨", 8),
    ("world.noon", "正午", 12),
    ("world.evening", "傍晚", 19),
    ("world.night", "夜晚", 0),
];

static EXTRA_MODELS: OnceLock<Vec<String>> = OnceLock::new();

/// Models from `ghst-trainer-vehicles.txt`, listed first on the Spawn vehicle page (once, before the menu is made;
/// later calls change nothing). Names are trimmed and lower-cased.
pub fn set_vehicle_models(names: &[String]) {
    let _ = EXTRA_MODELS.set(names.to_vec());
}

/// The item hash of a weapon row's id.
pub fn weapon_hash(id: &str) -> Option<u32> {
    u32::from_str_radix(id.strip_prefix(WEAPON_PREFIX)?, 16).ok()
}

/// The items' texts live as long as the process: leaked once, when the pages are made.
pub(crate) fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// The Spawn vehicle rows: the user's list (its own names), then every model the title has, by the name it shows.
fn vehicle_items<'a>(extra: impl Iterator<Item = &'a str>) -> Vec<Item> {
    let mut seen: Vec<String> = Vec::new();
    let mut items = Vec::new();
    let mut add = |model: &str, label: Option<&'static str>| {
        let model = model.trim().to_ascii_lowercase();
        if model.is_empty() || seen.contains(&model) {
            return;
        }
        let id = leak(format!("{MODEL_PREFIX}{model}"));
        let label = label.unwrap_or(&id[MODEL_PREFIX.len()..]);
        let help = leak(match class_of(&model) {
            Class::Boat => format!(
                "在你附近水面（40 米内）生成 {label}（{model}），用游戏自身载具生成方式；不在陆地。左右翻页。"
            ),
            Class::Aircraft { floats: true } => format!(
                "在你前方生成 {label}（{model}），用游戏自身载具生成方式；可漂浮，水上也行。左右翻页。"
            ),
            Class::Aircraft { floats: false } => format!(
                "在你前方生成 {label}（{model}），用游戏自身载具生成方式；仅限陆地。左右翻页。"
            ),
            Class::Land => format!(
                "在你前方生成 {label}（{model}），用游戏自身载具生成方式。左右翻页。"
            ),
        });
        let mut item = Item::new(id, label, help, Kind::Action);
        if MOVED_IN_V0_4_8.contains(&model.as_str()) {
            // Moved to the Boats or Aircraft tab in v0.4.8: orange, needs testing in game.
            item = item.new_test();
        }
        if RELABELED_IN_V0_5_2.contains(&model.as_str()) {
            // Renamed in v0.5.2 (the name table's text belonged to another vehicle): green and orange.
            item = item.new_ok().new_test();
        }
        items.push(item);
        seen.push(model);
    };
    for model in extra {
        add(model, None);
    }
    for (shown, model) in VEHICLES {
        add(model, Some(shown));
    }
    items
}

/// The 14 models moved out of the Vehicles tab in v0.4.8 (see [`crate::classes`]), starred orange there.
const MOVED_IN_V0_4_8: [&str; 14] = [
    "216cstreamer",
    "blade500",
    "clarion",
    "crake",
    "cretacean",
    "dzy200",
    "dzy80",
    "flatdeck",
    "fortune",
    "hemming",
    "nepa",
    "rhode",
    "tao",
    "torlan",
];

/// The 13 models whose shown name was corrected in v0.5.2 (ScriptHook VI's name table had another vehicle's standout
/// name, a description or a wrong maker for them; gta6master's catalog, joined by model key, has the right name),
/// starred green and orange.
const RELABELED_IN_V0_5_2: [&str; 13] = [
    "alvinov1",
    "ambulance2",
    "cypher",
    "dorado",
    "dubsta",
    "guardiantx2",
    "intruder",
    "nepa",
    "phantom3",
    "shuttle",
    "slamvan",
    "willard",
    "yosemite1500",
];

/// The spawn rows split by tab: the Vehicles tab's and the Motorbikes tab's, each under its group headers
/// ([`Group`], the game's own classes; models with no known class first, under "Your list"), then boats and aircraft.
struct Split {
    vehicles: Vec<Item>,
    motorbikes: Vec<Item>,
    boats: Vec<Item>,
    aircraft: Vec<Item>,
}

fn by_class(items: Vec<Item>) -> Split {
    let (mut boats, mut aircraft, mut yours) = (Vec::new(), Vec::new(), Vec::new());
    let mut groups: Vec<(Group, Vec<Item>)> = Group::ALL.iter().map(|&g| (g, Vec::new())).collect();
    for item in items {
        let model = &item.id[MODEL_PREFIX.len()..];
        match (class_of(model), group_of(model)) {
            (Class::Boat, _) => boats.push(item),
            (Class::Aircraft { .. }, _) => aircraft.push(item),
            (Class::Land, Some(g)) => groups
                .iter_mut()
                .find(|(h, _)| *h == g)
                .expect("every group is listed")
                .1
                .push(item),
            (Class::Land, None) => yours.push(item),
        }
    }
    let (mut vehicles, mut motorbikes) = (Vec::new(), Vec::new());
    if !yours.is_empty() {
        vehicles.push(Item::header("hdr.cars.yours", "你的列表").hide_when_searching());
        vehicles.extend(yours);
    }
    for (g, rows) in groups {
        if rows.is_empty() {
            continue;
        }
        if g.motorbike() {
            // Moved to their own tab in v0.5.1: green and orange.
            motorbikes.push(Item::header(g.id(), g.label()).hide_when_searching());
            motorbikes.extend(rows.into_iter().map(|i| i.new_ok().new_test()));
        } else {
            vehicles.push(Item::header(g.id(), g.label()).hide_when_searching());
            vehicles.extend(rows);
        }
    }
    Split {
        vehicles,
        motorbikes,
        boats,
        aircraft,
    }
}

fn character_items() -> Vec<Item> {
    let mut items = vec![
        action(
            "swap.lead",
            "切换 Jason / Lucia",
            "扮演另一名主角：游戏保留的搭档（你是 Lucia 时为 Jason，反之亦然）。仅步行；切换进行中或画面淡出时不可用。worldsmith 方式（CHANGE_PLAYER_TO_PED）。",
        )
        .new_ok()
        .new_test(),
        action(
            "swap.nearest",
            "扮演最近的人",
            "接管 10 米内最近的活人（非剧情角色）。仅步行。选“自己”返回。",
        )
        .new_ok()
        .new_test(),
        action(
            "ped.yourself",
            "自己",
            "回到第一次切换前的角色。为你生成的扮演人物会被移除。",
        )
        .new_ok()
        .new_test(),
    ];
    let mut seen =
        std::collections::HashSet::from([peds::JASON, peds::LUCIA, peds::MANDY, peds::VICKI]);
    for (name, hash) in PINNED {
        let id = leak(format!("ped.{hash:016x}"));
        let help = leak(format!(
            "扮演 {name}：在你身边生成一名 {name} 并接管。仅步行。选“自己”返回。"
        ));
        items.push(Item::new(id, name, help, Kind::Action).new_ok().new_test());
    }
    for ped in PEDS.iter().copied() {
        if !seen.insert(ped.hash) {
            continue;
        }
        let id = leak(format!("ped.{:016x}", ped.hash));
        let help = leak(format!(
            "{}（{}）：在你身边生成该模型人物并接管。仅步行。选“自己”返回。输入筛选列表。",
            ped.name, ped.model
        ));
        items.push(
            Item::new(id, ped.name, help, Kind::Action)
                .new_ok()
                .new_test(),
        );
    }
    items
}

/// A Character row's model hash (`ped.` plus 16 hex digits), or `None` for Yourself or another row.
pub fn ped_hash(id: &str) -> Option<u64> {
    id.strip_prefix("ped.")
        .filter(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|h| u64::from_str_radix(h, 16).ok())
}

fn weapon_items() -> Vec<Item> {
    let mut items = vec![
        // v0.5.5: moved from Player (acedeeno picked them as weapon rows). Same ids, so the game side is unchanged.
        toggle("more.explosive", "爆炸子弹", "你射击的目标会爆炸。")
            .pinned()
            .new_ok()
            .new_test(),
        toggle("more.one_shot", "一击必杀", "被你射击的人立即倒地。")
            .pinned()
            .new_ok()
            .new_test(),
        action(
            "weapons.full_mod",
            "枪械全改装",
            "把手中枪械每个配件槽随机装上有效部件并随机配色，每次按给出不同配置。对照菜单没有部件实测入口（VINCO 武器工坊称其为 Lab），因此暂未改动：按下仅记录并提示。未实测，可能无效。",
        )
        .new_test(),
        Item::new(
            "weapons.pickup",
            "交给",
            "随身：武器进入背包；地面：掉成可走过拾取的物品（在脚边）。不写入 ini：每次启动为默认。左右或 Enter 切换。",
            Kind::Choice(&GIVE_TO),
        )
        .pinned(),
        action(
            "weapons.loadout",
            "发放套装",
            "ini 设定的武器套装（或手枪、步枪、霰弹枪、冲锋枪），带弹药；若“交给”为地面则掉成拾取物。",
        )
        .pinned(),
    ];
    for (id, label, _) in WEAPON_SETS {
        items.push(
            action(
                id,
                label,
                "游戏自身作弊武器套装，发给你（ViceMenu 方式）。",
            )
            .pinned()
            .new_test(),
        );
    }
    let mut last = "";
    for w in WEAPONS {
        if w.group != last {
            last = w.group;
            items.push(Item::header(
                leak(format!(
                    "hdr.weapon.{group}",
                    group = w.group.to_ascii_lowercase().replace(' ', "_")
                )),
                w.group,
            ));
        }
        let id = leak(format!("{WEAPON_PREFIX}{:08x}", w.hash));
        let help = leak(format!(
            "{}：携带，配 250 发弹药。左右翻页。",
            w.group
        ));
        items.push(Item::new(id, w.name, help, Kind::Action));
    }
    items
}

fn current_vehicle_items() -> Vec<Item> {
    vec![
        Item::new(
            "vehicles.spawn_mode",
            "生成方式",
            "面前：生成的载具出现在你前方。车内：你坐上驾驶座、引擎已发动，可直接开走（船在附近水面，飞机在地面；拖车和火车车厢始终留在前方）。适用于所有生成列表（载具/摩托/船/飞机）。不写入 ini：每次启动为默认。左右或 Enter 切换。",
            Kind::Choice(&SPAWN_MODES),
        )
        .hide_when_searching()
        .new_ok()
        .new_test(),
        Item::header("hdr.vehicle.current", "当前载具").hide_when_searching(),
        action(
            "vehicle.flip",
            "翻正",
            "把载具翻回车轮着地。",
        )
        .hide_when_searching()
        .new_test(),
        action("vehicle.boost", "助推", "向前射出。")
            .hide_when_searching()
            .new_test(),
        toggle(
            "vehicle.god",
            "无敌载具",
            "当前载具不受伤害。",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.engine",
            "引擎",
            "启动或熄火；熄火后保持关闭。",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.power",
            "更强动力",
            "极速与拉力提升一半。",
        )
        .hide_when_searching(),
        page(
            "go.vehicle_more",
            "更多载具选项",
            "氮气、冲撞、车门、车灯、轮胎、改装等。",
            VEHICLE_MORE,
        )
        .hide_when_searching()
        .new_test(),
        Item::header("hdr.vehicle.spawn", "生成"),
    ]
}

const fn toggle(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Toggle)
}
const fn action(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Action)
}
const fn page(id: Id, label: &'static str, help: &'static str, to: usize) -> Item {
    Item::new(id, label, help, Kind::Submenu(to))
}

/// The pages; the first nine are the icon tabs.
pub fn pages() -> Vec<Page> {
    let mut pages = vec![
        Page {
            title: "",
            items: Vec::new(),
            searchable: false,
            tab: false
        };
        PAGES
    ];
    let mark_tab = |p: &mut Page, title: &'static str, items: Vec<Item>, searchable: bool| {
        p.title = title;
        p.items = items;
        p.searchable = searchable;
        p.tab = true;
    };
    mark_tab(
        &mut pages[PLAYER],
        "玩家",
        vec![
            toggle("player.god", "无敌模式", "你不会受到任何伤害。").new_ok().new_test(),
            toggle("player.never_wanted", "永不通缉", "警察永远不会追你。").new_test(),
            action(
                "player.heat_clear",
                "清除通缉与热度",
                "甩掉警察并清除热度：你的警察事件、警方对你和车辆的记录，以及报案记录（worldsmith 方式）。",
            )
            .new_ok()
            .new_test(),
            action("player.heal", "回血", "生命与各项状态拉满（游戏 native；未填满则用生命作弊）。").new_test(),
            toggle("player.ammo", "无限弹药", "无需换弹，弹药永不耗尽。").new_test(),
            page("go.money", "金钱（在线/风险）", "预设金额一次性增加；超过 $20,000 先解除钱包上限。除非 ini [risky] money=no，否则开启。", MONEY).new_test(),
            toggle("player.stamina", "无限体力", "奔跑游泳不会疲劳。"),
            toggle("player.fast_run", "快速奔跑", "奔跑速度快一半。").new_test(),
            toggle("player.proof_bullet", "防弹", "子弹不伤你。"),
            toggle("player.proof_fire", "防火", "火焰不伤你。"),
            toggle("player.proof_explosion", "防爆", "爆炸不伤你。"),
            toggle("player.proof_fall", "免摔落伤害", "坠落不伤你。"),
            toggle("player.no_ragdoll", "不受布娃娃物理", "被击中时保持站立。").new_test(),
            page("go.character", "角色", "扮演游戏中任意人物。输入筛选列表。", CHARACTER),
            Item::new(
                "player.relationship",
                "关系状态",
                "锁定 Jason 与 Lucia 的关系（1-4），或交给剧情。",
                Kind::Choice(&RELATIONSHIP_LABELS),
            ),
            Item::new(
                "player.criminal",
                "犯罪状态",
                "锁定 Jason 与 Lucia 的犯罪倾向（1-4），或交给剧情。",
                Kind::Choice(&CRIMINAL_LABELS),
            ),
            Item::new(
                "player.wanted",
                "通缉等级",
                "设置通缉等级（0-6 星），立即生效。",
                Kind::Number { min: 0.0, max: 6.0, step: 1.0, decimals: 0, suffix: "" },
            )
            .new_test(),
            Item::header("hdr.player.more", "更多（v0.4.0）"),
            toggle("more.invisible", "隐身", "没人能看见你。").new_ok(),
            toggle("more.police_ignore", "警察无视你", "警察视而不见。").new_test(),
            toggle("more.everyone_ignore", "所有人无视你", "没人对你有反应。").new_ok(),
            toggle("more.super_jump", "超级跳跃", "跳得又高又远。").new_ok(),
            toggle("more.noclip", "穿墙", "穿越一切：W/S 朝视线方向，Space/Ctrl 上下，Shift 加速。").new_ok(),
            toggle("more.freeze", "原地冻结", "你无法被移动。").new_ok(),
            toggle("more.breath", "长屏息", "在水下停留更久。").new_ok(),
            action("more.armour", "补满状态与护甲", "各项状态（生命、体力、护甲）拉满。").new_ok(),
            toggle("player.regen", "生命回复", "开启后生命自动回复：受伤时每半秒回最大生命的 5%。用游戏自身生命 native。").new_test(),
            page("go.attributes", "能力", "Lucia 与 Jason 的能力等级（gta6master 方式）。", ATTRIBUTES).new_test(),
        ],
        false,
    );
    pages[CHARACTER] = Page {
        title: "角色",
        items: character_items(),
        searchable: true,
        tab: true,
    };
    pages[WEAPONS_PAGE] = Page {
        title: "武器",
        items: weapon_items(),
        searchable: true,
        tab: true,
    };
    let extra = EXTRA_MODELS
        .get()
        .map(|v| v.iter().map(String::as_str).collect::<Vec<_>>())
        .unwrap_or_default();
    let split = by_class(vehicle_items(extra.into_iter()));
    let mut vehicles = current_vehicle_items();
    vehicles.extend(split.vehicles);
    pages[VEHICLES_PAGE] = Page {
        title: "载具",
        items: vehicles,
        searchable: true,
        tab: true,
    };
    pages[MOTORBIKES_PAGE] = Page {
        title: "摩托",
        items: split.motorbikes,
        searchable: true,
        tab: true,
    };
    pages[BOATS_PAGE] = Page {
        title: "船只",
        items: split.boats,
        searchable: true,
        tab: true,
    };
    pages[AIRCRAFT_PAGE] = Page {
        title: "飞机",
        items: split.aircraft,
        searchable: true,
        tab: true,
    };
    pages[TELEPORT] = Page {
        title: "传送",
        items: vec![
            action(
                "world.waypoint",
                "传送到导航点",
                "带你到地图导航点。v0.5.4：驾驶汽车、摩托或卡车时载具随你一起（Larp 也支持），船只放在导航点附近水面（无水面则拒绝）。乘客、飞机或火车中不可用。改编自 kk-nice 的 PR #18。",
            )
            .new_test(),
            action(
                "teleport.vehicle_waypoint",
                "载具传送到导航点",
                "驾驶陆地载具（汽车、摩托、卡车；不含船、飞机、火车）时：把载具连同你移到地图导航点最近的道路节点，朝向道路、落地、速度 0。无导航点、未驾驶陆地载具或找不到道路时会提示（不会移动你）。日志记在 tpveh: 行。",
            )
            .new_ok()
            .new_test(),
            action("teleport.save", "保存位置", "记住你当前所在位置。"),
            action(
                "teleport.load",
                "已存位置",
                "回到记忆的位置。",
            ),
            action(
                "teleport.undo",
                "撤销传送",
                "回到上次传送前的位置（任意传送行）。再按一次回到撤销处。只移动你，不移动载具。",
            )
            .new_test(),
            action("teleport.forward", "前进 10 米", "向前短跳一段。"),
            action(
                "more.tp_fwd50",
                "前进 50 米",
                "向前长跳一段（载具随你）。",
            )
            .new_ok(),
            action("more.tp_up", "上升 10 米", "垂直上升。").new_ok(),
            action("more.tp_down", "下降 10 米", "垂直下降。").new_ok(),
            action(
                "more.tp_other",
                "前往另一名主角",
                "到 Jason 或 Lucia 身边，看你当前是谁。",
            )
            .new_ok(),
            action(
                "more.bring_other",
                "带另一名主角过来",
                "把另一名主角带到你身边。",
            )
            .new_ok(),
            action(
                "more.tp_save2",
                "保存位置 2",
                "把此处存入槽位 2。",
            )
            .new_ok(),
            action("more.tp_load2", "位置 2", "回到槽位 2。").new_ok(),
            action(
                "more.tp_save3",
                "保存位置 3",
                "把此处存入槽位 3。",
            )
            .new_ok(),
            action("more.tp_load3", "位置 3", "回到槽位 3。").new_ok(),
        ],
        searchable: false,
        tab: true,
    };
    let mut world = Vec::new();
    // v0.5.5: Clear area first (acedeeno's most-used row on this page).
    world.push(action(
        "world.clear_area",
        "清理区域",
        "清除你周围的车辆和行人。",
    ));
    // v0.5.5 (acedeeno): traffic and pedestrians, each on/off with its own level, right after Clear area. Not kept in
    // the ini: every start both are on at Medium, the game's own density, and nothing is overridden until a row changes.
    world.extend([
        toggle(
            "more.traffic_on",
            "车流",
            "开启：车流如常，按车流等级。关闭：完全没有车流。每次启动开启（不写入 ini）。",
        )
        .new_test(),
        Item::new(
            "more.traffic_level",
            "车流等级",
            "车流开启时：低(0.3x)、中(1x，游戏默认)、高(2x)。每次启动为中（不写入 ini）。",
            Kind::Choice(&LEVEL_LABELS),
        )
        .new_test(),
        toggle(
            "more.peds_on",
            "行人",
            "开启：行人如常走动，按行人等级。关闭：完全没有随机行人。每次启动开启（不写入 ini）。",
        )
        .new_test(),
        Item::new(
            "more.peds_level",
            "行人等级",
            "行人开启时：低(0.3x)、中(1x，游戏默认)、高(2x)。每次启动为中（不写入 ini）。",
            Kind::Choice(&LEVEL_LABELS),
        )
        .new_test(),
    ]);
    for (id, label, hour) in TIMES {
        world.push(action(
            id,
            label,
            leak(format!("时段设为 {hour}:00。")),
        ));
    }
    world.extend([
        toggle("time.paused", "冻结时间", "时钟停止。"),
        page("go.weather", "天气", "选择天气。", WEATHER),
        toggle("world.slow", "慢动作", "所有事物 0.3 倍速。").new_test(),
        action("world.skip_mission", "跳过任务", "通过并跳过当前剧情任务。需允许任务脚本补丁。").new_test(),
        toggle("world.skip_checkpoint", "失败时跳过检查点", "任务失败界面始终显示跳过检查点。需允许任务脚本补丁；等待任务进行中。")
            .new_test(),
        action("world.skip_cutscene", "跳过过场", "跳过当前过场（允许任务脚本补丁时可强制跳过）。").new_test(),
        toggle(
            "world.mission_patches",
            "允许任务脚本补丁",
            "跳过任务、失败时跳过检查点需要此项（并让跳过过场可强制跳过）。与设置页同一开关；默认关闭。",
        )
        .new_test(),
        page("go.time", "时段", "任意时刻、前后调一小时、读取电脑时钟。", TIME),
        action("world.inspect", "检视", "把修改器看到的你和世界信息写入 ghst-trainer.log。"),
        action("world.companion", "生成同伴", "在你前方生成一个面向你的人。"),
        action("world.prop", "生成道具", "在你前方地面生成一个道具。"),
        action("world.look", "我在看什么", "正前方有什么。"),
        action("more.sunrise", "日出", "时段设为 6:00。").new_ok(),
        toggle("more.no_cops", "无随机警察", "没有巡逻警车。").new_ok(),
        toggle("more.no_trains", "无随机火车", "不生成火车。").new_ok(),
        toggle("more.no_boats", "无随机船只", "不生成船只。").new_ok(),
        toggle("more.peds_flee", "行人逃跑", "所有人都躲着你跑。").new_ok(),
        Item::new("more.gravity", "重力", "所有物体重力减小。", Kind::Choice(&GRAVITY_LABELS)).new_test(),
        Item::new("more.rain", "降雨", "雨势大小。", Kind::Number { min: 0.0, max: 1.0, step: 0.25, decimals: 2, suffix: "" }).new_ok(),
        Item::new("more.wind", "风力", "风速。", Kind::Number { min: 0.0, max: 12.0, step: 1.0, decimals: 0, suffix: " m/s" }).new_ok(),
        action("more.clear_effects", "清除画面特效", "移除画面滤镜。").new_ok(),
        action("more.stop_shake", "停止镜头晃动", "稳住镜头。").new_ok(),
        action("more.next_radio", "下一首电台", "跳过当前歌曲。").new_ok(),
        page("go.info", "信息", "位置、速度、生命、通缉等级和帧数。", INFO).new_ok(),
    ]);
    pages[WORLD] = Page {
        title: "世界",
        items: world,
        searchable: false,
        tab: true,
    };
    pages[WEATHER] = Page {
        title: "天气",
        items: vec![
            Item::new(
                "weather.type",
                "天气",
                "选择天气；保持到切回自然。",
                Kind::Choice(&WEATHER_LABELS),
            ),
            action(
                "weather.natural",
                "自然",
                "天气恢复自身循环。",
            ),
            toggle(
                "weather.freeze",
                "锁定天气",
                "天气不再变化。",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[TIME] = Page {
        title: "时段",
        items: vec![
            Item::new(
                "time.hour",
                "时刻",
                "设置时段。游戏仍在加载时不可用。",
                Kind::Number {
                    min: 0.0,
                    max: 23.0,
                    step: 1.0,
                    decimals: 0,
                    suffix: ":00",
                },
            ),
            action("time.forward", "前进一小时", "加一小时。"),
            action("time.back", "后退一小时", "减一小时。"),
            toggle(
                "time.system",
                "与系统同步",
                "时段跟随电脑时钟。",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[SETTINGS] = Page {
        title: "设置",
        items: vec![
            Item::new(
                "menu.scale",
                "菜单大小",
                "菜单相对画面高度的尺寸。",
                Kind::Number {
                    min: 0.6,
                    max: 1.6,
                    step: 0.05,
                    decimals: 2,
                    suffix: "x",
                },
            ),
            Item::new(
                "menu.side",
                "菜单位置",
                "菜单位于画面哪一侧（默认右上）。",
                Kind::Choice(&SIDE_LABELS),
            ),
            Item::new(
                "menu.opacity",
                "面板不透明度",
                "面板实心程度。90% 保证亮场景下文字可读。",
                Kind::Number {
                    min: 80.0,
                    max: 100.0,
                    step: 5.0,
                    decimals: 0,
                    suffix: "%",
                },
            ),
            Item::new(
                "menu.motion",
                "动效",
                "完整播放所有动画；精简只留选中项底板；关闭则立即切换。",
                Kind::Choice(&MOTION_LABELS),
            ),
            toggle(
                "settings.mission_patches",
                "允许任务脚本补丁",
                "默认关闭。跳过任务、失败时跳过检查点会改写剧情脚本字节，可能与其他 mod 冲突。",
            ),
            toggle(
                "settings.previews",
                "预览图",
                "默认开启。高亮载具或武器行时，菜单下方图片框显示对应图片。图片为 DLL 旁 ghst-previews\\vehicles\\<model>、ghst-previews\\weapons\\<name> 下的 PNG/JPG；图片包为可选独立下载（release 页 ghst-previews.zip），解压到 mods 文件夹。图片框本身不生成实体（幽灵预览是世界内副本）。",
            )
            .new_ok()
            .new_test(),
            toggle(
                "settings.ghost",
                "幽灵预览",
                "默认开启。浏览生成列表（载具/摩托/船/飞机）时，高亮载具的半透明冻结副本立于你前方：无碰撞、不受伤害、不旋转，同时只一个。离开列表、关闭菜单、进入载具、死亡/读档或生成真实载具时消失。直接创建，不走游戏载具作弊，因此上次生成的载具保留；火车无预览。不写入 ini：每次启动为默认。",
            )
            .new_ok()
            .new_test(),
            action(
                "settings.badges",
                "星级说明",
                "绿=新且已校验；橙=新增或改动，需游戏内测试；红=损坏；灰=待定。可叠加。",
            )
            .new_test(),
            action("settings.about", "关于", "本菜单是什么。"),
        ],
        searchable: false,
        tab: true,
    };
    pages[VEHICLE_MORE] = Page {
        title: "更多载具选项",
        items: vec![
        action("more.veh_fix_tyres", "修补轮胎", "补好所有爆胎。").new_test(),
        toggle("more.veh_tyres", "防弹轮胎", "轮胎永不爆。").new_ok(),
        toggle(
            "more.veh_autorepair",
            "自动修复",
            "每次游戏启动开启（在此关闭则保持关闭，ini 记为 auto_repair）。保持当前载具完好且不可损坏：受损即修复（每秒至多一次）、无敌、轮胎不爆。你自己的无敌模式是独立项，默认关闭。",
        )
        .new_ok()
        .new_test(),
        toggle("more.veh_invisible", "隐身载具", "没人能看到你乘坐的载具。").new_ok(),
        toggle("more.veh_seatbelt", "安全带", "你不会从摩托摔下或撞破挡风玻璃飞出。").new_ok(),
        action("more.veh_doors_open", "打开车门", "打开所有车门。").new_ok(),
        action("more.veh_doors_shut", "关闭车门", "关闭所有车门。").new_ok(),
        action("more.veh_lock", "锁车", "锁住载具。").new_ok(),
        action("more.veh_unlock", "解锁车门", "解锁载具。").new_ok(),
        toggle("more.veh_spawn_clean", "干净生成车辆", "默认开启。修改器生成的车辆不显示为赃车、归你所有、已解锁并移除追踪器部件，意在让喷漆店可登记（游戏内尚未确认）。测试：日志记录读取结果（spawnclean: 开头行）。").new_ok().new_test(),
        action("more.veh_remove_tracker", "移除追踪器", "拆下当前载具的追踪器部件，并标记为非赃车、归你所有。测试：确认追踪器图标已消失。").new_ok().new_test(),
        action("more.veh_register", "登记载具", "把当前载具标记为你的：非赃车、归你所有、已解锁、移除追踪器，并设置游戏所有权标识（worldsmith 方式）。v0.5.5 起还会把载具关联到你已有的同车型车库记录（“我的载具”所用关联），因为旧标识 alone 会让改装店提示未登记。若无该车型车辆则无记录可关联。未实测，可能无效。日志记 register: 行。").new_ok().new_test(),
        Item::new("more.veh_lights", "车灯", "大灯正常、常亮或关闭（关闭用旧作取值，需测试）。", Kind::Choice(&LIGHT_LABELS)).new_test(),
        action("more.veh_windows_down", "降下所有车窗", "把所有车窗降下。").new_test(),
        action("more.veh_windows_up", "升上所有车窗", "把所有车窗升上。").new_test(),
        action("more.veh_jump", "载具跳跃", "把载具向上弹起。").new_ok(),
        action("more.veh_stop", "立即停车", "把载具完全刹停。").new_ok(),
        Item::new("more.veh_power", "动力倍率", "游戏作弊动力提升（1x 原厂）。", Kind::Number { min: 1.0, max: 50.0, step: 1.0, decimals: 0, suffix: "x" }).new_test(),
        Item::new("more.veh_speed_limit", "极速限制", "限制载具速度；0 为不限。", Kind::Number { min: 0.0, max: 100.0, step: 5.0, decimals: 0, suffix: " m/s" }).new_test(),
        Item::new("more.veh_dirt", "污渍", "载具脏污程度（0 干净，15 极脏）。", Kind::Number { min: 0.0, max: 15.0, step: 1.0, decimals: 0, suffix: "" }).new_ok(),
        action("more.veh_enter_nearest", "进入最近载具", "坐上 50 米内最近载具的驾驶座。").new_ok(),
        action("more.veh_explode", "引爆载具", "炸毁当前载具（先下车）。").new_ok(),
        toggle("more.nos", "氮气", "开启后在载具内按住氮气键（左 Shift；ini nos_key）加速。").new_test(),
        Item::new("more.nos_strength", "氮气推力", "氮气推进力度。", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),
        toggle("more.juggernaut", "冲撞模式", "驾驶时：载具不受伤害，并把碰到的车辆推开（8 米内）。v0.4.6：推车前先唤醒车辆；日志记录操作。").new_test(),
        Item::new("more.juggernaut_strength", "冲撞力度", "推开其他车的力度（冲撞开启时生效）。", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),
        page("go.customize", "改装", "氮气、性能、车漆、贴膜、霓虹、轮毂与轮圈。", CUSTOMIZE).new_test(),
        Item::header("hdr.vehicle.mycars", "我的载具"),
        action("garage.list", "列出我的载具", "只读：把你拥有的车辆（车型、车库槽位、记录）及数量写入 ghst-trainer.log（garage: 开头行）并提示数量。不改动任何内容。").new_ok().new_test(),
        action("garage.spawn_all", "在周围生成所有我的载具", "把你拥有的每辆车（至多 40 辆）环形排布在你周围，按数量间距、车头朝中心；每帧几辆，先加载对应车型。每辆直接创建（同幽灵预览造车辆方式），上次生成的车保留，再关联到车库记录成为你的车并保留外观；游戏拒绝关联时仍是同车型。清除我生成的载具可移除它们。请先备份存档。").new_ok().new_test(),
        action("garage.clear", "清除我生成的载具", "移除“在周围生成所有我的载具”生成、仍在场的车辆（不含你正在乘坐的）。不动你的车库列表。").new_ok().new_test(),
        Item::header("hdr.vehicle.fuel", "油量与仪表"),
        action("fuel.refuel", "加油", "加满当前载具油箱（游戏自身燃油 native，Kerosene 方式）。").new_ok().new_test(),
        toggle("fuel.infinite", "无限燃油", "当前载具油箱不会耗尽；离开的车重新耗油，关闭后本车亦然。").new_ok().new_test(),
        toggle("vehicle.speedo", "时速表", "开启后，在载具内且菜单关闭时，右下角显示小速度面板（mph）。游戏自身速度读数。").new_ok().new_test(),
        Item::header("hdr.vehicle.unlocks", "解锁"),
        action("unlock.all", "解锁全部车辆部件与武器", "在改装店和枪店打开游戏为赛事、挑战或剧情保留的车辆部件、武器与配件（Octane 方式：游戏自身奖励流程）。不完成你的挑战；付费版物品不动。仅在 Octane 模拟器测试过、未在游戏内测试：务必先备份存档。读档后会重新锁定。").new_ok().new_test(),
        toggle("unlock.keep", "保持解锁", "开启后每 10 秒检查并重新打开被读档锁定的内容。关闭则停止检查；已打开的内容保留到下次读档。").new_ok().new_test(),
        ],
        searchable: false,
        tab: false,
    };
    pages[CUSTOMIZE] = Page {
        title: "改装",
        items: vec![
            toggle(
                "more.nitrous",
                "氮气",
                "给当前载具装上游戏氮气部件，开启期间保持满氮气（gta6master 方式）。",
            )
            .new_test(),
            Item::header("hdr.custom.performance", "性能"),
            action("custom.max_all", "性能拉满", "给当前载具装上最佳引擎（升级 4 阶）和变速箱（3 级）。游戏只接受为本车配备的部件，拒绝其他。部件 id：ViceHook；名称：Kerosene。").new_ok().new_test(),
            Item::new("custom.engine", "引擎", "按编号选择当前载具的引擎部件（很多属于某车型套件；不匹配的会被拒绝）。左右切换，立即装上。", Kind::Choice(&ENGINE_LABELS)).new_ok().new_test(),
            Item::new("custom.transmission", "变速箱", "当前载具的变速箱部件。", Kind::Choice(&TRANSMISSION_LABELS)).new_ok().new_test(),
            Item::new("custom.brakes", "刹车", "按编号选择刹车部件（各部件效果未测试）。", Kind::Choice(&BRAKE_LABELS)).new_ok().new_test(),
            Item::new("custom.suspension", "悬挂", "按编号选择悬挂部件（各部件效果未测试）。", Kind::Choice(&SUSPENSION_LABELS)).new_ok().new_test(),
            Item::header("hdr.custom.cosmetics", "外观"),
            Item::new("custom.primary", "主色", "当前载具游戏主漆（预调），替换原有车漆。", Kind::Choice(&PAINT_1_LABELS)).new_ok().new_test(),
            Item::new("custom.secondary", "副色", "游戏副漆（预调）。", Kind::Choice(&PAINT_2_LABELS)).new_ok().new_test(),
            Item::new("custom.paint3", "第三色", "游戏第三色（预调：多数车的饰条或拉花）。", Kind::Choice(&PAINT_3_LABELS)).new_ok().new_test(),
            Item::new("custom.tint", "车窗贴膜", "游戏车窗贴膜。", Kind::Choice(&TINT_LABELS)).new_ok().new_test(),
            Item::new("custom.neon_colour", "霓虹套件", "该颜色霓虹套件装到当前载具：游戏霓虹同时点亮所有区域。在 ViceHook 测试的部件列表中可见；发光效果尚未在画面确认。", Kind::Choice(&NEON_LABELS)).new_ok().new_test(),
            Item::new("custom.wheels", "轮毂样式", "游戏轮毂样式（无名称，按编号）。", Kind::Choice(&WHEEL_LABELS)).new_ok().new_test(),
            page("go.rims", "轮圈", "游戏内置全部轮圈，按店名列出（475）。输入筛选。", RIMS_PAGE).new_ok().new_test(),
            action("custom.random", "随机改装", "随机主副车漆、贴膜、轮毂样式和轮圈。").new_ok().new_test(),
            action("custom.stock", "恢复原厂", "卸除本次启动后 GHST 装到当前载具上的部件。无法还原 GHST 之外改动部件的原厂外观；游戏移除 native 会忽略部分部件而保留。未实测，可能无效。").new_test(),
            toggle("custom.neon_front", "霓虹前", NEON_ZONE_HELP).new_test(),
            toggle("custom.neon_sides", "霓虹侧", NEON_ZONE_HELP).new_test(),
            toggle("custom.neon_rear", "霓虹后", NEON_ZONE_HELP).new_test(),
            action("custom.light_colour", "车灯颜色", "循环切换当前载具大灯贴膜部件（大灯贴膜槽）。v0.4.2 方式会崩溃，已弃用。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.livery", "涂装", "循环切换涂装与拉花。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.body", "车身部件", "循环切换车身、造型、翼子板、尾箱与空气动力部件。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.plates", "车牌", "循环切换车牌样式。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.horn", "喇叭", "循环切换名称含喇叭的部件。对照菜单无喇叭行，游戏文件也未命名喇叭槽位，属推测。未实测，可能无效。").new_test(),
            action("custom.siren", "警笛", "循环切换警笛、灯条与警笛音效部件；车型无此类部件时尝试 Kerosene 的四个警笛部件（MIT）。Kerosene 通过游戏内部添加流程装入这些部件，因为添加 native 在非警车套件外会拒绝，可能装不上。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.tires", "轮胎", "循环切换轮胎。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.spoiler", "尾翼", "循环切换尾翼。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.bumpers", "保险杠", "循环切换前后保险杠。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.hood", "引擎盖", "循环切换引擎盖。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.skirts", "侧裙", "循环切换侧裙。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.exhaust", "排气", "循环切换排气。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.roof", "车顶", "循环切换车顶。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.interior", "内饰", "循环切换内饰。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.seats", "座椅", "循环切换座椅。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.tail_tint", "尾灯贴膜", "循环切换尾灯贴膜。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
            action("custom.pearlescent", "珠光漆", "循环切换珠光漆。每次装上车型套件中该类下一个部件（部件表 Octane，MIT；槽位游戏，Kerosene 方式，MIT），并卸除上次的部件。未实测，可能无效：游戏会拒绝部分部件，日志记录（custom: 行）。").new_test(),
        ],
        searchable: false,
        tab: false,
    };
    pages[RIMS_PAGE] = Page {
        title: "轮圈",
        items: crate::parts_data::RIMS
            .iter()
            .map(|&(name, part)| {
                Item::new(
                    leak(format!("{RIM_PREFIX}{part:08X}")),
                    name,
                    "把这些轮圈装到当前载具（游戏添加 native）。输入筛选。",
                    Kind::Action,
                )
                .new_ok()
                .new_test()
            })
            .collect(),
        searchable: true,
        tab: false,
    };
    pages[INFO] = Page {
        title: "信息",
        items: vec![
            action(
                "info.position",
                "位置",
                "你的所在位置，显示在底栏和日志。",
            )
            .new_ok(),
            action("info.speed", "速度", "你（或载具）的速度。").new_ok(),
            action("info.health", "生命", "当前生命占上限比例。").new_ok(),
            action(
                "info.wanted",
                "通缉等级",
                "你的通缉等级及上限。",
            )
            .new_ok(),
            action(
                "info.fps",
                "帧数",
                "修改器统计的每秒游戏更新次数。",
            )
            .new_ok(),
        ],
        searchable: false,
        tab: false,
    };
    let mut attributes = Vec::new();
    for (c, who) in ["Lucia", "Jason"].iter().enumerate() {
        attributes.push(Item::header(leak(format!("hdr.attr.{c}")), who));
        for (a, name) in ATTRIBUTE_LABELS.iter().enumerate() {
            attributes.push(
                Item::new(
                    leak(format!("attr.{c}.{a}")),
                    name,
                    leak(format!(
                        "{who} 的 {name} 等级，0-100（角色进度，立即生效）。"
                    )),
                    Kind::Number {
                        min: 0.0,
                        max: 100.0,
                        step: 5.0,
                        decimals: 0,
                        suffix: "",
                    },
                )
                .new_test(),
            );
        }
    }
    pages[ATTRIBUTES] = Page {
        title: "能力",
        items: attributes,
        searchable: false,
        tab: false,
    };
    pages[MONEY] = Page {
        title: "金钱",
        items: MONEY_PRESETS
            .iter()
            .map(|&(id, label, _)| {
                action(
                    id,
                    label,
                    "在线/风险。通过游戏自身库存奖励（gta6master 方式）立即把此金额加入剧情现金。务必先备份存档。若新总额超过游戏 $20,000 钱包上限，先解除上限（至 $2,147,483,647），同 v0.4.9 解除钱包上限的安全写法：仅当持有 $20,000 或已提高时。除非 ini [risky] money=no，否则开启；仅剧情模式；每步记录日志（money: 行）。",
                )
                .new_ok()
                .new_test()
            })
            .chain(std::iter::once(
                action(
                    "money.status",
                    "钱包与银行状态",
                    "显示手头现金（钱包）、储物、银行及总额，用游戏自身余额读取（KillianG gta6-mod-sdk，MIT；先校验读取器字节）。只读：不改动任何内容，因此无需 money=yes。",
                )
                .new_ok()
                .new_test(),
            ))
            .chain(std::iter::once(Item::header("hdr.money.buckme", "BuckMe 银行")))
            .chain(BUCKME_PRESETS.iter().map(|&(id, label, _)| {
                action(
                    id,
                    label,
                    "务必先备份存档。通过游戏自身存款（游戏收款时使用的交易：Octane 与 Kerosene 方式）把此金额存入 BuckMe 银行账户，绝不直接写余额。超出账户上限的部分不加入。仅剧情模式；ini [risky] money=no 时关闭；日志记 bank: 行。",
                )
                .new_ok()
                .new_test()
            }))
            .collect(),
        searchable: false,
        tab: false,
    };
    let _ = TABS;
    // v0.5.7: rows that likely can't work under SixM (6M) get the orange star and a note; none is disabled.
    crate::sixm::mark(&mut pages);
    pages
}

/// The backend: the menu's own settings, else the game actions.
pub struct Leonida {
    pub game: Box<dyn GameActions>,
}

impl Leonida {
    pub fn new(game: Box<dyn GameActions>) -> Leonida {
        Leonida { game }
    }
}

/// Rows the menu answers itself.
fn menus_own(id: Id) -> bool {
    id.starts_with("go.")
        || matches!(
            id,
            "menu.scale"
                | "menu.side"
                | "menu.opacity"
                | "menu.motion"
                | "settings.mission_patches"
                | "world.mission_patches"
                | "settings.previews"
                | "settings.ghost"
                | "vehicles.spawn_mode"
                | "settings.about"
                | "settings.badges"
        )
}

impl Backend for Leonida {
    fn value(&self, id: Id) -> Value {
        match id {
            "menu.scale" => Value::Number(f64::from(knobs::MENU_SCALE.get())),
            "menu.side" => {
                Value::Index(knobs::MENU_SIDE.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "menu.opacity" => Value::Number((f64::from(knobs::MENU_OPACITY.get()) * 100.0).round()),
            "menu.motion" => {
                Value::Index(knobs::MENU_MOTION.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "settings.mission_patches" | "world.mission_patches" => {
                Value::Bool(crate::config::mission_patches())
            }
            "weapons.pickup" => Value::Index(usize::from(crate::config::weapon_pickups())),
            "settings.previews" => {
                Value::Bool(knobs::PREVIEWS.load(std::sync::atomic::Ordering::Relaxed))
            }
            "settings.ghost" => Value::Bool(crate::config::ghost_preview()),
            "vehicles.spawn_mode" => Value::Index(usize::from(crate::config::spawn_inside())),
            id if menus_own(id) => Value::None,
            id => self.game.value(id),
        }
    }

    fn set(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
        let result = self.set_row(id, value);
        crate::sixm::note_apply(id, &result);
        result
    }

    fn available(&self, id: Id) -> Result<(), String> {
        if menus_own(id) {
            Ok(())
        } else {
            self.game.available(id)
        }
    }
}

impl Leonida {
    fn set_row(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
        match (id, value) {
            ("settings.previews", Value::Bool(on)) => {
                knobs::PREVIEWS.store(on, std::sync::atomic::Ordering::Relaxed);
                return Ok(Some(format!("Previews {}.", if on { "on" } else { "off" })));
            }
            ("settings.ghost", Value::Bool(on)) => {
                crate::config::set_ghost_preview(on);
                knobs::log(&format!(
                    "ghost: Ghost preview {}",
                    if on { "on" } else { "off" }
                ));
                return Ok(Some(format!(
                    "Ghost preview {}.",
                    if on { "on" } else { "off" }
                )));
            }
            ("vehicles.spawn_mode", value) => {
                let inside = match value {
                    Value::Index(i) => i != 0,
                    Value::Bool(on) => on,
                    _ => !crate::config::spawn_inside(),
                };
                crate::config::set_spawn_inside(inside);
                knobs::log(&format!("spawnmode: {}", SPAWN_MODES[usize::from(inside)]));
                return Ok(Some(if inside {
                    "生成方式：车内。你会被放到驾驶座，引擎已发动。".to_owned()
                } else {
                    "生成方式：前方。车辆出现在你前方。".to_owned()
                }));
            }
            ("menu.scale", Value::Number(v)) => knobs::MENU_SCALE.set(v as f32),
            ("menu.side", Value::Index(i)) => {
                knobs::MENU_SIDE.store(u8::from(i != 0), std::sync::atomic::Ordering::Relaxed);
            }
            ("menu.opacity", Value::Number(v)) => {
                let v = (v / 100.0).clamp(0.80, 1.0) as f32;
                knobs::MENU_OPACITY.set(v);
            }
            ("menu.motion", Value::Index(i)) => {
                knobs::MENU_MOTION.store(i.min(2) as u8, std::sync::atomic::Ordering::Relaxed);
            }
            ("settings.mission_patches" | "world.mission_patches", Value::Bool(on)) => {
                crate::config::set_mission_patches(on);
                return Ok(Some(if on {
                    "任务脚本补丁已开启：跳过任务、失败时跳过检查点现在可改写剧情脚本字节；可能与其他模组冲突。".to_owned()
                } else {
                    "任务脚本补丁已关闭：跳过任务、失败时跳过检查点再次置灰。".to_owned()
                }));
            }
            ("settings.badges", _) => {
                return Ok(Some("星级：绿=新且已校验；橙=新增或改动，需游戏内测试；红=损坏；灰=待定。可叠加。".into()));
            }
            ("settings.about", _) => {
                return Ok(Some(format!(
                    "GHST Trainer {}: VIper's trainer menu for VIctory-NVIDIA. F4 opens and closes it; arrows or the number pad move, Enter or 5 selects, Backspace or 0 goes back. Single player only. GPL-3.0-or-later.",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            ("weapons.pickup", value) => {
                let on = match value {
                    crate::model::Value::Index(i) => i != 0,
                    crate::model::Value::Bool(on) => on,
                    _ => false,
                };
                return self
                    .game
                    .apply("weapons.pickup", crate::model::Value::Bool(on));
            }
            (id, value) if !menus_own(id) => return self.game.apply(id, value),
            _ => {}
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_traffic_and_pedestrian_rows_follow_clear_area_with_orange_stars() {
        use crate::model::Badge;
        let p = pages();
        let ids: Vec<&str> = p[WORLD].items.iter().map(|i| i.id).collect();
        assert_eq!(
            &ids[..5],
            [
                "world.clear_area",
                "more.traffic_on",
                "more.traffic_level",
                "more.peds_on",
                "more.peds_level"
            ]
        );
        for id in &ids[1..5] {
            let item = p[WORLD].items.iter().find(|i| i.id == *id).unwrap();
            assert!(item.badge.has(Badge::TEST), "{id} has the orange star");
        }
        for id in [
            "more.population",
            "more.traffic",
            "more.peds",
            "more.no_npcs",
        ] {
            assert!(!ids.contains(&id), "{id} was replaced");
        }
        for id in ["more.no_cops", "more.no_trains", "more.no_boats"] {
            assert!(ids.contains(&id), "{id} stays");
        }
        assert_eq!(LEVEL_LABELS, ["低", "中", "高"]);
    }

    #[test]
    fn the_clean_car_rows_are_on_the_vehicle_page_with_both_stars() {
        use crate::model::Badge;
        let p = pages();
        for (id, label, kind) in [
            ("more.veh_spawn_clean", "干净生成车辆", Kind::Toggle),
            ("more.veh_remove_tracker", "移除追踪器", Kind::Action),
            ("more.veh_register", "登记载具", Kind::Action),
        ] {
            let item = p[VEHICLE_MORE].items.iter().find(|i| i.id == id).unwrap();
            assert_eq!(item.label, label);
            assert_eq!(item.kind, kind);
            assert!(
                item.badge.has(Badge::NEW) && item.badge.has(Badge::TEST),
                "{id}"
            );
        }
    }

    #[test]
    fn the_neon_zones_are_enabled_with_orange_stars_and_the_neon_kit_is_orange() {
        use crate::model::Badge;
        let p = pages();
        let find = |id: &str| {
            p.iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id == id)
                .unwrap()
        };
        for (id, label) in [
            ("custom.neon_front", "霓虹前"),
            ("custom.neon_sides", "霓虹侧"),
            ("custom.neon_rear", "霓虹后"),
        ] {
            let item = find(id);
            assert_eq!(item.label, label);
            assert!(
                item.badge.has(Badge::TEST) && !item.badge.has(Badge::PENDING),
                "{id}"
            );
        }
        let kit = find("custom.neon_colour");
        assert_eq!(kit.label, "霓虹套件");
        assert!(
            kit.badge.has(Badge::NEW)
                && kit.badge.has(Badge::TEST)
                && !kit.badge.has(Badge::PENDING)
        );
        let light = find("custom.light_colour");
        assert!(
            light.badge.has(Badge::TEST)
                && !light.badge.has(Badge::PENDING)
                && !light.badge.has(Badge::BROKEN)
        );
        let ids: Vec<_> = p
            .iter()
            .flat_map(|p| p.items.iter())
            .map(|i| i.id)
            .collect();
        assert!(!ids.contains(&"more.neon") && !ids.contains(&"more.light_colour"));
    }

    #[test]
    fn god_mode_is_the_new_name_of_invincibility_and_set_cash_has_both_stars() {
        use crate::model::Badge;
        let p = pages();
        let find = |id: &str| {
            p.iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id == id)
                .unwrap()
        };
        let god = find("player.god");
        assert_eq!(god.label, "无敌模式");
        assert!(god.badge.has(Badge::TEST));
        for (id, label, _) in MONEY_PRESETS {
            let row = find(id);
            assert_eq!(row.label, label);
            assert!(row.badge.has(Badge::NEW) && row.badge.has(Badge::TEST));
        }
        for gone in ["money.amount", "money.give", "money.set", "money.no_limit"] {
            assert!(
                !p.iter().flat_map(|p| p.items.iter()).any(|i| i.id == gone),
                "{gone} was removed from the Money page in v0.5.0"
            );
        }
        assert!(find("settings.badges").help.contains("灰=待定"));
    }
    use crate::actions::NotYet;
    use crate::model::{Input, Menu};

    #[test]
    fn every_submenu_points_at_a_page_and_ids_are_unique() {
        let pages = pages();
        let mut ids = std::collections::HashSet::new();
        for p in &pages {
            assert!(!p.title.is_empty() && !p.items.is_empty(), "{}", p.title);
            for item in &p.items {
                assert!(ids.insert(item.id), "{} twice", item.id);
                if let Kind::Submenu(to) = item.kind {
                    assert!(to < pages.len());
                }
            }
        }
        let tabs: Vec<_> = pages.iter().filter(|p| p.tab).map(|p| p.title).collect();
        assert_eq!(
            tabs,
            [
                "玩家",
                "角色",
                "武器",
                "载具",
                "摩托",
                "船只",
                "飞机",
                "传送",
                "世界",
                "设置"
            ]
        );
        assert_eq!(pages.iter().filter(|p| p.tab).count(), TABS);
    }

    #[test]
    fn vipers_rows_are_there_in_vipers_order() {
        let p = pages();
        let labels = |i: usize| p[i].items.iter().map(|i| i.label).collect::<Vec<_>>();
        assert_eq!(
            labels(PLAYER)[..13],
            [
                // v0.5.5: acedeeno's most-used rows first, in his order.
                "无敌模式",
                "永不通缉",
                "清除通缉与热度",
                "回血",
                "无限弹药",
                "金钱（在线/风险）",
                "无限体力",
                "快速奔跑",
                "防弹",
                "防火",
                "防爆",
                "免摔落伤害",
                "不受布娃娃物理"
            ]
        );
        let vehicles = labels(VEHICLES_PAGE);
        // v0.5.3: Spawn mode is the first row of the Vehicles tab.
        assert_eq!(vehicles[0], "生成方式");
        let vehicles = &vehicles[1..];
        assert_eq!(vehicles[0], "当前载具");
        assert_eq!(
            &vehicles[1..6],
            [
                "翻正",
                "助推",
                "无敌载具",
                "引擎",
                "更强动力"
            ]
        );
        assert_eq!(vehicles[6], "更多载具选项");
        assert_eq!(vehicles[7], "生成");
        assert_eq!(
            labels(WORLD)[..15],
            [
                // v0.5.5: Clear area first, then the four traffic and pedestrian rows.
                "清理区域",
                "车流",
                "车流等级",
                "行人",
                "行人等级",
                "早晨",
                "正午",
                "傍晚",
                "夜晚",
                "冻结时间",
                "天气",
                "慢动作",
                "跳过任务",
                "失败时跳过检查点",
                "跳过过场"
            ]
        );
        assert!(
            p[WEAPONS_PAGE].items.len() > 2 + WEAPONS.len(),
            "headers plus weapons"
        );
        assert_eq!(
            p[WEAPONS_PAGE].items.iter().filter(|i| !i.header).count(),
            // v0.5.5: plus Explosive bullets and One-shot kills, moved here from Player.
            // v0.5.5: plus Fully mod my gun.
            5 + WEAPON_SETS.len() + WEAPONS.len()
        );
        assert_eq!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .filter(|i| i.id.starts_with(MODEL_PREFIX))
                .count()
                + p[MOTORBIKES_PAGE]
                    .items
                    .iter()
                    .filter(|i| !i.header)
                    .count()
                + p[BOATS_PAGE].items.len()
                + p[AIRCRAFT_PAGE].items.len(),
            crate::catalog::VEHICLES.len()
        );
    }

    #[test]
    fn the_character_page_lists_vipers_three_then_every_ped() {
        let p = pages();
        let items = &p[CHARACTER].items;
        assert_eq!(items[0].id, "swap.lead");
        assert_eq!(items[1].id, "swap.nearest");
        assert_eq!(items[2].id, "ped.yourself");
        assert_eq!(items[3].label, "Jason");
        assert_eq!(ped_hash(items[3].id), Some(peds::JASON));
        assert_eq!(items[4].label, "Lucia");
        assert_eq!(items[5].label, "Mandy");
        assert_eq!(items[6].label, "Vicki");
        assert_eq!(ped_hash(items[6].id), Some(peds::VICKI));
        assert_eq!(
            items.len(),
            3 + PEDS.len(),
            "Switch, nearest, Yourself + every catalog ped, Jason/Lucia/Mandy/Vicki not repeated"
        );
        for item in &items[..7] {
            assert!(
                item.badge.has(crate::model::Badge::NEW)
                    && item.badge.has(crate::model::Badge::TEST),
                "{}",
                item.id
            );
        }
        assert!(p[CHARACTER].searchable);
        assert!(p[VEHICLES_PAGE].searchable && p[WEAPONS_PAGE].searchable);
        assert!(!p[PLAYER].searchable);
        let hashes: Vec<_> = items.iter().filter_map(|i| ped_hash(i.id)).collect();
        assert_eq!(
            hashes.len(),
            hashes
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
        );
    }

    #[test]
    fn no_boat_helicopter_or_plane_is_left_in_the_vehicles_tab_and_each_is_in_its_own() {
        use crate::classes::{AIRCRAFT, BOATS, Class, class_of};
        use crate::model::Badge;
        let p = pages();
        let models = |page: usize| -> Vec<&str> {
            p[page]
                .items
                .iter()
                .filter(|i| i.id.starts_with(MODEL_PREFIX))
                .map(|i| &i.id[MODEL_PREFIX.len()..])
                .collect()
        };
        let (mut cars, boats, air) = (
            models(VEHICLES_PAGE),
            models(BOATS_PAGE),
            models(AIRCRAFT_PAGE),
        );
        cars.extend(models(MOTORBIKES_PAGE));
        // What the game's category table says each of the 14 is (gta6master's export of it).
        let moved_boats = [
            "blade500",
            "clarion",
            "cretacean",
            "flatdeck",
            "fortune",
            "hemming",
            "nepa",
            "rhode",
            "tao",
            "torlan",
        ];
        let moved_air = ["216cstreamer", "crake", "dzy200", "dzy80"];
        for m in moved_boats {
            assert!(boats.contains(&m), "{m} is not in the Boats tab");
        }
        for m in moved_air {
            assert!(air.contains(&m), "{m} is not in the Aircraft tab");
        }
        assert!(!BOATS.is_empty() && !AIRCRAFT.is_empty());
        for m in &cars {
            assert_eq!(class_of(m), Class::Land, "{m} is in the Vehicles tab");
        }
        assert!(boats.iter().all(|m| class_of(m) == Class::Boat));
        assert!(
            air.iter()
                .all(|m| matches!(class_of(m), Class::Aircraft { .. }))
        );
        assert_eq!(boats.len(), BOATS.len());
        assert_eq!(air.len(), AIRCRAFT.len());
        for m in MOVED_IN_V0_4_8 {
            assert!(!cars.contains(&m), "{m} still in the Vehicles tab");
            let item = p
                .iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id[MODEL_PREFIX.len()..] == *m)
                .unwrap_or_else(|| panic!("{m} is in neither the Boats nor the Aircraft tab"));
            assert!(item.badge.has(Badge::TEST), "{m} is not starred orange");
        }
    }

    #[test]
    fn boats_and_aircraft_have_their_own_pages() {
        use crate::classes::{AIRCRAFT, BOATS};
        let p = pages();
        assert_eq!(p[BOATS_PAGE].items.len(), BOATS.len());
        assert_eq!(p[AIRCRAFT_PAGE].items.len(), AIRCRAFT.len());
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" && i.label == "Calder Dibnah")
        );
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .all(|i| i.help.contains("open water"))
        );
        assert!(
            p[AIRCRAFT_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.buzzard")
        );
        assert!(
            !p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" || i.id == "model.buzzard")
        );
        assert!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.trailerboats1")
        );
    }

    #[test]
    fn vehicle_and_weapon_rows_carry_what_the_title_needs() {
        let items = vehicle_items(["  Sanchez ", "mycar", "", "MYCAR"].into_iter());
        assert_eq!(items[0].id, "model.sanchez");
        assert_eq!(
            items[0].label, "sanchez",
            "the user's own list shows its names"
        );
        assert_eq!(items[1].id, "model.mycar");
        assert_eq!(
            items.iter().filter(|i| i.id == "model.sanchez").count(),
            1,
            "no repeat from the built-in list"
        );
        assert_eq!(items.len(), VEHICLES.len() + 1);
        let airbus = items.iter().find(|i| i.id == "model.airbus").unwrap();
        assert_eq!(airbus.label, "Whiffler Airport Bus");
        let duke = weapon_items()
            .into_iter()
            .find(|i| i.label == "Duke 1922")
            .unwrap();
        assert_eq!(weapon_hash(duke.id), Some(0x6370_1876));
        assert_eq!(weapon_hash("weapon.zz"), None);
        assert_eq!(weapon_hash("model.x"), None);
    }

    #[test]
    fn game_features_say_why_they_are_not_there() {
        let mut b = Leonida::new(Box::new(NotYet));
        let mut m = Menu::new(pages(), 11);
        m.handle(Input::Toggle, &mut b);
        let v = m.view(&b);
        assert_eq!(v.caption, "玩家");
        assert_eq!(v.tab, PLAYER);
        // v0.5.8: never greyed out; while the game is still loading, no star either
        assert!(v.rows[0].enabled && v.rows[0].badge == pages()[0].items[0].badge);
        assert!(v.footer_warns && v.footer.contains("ghst-trainer.log"));
        m.handle(Input::Select, &mut b);
        assert!(m.view(&b).footer.starts_with("不可用"));
    }

    #[test]
    fn the_menus_own_rows_work_without_the_game() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        knobs::MENU_SCALE.set(1.0);
        let mut b = Leonida::new(Box::new(NotYet));
        assert!(b.available("menu.scale").is_ok());
        b.set("menu.scale", Value::Number(1.25)).unwrap();
        assert_eq!(b.value("menu.scale"), Value::Number(1.25));
        knobs::MENU_SCALE.set(1.0);
        assert!(
            b.set("settings.about", Value::None)
                .unwrap()
                .unwrap()
                .contains("F4")
        );
    }

    #[test]
    fn the_mission_patches_toggle_really_turns_them_on_and_off() {
        // v0.3.1 bug: the Settings toggle fell through to nothing, so Skip mission and Skip checkpoint stayed
        // dimmed whatever was picked (only the ini key worked).
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut b = Leonida::new(Box::new(NotYet));
        let line = b
            .set("settings.mission_patches", Value::Bool(true))
            .unwrap()
            .unwrap();
        assert!(crate::config::mission_patches());
        assert_eq!(b.value("settings.mission_patches"), Value::Bool(true));
        assert!(line.contains("跳过任务"), "{line}");
        b.set("settings.mission_patches", Value::Bool(false))
            .unwrap();
        assert!(!crate::config::mission_patches());
    }
}

#[cfg(test)]
mod duplicate_tests {
    use super::*;
    use crate::catalog::{VEHICLES, WEAPONS};
    use crate::peds::PEDS;
    use std::collections::HashMap;

    fn dups<T: std::hash::Hash + Eq + std::fmt::Debug + Clone>(
        items: impl Iterator<Item = T>,
    ) -> Vec<T> {
        let mut seen = HashMap::new();
        for i in items {
            *seen.entry(i).or_insert(0usize) += 1;
        }
        seen.into_iter()
            .filter(|(_, n)| *n > 1)
            .map(|(k, _)| k)
            .collect()
    }

    #[test]
    fn no_spawn_list_has_a_duplicate_hash_or_name() {
        assert_eq!(
            dups(VEHICLES.iter().map(|(_, m)| m.to_ascii_lowercase())),
            Vec::<String>::new(),
            "vehicle models"
        );
        assert_eq!(
            dups(VEHICLES.iter().map(|(n, _)| n.to_ascii_lowercase())),
            Vec::<String>::new(),
            "vehicle names"
        );
        assert_eq!(
            dups(WEAPONS.iter().map(|w| w.hash)),
            Vec::<u32>::new(),
            "weapon hashes"
        );
        assert_eq!(
            dups(WEAPONS.iter().map(|w| w.name.to_ascii_lowercase())),
            Vec::<String>::new(),
            "weapon names"
        );
        assert_eq!(
            dups(PEDS.iter().map(|p| p.hash)),
            Vec::<u64>::new(),
            "ped hashes"
        );
        assert_eq!(
            dups(PEDS.iter().map(|p| p.model.to_ascii_lowercase())),
            Vec::<String>::new(),
            "ped models"
        );
    }

    #[test]
    fn no_page_has_a_duplicate_row_label_or_id() {
        for page in pages() {
            // Labels are unique within a group (between two headers): the Attributes page lists the same four
            // attribute names under "Lucia" and under "Jason", which are different rows.
            let grouped = page.items.iter().scan(0usize, |g, i| {
                if i.header {
                    *g += 1;
                }
                Some((*g, i))
            });
            let labels = dups(
                grouped
                    .filter(|(_, i)| !i.header)
                    .map(|(g, i)| (g, i.label.to_ascii_lowercase())),
            );
            assert!(
                labels.is_empty(),
                "{}: duplicate row labels {labels:?}",
                page.title
            );
            let ids = dups(page.items.iter().map(|i| i.id));
            assert!(ids.is_empty(), "{}: duplicate row ids {ids:?}", page.title);
        }
    }

    /// v0.5.1: the spawn tabs (Vehicles with its class headers, Motorbikes, Boats, Aircraft) list every catalog model
    /// exactly once, each under the header of its game class, and no label twice on a tab.
    #[test]
    fn every_vehicle_is_listed_once_under_its_class() {
        use crate::classes::{Group, group_of};
        let p = pages();
        let spawn = [VEHICLES_PAGE, MOTORBIKES_PAGE, BOATS_PAGE, AIRCRAFT_PAGE];
        let mut all = Vec::new();
        for &page in &spawn {
            let mut header: Option<&str> = None;
            let mut labels = Vec::new();
            for i in &p[page].items {
                if i.header {
                    header = Some(i.id);
                    continue;
                }
                let Some(model) = i.id.strip_prefix(MODEL_PREFIX) else {
                    continue;
                };
                all.push(model);
                labels.push(i.label.to_ascii_lowercase());
                match group_of(model) {
                    Some(g) => {
                        assert_eq!(header, Some(g.id()), "{model} under the wrong header");
                        assert_eq!(
                            page == MOTORBIKES_PAGE,
                            g.motorbike(),
                            "{model} on the wrong tab"
                        );
                    }
                    None => assert!(
                        page == BOATS_PAGE || page == AIRCRAFT_PAGE,
                        "{model} has no class"
                    ),
                }
            }
            assert_eq!(
                dups(labels.into_iter()),
                Vec::<String>::new(),
                "{}: duplicate labels",
                p[page].title
            );
        }
        assert_eq!(
            dups(all.iter().copied()),
            Vec::<&str>::new(),
            "a model on two tabs or twice"
        );
        assert_eq!(all.len(), VEHICLES.len());
        for (_, m) in VEHICLES {
            assert!(all.contains(&m), "{m} missing");
        }
        // Each header once, and only with rows under it.
        for &page in &spawn {
            let headers: Vec<&str> = p[page]
                .items
                .iter()
                .filter(|i| i.header)
                .map(|i| i.id)
                .collect();
            assert_eq!(dups(headers.iter().copied()), Vec::<&str>::new());
        }
        let count = |g: Group| {
            VEHICLES
                .iter()
                .filter(|(_, m)| group_of(m) == Some(g))
                .count()
        };
        assert_eq!(count(Group::Motorcycles) + count(Group::Bicycles), 27);
        assert_eq!(
            p[MOTORBIKES_PAGE]
                .items
                .iter()
                .filter(|i| !i.header)
                .count(),
            27
        );
        assert_eq!(count(Group::Exotic), 7);
        assert_eq!(count(Group::Regular), 52);
    }

    #[test]
    fn a_listed_model_the_catalog_lacks_goes_under_your_list() {
        let split = by_class(vehicle_items(["mycar", "sanchez"].into_iter()));
        assert_eq!(split.vehicles[0].id, "hdr.cars.yours");
        assert_eq!(split.vehicles[1].id, "model.mycar");
        assert!(split.vehicles.iter().all(|i| i.id != "model.sanchez"));
        assert!(split.motorbikes.iter().any(|i| i.id == "model.sanchez"));
    }

    #[test]
    fn the_money_page_is_the_eight_presets_and_the_status() {
        let p = pages();
        let money = p.iter().find(|p| p.title == "Money").unwrap();
        let labels: Vec<&str> = money.items.iter().map(|i| i.label).collect();
        assert_eq!(
            labels,
            [
                "+$10,000",
                "+$20,000",
                "+$30,000",
                "+$40,000",
                "+$100,000",
                "+$200,000",
                "+$500,000",
                "+$1,000,000",
                "Wallet & bank status",
                "BuckMe bank",
                "+$10,000 to BuckMe",
                "+$100,000 to BuckMe",
                "+$1,000,000 to BuckMe",
                "+$10,000,000 to BuckMe"
            ]
        );
    }

    #[test]
    fn the_v0_5_4_rows_are_there_once_orange_and_name_no_hotkey() {
        use crate::model::Badge;
        let p = pages();
        let all: Vec<&Item> = p.iter().flat_map(|p| p.items.iter()).collect();
        let find = |id: &str| -> &Item {
            let hits: Vec<_> = all.iter().filter(|i| i.id == id).collect();
            assert_eq!(hits.len(), 1, "{id}");
            hits[0]
        };
        let orange = [
            "bank.add.10000",
            "bank.add.100000",
            "bank.add.1000000",
            "bank.add.10000000",
            "custom.max_all",
            "custom.engine",
            "custom.transmission",
            "custom.brakes",
            "custom.suspension",
            "custom.primary",
            "custom.secondary",
            "custom.paint3",
            "custom.tint",
            "custom.neon_colour",
            "custom.wheels",
            "go.rims",
            "custom.random",
            "unlock.all",
            "unlock.keep",
            "garage.list",
            "garage.spawn_all",
            "garage.clear",
            "fuel.refuel",
            "fuel.infinite",
            "vehicle.speedo",
            "player.regen",
            "teleport.undo",
            "world.waypoint",
        ];
        for id in orange {
            let item = find(id);
            assert!(item.badge.has(Badge::TEST), "{id} is not orange");
            for key in ["(F", "Shift+", "Ctrl+", "Hotkey"] {
                assert!(
                    !item.label.contains(key) && !item.help.contains(key),
                    "{id} names a hotkey"
                );
            }
        }
        for id in [
            "custom.stock",
            "custom.livery",
            "custom.body",
            "custom.plates",
            "custom.horn",
            "custom.siren",
            "custom.tires",
            "custom.spoiler",
            "custom.bumpers",
            "custom.hood",
            "custom.skirts",
            "custom.exhaust",
            "custom.roof",
            "custom.interior",
            "custom.seats",
            "custom.tail_tint",
            "custom.pearlescent",
        ] {
            let item = find(id);
            assert!(
                item.badge.has(Badge::TEST) && !item.badge.has(Badge::PENDING),
                "{id} is enabled with an orange star"
            );
            assert!(
                item.help.contains("may not work"),
                "{id} says it may not work"
            );
        }
        assert!(
            find("bank.add.10000")
                .help
                .starts_with("务必先备份存档")
        );
        assert!(find("unlock.all").help.contains("务必先备份存档"));
        let rims: Vec<_> = p[RIMS_PAGE].items.iter().collect();
        assert_eq!(rims.len(), crate::parts_data::RIMS.len());
        assert!(
            rims.iter()
                .all(|i| crate::kit::rim_part(i.id).is_some() && i.badge.has(Badge::TEST))
        );
        assert!(p[RIMS_PAGE].searchable);
    }

    #[test]
    fn no_two_rows_share_an_id_and_only_the_known_labels_repeat() {
        let pages = pages();
        let rows: Vec<&Item> = pages.iter().flat_map(|p| p.items.iter()).collect();
        let mut ids: Vec<&str> = rows.iter().map(|i| i.id).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len(), "two rows share an id");
        // The labels that repeat on purpose (a different thing each time, or the same switch kept in two places):
        // Wanted level (set / read-out), Engine (on-off / part), Weather (page / choice), Allow mission script
        // patches (World and Settings: one switch), and the attribute names of Lucia and Jason (+ Health read-out).
        let known = [
            "Wanted level",
            "Engine",
            "Weather",
            "Allow mission script patches",
            "Health",
            "Stamina",
            "Melee",
            "Focus",
        ];
        let mut seen = std::collections::HashMap::<&str, usize>::new();
        for r in rows.iter().filter(|r| !r.header) {
            *seen.entry(r.label).or_default() += 1;
        }
        let repeated: Vec<&&str> = seen
            .iter()
            .filter(|(l, n)| **n > 1 && !known.contains(l))
            .map(|(l, _)| l)
            .collect();
        assert!(
            repeated.is_empty(),
            "a label repeats that is not on the list: {repeated:?}"
        );
    }
    #[test]
    fn the_most_used_rows_are_at_the_top_of_their_pages_and_the_rest_keep_their_order() {
        use crate::model::Badge;
        let p = pages();
        let labels = |i: usize| p[i].items.iter().map(|i| i.label).collect::<Vec<_>>();
        let ids = |i: usize| p[i].items.iter().map(|i| i.id).collect::<Vec<_>>();
        // Player: his eight first, then the others in their old order, without the two moved weapon rows.
        assert_eq!(
            labels(PLAYER)[..8],
            [
                "无敌模式",
                "永不通缉",
                "清除通缉与热度",
                "回血",
                "无限弹药",
                "金钱（在线/风险）",
                "无限体力",
                "快速奔跑"
            ]
        );
        assert_eq!(
            ids(PLAYER)[8..],
            [
                "player.proof_bullet",
                "player.proof_fire",
                "player.proof_explosion",
                "player.proof_fall",
                "player.no_ragdoll",
                "go.character",
                "player.relationship",
                "player.criminal",
                "player.wanted",
                "hdr.player.more",
                "more.invisible",
                "more.police_ignore",
                "more.everyone_ignore",
                "more.super_jump",
                "more.noclip",
                "more.freeze",
                "more.breath",
                "more.armour",
                "player.regen",
                "go.attributes"
            ]
        );
        // Weapons: the two moved rows first, same ids, orange star, then the old rows.
        assert_eq!(
            labels(WEAPONS_PAGE)[..5],
            [
                "Explosive bullets",
                "One-shot kills",
                "Fully mod my gun",
                "Give to",
                "Give loadout"
            ]
        );
        assert_eq!(ids(WEAPONS_PAGE)[..2], ["more.explosive", "more.one_shot"]);
        for item in &p[WEAPONS_PAGE].items[..2] {
            assert!(
                item.badge.has(Badge::TEST),
                "{} has the orange star",
                item.label
            );
            assert!(item.pinned, "{} stays while a filter is typed", item.label);
        }
        assert!(
            !ids(PLAYER).contains(&"more.explosive") && !ids(PLAYER).contains(&"more.one_shot")
        );
        // Each moved row is there once in the whole menu.
        let all: Vec<&str> = p
            .iter()
            .flat_map(|p| p.items.iter().map(|i| i.id))
            .collect();
        assert_eq!(all.iter().filter(|id| **id == "more.explosive").count(), 1);
        assert_eq!(all.iter().filter(|id| **id == "more.one_shot").count(), 1);
        // Teleport: Teleport to waypoint first (it already was).
        assert_eq!(labels(TELEPORT)[0], "传送到导航点");
        // World: Clear area first.
        assert_eq!(labels(WORLD)[0], "清理区域");
    }
}
