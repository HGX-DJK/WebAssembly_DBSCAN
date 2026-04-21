use crate::error::ErrorCode;
use hdbscan::{Hdbscan, HdbscanHyperParams};
use kiddo::{KdTree, SquaredEuclidean};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize)]
pub struct ClusteringResult {
    pub labels: Vec<i32>,
    pub num_clusters: usize,
    pub num_noise: usize,
    pub cluster_sizes: HashMap<i32, usize>,
}

const UNVISITED: i32 = -1;
const NOISE: i32 = -2;

/// 案件坐标解析：保持原始经纬度，不进行归一化
fn parse_incident_coordinates(
    csv_data: &[u8],
    lng_field: &str,
    lat_field: &str,
) -> Result<Vec<[f64; 2]>, ErrorCode> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_reader(csv_data);

    let headers = reader.headers().map_err(|_| ErrorCode::InvalidBuffer)?;
    
    let lng_idx = headers.iter().position(|h| h.eq_ignore_ascii_case(lng_field))
        .ok_or(ErrorCode::InvalidFieldMapping)?;
    let lat_idx = headers.iter().position(|h| h.eq_ignore_ascii_case(lat_field))
        .ok_or(ErrorCode::InvalidFieldMapping)?;

    let mut coords = Vec::new();
    for result in reader.records() {
        let record = result.map_err(|_| ErrorCode::ClusteringFailed)?;
        let lng: f64 = record.get(lng_idx).and_then(|s| s.parse().ok()).unwrap_or(0.0);
        let lat: f64 = record.get(lat_idx).and_then(|s| s.parse().ok()).unwrap_or(0.0);
        
        // 过滤掉经纬度为 0 的非法数据（常见于脏数据）
        if lng.abs() > 0.0001 && lat.abs() > 0.0001 {
            coords.push([lng, lat]);
        }
    }
    Ok(coords)
}

/// 地理空间投影近似（针对城市级分析）
/// 为了使用 KD-Tree 的欧式距离搜索，我们将经纬度近似转换为以“公里”为单位的平面坐标
/// 这种方法在城市尺度（<100km）下精度极高，且计算极快
fn project_to_km(coords: &[[f64; 2]]) -> Vec<[f64; 2]> {
    if coords.is_empty() { return vec![]; }
    
    // 以数据集的中心点作为投影原点
    let center_lat = coords.iter().map(|c| c[1]).sum::<f64>() / coords.len() as f64;
    
    // 纬度 1 度约等于 111 公里
    // 经度 1 度约等于 111 * cos(lat) 公里
    let lat_km_per_degree = 111.32;
    let lng_km_per_degree = 111.32 * (center_lat.to_radians().cos());

    coords.iter().map(|c| {
        [
            c[0] * lng_km_per_degree, // X轴: 经度转公里
            c[1] * lat_km_per_degree  // Y轴: 纬度转公里
        ]
    }).collect()
}

/// 高性能 DBSCAN 核心
fn dbscan_urban(projected_coords: &[[f64; 2]], epsilon_km: f64, min_points: usize) -> Vec<i32> {
    let n = projected_coords.len();
    let mut labels = vec![UNVISITED; n];
    let mut cluster_id = 0i32;

    let mut tree: KdTree<f64, 2> = KdTree::with_capacity(n);
    for (idx, pos) in projected_coords.iter().enumerate() {
        tree.add(pos, idx as u64);
    }

    let eps_sq = epsilon_km * epsilon_km;
    let mut in_queue = vec![false; n]; // 防止种子重复进入队列的位图

    for i in 0..n {
        if labels[i] != UNVISITED { continue; }

        let neighbors: Vec<usize> = tree
            .within_unsorted::<SquaredEuclidean>(&projected_coords[i], eps_sq)
            .iter()
            .map(|item| item.item as usize)
            .collect();

        if neighbors.len() < min_points {
            labels[i] = NOISE;
        } else {
            // 扩展集群
            labels[i] = cluster_id;
            let mut queue = neighbors;
            for &idx in &queue { in_queue[idx] = true; }

            let mut head = 0;
            while head < queue.len() {
                let current_idx = queue[head];
                head += 1;

                if labels[current_idx] == NOISE { labels[current_idx] = cluster_id; }
                if labels[current_idx] != UNVISITED { continue; }

                labels[current_idx] = cluster_id;
                
                let next_neighbors: Vec<usize> = tree
                    .within_unsorted::<SquaredEuclidean>(&projected_coords[current_idx], eps_sq)
                    .iter()
                    .map(|item| item.item as usize)
                    .collect();

                if next_neighbors.len() >= min_points {
                    for n_idx in next_neighbors {
                        if !in_queue[n_idx] {
                            in_queue[n_idx] = true;
                            queue.push(n_idx);
                        }
                    }
                }
            }
            cluster_id += 1;
        }
    }
    labels
}
 
/// 案件聚类主函数
pub fn cluster_csv(
    csv_data: &[u8],
    lng_field: &str,
    lat_field: &str,
    min_cluster_size: usize,
    min_samples: Option<usize>,
    epsilon_km: Option<f64>,
) -> Result<ClusteringResult, ErrorCode> {
    // 1. 解析
    let raw_coords = parse_incident_coordinates(csv_data, lng_field, lat_field)?;
    
    // 2. 投影（解决经纬度扭曲问题，使距离单位变为公里）
    let projected = project_to_km(&raw_coords);

    // 3. 聚类
    let samples = min_samples.unwrap_or(5);
    let mut labels = match epsilon_km {
        Some(eps) => dbscan_urban(&projected, eps, samples),
        None => {
            // 使用 HDBSCAN
            let data: Vec<Vec<f64>> = projected.iter().map(|&c| c.to_vec()).collect();
            let config = HdbscanHyperParams::builder()
                .min_cluster_size(min_cluster_size)
                .min_samples(samples)
                .build();
            
            let clusterer = Hdbscan::new(&data, config);
            let result = clusterer.cluster().map_err(|_| ErrorCode::ClusteringFailed)?;
            result.into_iter().map(|l| l as i32).collect()
        }
    };

    // 4. 统计并过滤
    let mut cluster_sizes = HashMap::new();
    for &l in &labels {
        if l >= 0 {
            *cluster_sizes.entry(l).or_insert(0) += 1;
        }
    }

    // 过滤掉小于 min_cluster_size 的聚类，并重新分配 ID 以保证 ID 连续
    let mut old_to_new_id = HashMap::new();
    let mut final_cluster_sizes = HashMap::new();
    let mut next_new_id = 0;

    // 排序 old_id 以保证结果的稳定性
    let mut sorted_old_ids: Vec<_> = cluster_sizes.keys().collect();
    sorted_old_ids.sort();

    for &&old_id in &sorted_old_ids {
        let &size = cluster_sizes.get(&old_id).unwrap();
        if size >= min_cluster_size {
            old_to_new_id.insert(old_id, next_new_id);
            final_cluster_sizes.insert(next_new_id, size);
            next_new_id += 1;
        }
    }

    let mut num_noise = 0;
    for label in labels.iter_mut() {
        if *label >= 0 {
            if let Some(&new_id) = old_to_new_id.get(label) {
                *label = new_id;
            } else {
                *label = NOISE;
                num_noise += 1;
            }
        } else {
            num_noise += 1;
        }
    }

    Ok(ClusteringResult {
        labels,
        num_clusters: next_new_id as usize,
        num_noise,
        cluster_sizes: final_cluster_sizes,
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cluster_csv_filtering() {
        let csv_data = b"lng,lat\n120.0,30.0\n120.001,30.001\n120.002,30.002\n121.0,31.0\n121.001,31.001";
        // Two clusters potential: 
        // 1. [120.0, 30.0], [120.001, 30.001], [120.002, 30.002] (size 3)
        // 2. [121.0, 31.0], [121.001, 31.001] (size 2)

        // Case 1: min_cluster_size = 3
        let result = cluster_csv(csv_data, "lng", "lat", 3, Some(2), Some(1.0)).unwrap();
        assert_eq!(result.num_clusters, 1);
        assert_eq!(result.cluster_sizes.get(&0), Some(&3));
        
        // Case 2: min_cluster_size = 2
        let result = cluster_csv(csv_data, "lng", "lat", 2, Some(2), Some(1.0)).unwrap();
        assert_eq!(result.num_clusters, 2);
        assert_eq!(result.cluster_sizes.get(&0), Some(&3));
        assert_eq!(result.cluster_sizes.get(&1), Some(&2));
    }

    #[test]
    fn test_hdbscan_logic() {
        let csv_data = b"lng,lat\n120.0,30.0\n120.001,30.001\n120.002,30.002\n121.0,31.0\n121.001,31.001";
        
        // When epsilon is None, it should use HDBSCAN
        // min_cluster_size=2, min_samples=2
        let result = cluster_csv(csv_data, "lng", "lat", 2, Some(2), None).unwrap();
        
        // HDBSCAN should find at least the larger cluster if parameters are right
        assert!(result.num_clusters >= 1);
        assert!(result.labels.len() == 5);
    }
}

