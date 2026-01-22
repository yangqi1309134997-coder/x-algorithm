// L1内存缓存实现
// 使用LRU（最近最少使用）策略

use super::{CacheValue, CacheError};
use lru::LruCache;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::sync::{Arc, RwLock};

/// L1内存缓存
pub struct InMemoryCache {
    /// LRU缓存
    cache: Arc<RwLock<LruCache<String, CacheValue>>>,
    /// 缓存统计
    stats: Arc<RwLock<CacheStats>>,
}

/// 缓存统计信息
#[derive(Debug, Default, Clone)]
pub struct CacheStats {
    /// 命中次数
    pub hits: u64,
    /// 未命中次数
    pub misses: u64,
    /// 设置次数
    pub sets: u64,
    /// 删除次数
    pub deletes: u64,
}

impl InMemoryCache {
    /// 创建新的L1缓存
    pub fn new(max_size: usize) -> Self {
        let size = NonZeroUsize::new(max_size.max(1))
            .expect("max_size must be positive");
        
        Self {
            cache: Arc::new(RwLock::new(LruCache::new(size))),
            stats: Arc::new(RwLock::new(CacheStats::default())),
        }
    }
    
    /// 获取缓存值
    pub fn get<T>(&self, key: &str) -> Result<Option<T>, CacheError>
    where
        T: for<'de> Deserialize<'de>,
    {
        let mut cache = self.cache.write().expect("Failed to acquire write lock");
        let mut stats = self.stats.write().expect("Failed to acquire write lock");
        
        match cache.get(key) {
            Some(cache_value) => {
                // 检查是否过期
                if cache_value.is_expired() {
                    stats.misses += 1;
                    cache.pop(key);
                    return Ok(None);
                }
                
                // 反序列化
                let value: T = bincode::deserialize(&cache_value.value)
                    .map_err(|e| CacheError::Deserialization(e.to_string()))?;
                
                stats.hits += 1;
                Ok(Some(value))
            }
            None => {
                stats.misses += 1;
                Ok(None)
            }
        }
    }
    
    /// 设置缓存值
    pub fn set<T>(&self, key: &str, value: &T, ttl: u64) -> Result<(), CacheError>
    where
        T: Serialize,
    {
        let serialized = bincode::serialize(value)
            .map_err(|e| CacheError::Serialization(e.to_string()))?;
        
        let cache_value = CacheValue::new(serialized, ttl);
        
        let mut cache = self.cache.write().expect("Failed to acquire write lock");
        let mut stats = self.stats.write().expect("Failed to acquire write lock");
        
        cache.put(key.to_string(), cache_value);
        stats.sets += 1;
        
        Ok(())
    }
    
    /// 删除缓存值
    pub fn delete(&self, key: &str) -> Result<(), CacheError> {
        let mut cache = self.cache.write().expect("Failed to acquire write lock");
        let mut stats = self.stats.write().expect("Failed to acquire write lock");
        
        cache.pop(key);
        stats.deletes += 1;
        
        Ok(())
    }
    
    /// 清空所有缓存
    pub fn clear(&self) -> Result<(), CacheError> {
        let mut cache = self.cache.write().expect("Failed to acquire write lock");
        cache.clear();
        Ok(())
    }
    
    /// 获取缓存大小
    pub fn size(&self) -> usize {
        let cache = self.cache.read().expect("Failed to acquire read lock");
        cache.len()
    }
    
    /// 获取缓存统计信息
    pub fn stats(&self) -> CacheStats {
        let stats = self.stats.read().expect("Failed to acquire read lock");
        stats.clone()
    }
    
    /// 计算缓存命中率
    pub fn hit_rate(&self) -> f64 {
        let stats = self.stats.read().expect("Failed to acquire read lock");
        let total = stats.hits + stats.misses;
        
        if total == 0 {
            return 0.0;
        }
        
        stats.hits as f64 / total as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_l1_cache_basic_operations() {
        let cache = InMemoryCache::new(100);
        
        // 测试设置和获取
        cache.set("key1", &"value1", 3600).expect("Failed to set");
        let result: Option<String> = cache.get("key1").expect("Failed to get");
        assert_eq!(result, Some("value1".to_string()));
        
        // 测试未命中
        let result: Option<String> = cache.get("key2").expect("Failed to get");
        assert_eq!(result, None);
        
        // 测试删除
        cache.delete("key1").expect("Failed to delete");
        let result: Option<String> = cache.get("key1").expect("Failed to get");
        assert_eq!(result, None);
    }
    
    #[test]
    fn test_l1_cache_lru_eviction() {
        let cache = InMemoryCache::new(3);
        
        cache.set("key1", &1, 3600).expect("Failed to set");
        cache.set("key2", &2, 3600).expect("Failed to set");
        cache.set("key3", &3, 3600).expect("Failed to set");
        cache.set("key4", &4, 3600).expect("Failed to set");
        
        // key1应该被淘汰
        let result: Option<i32> = cache.get("key1").expect("Failed to get");
        assert_eq!(result, None);
        
        // 其他key应该存在
        let result: Option<i32> = cache.get("key2").expect("Failed to get");
        assert_eq!(result, Some(2));
    }
    
    #[test]
    fn test_l1_cache_hit_rate() {
        let cache = InMemoryCache::new(100);
        
        cache.set("key1", &"value1", 3600).expect("Failed to set");
        
        cache.get::<String>("key1").expect("Failed to get");
        cache.get::<String>("key1").expect("Failed to get");
        cache.get::<String>("key2").expect("Failed to get");
        
        let hit_rate = cache.hit_rate();
        assert!((hit_rate - 0.6667).abs() < 0.01);
    }
}
