use std::{
    cmp::Ordering,
    path::{Path, PathBuf},
    time::Duration,
};

pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let a = a.to_lowercase();
    let b = b.to_lowercase();
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].is_ascii_digit() && b[j].is_ascii_digit() {
            let (mut x, mut y) = (i, j);
            while x < a.len() && a[x].is_ascii_digit() {
                x += 1;
            }
            while y < b.len() && b[y].is_ascii_digit() {
                y += 1;
            }
            let (mut ai, mut bj) = (i, j);
            while ai < x && a[ai] == b'0' {
                ai += 1;
            }
            while bj < y && b[bj] == b'0' {
                bj += 1;
            }
            let order = (x - ai)
                .cmp(&(y - bj))
                .then_with(|| a[ai..x].cmp(&b[bj..y]));
            if order != Ordering::Equal {
                return order;
            }
            i = x;
            j = y;
        } else {
            let order = a[i].cmp(&b[j]);
            if order != Ordering::Equal {
                return order;
            }
            i += 1;
            j += 1;
        }
    }
    (a.len() - i).cmp(&(b.len() - j))
}

pub fn list_media(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file()))
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| !n.starts_with('.') && crate::is_image_path(n))
        })
        .collect();
    files.sort_by(|a, b| {
        natural_cmp(
            &a.file_name().unwrap().to_string_lossy(),
            &b.file_name().unwrap().to_string_lossy(),
        )
        .then_with(|| a.cmp(b))
    });
    files
}

pub fn clamp_interval_min(value: u64) -> u64 {
    value.clamp(1, 240)
}
pub fn clamp_display_s(value: u64, interval: u64) -> u64 {
    value
        .clamp(5, 600)
        .min(clamp_interval_min(interval) * 60 - 1)
}
pub fn next_index(current: usize, len: usize) -> usize {
    if len == 0 {
        0
    } else {
        (current % len + 1) % len
    }
}
pub fn roll_day(day: &mut Option<String>, done: &mut u32, skipped: &mut u32, today: &str) -> bool {
    if day.as_deref() == Some(today) {
        return false;
    }
    *day = Some(today.to_owned());
    *done = 0;
    *skipped = 0;
    true
}

pub fn today_label(done: u32, skipped: u32) -> String {
    format!("Today: {done} done · {skipped} skipped")
}

/// What happens to the viewer windows when reminder mode starts or stops.
#[derive(Debug, PartialEq, Eq)]
pub enum ViewerChange {
    Hide,
    Show,
}

/// Reminder mode is "running" when it is enabled and its folder has files.
/// Starting it hides the viewers (only the reminder appears); stopping it
/// brings them back. Other settings changes leave the viewers alone.
pub fn viewer_change(was_running: bool, now_running: bool) -> Option<ViewerChange> {
    match (was_running, now_running) {
        (false, true) => Some(ViewerChange::Hide),
        (true, false) => Some(ViewerChange::Show),
        _ => None,
    }
}

pub async fn run_every<F: FnMut()>(interval: Duration, mut tick: F) {
    loop {
        tokio::time::sleep(interval).await;
        tick();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        sync::{
            atomic::{AtomicUsize, Ordering},
            Arc,
        },
    };

    #[test]
    fn starting_reminders_hides_viewers_and_stopping_shows_them() {
        assert_eq!(viewer_change(false, true), Some(ViewerChange::Hide));
        assert_eq!(viewer_change(true, false), Some(ViewerChange::Show));
        assert_eq!(viewer_change(true, true), None);
        assert_eq!(viewer_change(false, false), None);
    }

    #[test]
    fn daily_counts_roll_over_and_format() {
        let mut day = None;
        let (mut done, mut skipped) = (0, 0);
        assert!(roll_day(&mut day, &mut done, &mut skipped, "2026-12-13"));
        done += 1;
        skipped += 1;
        done += 1;
        assert_eq!(today_label(done, skipped), "Today: 2 done · 1 skipped");
        assert!(!roll_day(&mut day, &mut done, &mut skipped, "2026-12-13"));
        assert_eq!((done, skipped), (2, 1));
        assert!(roll_day(&mut day, &mut done, &mut skipped, "2026-12-14"));
        assert_eq!(today_label(done, skipped), "Today: 0 done · 0 skipped");
    }

    #[test]
    fn clamps_reminder_timing() {
        assert_eq!(clamp_interval_min(0), 1);
        assert_eq!(clamp_interval_min(500), 240);
        assert_eq!(clamp_display_s(0, 30), 5);
        assert_eq!(clamp_display_s(601, 30), 600);
        assert_eq!(clamp_display_s(60, 1), 59);
    }

    #[test]
    fn natural_order_and_wrap() {
        let mut names: Vec<_> = (1..=13).rev().map(|n| format!("jifa_{n}.gif")).collect();
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(
            names,
            (1..=13)
                .map(|n| format!("jifa_{n}.gif"))
                .collect::<Vec<_>>()
        );
        assert_eq!(next_index(12, 13), 0);
        assert_eq!(next_index(0, 13), 1);
    }

    #[test]
    fn lists_only_visible_media() {
        let dir = std::env::temp_dir().join(format!(
            "float-reminder-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir_all(&dir).unwrap();
        for name in [
            "jifa_10.gif",
            "jifa_2.gif",
            "jifa_1.mp4",
            ".DS_Store",
            ".hidden.gif",
            "note.txt",
        ] {
            fs::write(dir.join(name), []).unwrap();
        }
        fs::create_dir(dir.join("folder.gif")).unwrap();
        let names: Vec<_> = list_media(&dir)
            .into_iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(names, ["jifa_1.mp4", "jifa_2.gif", "jifa_10.gif"]);
    }

    #[tokio::test(start_paused = true)]
    async fn timer_waits_then_ticks() {
        let count = Arc::new(AtomicUsize::new(0));
        let ticks = count.clone();
        let task = tokio::spawn(run_every(Duration::from_secs(60), move || {
            ticks.fetch_add(1, Ordering::SeqCst);
        }));
        tokio::task::yield_now().await;
        tokio::time::advance(Duration::from_secs(59)).await;
        tokio::task::yield_now().await;
        assert_eq!(count.load(Ordering::SeqCst), 0);
        for seconds in [1, 60, 60] {
            tokio::time::advance(Duration::from_secs(seconds)).await;
            tokio::task::yield_now().await;
        }
        assert_eq!(count.load(Ordering::SeqCst), 3);
        task.abort();
    }
}
