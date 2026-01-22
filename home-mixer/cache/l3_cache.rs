// L3磁盘缓存实现
// 持久化缓存，用于长期存储

use super::{CacheValue, CacheError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use tokio::sync::RwLock as AsyncRwLock;

/// 磁盘缓存
pub struct DiskCache {
    /// 缓存目录
    cache_dir: PathBuf,
    /// 内存索引（用于快速查找）
    index: Arc<AsyncRwLock<HashMap<String, CacheEntry>>>,
    /// 缓存统计
    stats: Arc<AsyncRwLock<CacheStats>>,
}

/// 缓存条目
#[derive(Debug, Clone)]
struct CacheEntry {
    /// 文件路径
    file_path: PathBuf,
    /// 创建时间戳
    created_at: u64,
    /// TTL（秒）
    ttl: u64,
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

impl DiskCache {
    /// 创建新的磁盘缓存
    pub fn new(cache_dir: &str) -> Result<Self, CacheError> {
        let cache_path = PathBuf::from(cache_dir);
        
        // 创建缓存目录
        fs::create_dir_all(&cache_path)
            .map_err(|e| CacheError::Io(format!("Failed to create cache dir: {}", e)))?;
        
        // 加载现有索引
        let index = Self::load_index(&cache_path)?;
        
        Ok(Self {
            cache_dir: cache_path,
            index: Arc::new(AsyncRwLock::new(index)),
            stats: Arc::new(AsyncRwLock::new(CacheStats::default())),
        })
    }
    
    /// 加载索引
    fn load_index(cache_dir: &Path) -> Result<HashMap<String, CacheEntry>, CacheError> {
        let index_path = cache_dir.join("index.json");
        
        if !index_path.exists() {
            return Ok(HashMap::new());
        }
        
        let index_data = fs::read_to_string(&index_path)
            .map_err(|e| CacheError::Io(format!("Failed to read index: {}", e)))?;
        
        let index: HashMap<String, CacheEntry> = serde_json::from_str(&index_data)
            .map_err(|e| CacheError::Deserialization(e.to_string()))?;
        
        Ok(index)
    }
    
    /// 保存索引
    fn save_index(cache_dir: &Path, index: &HashMap<String, CacheEntry>) -> Result<(), CacheError> {
        let index_path = cache_dir.join("index.json");
        let index_data = serde_json::to_string_pretty(index)
            .map_err(|e| CacheError::Serialization(e.to_string()))?;
        
        fs::write(&index_path, index_data)
            .map_err(|e| CacheError::Io(format!("Failed to write index: {}", e)))?;
        
        Ok(())
    }
    
    /// 获取缓存值
    pub async fn get<T>(&self, key: &str) -> Result<Option<T>, CacheError>
    where
        T: for<'de> Deserialize<'de>,
    {
        let mut index = self.index.write().await;
        let mut stats = self.stats.write().await;
        
        match index.get(key) {
            Some(entry) => {
                // 检查是否过期
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .expect("Failed to get system time")
                    .as_secs();
                
                if now > entry.created_at + entry.ttl {
                    stats.misses += 1;
                    // 删除过期文件
                    let _ = fs::remove_file(&entry.file_path);
                    index.remove(key);
                    return Ok(None);
                }
                
                // 读取文件
                let data = fs::read(&entry.file_path)
                    .map_err(|e| CacheError::Io(format!("Failed to read cache file: {}", e)))?;
                
                // 反序列化
                let cache_value: CacheValue = bincode::deserialize(&data)
                    .map_err(|e| CacheError::Deserialization(e.to_string()))?;
                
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
        
        // 生成文件名（使用key的hash）
        let file_name = format!("{}.cache", md5::compute(key.as_bytes()));
        let file_path = self.cache_dir.join(&file_name);
        
        // 写入文件
        fs::write(&file_path, cache_bytes)
            .map_err(|e| CacheError::Io(format!("Failed to write cache file: {}", e)))?;
        
        // 更新索引
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("Failed to get system time")
            .as_secs();
        
        let entry = CacheEntry {
            file_path,
            created_at: now,
            ttl,
        };
        
        let mut index = self.index.write().await;
        index.insert(key.to_string(), entry);
        
        // 保存索引
        Self::save_index(&self.cache_dir, &index)?;
        
        let mut stats = self.stats.write().await;
        stats.sets += 1;
        
        Ok(())
    }
    
    /// 删除缓存值
    pub async fn delete(&self, key: &str) -> Result<(), CacheError> {
        let mut index = self.index.write().await;
        
        if let Some(entry) = index.remove(key) {
            // 删除文件
            let _ = fs::remove_file(&entry.file_path);
            
            // 保存索引
            Self::save_index(&self.cache_dir, &index)?;
        }
        
        let mut stats = self.stats.write().await;
        stats.deletes += 1;
        
        Ok(())
    }
    
    /// 清空所有缓存
    pub async fn clear(&self) -> Result<(), CacheError> {
        let mut index = self.index.write().await;
        
        // 删除所有文件
        for entry in index.values() {
            let _ = fs::remove_file(&entry.file_path);
        }
        
        index.clear();
        
        // 保存索引
        Self::save_index(&self.cache_dir, &index)?;
        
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
    use tempfile::TempDir;
    
    #[tokio::test]
    async fn test_disk_cache_basic_operations() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache = DiskCache::new(temp_dir.path().to_str().unwrap())
            .expect("Failed to create cache");
        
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
    async fn test_disk_cache_hit_rate() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache = DiskCache::new(temp_dir.path().to_str().unwrap())
            .expect("Failed to create cache");
        
        cache.set("key1", &"value1", 3600).await.expect("Failed to set");
        
        cache.get::<String>("key1").await.expect("Failed to get");
        cache.get::<String>("key1").await.expect("Failed to get");
        cache.get::<String>("key2").await.expect("Failed to get");
        
        let hit_rate = cache.hit_rate().await;
        assert!((hit_rate - 0.6667).abs() < 0.01);
    }
}
