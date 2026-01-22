// L2 Redis缓存实现
// 分布式缓存，支持多实例共享

use super::{CacheValue, CacheError};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Redis缓存客户端
pub struct RedisCache {
    /// Redis客户端
    client: Arc<redis::Client>,
    /// 连接池
    pool: Arc<deadpool_redis::Pool>,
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

impl RedisCache {
    /// 创建新的Redis缓存
    pub fn new(redis_url: &str) -> Result<Self, CacheError> {
        let client = redis::Client::open(redis_url)
            .map_err(|e| CacheError::Redis(format!("Failed to create Redis client: {}", e)))?;
        
        // 创建连接池
        let config = deadpool_redis::Config::new(redis_url);
        let pool = config
            .create_pool()
            .map_err(|e| CacheError::Redis(format!("Failed to create pool: {}", e)))?;
        
        Ok(Self {
            client: Arc::new(client),
            pool: Arc::new(pool),
            stats: Arc::new(RwLock::new(CacheStats::default())),
        })
    }
    
    /// 获取缓存值
    pub async fn get<T>(&self, key: &str) -> Result<Option<T>, CacheError>
    where
        T: for<'de> Deserialize<'de>,
    {
        let mut conn = self.pool
            .get()
            .await
            .map_err(|e| CacheError::Redis(format!("Failed to get connection: {}", e)))?;
        
        let data: Option<Vec<u8>> = conn.get(key).await
            .map_err(|e| CacheError::Redis(format!("Failed to get key: {}", e)))?;
        
        let mut stats = self.stats.write().await;
        
        match data {
            Some(bytes) => {
                // 反序列化
                let cache_value: CacheValue = bincode::deserialize(&bytes)
                    .map_err(|e| CacheError::Deserialization(e.to_string()))?;
                
                // 检查是否过期
                if cache_value.is_expired() {
                    stats.misses += 1;
                    return Ok(None);
                }
                
                // 反序列化实际值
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
    pub async fn set<T>(&self, key: &str, value: &T, ttl: u64) -> Result<(), CacheError>
    where
        T: Serialize,
    {
        let serialized = bincode::serialize(value)
            .map_err(|e| CacheError::Serialization(e.to_string()))?;
        
        let cache_value = CacheValue::new(serialized, ttl);
        let cache_bytes = bincode::serialize(&cache_value)
            .map_err(|e| CacheError::Serialization(e.to_string()))?;
        
        let mut conn = self.pool
            .get()
            .await
            .map_err(|e| CacheError::Redis(format!("Failed to get connection: {}", e)))?;
        
        conn.set(key, cache_bytes).await
            .map_err(|e| CacheError::Redis(format!("Failed to set key: {}", e)))?;
        
        let mut stats = self.stats.write().await;
        stats.sets += 1;
        
        Ok(())
    }
    
    /// 删除缓存值
    pub async fn delete(&self, key: &str) -> Result<(), CacheError> {
        let mut conn = self.pool
            .get()
            .await
            .map_err(|e| CacheError::Redis(format!("Failed to get connection: {}", e)))?;
        
        conn.del(key).await
            .map_err(|e| CacheError::Redis(format!("Failed to delete key: {}", e)))?;
        
        let mut stats = self.stats.write().await;
        stats.deletes += 1;
        
        Ok(())
    }
    
    /// 清空所有缓存
    pub async fn clear(&self) -> Result<(), CacheError> {
        let mut conn = self.pool
            .get()
            .await
            .map_err(|e| CacheError::Redis(format!("Failed to get connection: {}", e)))?;
        
        redis::cmd("FLUSHDB").query_async(&mut conn).await
            .map_err(|e| CacheError::Redis(format!("Failed to clear cache: {}", e)))?;
        
        Ok(())
    }
    
    /// 获取缓存统计信息
    pub async fn stats(&self) -> CacheStats {
        let stats = self.stats.read().await;
        stats.clone()
    }
    
    /// 计算缓存命中率
    pub async fn hit_rate(&self) -> f64 {
        let stats = self.stats.read().await;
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
    
    #[tokio::test]
    async fn test_redis_cache_basic_operations() {
        // 注意：这个测试需要Redis服务运行
        let cache = RedisCache::new("redis://127.0.0.1:6379");
        
        if cache.is_err() {
            // Redis不可用，跳过测试
            return;
        }
        
        let cache = cache.unwrap();
        
        // 测试设置和获取
        cache.set("key1", &"value1", 3600).await.expect("Failed to set");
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
    async fn test_redis_cache_hit_rate() {
        let cache = RedisCache::new("redis://127.0.0.1:6379");
        
        if cache.is_err() {
            return;
        }
        
        let cache = cache.unwrap();
        
        cache.set("key1", &"value1", 3600).await.expect("Failed to set");
        
        cache.get::<String>("key1").await.expect("Failed to get");
        cache.get::<String>("key1").await.expect("Failed to get");
        cache.get::<String>("key2").await.expect("Failed to get");
        
        let hit_rate = cache.hit_rate().await;
        assert!((hit_rate - 0.6667).abs() < 0.01);
    }
}
