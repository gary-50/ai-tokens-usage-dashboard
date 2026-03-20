use std::sync::{Arc, RwLock};
use crate::types::DashboardData;

pub struct DashboardCache {
    inner: RwLock<CacheInner>,
}

struct CacheInner {
    data: Option<Arc<DashboardData>>,
    valid: bool,
}

impl DashboardCache {
    pub fn new() -> Self {
        Self {
            inner: RwLock::new(CacheInner {
                data: None,
                valid: false,
            }),
        }
    }

    /// Return cached data if valid (cheap Arc clone, no deep copy).
    pub fn get(&self) -> Option<Arc<DashboardData>> {
        let guard = self.inner.read().ok()?;
        if guard.valid {
            guard.data.clone()
        } else {
            None
        }
    }

    /// Store freshly computed data, wrap in Arc, mark valid, return the Arc.
    pub fn set(&self, data: DashboardData) -> Arc<DashboardData> {
        let arc = Arc::new(data);
        if let Ok(mut guard) = self.inner.write() {
            guard.data = Some(Arc::clone(&arc));
            guard.valid = true;
        }
        arc
    }

    /// Mark cache as stale. The next get() will return None.
    pub fn invalidate(&self) {
        if let Ok(mut guard) = self.inner.write() {
            guard.valid = false;
        }
    }
}
