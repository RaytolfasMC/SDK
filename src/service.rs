use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Default)]
pub struct ServiceRegistry {
    services: RwLock<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
}

impl ServiceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<T: Send + Sync + 'static>(&self, service: Arc<T>) {
        if let Ok(mut map) = self.services.write() {
            map.insert(TypeId::of::<T>(), service);
        }
    }

    pub fn get<T: Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        let map = self.services.read().ok()?;
        let raw = map.get(&TypeId::of::<T>())?.clone();
        Arc::downcast::<T>(raw).ok()
    }

    pub fn unregister<T: Send + Sync + 'static>(&self) -> bool {
        if let Ok(mut map) = self.services.write() {
            return map.remove(&TypeId::of::<T>()).is_some();
        }
        false
    }
}
