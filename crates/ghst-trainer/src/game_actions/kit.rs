//! v0.5.4's rows, the game side: BuckMe deposits (bank), full car customization through the game's add native,
//! unlocks, my cars around me (garage), fuel, health regen, the speedometer's reading and undo teleport. Each row
//! is asked for on the menu's thread ([ask]) and done on the title's ([Game::kit], [Game::keep_kit]).

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use leonida_menu::kit::{self as rows, PART_CHOICES};
use leonida_menu::knobs;
use leonida_menu::model::Value;
#[cfg(windows)]
use leonida_menu::parts_data::NEON_KITS;
use leonida_menu::parts_data::{MAX_PERFORMANCE, PAINT_1, PAINT_2, RIMS, TINTS, WHEELS};
use leonida_menu::speedo;

use super::custom;
use super::more::M;
use super::nat::{N, f, out_f};
use super::{Game, Request, viper};
use crate::log::line as log;

mod bank;
pub(super) mod garage;
mod unlocks;

/// A v0.5.4 row, as the menu has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Bank(i64),
    /// A Customize choice row (its id names its part table).
    Choice(&'static str),
    Rim(u32),
    MaxAll,
    Stock,
    NeonZone,
    Step(custom::Cat),
    Random,
    UnlockAll,
    UnlockKeep,
    GarageList,
    GarageSpawn,
    GarageClear,
    Refuel,
    FuelInfinite,
    Regen,
    Speedo,
    Undo,
}

/// What the title's thread is asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Bank(i64),
    Part(u32),
    Step(custom::Cat),
    Stock,
    NeonZone(bool),
    NeonOff,
    MaxAll,
    Random,
    Unlock,
    GarageList,
    GarageSpawn,
    GarageClear,
    Refuel,
    FuelOff,
    Undo,
}

pub fn feat(id: &str) -> Option<Row> {
    if let Some(amount) = rows::buckme_amount(id) {
        return Some(Row::Bank(amount));
    }
    if let Some(part) = rows::rim_part(id) {
        return Some(Row::Rim(part));
    }
    if let Some((row, _)) = PART_CHOICES.iter().find(|(row, _)| *row == id) {
        return Some(Row::Choice(row));
    }
    Some(match id {
        "custom.max_all" => Row::MaxAll,
        "custom.random" => Row::Random,
        "custom.stock" => Row::Stock,
        "custom.neon_front" | "custom.neon_sides" | "custom.neon_rear" => Row::NeonZone,
        id if custom::cat_of(id).is_some() => {
            Row::Step(custom::cat_of(id).unwrap_or(custom::Cat::Livery))
        }
        "unlock.all" => Row::UnlockAll,
        "unlock.keep" => Row::UnlockKeep,
        "garage.list" => Row::GarageList,
        "garage.spawn_all" => Row::GarageSpawn,
        "garage.clear" => Row::GarageClear,
        "fuel.refuel" => Row::Refuel,
        "fuel.infinite" => Row::FuelInfinite,
        "player.regen" => Row::Regen,
        "vehicle.speedo" => Row::Speedo,
        "teleport.undo" => Row::Undo,
        _ => return None,
    })
}

static UNLOCK_KEEP: AtomicBool = AtomicBool::new(false);
static FUEL_ON: AtomicBool = AtomicBool::new(false);
static REGEN_ON: AtomicBool = AtomicBool::new(false);
/// The index each Customize choice row shows (the last one given).
static CHOSEN: Mutex<Option<HashMap<&'static str, usize>>> = Mutex::new(None);
/// The vehicle infinite fuel was last given to, so it burns fuel again once you leave it.
static FUEL_CAR: Mutex<Option<[u64; 2]>> = Mutex::new(None);
/// Where the last teleport started (or where Undo teleport left from).
static BACK: Mutex<Option<[f32; 3]>> = Mutex::new(None);
static REGEN_AT: AtomicU64 = AtomicU64::new(0);
static FUEL_AT: AtomicU64 = AtomicU64::new(0);
static SPEEDO_AT: AtomicU64 = AtomicU64::new(0);

/// Health regen: updates between two gifts, and the share of the most health each gives (1/20 = 5%).
const REGEN_EVERY: u64 = 30;
const REGEN_SHARE: i32 = 20;
const FUEL_EVERY: u64 = 30;
const SPEEDO_EVERY: u64 = 6;
const MPH_PER_MS: f32 = 2.236_936;

fn chosen() -> std::sync::MutexGuard<'static, Option<HashMap<&'static str, usize>>> {
    CHOSEN.lock().unwrap_or_else(|e| e.into_inner())
}

fn back() -> std::sync::MutexGuard<'static, Option<[f32; 3]>> {
    BACK.lock().unwrap_or_else(|e| e.into_inner())
}

/// The natives a row calls.
fn natives(row: Row) -> &'static [N] {
    match row {
        Row::Stock => &[
            N::PLAYER_PED_ID,
            N::GET_VEHICLE_PED_IS_USING,
            N::VEHICLE_PART_REMOVE,
        ],
        Row::NeonZone | Row::Step(_) | Row::Choice(_) | Row::Rim(_) | Row::MaxAll | Row::Random => {
            &[
                N::PLAYER_PED_ID,
                N::GET_VEHICLE_PED_IS_USING,
                N::VEHICLE_PART_ADD,
            ]
        }
        Row::Refuel | Row::FuelInfinite => &[
            N::PLAYER_PED_ID,
            N::GET_VEHICLE_PED_IS_USING,
            N::SET_PETROL_LEVEL_FRACTION,
            N::SET_MIN_PETROL_LEVEL_FRACTION,
            N::DOES_ENTITY_EXIST,
        ],
        Row::Regen => &[
            N::PLAYER_PED_ID,
            N::GET_ENTITY_HEALTH,
            N::GET_ENTITY_MAX_HEALTH,
            N::SET_ENTITY_HEALTH,
        ],
        Row::Speedo => &[
            N::PLAYER_PED_ID,
            N::GET_VEHICLE_PED_IS_USING,
            N::GET_ENTITY_SPEED,
        ],
        Row::Undo => &[
            N::PLAYER_PED_ID,
            N::GET_VEHICLE_PED_IS_USING,
            N::GET_ENTITY_COORDS,
            N::SET_ENTITY_COORDS,
        ],
        Row::GarageSpawn => &[
            N::PLAYER_PED_ID,
            N::REQUEST_MODEL,
            N::ACTIVATE_PHYSICS,
            N::VEHICLE_LINK_RECORD,
            N::VEHICLE_APPLY_RECORD,
        ],
        Row::Bank(_) | Row::UnlockAll | Row::UnlockKeep | Row::GarageList | Row::GarageClear => &[],
    }
}

/// Why a row is dimmed now, if it is.
pub fn missing(game: &Game, row: Row) -> Result<(), String> {
    if let Some(why) = super::more::missing_of(game, natives(row)) {
        return Err(why);
    }
    match row {
        Row::Bank(_) => bank::gate(game),
        Row::UnlockAll | Row::UnlockKeep => unlocks::gate(game),
        Row::GarageList => garage::list_gate(game),
        Row::GarageSpawn => garage::spawn_gate(game),
        Row::GarageClear => garage::clear_gate(game),
        _ => Ok(()),
    }
}

pub fn value(row: Row) -> Value {
    match row {
        Row::Choice(id) => Value::Index(
            chosen()
                .as_ref()
                .and_then(|m| m.get(id).copied())
                .unwrap_or(0),
        ),
        Row::UnlockKeep => Value::Bool(UNLOCK_KEEP.load(Ordering::Relaxed)),
        Row::FuelInfinite => Value::Bool(FUEL_ON.load(Ordering::Relaxed)),
        Row::Regen => Value::Bool(REGEN_ON.load(Ordering::Relaxed)),
        Row::Speedo => Value::Bool(speedo::on()),
        _ => Value::None,
    }
}

fn on_off(on: bool) -> &'static str {
    if on { "开" } else { "关" }
}

/// On the menu's thread: what to ask the title for, and the line the footer shows.
pub fn ask(row: Row, value: Value) -> Result<(Option<K>, String), String> {
    Ok(match (row, value) {
        (Row::Bank(amount), _) => {
            if bank::busy() {
                return Err(
                    "BuckMe：上一笔存款仍在核验，请稍候。".into(),
                );
            }
            (
                Some(K::Bank(amount)),
                format!(
                    "BuckMe：已请求 {}（bank: 见 ghst-trainer.log）。",
                    dollars(amount)
                ),
            )
        }
        (Row::Choice(id), Value::Index(i)) => {
            let part = rows::part_of_choice(id, i).ok_or("没有这个部件")?;
            chosen().get_or_insert_with(HashMap::new).insert(id, i);
            (
                Some(K::Part(part)),
                format!("已请求部件 {part:#010x}。"),
            )
        }
        (Row::Choice(_), _) => return Err("用左右方向键选择部件".into()),
        (Row::Rim(part), _) => (
            Some(K::Part(part)),
            format!("已请求轮毂 {part:#010x}。"),
        ),
        (Row::MaxAll, _) => (
            Some(K::MaxAll),
            "已请求最佳引擎与变速箱部件。".into(),
        ),
        (Row::Random, _) => (Some(K::Random), "已请求随机改装外观。".into()),
        (Row::Stock, _) => (
            Some(K::Stock),
            "已请求移除 GHST 加装到这辆车上的部件。".into(),
        ),
        (Row::NeonZone, Value::Bool(on)) => (
            Some(if on { K::NeonZone(true) } else { K::NeonOff }),
            format!("霓虹 {}。", if on { "开" } else { "关" }),
        ),
        (Row::NeonZone, _) => return Err("这一项只接受开或关".into()),
        (Row::Step(cat), _) => (
            Some(K::Step(cat)),
            format!(
                "{}：已请求这辆车的下一个部件。",
                custom::label(cat)
            ),
        ),
        (Row::UnlockAll, _) => {
            unlocks::want_once();
            (
                Some(K::Unlock),
                "解锁：正在查找被锁定的内容（unlock: 见日志）。".into(),
            )
        }
        (Row::UnlockKeep, Value::Bool(on)) => {
            UNLOCK_KEEP.store(on, Ordering::Relaxed);
            if on {
                unlocks::want_once();
            }
            (
                on.then_some(K::Unlock),
                format!("保持已解锁 {}。", on_off(on)),
            )
        }
        (Row::GarageList, _) => (
            Some(K::GarageList),
            "正在读取你的车库（garage: 见日志）。".into(),
        ),
        (Row::GarageSpawn, _) => {
            if garage::busy() {
                return Err("你的车辆仍在召唤中，请等待完成。".into());
            }
            (
                Some(K::GarageSpawn),
                "正在把你的车辆分批带到你身边。".into(),
            )
        }
        (Row::GarageClear, _) => (
            Some(K::GarageClear),
            "正在移除“生成我的全部车辆”带出的车。".into(),
        ),
        (Row::Refuel, _) => (Some(K::Refuel), "已请求加满油箱。".into()),
        (Row::FuelInfinite, Value::Bool(on)) => {
            FUEL_ON.store(on, Ordering::Relaxed);
            FUEL_AT.store(0, Ordering::Relaxed);
            (
                (!on).then_some(K::FuelOff),
                format!("无限燃料 {}。", on_off(on)),
            )
        }
        (Row::Regen, Value::Bool(on)) => {
            REGEN_ON.store(on, Ordering::Relaxed);
            (None, format!("生命回复 {}。", on_off(on)))
        }
        (Row::Speedo, Value::Bool(on)) => {
            speedo::set_on(on);
            (None, format!("车速表 {}。", on_off(on)))
        }
        (Row::Undo, _) => {
            if back().is_none() {
                return Err("还没有可撤销的传送。".into());
            }
            (
                Some(K::Undo),
                "已请求回到上一次传送的起点。".into(),
            )
        }
        (_, _) => return Err("这一项只接受开或关".into()),
    })
}

/// Whether a request moves the player somewhere else: where they stood is noted first, for Undo teleport.
pub fn is_teleport(request: &Request) -> bool {
    matches!(
        request,
        Request::Teleport { .. }
            | Request::TeleportVehicle
            | Request::More(
                M::Forward50 | M::Up10 | M::Down10 | M::EnterNearest | M::GoOther | M::Load(_),
                _
            )
    ) || viper::is_waypoint(request)
}

fn due(at: &AtomicU64, every: u64, frame: u64) -> bool {
    let last = at.load(Ordering::Relaxed);
    frame >= last + every || frame < last
}

/// Whether the title's thread has v0.5.4 work this update.
pub fn busy(frame: u64) -> bool {
    bank::busy()
        || garage::busy()
        || unlocks::busy(UNLOCK_KEEP.load(Ordering::Relaxed))
        || (REGEN_ON.load(Ordering::Relaxed) && due(&REGEN_AT, REGEN_EVERY, frame))
        || (FUEL_ON.load(Ordering::Relaxed) && due(&FUEL_AT, FUEL_EVERY, frame))
        || (speedo::on() && due(&SPEEDO_AT, SPEEDO_EVERY, frame))
}

/// A cheap random number (the clock's nanoseconds, mixed), for Random custom.
fn random(salt: u64) -> u64 {
    let mut x = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64)
        ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 33;
    x = x.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    x ^ (x >> 33)
}

fn pick(table: &[(&str, u32)], salt: u64) -> u32 {
    table[(random(salt) % table.len() as u64) as usize].1
}

impl Game {
    /// Notes where the player (or the vehicle they're in) is, before a teleport.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn note_back(&self) {
        // SAFETY: forwarded.
        let here = unsafe { self.mover_h().and_then(|m| self.coords_of(m)) };
        if let Ok(here) = here {
            *back() = Some(here);
        }
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn add_parts(&self, parts: &[u32]) -> Result<(), String> {
        // SAFETY: forwarded; VEHICLE_PART_ADD (vehicle, part), as ViceHook's Looks page and gta6master call it.
        unsafe {
            let (_, v) = self.need_vehicle()?;
            for &part in parts {
                self.call(N::VEHICLE_PART_ADD, &[v[0], v[1], u64::from(part)])?;
                custom::note_added(v, part);
            }
        }
        Ok(())
    }

    /// A v0.5.4 row's work, once.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn kit(&self, k: K, frame: u64) -> Result<String, String> {
        // SAFETY: forwarded; every native is called with its NativeDB slots.
        unsafe {
            match k {
                K::Bank(amount) => self.bank_deposit(amount, frame),
                K::Part(part) => {
                    self.add_parts(&[part])?;
                    Ok(format!(
                        "已在你的载具上请求部件 {part:#010x}（游戏会拒绝非本车套件的部件）"
                    ))
                }
                K::MaxAll => {
                    self.add_parts(&MAX_PERFORMANCE)?;
                    knobs::notify(
                        "已请求最佳引擎与变速箱：游戏保留为本车原配的部件。",
                        false,
                    );
                    Ok(format!(
                        "最佳性能：已请求 {} 个部件",
                        MAX_PERFORMANCE.len()
                    ))
                }
                K::Random => {
                    let parts = [
                        pick(&PAINT_1, 1),
                        pick(&PAINT_2, 2),
                        pick(&TINTS, 3),
                        pick(&WHEELS, 4),
                        pick(&RIMS, 5),
                    ];
                    self.add_parts(&parts)?;
                    Ok(format!("随机改装：已请求部件 {parts:08x?}"))
                }
                K::Step(cat) => self.custom_step(cat),
                K::Stock => self.custom_stock(),
                K::NeonZone(_) => self.custom_neon(true),
                K::NeonOff => self.custom_neon(false),
                K::Unlock => Ok("解锁：已请求，将在后续更新中执行".into()),
                K::GarageList => self.garage_list(),
                K::GarageSpawn => self.garage_spawn(frame),
                K::GarageClear => self.garage_clear(),
                K::Refuel => {
                    let (_, v) = self.need_vehicle()?;
                    self.call(N::SET_PETROL_LEVEL_FRACTION, &[v[0], v[1], f(1.0)])?;
                    knobs::notify("油箱已加满。", false);
                    Ok("燃料：车辆油箱已加满".into())
                }
                K::FuelOff => {
                    let had = FUEL_CAR.lock().unwrap_or_else(|e| e.into_inner()).take();
                    if let Some(v) = had {
                        self.fuel_floor(v, 0.0);
                    }
                    Ok("燃料：无限燃料已关闭；车辆重新消耗燃料".into())
                }
                K::Undo => {
                    let to = (*back()).ok_or("还没有可撤销的传送")?;
                    let mover = self.mover_h()?;
                    let here = self.coords_of(mover)?;
                    self.put(mover, to)?;
                    *back() = Some(here);
                    Ok(format!(
                        "撤销传送：已回到（{:.1}, {:.1}, {:.1}）；再次按将回到（{:.1}, {:.1}, {:.1}）",
                        to[0], to[1], to[2], here[0], here[1], here[2]
                    ))
                }
            }
        }
    }

    /// Sets the fuel floor of a vehicle that still exists.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn fuel_floor(&self, v: [u64; 2], floor: f32) {
        // SAFETY: forwarded; DOES_ENTITY_EXIST (entity), then (vehicle, fraction).
        unsafe {
            let there = self
                .call(N::DOES_ENTITY_EXIST, &[v[0], v[1]])
                .is_ok_and(|r| r[0] & 0xFF != 0);
            if there {
                let _ = self.call(N::SET_MIN_PETROL_LEVEL_FRACTION, &[v[0], v[1], f(floor)]);
            }
        }
    }

    /// What v0.5.4 keeps up each update it is due.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_kit(&self, frame: u64) {
        let go = |at: &AtomicU64, every: u64| {
            let yes = due(at, every, frame);
            if yes {
                at.store(frame, Ordering::Relaxed);
            }
            yes
        };
        // SAFETY: forwarded; every native is called with its NativeDB slots.
        unsafe {
            if bank::busy() {
                self.keep_bank(frame);
            }
            if garage::busy() {
                self.keep_garage(frame);
            }
            let keep = UNLOCK_KEEP.load(Ordering::Relaxed);
            if unlocks::busy(keep) {
                self.keep_unlocks(frame, keep);
            }
            if REGEN_ON.load(Ordering::Relaxed) && go(&REGEN_AT, REGEN_EVERY) {
                self.regen();
            }
            if FUEL_ON.load(Ordering::Relaxed) && go(&FUEL_AT, FUEL_EVERY) {
                self.keep_fuel(frame);
            }
            if speedo::on() && go(&SPEEDO_AT, SPEEDO_EVERY) {
                let speed = self
                    .ped_h()
                    .ok()
                    .and_then(|me| self.vehicle_h(me))
                    .and_then(|v| self.call(N::GET_ENTITY_SPEED, &[v[0], v[1]]).ok())
                    .map(|r| out_f(&r) * MPH_PER_MS)
                    .filter(|s| s.is_finite() && *s >= 0.0);
                speedo::set_speed(speed);
            }
        }
    }

    /// Health regen: a share of the most health back, while alive and short of it.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn regen(&self) {
        // SAFETY: forwarded; SET_ENTITY_HEALTH (ped, health, no culprit (two slots), false, false), as Heal does.
        unsafe {
            let Ok(me) = self.ped_h() else { return };
            let Some((hp, max)) = self.health(me) else {
                return;
            };
            if let Some(to) = regen_to(hp, max) {
                let _ = self.call(N::SET_ENTITY_HEALTH, &[me[0], me[1], to as u64, 0, 0, 0, 0]);
            }
        }
    }

    /// Infinite fuel: the floor at a full tank on the vehicle you're in, and off on the one you left.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn keep_fuel(&self, frame: u64) {
        // SAFETY: forwarded.
        unsafe {
            let now = self.ped_h().ok().and_then(|me| self.vehicle_h(me));
            let mut car = FUEL_CAR.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(old) = *car
                && Some(old) != now
            {
                self.fuel_floor(old, 0.0);
                log(&format!(
                    "update {frame}: fuel: the vehicle you left burns fuel again"
                ));
            }
            if let Some(v) = now {
                let _ = self.call(N::SET_MIN_PETROL_LEVEL_FRACTION, &[v[0], v[1], f(1.0)]);
            }
            *car = now;
        }
    }
}

/// The health regen gives next: a twentieth of the most more, never past it; nothing when dead or full.
pub fn regen_to(hp: i32, max: i32) -> Option<i32> {
    (hp > 0 && max > 0 && hp < max).then(|| (hp + (max / REGEN_SHARE).max(1)).min(max))
}

/// An amount as the game shows money: a dollar sign and thousands commas.
pub fn dollars(amount: i64) -> String {
    let digits = amount.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    format!("{}${out}", if amount < 0 { "-" } else { "" })
}

impl Game {
    /// The parts of cat's slots that the model key has, by asking the game for each part's slot.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn custom_candidates(&self, key: u64, cat: custom::Cat) -> Vec<(u32, &'static str)> {
        let Some(parts) = custom::parts_of_model(key) else {
            return Vec::new();
        };
        if cat == custom::Cat::Horn {
            return custom::horn_parts(parts)
                .into_iter()
                .map(|p| (p, "Horn"))
                .collect();
        }
        let mut out = Vec::new();
        // SAFETY: forwarded; VEHICLE_ITEM_SLOT (item).
        unsafe {
            for &part in parts {
                let Ok(r) = self.call(N::VEHICLE_ITEM_SLOT, &[u64::from(part)]) else {
                    break;
                };
                let slot = r[0] as u32;
                if slot == 0 || slot == part {
                    continue;
                }
                if let Some(&(_, name)) = custom::slots(cat).iter().find(|s| s.0 == slot) {
                    out.push((part, name));
                }
            }
        }
        out
    }

    /// One press of a category row: the next part of that category for this vehicle.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn custom_step(&self, cat: custom::Cat) -> Result<String, String> {
        let label = custom::label(cat);
        // SAFETY: forwarded; every native is called with its NativeDB slots.
        unsafe {
            let (_, v) = self.need_vehicle()?;
            let key = self
                .call(N::GET_ENTITY_MODEL, &[v[0], v[1]])
                .map(|r| r[0])
                .unwrap_or(0);
            let mut list = self.custom_candidates(key, cat);
            if list.is_empty() && cat == custom::Cat::Siren {
                list = custom::SIREN_PARTS
                    .iter()
                    .map(|&p| (p, "警笛"))
                    .collect();
                log(&format!(
                    "custom: siren: {} has no siren part in its kits; trying Kerosene's four police siren parts",
                    custom::model_name(key)
                ));
            }
            log(&format!(
                "custom: {label}: vehicle {:#x}, model {} ({key:#x}), {} candidate parts",
                v[0],
                custom::model_name(key),
                list.len()
            ));
            if list.is_empty() {
                let why = if cat == custom::Cat::Horn {
                    "该型号没有列出喇叭部件（游戏文件未命名喇叭槽位）"
                } else {
                    "该型号套件中没有此分类的部件"
                };
                knobs::notify(format!("{label}: {why}."), true);
                return Err(format!("custom: {label}: {why}"));
            }
            let (at, previous) = custom::step(v, cat);
            if let Some(prev) = previous {
                let _ = self.call(N::VEHICLE_PART_REMOVE, &[v[0], v[1], u64::from(prev)]);
                log(&format!(
                    "custom: {label}: asked to take off the previous part {prev:#010x}"
                ));
            }
            let (part, slot) = list[at % list.len()];
            let asked = self.call(N::VEHICLE_PART_ADD, &[v[0], v[1], u64::from(part)]);
            custom::note_added(v, part);
            custom::put_on(v, cat, Some(part));
            log(&format!(
                "custom: {label}: {} of {}: {slot} {part:#010x} ({}) asked for: {}",
                at % list.len() + 1,
                list.len(),
                custom::part_name(part),
                asked.as_ref().map_or_else(
                    |e| format!("refused by the call: {e}"),
                    |_| "sent (the game may still refuse a part outside its reach)".to_owned()
                )
            ));
            asked?;
            knobs::notify(
                format!(
                    "{label}: {}（{}/{}）；未经测试，可能无效。",
                    custom::part_name(part),
                    at % list.len() + 1,
                    list.len()
                ),
                false,
            );
            Ok(format!("改装：{label}: 已请求部件 {part:#010x}"))
        }
    }

    /// Stock: takes off the parts GHST put on this vehicle since the game started.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn custom_stock(&self) -> Result<String, String> {
        // SAFETY: forwarded.
        unsafe {
            let (_, v) = self.need_vehicle()?;
            let parts = custom::take_added(v);
            if parts.is_empty() {
                knobs::notify(
                    "原厂：GHST 未改动这辆车，没有可移除的部件。",
                    false,
                );
                return Ok("改装：原厂：GHST 未给这辆车加装部件".into());
            }
            let mut sent = 0;
            for &part in &parts {
                match self.call(N::VEHICLE_PART_REMOVE, &[v[0], v[1], u64::from(part)]) {
                    Ok(_) => {
                        sent += 1;
                        log(&format!(
                            "custom: stock: asked to take off {part:#010x} ({})",
                            custom::part_name(part)
                        ));
                    }
                    Err(e) => log(&format!(
                        "custom: stock: taking off {part:#010x} failed: {e}"
                    )),
                }
            }
            knobs::notify(
                format!(
                    "原厂：已请求移除 GHST 加装的 {sent} 个部件。游戏无法移除的部件会保留；未经测试。"
                ),
                false,
            );
            Ok(format!(
                "改装：原厂：{} 个部件，已发送 {sent} 次移除",
                parts.len()
            ))
        }
    }

    /// Neon front, sides or rear: the game's neon is one kit for every zone, so on puts the first neon kit on and off
    /// hides the neon with SUPPRESS_NEONS_ON_VEHICLE.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn custom_neon(&self, on: bool) -> Result<String, String> {
        // SAFETY: forwarded.
        unsafe {
            let (_, v) = self.need_vehicle()?;
            if on {
                self.add_parts(&[NEON_KITS[0].1])?;
            }
            let r = self.call(N::SUPPRESS_NEONS_ON_VEHICLE, &[v[0], v[1], u64::from(!on)]);
            log(&format!(
                "custom: neon {}: suppress call {}",
                if on { "开" } else { "关" },
                r.as_ref()
                    .map_or_else(|e| format!("failed: {e}"), |_| "sent".to_owned())
            ));
            if on {
                knobs::notify(
                    "霓虹已开启（所有区域同时；未经测试，可能无效）。",
                    false,
                );
            } else {
                r.map_err(|e| format!("关闭霓虹失败：{e}"))?;
                knobs::notify(
                    "已请求关闭霓虹（所有区域同时；未经测试，可能无效）。",
                    false,
                );
            }
            Ok(format!("改装：霓虹 {}", if on { "开" } else { "关" }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dollars_read_as_the_game_shows_them() {
        assert_eq!(dollars(10_000_000), "$10,000,000");
        assert_eq!(dollars(100), "$100");
        assert_eq!(dollars(-1_000), "-$1,000");
    }

    #[test]
    fn regen_gives_a_twentieth_up_to_the_most_and_nothing_when_dead() {
        assert_eq!(regen_to(100, 200), Some(110));
        assert_eq!(regen_to(195, 200), Some(200));
        assert_eq!(regen_to(200, 200), None);
        assert_eq!(regen_to(0, 200), None);
    }

    #[test]
    fn every_v0_5_4_row_is_routed_and_the_formerly_dimmed_ones_are_too() {
        for p in leonida_menu::tree::pages() {
            for item in &p.items {
                let new = item.id.starts_with("bank.")
                    || item.id.starts_with("rim.")
                    || item.id.starts_with("garage.")
                    || item.id.starts_with("fuel.")
                    || item.id.starts_with("unlock.")
                    || matches!(item.id, "player.regen" | "vehicle.speedo" | "teleport.undo");
                if new {
                    assert!(feat(item.id).is_some(), "{} has no route", item.id);
                }
            }
        }
        for id in [
            "custom.stock",
            "custom.livery",
            "custom.siren",
            "custom.neon_front",
            "custom.light_colour",
        ] {
            assert!(feat(id).is_some(), "{id} is enabled and routed");
        }
    }

    #[test]
    fn a_teleport_is_noted_before_and_nothing_else_is() {
        assert!(is_teleport(&Request::Teleport { to: [0.0; 3] }));
        assert!(is_teleport(&Request::TeleportVehicle));
        assert!(is_teleport(&Request::More(M::Load(0), Value::None)));
        assert!(!is_teleport(&Request::Heal));
        assert!(!is_teleport(&Request::Kit(K::Undo)));
    }

    #[test]
    fn a_choice_row_gives_the_part_of_its_table() {
        let (part, line) = match ask(Row::Choice("custom.tint"), Value::Index(1)) {
            Ok((Some(K::Part(p)), line)) => (p, line),
            other => panic!("{other:?}"),
        };
        assert_eq!(part, TINTS[1].1);
        assert!(line.contains("部件"));
        assert_eq!(value(Row::Choice("custom.tint")), Value::Index(1));
    }
}
