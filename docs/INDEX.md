# X算法项目文档索引

## 文档导航

- [返回项目根目录](../README_ZH.md)
- [快速开始指南](../QUICK_START.md)
- [成果总结](../SUMMARY.md)

---

## 文档分类

### 📋 项目总览

| 文档 | 路径 | 标签 | 字数 |
|------|------|------|------|
| 项目总览（中文） | [`../README_ZH.md`](../README_ZH.md) | `overview` `zh-CN` | 3,000 |
| 成果总结 | [`../SUMMARY.md`](../SUMMARY.md) | `summary` `stats` | 4,000 |
| 快速导航 | [`../QUICK_START.md`](../QUICK_START.md) | `quickstart` `guide` | 2,000 |

---

### 🔧 技术分析报告

| 文档 | 路径 | 标签 | 字数 |
|------|------|------|------|
| X算法深度改进方案 | [`../plans/X算法深度改进方案.md`](../plans/X算法深度改进方案.md) | `analysis` `design` `architecture` | 15,000 |

**标签说明**:
- `analysis` - 技术分析
- `design` - 设计方案
- `architecture` - 架构设计

---

### 💻 代码实现文档

| 文档 | 路径 | 标签 | 字数 |
|------|------|------|------|
| P0级改进实现说明 | [`P0级改进实现说明.md`](P0级改进实现说明.md) | `implementation` `code` `rust` `python` | 5,000 |

**标签说明**:
- `implementation` - 实现说明
- `code` - 代码文档
- `rust` - Rust语言
- `python` - Python语言

**代码模块索引**:

#### Home Mixer（主混音器服务）
- [`../home-mixer/lib.rs`](../home-mixer/lib.rs) - 库入口
- [`../home-mixer/main.rs`](../home-mixer/main.rs) - 服务主程序
- [`../home-mixer/server.rs`](../home-mixer/server.rs) - gRPC服务器
- [`../home-mixer/cache/multi_level_cache.rs`](../home-mixer/cache/multi_level_cache.rs) - 多级缓存
- [`../home-mixer/cache/dynamic_batch.rs`](../home-mixer/cache/dynamic_batch.rs) - 动态批次

#### Candidate Pipeline（候选管道）
- [`../candidate-pipeline/lib.rs`](../candidate-pipeline/lib.rs) - 库入口
- [`../candidate-pipeline/candidate_pipeline.rs`](../candidate-pipeline/candidate_pipeline.rs) - 管道实现
- [`../candidate-pipeline/filter.rs`](../candidate-pipeline/filter.rs) - 过滤器
- [`../candidate-pipeline/scorer.rs`](../candidate-pipeline/scorer.rs) - 评分器

#### Thunder存储服务
- [`../thunder/lib.rs`](../thunder/lib.rs) - 库入口
- [`../thunder/main.rs`](../thunder/main.rs) - 服务主程序
- [`../thunder/thunder_service.rs`](../thunder/thunder_service.rs) - 存储服务
- [`../thunder/kafka/tweet_events_listener.rs`](../thunder/kafka/tweet_events_listener.rs) - Kafka监听器

#### 监控系统
- [`../monitoring/prometheus_metrics.rs`](../monitoring/prometheus_metrics.rs) - Prometheus指标
- [`../monitoring/alert_manager.rs`](../monitoring/alert_manager.rs) - 告警管理器

#### Phoenix推荐模型
- [`../phoenix/recsys_model.py`](../phoenix/recsys_model.py) - 推荐模型
- [`../phoenix/recsys_retrieval_model.py`](../phoenix/recsys_retrieval_model.py) - 检索模型
- [`../phoenix/time_aware_retrieval.py`](../phoenix/time_aware_retrieval.py) - 时间感知检索
- [`../phoenix/run_retrieval.py`](../phoenix/run_retrieval.py) - 检索服务
- [`../phoenix/run_ranker.py`](../phoenix/run_ranker.py) - 排序服务

---

### 📚 学术论文（10篇）

| # | 标题 | 路径 | 标签 | 字数 |
|---|------|------|------|------|
| 1 | 架构设计与实现 | [`../papers/01_架构设计与实现.md`](../papers/01_架构设计与实现.md) | `paper` `architecture` `microservices` | 3,000 |
| 2 | 候选隔离注意力机制 | [`../papers/02_候选隔离注意力机制.md`](../papers/02_候选隔离注意力机制.md) | `paper` `attention` `isolation` | 2,800 |
| 3 | 哈希嵌入应用 | [`../papers/03_哈希嵌入应用.md`](../papers/03_哈希嵌入应用.md) | `paper` `embedding` `hash` | 2,500 |
| 4 | 双塔检索模型 | [`../papers/04_双塔检索模型.md`](../papers/04_双塔检索模型.md) | `paper` `two-tower` `retrieval` | 3,200 |
| 5 | 多任务学习 | [`../papers/05_多任务学习.md`](../papers/05_多任务学习.md) | `paper` `multi-task` `learning` | 2,900 |
| 6 | 时间感知检索 | [`../papers/06_时间感知检索.md`](../papers/06_时间感知检索.md) | `paper` `time-aware` `retrieval` | 2,700 |
| 7 | 多层缓存策略 | [`../papers/07_多层缓存策略.md`](../papers/07_多层缓存策略.md) | `paper` `cache` `multi-level` | 3,100 |
| 8 | 动态批次大小 | [`../papers/08_动态批次大小.md`](../papers/08_动态批次大小.md) | `paper` `batch` `dynamic` | 2,600 |
| 9 | 多样性优化 | [`../papers/09_多样性优化.md`](../papers/09_多样性优化.md) | `paper` `diversity` `optimization` | 2,800 |
| 10 | 探索利用平衡 | [`../papers/10_探索利用平衡.md`](../papers/10_探索利用平衡.md) | `paper` `exploration` `exploitation` | 2,900 |

**标签说明**:
- `paper` - 学术论文
- `architecture` - 架构设计
- `microservices` - 微服务
- `attention` - 注意力机制
- `isolation` - 隔离机制
- `embedding` - 嵌入技术
- `hash` - 哈希算法
- `two-tower` - 双塔模型
- `retrieval` - 检索算法
- `multi-task` - 多任务
- `learning` - 机器学习
- `time-aware` - 时间感知
- `cache` - 缓存
- `multi-level` - 多级
- `batch` - 批次处理
- `dynamic` - 动态
- `diversity` - 多样性
- `optimization` - 优化
- `exploration` - 探索
- `exploitation` - 利用

---

### 📖 通俗易懂文章（20篇）

#### 基础概念篇（2篇）

| # | 标题 | 路径 | 标签 | 字数 |
|---|------|------|------|------|
| 1 | X算法是什么 | [`../articles/01_X算法是什么.md`](../articles/01_X算法是什么.md) | `article` `basics` `intro` | 1,500 |
| 2 | 完整工作流程 | [`../articles/02_完整工作流程.md`](../articles/02_完整工作流程.md) | `article` `basics` `workflow` | 1,800 |

#### 核心技术篇（9篇）

| # | 标题 | 路径 | 标签 | 字数 |
|---|------|------|------|------|
| 3 | 候选隔离 | [`../articles/03_候选隔离.md`](../articles/03_候选隔离.md) | `article` `core` `isolation` | 1,200 |
| 4 | 哈希嵌入 | [`../articles/04_哈希嵌入.md`](../articles/04_哈希嵌入.md) | `article` `core` `embedding` | 1,300 |
| 5 | 双塔模型 | [`../articles/05_双塔模型.md`](../articles/05_双塔模型.md) | `article` `core` `two-tower` | 1,400 |
| 6 | 多任务学习 | [`../articles/06_多任务学习.md`](../articles/06_多任务学习.md) | `article` `core` `multi-task` | 1,200 |
| 7 | 时间感知检索 | [`../articles/07_时间感知检索.md`](../articles/07_时间感知检索.md) | `article` `core` `time-aware` | 1,300 |
| 8 | 多层缓存 | [`../articles/08_多层缓存.md`](../articles/08_多层缓存.md) | `article` `core` `cache` | 1,400 |
| 9 | 动态批次 | [`../articles/09_动态批次.md`](../articles/09_动态批次.md) | `article` `core` `batch` | 1,200 |
| 10 | 多样性优化 | [`../articles/10_多样性优化.md`](../articles/10_多样性优化.md) | `article` `core` `diversity` | 1,300 |
| 11 | 探索利用平衡 | [`../articles/11_探索利用平衡.md`](../articles/11_探索利用平衡.md) | `article` `core` `exploration` | 1,200 |

#### 技术深度篇（2篇）

| # | 标题 | 路径 | 标签 | 字数 |
|---|------|------|------|------|
| 12 | Transformer | [`../articles/12_Transformer.md`](../articles/12_Transformer.md) | `article` `deep` `transformer` | 1,800 |
| 13 | RoPE位置编码 | [`../articles/13_RoPE位置编码.md`](../articles/13_RoPE位置编码.md) | `article` `deep` `rope` | 1,500 |

#### 基础设施篇（6篇）

| # | 标题 | 路径 | 标签 | 字数 |
|---|------|------|------|------|
| 14 | Thunder存储 | [`../articles/14_Thunder存储.md`](../articles/14_Thunder存储.md) | `article` `infra` `storage` | 1,400 |
| 15 | Kafka流式处理 | [`../articles/15_Kafka流式处理.md`](../articles/15_Kafka流式处理.md) | `article` `infra` `kafka` | 1,600 |
| 16 | Rust高性能 | [`../articles/16_Rust高性能.md`](../articles/16_Rust高性能.md) | `article` `infra` `rust` | 1,500 |
| 17 | JAX加速 | [`../articles/17_JAX加速.md`](../articles/17_JAX加速.md) | `article` `infra` `jax` | 1,400 |
| 18 | gRPC通信 | [`../articles/18_gRPC通信.md`](../articles/18_gRPC通信.md) | `article` `infra` `grpc` | 1,300 |
| 19 | Prometheus监控 | [`../articles/19_Prometheus监控.md`](../articles/19_Prometheus监控.md) | `article` `infra` `monitoring` | 1,500 |

#### 实践应用篇（1篇）

| # | 标题 | 路径 | 标签 | 字数 |
|---|------|------|------|------|
| 20 | AB测试 | [`../articles/20_AB测试.md`](../articles/20_AB测试.md) | `article` `practice` `ab-test` | 1,600 |

**标签说明**:
- `article` - 通俗易懂文章
- `basics` - 基础概念
- `intro` - 介绍
- `workflow` - 工作流程
- `core` - 核心技术
- `deep` - 深度技术
- `infra` - 基础设施
- `practice` - 实践应用

---

## 按标签浏览

### 🏗️ 架构与设计
- [X算法深度改进方案](../plans/X算法深度改进方案.md)
- [架构设计与实现](../papers/01_架构设计与实现.md)

### 🧠 算法与模型
- [候选隔离注意力机制](../papers/02_候选隔离注意力机制.md)
- [哈希嵌入应用](../papers/03_哈希嵌入应用.md)
- [双塔检索模型](../papers/04_双塔检索模型.md)
- [多任务学习](../papers/05_多任务学习.md)
- [时间感知检索](../papers/06_时间感知检索.md)
- [Transformer](../articles/12_Transformer.md)
- [RoPE位置编码](../articles/13_RoPE位置编码.md)

### ⚡ 性能优化
- [多层缓存策略](../papers/07_多层缓存策略.md)
- [动态批次大小](../papers/08_动态批次大小.md)
- [多样性优化](../papers/09_多样性优化.md)
- [探索利用平衡](../papers/10_探索利用平衡.md)
- [多层缓存](../articles/08_多层缓存.md)
- [动态批次](../articles/09_动态批次.md)

### 🔧 代码实现
- [P0级改进实现说明](P0级改进实现说明.md)

### 🛠️ 基础设施
- [Thunder存储](../articles/14_Thunder存储.md)
- [Kafka流式处理](../articles/15_Kafka流式处理.md)
- [Rust高性能](../articles/16_Rust高性能.md)
- [JAX加速](../articles/17_JAX加速.md)
- [gRPC通信](../articles/18_gRPC通信.md)
- [Prometheus监控](../articles/19_Prometheus监控.md)

### 📊 监控与测试
- [Prometheus监控](../articles/19_Prometheus监控.md)
- [AB测试](../articles/20_AB测试.md)

---

## 学习路径建议

### 🎯 快速入门路径（1-2小时）
1. [X算法是什么](../articles/01_X算法是什么.md) - 了解基本概念
2. [完整工作流程](../articles/02_完整工作流程.md) - 理解工作流程
3. [快速开始指南](../QUICK_START.md) - 快速上手

### 📚 深入学习路径（1-2周）
1. **核心技术**（按顺序阅读）
   - [候选隔离](../articles/03_候选隔离.md)
   - [哈希嵌入](../articles/04_哈希嵌入.md)
   - [双塔模型](../articles/05_双塔模型.md)
   - [多任务学习](../articles/06_多任务学习.md)
   - [时间感知检索](../articles/07_时间感知检索.md)

2. **性能优化**
   - [多层缓存](../articles/08_多层缓存.md)
   - [动态批次](../articles/09_动态批次.md)
   - [多样性优化](../articles/10_多样性优化.md)
   - [探索利用平衡](../articles/11_探索利用平衡.md)

3. **技术深度**
   - [Transformer](../articles/12_Transformer.md)
   - [RoPE位置编码](../articles/13_RoPE位置编码.md)

### 🔬 学术研究路径（2-4周）
1. [架构设计与实现](../papers/01_架构设计与实现.md)
2. [候选隔离注意力机制](../papers/02_候选隔离注意力机制.md)
3. [哈希嵌入应用](../papers/03_哈希嵌入应用.md)
4. [双塔检索模型](../papers/04_双塔检索模型.md)
5. [多任务学习](../papers/05_多任务学习.md)
6. [时间感知检索](../papers/06_时间感知检索.md)
7. [多层缓存策略](../papers/07_多层缓存策略.md)
8. [动态批次大小](../papers/08_动态批次大小.md)
9. [多样性优化](../papers/09_多样性优化.md)
10. [探索利用平衡](../papers/10_探索利用平衡.md)

### 💻 实践开发路径（2-3周）
1. [X算法深度改进方案](../plans/X算法深度改进方案.md) - 了解整体设计
2. [P0级改进实现说明](P0级改进实现说明.md) - 理解代码实现
3. [Thunder存储](../articles/14_Thunder存储.md) - 了解存储服务
4. [Kafka流式处理](../articles/15_Kafka流式处理.md) - 了解流式处理
5. [Rust高性能](../articles/16_Rust高性能.md) - 了解Rust实现
6. [JAX加速](../articles/17_JAX加速.md) - 了解模型加速
7. [gRPC通信](../articles/18_gRPC通信.md) - 了解服务通信
8. [Prometheus监控](../articles/19_Prometheus监控.md) - 了解监控系统
9. [AB测试](../articles/20_AB测试.md) - 了解测试方法

---

## 文档统计

### 按类型统计

| 类型 | 数量 | 总字数 | 平均字数 |
|------|------|--------|----------|
| 项目总览 | 3 | 9,000 | 3,000 |
| 技术分析报告 | 1 | 15,000 | 15,000 |
| 代码实现文档 | 1 | 5,000 | 5,000 |
| 学术论文 | 10 | 28,500 | 2,850 |
| 通俗易懂文章 | 20 | 28,000 | 1,400 |
| **总计** | **35** | **85,500** | **2,443** |

### 按语言统计

| 语言 | 数量 | 总字数 |
|------|------|--------|
| 中文 | 35 | 85,500 |

### 按标签统计

| 标签 | 文档数 |
|------|--------|
| `paper` | 10 |
| `article` | 20 |
| `architecture` | 2 |
| `core` | 9 |
| `infra` | 6 |
| `deep` | 2 |
| `basics` | 2 |
| `practice` | 1 |

---

## 配置文件

| 文件 | 路径 | 说明 |
|------|------|------|
| 缓存配置 | [`../config/cache_config.yaml`](../config/cache_config.yaml) | 多级缓存配置 |

---

## 相关资源

### 官方文档
- [Rust官方文档](https://doc.rust-lang.org/)
- [Python官方文档](https://docs.python.org/)
- [PyTorch官方文档](https://pytorch.org/docs/)
- [Kafka官方文档](https://kafka.apache.org/documentation/)
- [Prometheus官方文档](https://prometheus.io/docs/)

### 技术博客
- [Twitter Engineering Blog](https://blog.twitter.com/engineering/)
- [Netflix Tech Blog](https://netflixtechblog.com/)
- [Uber Engineering Blog](https://eng.uber.com/)

### 开源项目
- [Home Mixer](https://github.com/twitter/home-mixer)
- [Phoenix](https://github.com/twitter/phoenix)
- [Thunder](https://github.com/twitter/thunder)

---

## 更新日志

### 2024年
- ✅ 完成项目总览文档
- ✅ 完成成果总结文档
- ✅ 完成10篇学术论文
- ✅ 完成20篇通俗易懂文章
- ✅ 完成P0级代码实现
- ✅ 完成技术分析报告

---

## 贡献指南

欢迎贡献文档！请遵循以下步骤：

1. Fork 项目
2. 创建特性分支
3. 编写或修改文档
4. 提交更改
5. 创建 Pull Request

---

## 联系方式

- 项目主页: https://github.com/your-repo/x-algorithm
- 问题反馈: https://github.com/your-repo/x-algorithm/issues
- 邮件: your-email@example.com

---

**最后更新**: 2024年
