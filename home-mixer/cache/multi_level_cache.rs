// 多层缓存管理器
// 统一管理L1/L2/L3三级缓存

use super::{CacheConfig, CacheError, InMemoryCache, RedisCache, DiskCache};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 多层缓存管理器
pub struct MultiLevelCacheManager {
    /// L1缓存（内存）
    l1_cache: Arc<InMemoryCache>,
    /// L2缓存（Redis）
    l2_cache: Option<Arc<RedisCache>>,
    /// L3缓存（磁盘）
    l3_cache: Option<Arc<DiskCache>>,
    /// 配置
    config: CacheConfig,
}

impl MultiLevelCacheManager {
    /// 创建新的多层缓存管理器
    pub fn new(config: CacheConfig) -> Self {
        let l1_cache = Arc::new(InMemoryCache::new(config.l1_max_size));
        
        Self {
            l1_cache,
            l2_cache: None,
            l3_cache: None,
            config,
        }
    }
    
    /// 设置L2缓存
    pub fn with_l2_cache(mut self, redis_url: &str) -> Result<Self, CacheError> {
        let l2_cache = Arc::new(RedisCache::new(redis_url)?);
        self.l2_cache = Some(l2_cache);
        Ok(self)
    }
    
    /// 设置L3缓存
    pub fn with_l3_cache(mut self, cache_dir: &str) -> Result<Self, CacheError> {
        let l3_cache = Arc::new(DiskCache::new(cache_dir)?);
        self.l3_cache = Some(l3_cache);
        Ok(self)
    }
    
    /// 从缓存获取（自动查找L1->L2->L3）
    pub async fn get<T>(&self, key: &str) -> Result<Option<T>, CacheError>
    where
        T: for<'de> Deserialize<'de>,
    {
        // L1缓存
        if let Some(value) = self.l1_cache.get(key)? {
            return Ok(Some(value));
        }
        
        // L2缓存
        if let Some(ref l2_cache) = self.l2_cache {
            if let Some(value) = l2_cache.get(key).await? {
                // 提升到L1
                self.l1_cache.set(key, &value, self.config.l1_ttl_seconds)?;
                return Ok(Some(value));
            }
        }
        
        // L3缓存
        if let Some(ref l3_cache) = self.l3_cache {
            if let Some(value) = l3_cache.get(key).await? {
                // 提升到L2
                if let Some(ref l2_cache) = self.l2_cache {
                    l2_cache.set(key, &value, self.config.l2_ttl_seconds).await?;
                }
                // 提升到L1
                self.l1_cache.set(key, &value, self.config.l1_ttl_seconds)?;
                return Ok(Some(value));
            }
        }
        
        Ok(None)
    }
    
    /// 设置缓存（写入所有级别）
    pub async fn set<T>(&self, key: &str, value: &T, ttl: Option<u64>) -> Result<(), CacheError>
    where
        T: Serialize,
    {
        let l1_ttl = ttl.unwrap_or(self.config.l1_ttl_seconds);
        let l2_ttl = ttl.unwrap_or(self.config.l2_ttl_seconds);
        let l3_ttl = ttl.unwrap_or(self.config.l3_ttl_seconds);
        
        // 写入L1
        self.l1_cache.set(key, value, l1_ttl)?;
        
        // 写入L2
        if let Some(ref l2_cache) = self.l2_cache {
            l2_cache.set(key, value, l2_ttl).await?;
        }
        
        // 写入L3
        if let Some(ref l3_cache) = self.l3_cache {
            l3_cache.set(key, value, l3_ttl).await?;
        }
        
        Ok(())
    }
    
    /// 删除缓存（从所有级别删除）
    pub async fn delete(&self, key: &str) -> Result<(), CacheError> {
        // 从L1删除
        self.l1_cache.delete(key)?;
        
        // 从L2删除
        if let Some(ref l2_cache) = self.l2_cache {
            l2_cache.delete(key).await?;
        }
        
        // 从L3删除
        if let Some(ref l3_cache) = self.l3_cache {
            l3_cache.delete(key).await?;
        }
        
        Ok(())
    }
    
    /// 清空所有缓存
    pub async fn clear(&self) -> Result<(), CacheError> {
        self.l1_cache.clear()?;
        
        if let Some(ref l2_cache) = self.l2_cache {
            l2_cache.clear().await?;
        }
        
        if let Some(ref l3_cache) = self.l3_cache {
            l3_cache.clear().await?;
        }
        
        Ok(())
    }
    
    /// 获取L1缓存统计
    pub fn l1_stats(&self) -> super::l1_cache::CacheStats {
        self.l1_cache.stats()
    }
    
    /// 获取L2缓存统计
    pub async fn l2_stats(&self) -> Option<super::l2_cache::CacheStats> {
        if let Some(ref l2_cache) = self.l2_cache {
            Some(l2_cache.stats().await)
        } else {
            None
        }
    }
    
    /// 获取L3缓存统计
    pub async fn l3_stats(&self) -> Option<super::l3_cache::CacheStats> {
        if let Some(ref l3_cache) = self.l3_cache {
            Some(l3_cache.stats().await)
        } else {
            None
        }
    }
    
    /// 获取L1缓存命中率
    pub fn l1_hit_rate(&self) -> f64 {
        self.l1_cache.hit_rate()
    }
    
    /// 获取L2缓存命中率
    pub async fn l2_hit_rate(&self) -> Option<f64> {
        if let Some(ref l2_cache) = self.l2_cache {
            Some(l2_cache.hit_rate().await)
        } else {
            None
        }
    }
    
    /// 获取L3缓存命中率
    pub async fn l3_hit_rate(&self) -> Option<f64> {
        if let Some(ref l3_cache) = self.l3_cache {
            Some(l3_cache.hit_rate().await)
        } else {
            None
        }
    }
    
    /// 获取总体缓存命中率
    pub async fn overall_hit_rate(&self) -> f64 {
        let l1_stats = self.l1_stats();
        let l1_total = l1_stats.hits + l1_stats.misses;
        
        if l1_total == 0 {
            return 0.0;
        }
        
        l1_stats.hits as f64 / l1_total as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[tokio::test]
    async fn test_multi_level_cache_basic() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        
        let cache = MultiLevelCacheManager::new(CacheConfig::default())
            .with_l3_cache(temp_dir.path().to_str().unwrap())
            .expect("Failed to create cache");
        
        // 测试设置和获取
        cache.set("key1", &"value1", None).await.expect("Failed to set");
        let result: Option<String> = cache.get("key1").await.expect("Failed to get");
        assert_eq!(result, Some("value1".to_string()));
        
        // 测试未命中
        let result: Option<String> = cache.get("key2").await.expect("Failed to get");
        assert_eq!(result, None);
        
        // 测试删除
        cache.delete("key1").await.expect("Failed to delete");
        let result: Option<String> = cache.get("key1").await.expect("Failed to get");
        assert_eq!(result, None);
    }
    
    #[tokio::test]
    async fn test_multi_level_cache_promotion() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        
        let cache = MultiLevelCacheManager::new(CacheConfig::default())
            .with_l3_cache(temp_dir.path().to_str().unwrap())
            .expect("Failed to create cache");
        
        // 写入L3
        cache.set("key1", &"value1", None).await.expect("Failed to set");
        
        // 清空L1
        cache.l1_cache.clear().expect("Failed to clear L1");
        
        // 从L3获取，应该自动提升到L1
        let result: Option<String> = cache.get("key1").await.expect("Failed to get");
        assert_eq!(result, Some("value1".to_string()));
        
        // 验证L1中现在有值
        let result: Option<String> = cache.l1_cache.get("key1").expect("Failed to get");
        assert_eq!(result, Some("value1".to_string()));
    }
}
