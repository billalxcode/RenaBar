use renabar_core::{AgendaItem, Appearance, BtDevice, DeviceSnapshot, Msg, SystemStats};
use std::process::Command;
use std::time::Duration;
use tao::event_loop::EventLoopProxy;

const TELEMETRY_INTERVAL: Duration = Duration::from_secs(10);

#[cfg(target_os = "macos")]
const AGENDA_JXA: &str = r#"
const app = Application("Calendar");
const now = new Date();
const end = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 23, 59, 59);
const out = [];
for (const cal of app.calendars()) {
  for (const ev of cal.events.whose({ _and: [{ startDate: { _greaterThan: now } }, { startDate: { _lessThan: end } }] })()) {
    const d = ev.startDate();
    const hm = String(d.getHours()).padStart(2, "0") + ":" + String(d.getMinutes()).padStart(2, "0");
    out.push(ev.summary() + "\t" + hm);
    if (out.length >= 3) break;
  }
  if (out.length >= 3) break;
}
out.join("\n");
"#;

pub fn spawn(proxy: EventLoopProxy<Msg>) {
    #[cfg(target_os = "macos")]
    std::thread::spawn(move || run_loop(proxy));
    #[cfg(not(target_os = "macos"))]
    let _ = proxy;
}

#[cfg(target_os = "macos")]
fn run_loop(proxy: EventLoopProxy<Msg>) {
    let mut last = DeviceSnapshot::default();
    let mut last_app = Appearance::Dark;
    loop {
        sync_appearance(&proxy, &mut last_app);
        let mut snap = collect_fast(last.agenda.clone());
        send_if_changed(&proxy, &mut last, &snap);
        let ag_raw = run_cmd("osascript", &["-l", "JavaScript", "-e", AGENDA_JXA]).unwrap_or_default();
        snap.agenda = parse_agenda(&ag_raw);
        send_if_changed(&proxy, &mut last, &snap);
        std::thread::sleep(TELEMETRY_INTERVAL);
    }
}

#[cfg(target_os = "macos")]
fn sync_appearance(proxy: &EventLoopProxy<Msg>, last_app: &mut Appearance) {
    let is_dark = run_cmd("defaults", &["read", "-g", "AppleInterfaceStyle"]).is_some_and(|s| s.trim() == "Dark");
    let next = if is_dark { Appearance::Dark } else { Appearance::Light };
    if next != *last_app {
        *last_app = next;
        let _ = proxy.send_event(Msg::AppearanceChanged(next));
    }
}

#[cfg(target_os = "macos")]
fn send_if_changed(proxy: &EventLoopProxy<Msg>, last: &mut DeviceSnapshot, snap: &DeviceSnapshot) {
    if snap != last {
        *last = snap.clone();
        let _ = proxy.send_event(Msg::TelemetryResult(snap.clone()));
    }
}

#[cfg(target_os = "macos")]
fn collect_fast(agenda: Vec<AgendaItem>) -> DeviceSnapshot {
    let stats = SystemStats {
        battery_pct: run_cmd("pmset", &["-g", "batt"]).as_deref().and_then(parse_battery),
        cpu_pct: read_cpu_pct(),
        mem_pct: read_mem_pct(),
        disk_pct: run_cmd("df", &["-k", "/"]).as_deref().and_then(parse_disk).unwrap_or(0),
    };
    DeviceSnapshot { stats, wifi: read_wifi(), bluetooth: read_bluetooth(), agenda }
}

#[cfg(target_os = "macos")]
fn read_wifi() -> Option<String> {
    if let Some(ssid) = run_cmd("networksetup", &["-getairportnetwork", "en0"]).as_deref().and_then(parse_wifi_ssid) {
        return Some(ssid);
    }
    if let Some(ip) = run_cmd("ipconfig", &["getifaddr", "en0"]).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    {
        return Some(ip);
    }
    run_cmd("ifconfig", &["en0"]).as_deref().and_then(parse_ifconfig_active)
}

#[cfg(target_os = "macos")]
fn read_bluetooth() -> Vec<BtDevice> {
    let sp = run_cmd("system_profiler", &["SPBluetoothDataType"]).unwrap_or_default();
    let mut devs = parse_bt_profiler(&sp);
    let ioreg = run_cmd("ioreg", &["-r", "-l", "-n", "AppleDeviceManagementHIDEventService"]).unwrap_or_default();
    for d in parse_bt_ioreg(&ioreg) {
        if !devs.iter().any(|x| x.name == d.name) {
            devs.push(d);
        }
    }
    devs.truncate(3);
    devs
}

fn run_cmd(prog: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(prog).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(target_os = "macos")]
fn read_cpu_pct() -> u8 {
    run_cmd("top", &["-l", "1", "-n", "0", "-s", "0"]).as_deref().and_then(parse_top_cpu).unwrap_or(0)
}

#[cfg(target_os = "macos")]
fn read_mem_pct() -> u8 {
    let total = run_cmd("sysctl", &["-n", "hw.memsize"]).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(1.0);
    let vm = run_cmd("vm_stat", &[]).unwrap_or_default();
    parse_vm_mem(&vm, total)
}

pub fn parse_top_cpu(raw: &str) -> Option<u8> {
    let line = raw.lines().find(|l| l.contains("CPU usage:"))?;
    let idle = line
        .split(',')
        .find(|part| part.contains("idle"))?
        .split_whitespace()
        .find_map(|tok| tok.strip_suffix('%'))?
        .parse::<f32>()
        .ok()?;
    Some((100.0 - idle).round().clamp(0.0, 100.0) as u8)
}

pub fn parse_vm_mem(vm: &str, total_bytes: f64) -> u8 {
    let page_bytes = vm_page_size(vm);
    let pages = vm_pages(vm, "Pages active:")
        + vm_pages(vm, "Pages wired down:")
        + vm_pages(vm, "Pages occupied by compressor:");
    ((pages * page_bytes / total_bytes.max(1.0)) * 100.0).round().clamp(0.0, 100.0) as u8
}

fn vm_page_size(vm: &str) -> f64 {
    let first = vm.lines().next().unwrap_or("");
    let pos = first.find("page size of ").map(|i| i + 13);
    pos.and_then(|i| first[i..].split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(16384.0)
}

fn vm_pages(vm: &str, label: &str) -> f64 {
    vm.lines()
        .find(|l| l.starts_with(label))
        .and_then(|l| l.split(':').nth(1))
        .and_then(|v| v.trim().trim_end_matches('.').parse::<f64>().ok())
        .unwrap_or(0.0)
}

pub fn parse_battery(raw: &str) -> Option<u8> {
    for token in raw.split_whitespace() {
        if let Some(num) = token.trim_end_matches(';').strip_suffix('%')
            && let Ok(pct) = num.parse::<u8>()
        {
            return Some(pct.min(100));
        }
    }
    None
}

pub fn parse_disk(raw: &str) -> Option<u8> {
    let line = raw.lines().nth(1)?;
    for token in line.split_whitespace() {
        if let Some(num) = token.strip_suffix('%')
            && let Ok(pct) = num.parse::<u8>()
        {
            return Some(pct.min(100));
        }
    }
    None
}

pub fn parse_wifi_ssid(raw: &str) -> Option<String> {
    let rest = raw.trim().strip_prefix("Current Wi-Fi Network:")?.trim();
    (!rest.is_empty()).then(|| rest.to_string())
}

pub fn parse_ifconfig_active(raw: &str) -> Option<String> {
    raw.lines().any(|l| l.trim() == "status: active").then(|| "Connected".into())
}

pub fn parse_bt_profiler(raw: &str) -> Vec<BtDevice> {
    let mut out = Vec::new();
    let lines = raw.lines().skip_while(|l| l.trim() != "Connected:").skip(1);
    for line in lines {
        let indent = line.len() - line.trim_start().len();
        let trimmed = line.trim();
        if indent <= 6 && trimmed.ends_with(':') {
            break;
        }
        step_bt_line(trimmed, indent, &mut out);
    }
    out.truncate(3);
    out
}

fn step_bt_line(trimmed: &str, indent: usize, out: &mut Vec<BtDevice>) {
    if indent == 10
        && let Some(name) = trimmed.strip_suffix(':')
    {
        out.push(BtDevice { name: name.into(), battery_pct: None });
    } else if let Some(last) = out.last_mut()
        && let Some(pct) = profiler_battery(trimmed)
    {
        last.battery_pct = Some(last.battery_pct.map_or(pct, |cur| cur.min(pct)));
    }
}

fn profiler_battery(trimmed: &str) -> Option<u8> {
    for key in ["Battery Level:", "Left Battery Level:", "Right Battery Level:"] {
        if let Some(rest) = trimmed.strip_prefix(key) {
            return rest.trim().strip_suffix('%')?.parse::<u8>().ok().map(|p| p.min(100));
        }
    }
    None
}

pub fn parse_bt_ioreg(raw: &str) -> Vec<BtDevice> {
    let mut devices = Vec::new();
    let mut name: Option<String> = None;
    for line in raw.lines() {
        if let Some(v) = quoted_value(line, "\"Product\" = \"") {
            name = Some(v);
        } else if let Some(pct) = int_value(line, "\"BatteryPercent\" = ")
            && let Some(n) = name.take()
        {
            devices.push(BtDevice { name: n, battery_pct: Some(pct.min(100)) });
        }
    }
    devices.truncate(3);
    devices
}

fn quoted_value(line: &str, prefix: &str) -> Option<String> {
    let start = line.find(prefix)? + prefix.len();
    let rest = &line[start..];
    Some(rest[..rest.find('"')?].trim().into())
}

fn int_value(line: &str, prefix: &str) -> Option<u8> {
    let start = line.find(prefix)? + prefix.len();
    line[start..].trim().parse::<u8>().ok()
}

pub fn parse_agenda(raw: &str) -> Vec<AgendaItem> {
    raw.lines()
        .filter_map(|l| {
            let (title, time) = l.split_once('\t')?;
            Some(AgendaItem { title: title.trim().into(), time: time.trim().into() })
        })
        .take(3)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_battery_and_disk() {
        assert_eq!(parse_battery(" -InternalBattery-0 (id=1)\t84%; discharging;"), Some(84));
        assert_eq!(parse_battery("Now drawing from 'AC Power'"), None);
        assert_eq!(parse_disk("Fs 1024 Used Avail Cap\n/dev/disk3 100 42 58 42% /"), Some(42));
        assert_eq!(parse_top_cpu("CPU usage: 12.5% user, 7.5% sys, 80.0% idle"), Some(20));
        let vm = "Mach Virtual Memory Statistics: (page size of 4096 bytes)\nPages active: 1000.\nPages wired down: 500.\nPages occupied by compressor: 500.\n";
        assert_eq!(parse_vm_mem(vm, 16_384_000.0), 50);
    }

    #[test]
    fn parses_bt_and_agenda() {
        let bt = "  \"Product\" = \"Magic Keyboard\"\n  \"BatteryPercent\" = 91\n";
        assert_eq!(parse_bt_ioreg(bt), vec![BtDevice { name: "Magic Keyboard".into(), battery_pct: Some(91) }]);
        let sp = "Bluetooth:\n      Connected:\n          AirPods Pro:\n              Left Battery Level: 85%\n              Right Battery Level: 90%\n          Sony WH:\n              Address: AA:BB\n      Not Connected:\n";
        let devs = parse_bt_profiler(sp);
        assert_eq!(devs[0], BtDevice { name: "AirPods Pro".into(), battery_pct: Some(85) });
        assert_eq!(devs[1], BtDevice { name: "Sony WH".into(), battery_pct: None });
        assert_eq!(parse_wifi_ssid("Current Wi-Fi Network: Office5G"), Some("Office5G".into()));
        assert_eq!(parse_agenda("Standup\t09:30\nReview\t14:00").len(), 2);
    }
}
