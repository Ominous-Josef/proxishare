use notify::{Event, RecursiveMode, Watcher};
use std::path::PathBuf;
use tokio::sync::mpsc;

pub struct FolderWatcher {
    _watcher: notify::RecommendedWatcher,
}

impl FolderWatcher {
    pub fn new(
        path: PathBuf,
        event_tx: mpsc::Sender<Event>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            if let Ok(event) = res {
                let _ = event_tx.blocking_send(event);
            }
        })?;

        watcher.watch(&path, RecursiveMode::Recursive)?;

        Ok(Self { _watcher: watcher })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test(flavor = "multi_thread")]
    async fn reports_a_new_file() {
        let dir = std::env::temp_dir().join(format!("proxishare-watcher-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let (tx, mut rx) = mpsc::channel(16);
        let _watcher = FolderWatcher::new(dir.clone(), tx).unwrap();

        let file = dir.join("notes.txt");
        std::fs::write(&file, b"hello").unwrap();

        let seen = tokio::time::timeout(Duration::from_secs(5), async {
            while let Some(event) = rx.recv().await {
                if event.paths.iter().any(|p| p.ends_with("notes.txt")) {
                    return true;
                }
            }
            false
        })
        .await;
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(seen, Ok(true), "no event for the new file");
    }
}
