use renabar_core::{AgendaItem, BtDevice, DeviceSnapshot, Msg, SystemStats};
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
    loop {
        let mut snap = collect_fast();
        send_if_changed(&proxy, &mut last, &snap);
        let ag_raw = run_cmd("osascript", &["-l", "JavaScript", "-e", AGENDA_JXA]).unwrap_or_default();
        snap.agenda = parse_agenda(&ag_raw);
        send_if_changed(&proxy, &mut last, &snap);
        std::thread::sleep(TELEMETRY_INTERVAL);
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
fn collect_fast() -> DeviceSnapshot {
    let stats = SystemStats {
        battery_pct: run_cmd("pmset", &["-g", "batt"]).as_deref().and_then(parse_battery),
        cpu_pct: read_cpu_pct(),
        mem_pct: read_mem_pct(),
        disk_pct: run_cmd("df", &["-k", "/"]).as_deref().and_then(parse_disk).unwrap_or(0),
    };
    let bt_raw = run_cmd("ioreg", &["-r", "-l", "-n", "AppleDeviceManagementHIDEventService"]).unwrap_or_default();
    DeviceSnapshot { stats, bluetooth: parse_bt_ioreg(&bt_raw), agenda: last_empty_agenda() }
}

#[cfg(target_os = "macos")]
fn last_empty_agenda() -> Vec<AgendaItem> {
    Vec::new()
}

fn run_cmd(prog: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(prog).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(target_os = "macos")]
fn read_cpu_pct() -> u8 {
    let cores = run_cmd("sysctl", &["-n", "hw.ncpu"]).and_then(|s| s.trim().parse::<f32>().ok()).unwrap_or(1.0);
    let ps = run_cmd("ps", &["-A", "-o", "%cpu"]).unwrap_or_default();
    let total: f32 = ps.lines().skip(1).filter_map(|l| l.trim().parse::<f32>().ok()).sum();
    (total / cores.max(1.0)).round().clamp(0.0, 100.0) as u8
}

#[cfg(target_os = "macos")]
fn read_mem_pct() -> u8 {
    let total = run_cmd("sysctl", &["-n", "hw.memsize"]).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(1.0);
    let vm = run_cmd("vm_stat", &[]).unwrap_or_default();
    let active = vm_pages(&vm, "Pages active:") + vm_pages(&vm, "Pages wired down:");
    let used = active * 16384.0;
    ((used / total.max(1.0)) * 100.0).round().clamp(0.0, 100.0) as u8
}

#[cfg(target_os = "macos")]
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

pub fn parse_bt_ioreg(raw: &str) -> Vec<BtDevice> {
    let mut devices = Vec::new();
    let mut name: Option<String> = None;
    for line in raw.lines() {
        if let Some(v) = quoted_value(line, "\"Product\" = \"") {
            name = Some(v);
        } else if let Some(pct) = int_value(line, "\"BatteryPercent\" = ")
            && let Some(n) = name.take()
        {
            devices.push(BtDevice { name: n, battery_pct: pct.min(100) });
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
    }

    #[test]
    fn parses_bt_and_agenda() {
        let bt = "  \"Product\" = \"Magic Keyboard\"\n  \"BatteryPercent\" = 91\n";
        assert_eq!(parse_bt_ioreg(bt), vec![BtDevice { name: "Magic Keyboard".into(), battery_pct: 91 }]);
        let ag = "Standup\t09:30\nDesign Review\t14:00";
        assert_eq!(parse_agenda(ag).len(), 2);
    }
}
