use crate::types::{DeviceProfile, RegistrationResult};
use rand::Rng;
use serde_json::Value;
use opencv::{
    prelude::*,
    videoio::{self, VideoCapture, CAP_ANY},
    core::{Mat, Point, Scalar, Size, Vector, BORDER_DEFAULT, AlgorithmHint},
    imgproc,
    highgui,
};
use std::sync::{Arc};
use parking_lot::Mutex;

// ============================================
// IoTtalk Device Configuration
// ============================================
// ServerURL: https://class.iottalk.tw
// MQTT_broker: iot.iottalk.tw
// MQTT_port: 8883
// MQTT_encryption: true
// MQTT_User: iottalk
// MQTT_PW: iottalk2023
// device_model: Dummy_Device
// IDF_list: ['Dummy_Sensor']
// ODF_list: ['Dummy_Control']
// exec_interval: 1 second
// 
// Dummy_Sensor 格式: [手勢值, 0]
// 手勢值:
//   1 = 手往上揮 (Hand swipe up)
//   0 = 手往下揮 (Hand swipe down)
// ============================================

/// User configuration structure
#[derive(Debug, Clone)]
pub struct SaConfig {
    pub server_url: Option<String>,
    pub mqtt_broker: Option<String>,
    pub mqtt_port: u16,
    pub mqtt_encryption: bool,
    pub mqtt_user: Option<String>,
    pub mqtt_pw: Option<String>,
    pub device_model: String,
    pub device_name: Option<String>,
    pub device_id: Option<String>,
    pub idf_list: Vec<String>,
    pub odf_list: Vec<String>,
    pub exec_interval: u64,
}

impl Default for SaConfig {
    fn default() -> Self {
        Self {
            server_url: Some("https://class.iottalk.tw".to_string()),
            mqtt_broker: Some("iot.iottalk.tw".to_string()),
            mqtt_port: 8883,
            mqtt_encryption: true,
            mqtt_user: Some("iottalk".to_string()),
            mqtt_pw: Some("iottalk2023".to_string()),
            device_model: "Dummy_Device".to_string(),
            device_name: None,
            device_id: None,
            idf_list: vec!["Dummy_Sensor".to_string()],
            odf_list: vec!["Dummy_Control".to_string()],
            exec_interval: 1,
        }
    }
}

impl SaConfig {
    pub fn to_profile(&self) -> DeviceProfile {
        let mut df_list = self.idf_list.clone();
        df_list.extend(self.odf_list.clone());

        DeviceProfile {
            dm_name: self.device_model.clone(),
            d_name: self.device_name.clone(),
            u_name: None,
            is_sim: Some(false),
            df_list,
            mqtt_enable: if self.mqtt_broker.is_some() {
                Some(true)
            } else {
                None
            },
        }
    }
}

/// Trait for defining device-specific functionality
pub trait SpecializedApp: Send + Sync {
    /// Called when device registers successfully
    fn on_register(&self, result: &RegistrationResult) {
        println!("Device name: {}", result.d_name);
        // Default implementation - users can override
    }

    /// Input Device Feature function - returns sensor data
    /// Return None if no data to send
    fn idf_function(&self, idf_name: &str) -> Option<Value>;

    /// Output Device Feature function - receives control data
    fn odf_function(&self, odf_name: &str, data: Value);
}

/// Gesture Detector Device Implementation with OpenCV
/// 使用 OpenCV 的手勢偵測裝置
pub struct GestureDetector {
    camera: Arc<Mutex<Option<VideoCapture>>>,
    prev_frame_gray: Arc<Mutex<Option<Mat>>>,
    last_gesture_time: Arc<Mutex<std::time::Instant>>,
    gesture_cooldown: std::time::Duration,
    motion_threshold: f64,
}

impl GestureDetector {
    pub fn new() -> Self {
        println!("\n📹 正在初始化攝像頭...");
        println!("📹 Initializing camera...\n");
        
        let camera = Arc::new(Mutex::new(Self::init_camera()));
        
        if camera.lock().is_some() {
            println!("✅ 攝像頭初始化成功！");
            println!("✅ Camera initialized successfully!\n");
            println!("💡 提示：在攝像頭前向上或向下揮手");
            println!("💡 Tip: Wave your hand up or down in front of the camera\n");
        } else {
            println!("⚠️  無法開啟攝像頭，將使用模擬模式");
            println!("⚠️  Cannot open camera, using simulation mode\n");
        }
        
        Self {
            camera,
            prev_frame_gray: Arc::new(Mutex::new(None)),
            last_gesture_time: Arc::new(Mutex::new(std::time::Instant::now())),
            gesture_cooldown: std::time::Duration::from_secs(2),
            motion_threshold: 25.0,
        }
    }

    /// 初始化攝像頭
    fn init_camera() -> Option<VideoCapture> {
        match VideoCapture::new(0, CAP_ANY) {
            Ok(mut cam) => {
                if cam.is_opened().unwrap_or(false) {
                    // 設定解析度
                    let _ = cam.set(videoio::CAP_PROP_FRAME_WIDTH, 640.0);
                    let _ = cam.set(videoio::CAP_PROP_FRAME_HEIGHT, 480.0);
                    Some(cam)
                } else {
                    None
                }
            }
            Err(e) => {
                eprintln!("❌ 開啟攝像頭失敗: {}", e);
                None
            }
        }
    }

    /// 使用 OpenCV 偵測手勢
    fn detect_gesture(&self) -> Option<i32> {
        // 檢查冷卻時間
        {
            let last_time = self.last_gesture_time.lock();
            let now = std::time::Instant::now();
            if now.duration_since(*last_time) < self.gesture_cooldown {
                return None;
            }
        }

        let mut camera_guard = self.camera.lock();
        if camera_guard.is_none() {
            // 如果沒有攝像頭，使用模擬模式
            return self.detect_gesture_simulated();
        }

        let camera = camera_guard.as_mut().unwrap();
        
        // 讀取畫面
        let mut frame = Mat::default();
        match camera.read(&mut frame) {
            Ok(true) if !frame.empty() => {
                // 轉換為灰階
                let mut gray = Mat::default();
                if imgproc::cvt_color(&frame, &mut gray, imgproc::COLOR_BGR2GRAY, 0, AlgorithmHint::ALGO_HINT_DEFAULT).is_err() {
                    return None;
                }

                // 高斯模糊以減少噪音
                let mut blurred = Mat::default();
                if imgproc::gaussian_blur(
                    &gray,
                    &mut blurred,
                    Size::new(21, 21),
                    0.0,
                    0.0,
                    BORDER_DEFAULT,
                    AlgorithmHint::ALGO_HINT_DEFAULT,
                ).is_err() {
                    return None;
                }

                let gesture = {
                    let mut prev_guard = self.prev_frame_gray.lock();
                    
                    if let Some(prev_frame) = prev_guard.as_ref() {
                        // 計算畫面差異
                        let mut frame_delta = Mat::default();
                        if opencv::core::absdiff(prev_frame, &blurred, &mut frame_delta).is_err() {
                            *prev_guard = Some(blurred);
                            return None;
                        }

                        // 二值化
                        let mut thresh = Mat::default();
                        if imgproc::threshold(
                            &frame_delta,
                            &mut thresh,
                            self.motion_threshold,
                            255.0,
                            imgproc::THRESH_BINARY,
                        ).is_err() {
                            *prev_guard = Some(blurred);
                            return None;
                        }

                        // 膨脹以填補空洞
                        let kernel = imgproc::get_structuring_element(
                            imgproc::MORPH_RECT,
                            Size::new(10, 10),
                            Point::new(-1, -1),
                        ).ok()?;
                        
                        let mut dilated = Mat::default();
                        if imgproc::dilate(
                            &thresh,
                            &mut dilated,
                            &kernel,
                            Point::new(-1, -1),
                            2,
                            BORDER_DEFAULT,
                            imgproc::morphology_default_border_value().ok()?,
                        ).is_err() {
                            *prev_guard = Some(blurred);
                            return None;
                        }

                        // 尋找輪廓
                        let mut contours = Vector::<Vector<Point>>::new();
                        if imgproc::find_contours(
                            &dilated,
                            &mut contours,
                            imgproc::RETR_EXTERNAL,
                            imgproc::CHAIN_APPROX_SIMPLE,
                            Point::new(0, 0),
                        ).is_err() {
                            *prev_guard = Some(blurred);
                            return None;
                        }

                        // 分析運動方向
                        let gesture_result = self.analyze_motion(&contours, &frame);
                        
                        *prev_guard = Some(blurred);
                        gesture_result
                    } else {
                        // 第一幀，保存後返回
                        *prev_guard = Some(blurred);
                        None
                    }
                };

                // 顯示畫面（可選）
                let _ = highgui::imshow("Gesture Detection - 手勢偵測", &frame);
                let _ = highgui::wait_key(1);

                gesture
            }
            _ => None,
        }
    }

    /// 分析運動方向
    fn analyze_motion(&self, contours: &Vector<Vector<Point>>, frame: &Mat) -> Option<i32> {
        if contours.is_empty() {
            return None;
        }

        // 找到最大的輪廓（假設是手）
        let mut max_area = 0.0;
        let mut max_contour_idx = 0;
        
        for (idx, contour) in contours.iter().enumerate() {
            let area = imgproc::contour_area(&contour, false).unwrap_or(0.0);
            if area > max_area {
                max_area = area;
                max_contour_idx = idx;
            }
        }

        // 如果面積太小，忽略（可能是噪音）
        if max_area < 3000.0 {
            return None;
        }

        // 獲取最大輪廓的質心
        if let Ok(contour) = contours.get(max_contour_idx) {
            if let Ok(moments) = imgproc::moments(&contour, false) {
                if moments.m00 == 0.0 {
                    return None;
                }

                let cx = (moments.m10 / moments.m00) as i32;
                let cy = (moments.m01 / moments.m00) as i32;

                // 在畫面上繪製偵測結果
                let mut display_frame = frame.clone();
                let _ = imgproc::circle(
                    &mut display_frame,
                    Point::new(cx, cy),
                    10,
                    Scalar::new(0.0, 255.0, 0.0, 0.0),
                    -1,
                    imgproc::LINE_8,
                    0,
                );

                // 判斷位置（上半部或下半部）
                let frame_height = frame.rows();
                let middle_y = frame_height / 2;

                let gesture = if cy < middle_y - 80 {
                    // 手在上半部 = 向上揮
                    let _ = imgproc::put_text(
                        &mut display_frame,
                        "UP (1)",
                        Point::new(10, 30),
                        imgproc::FONT_HERSHEY_SIMPLEX,
                        1.0,
                        Scalar::new(0.0, 255.0, 0.0, 0.0),
                        2,
                        imgproc::LINE_8,
                        false,
                    );
                    Some(1)
                } else if cy > middle_y + 80 {
                    // 手在下半部 = 向下揮
                    let _ = imgproc::put_text(
                        &mut display_frame,
                        "DOWN (0)",
                        Point::new(10, 30),
                        imgproc::FONT_HERSHEY_SIMPLEX,
                        1.0,
                        Scalar::new(0.0, 0.0, 255.0, 0.0),
                        2,
                        imgproc::LINE_8,
                        false,
                    );
                    Some(0)
                } else {
                    None
                };

                let _ = highgui::imshow("Gesture Detection - 手勢偵測", &display_frame);

                if let Some(g) = gesture {
                    // 更新最後偵測時間
                    let mut last_time = self.last_gesture_time.lock();
                    *last_time = std::time::Instant::now();
                    
                    match g {
                        1 => println!("🔼 偵測到：手往上揮 (Hand swipe UP) 📹"),
                        0 => println!("🔽 偵測到：手往下揮 (Hand swipe DOWN) 📹"),
                        _ => {}
                    }
                }

                return gesture;
            }
        }

        None
    }

    /// 模擬模式（當沒有攝像頭時使用）
    fn detect_gesture_simulated(&self) -> Option<i32> {
        let mut last_time = self.last_gesture_time.lock();
        let now = std::time::Instant::now();
        
        if now.duration_since(*last_time).as_secs() >= 3 {
            *last_time = now;
            let mut rng = rand::thread_rng();
            let gesture = rng.gen_range(0..=1);
            
            match gesture {
                1 => {
                    println!("🔼 偵測到：手往上揮 (Hand swipe UP) 🤖 [模擬]");
                    Some(1)
                }
                0 => {
                    println!("🔽 偵測到：手往下揮 (Hand swipe DOWN) 🤖 [模擬]");
                    Some(0)
                }
                _ => None,
            }
        } else {
            None
        }
    }
}

impl Drop for GestureDetector {
    fn drop(&mut self) {
        // 關閉攝像頭和視窗
        if let Some(mut cam) = self.camera.lock().take() {
            let _ = cam.release();
        }
        let _ = highgui::destroy_all_windows();
    }
}

impl Default for GestureDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl SpecializedApp for GestureDetector {
    fn idf_function(&self, idf_name: &str) -> Option<Value> {
        match idf_name {
            "Dummy_Sensor" => {
                // 偵測手勢並以 Dummy_Sensor 格式傳送 [手勢值, 0]
                if let Some(gesture) = self.detect_gesture() {
                    Some(serde_json::json!([gesture, 0]))
                } else {
                    None // 沒有偵測到新手勢，不傳送資料
                }
            }
            _ => None,
        }
    }

    fn odf_function(&self, odf_name: &str, data: Value) {
        match odf_name {
            "Dummy_Control" => {
                // 接收控制訊號（可選）
                println!("📥 收到控制訊號: {}", data);
            }
            _ => {}
        }
    }

    fn on_register(&self, result: &RegistrationResult) {
        println!("\n╔═════════════════════════════════════════════════╗");
        println!("║    📹 OpenCV 手勢偵測裝置已註冊              ║");
        println!("║    OpenCV Gesture Detector Registered        ║");
        println!("╠═════════════════════════════════════════════════╣");
        println!("║ 裝置名稱: {:<37} ║", result.d_name);
        println!("║ 伺服器: {:<39} ║", result.server);
        println!("║ 裝置模型: Dummy_Device (使用現有模型)         ║");
        println!("║ 資料特徵: Dummy_Sensor [手勢, 0]              ║");
        println!("╠═════════════════════════════════════════════════╣");
        println!("║ 使用方式:                                       ║");
        println!("║   📹 在攝像頭前揮手                             ║");
        println!("║   👆 手放在畫面上半部 → 送出 [1, 0] (向上)    ║");
        println!("║   👇 手放在畫面下半部 → 送出 [0, 0] (向下)    ║");
        println!("╠═════════════════════════════════════════════════╣");
        println!("║ 技術說明:                                       ║");
        println!("║   • 使用運動偵測追蹤手部                        ║");
        println!("║   • 根據手的位置判斷方向                        ║");
        println!("║   • 冷卻時間 2 秒避免重複偵測                   ║");
        println!("║   • 會顯示攝像頭視窗                            ║");
        println!("╠═════════════════════════════════════════════════╣");
        println!("║ 資料格式:                                       ║");
        println!("║   [1, 0] = 手往上揮 👆 (Hand swipe UP)        ║");
        println!("║   [0, 0] = 手往下揮 👇 (Hand swipe DOWN)      ║");
        println!("╚═════════════════════════════════════════════════╝");
        println!("\n🚀 開始偵測手勢... (Starting gesture detection...)");
        println!("🎥 攝像頭視窗已開啟，您可以看到即時畫面");
        println!("💡 使用現有的 Dummy_Device 模型來傳送手勢資料\n");
    }
}

/// Legacy Dummy Device - 保留供參考
/// Dummy Device implementation (kept for reference)
pub struct DummyDevice;

impl SpecializedApp for DummyDevice {
    fn idf_function(&self, idf_name: &str) -> Option<Value> {
        match idf_name {
            "Dummy_Sensor" => {
                let mut rng = rand::thread_rng();
                let val1 = rng.gen_range(0..=100);
                let val2 = rng.gen_range(0..=100);
                Some(serde_json::json!([val1, val2]))
            }
            _ => None,
        }
    }

    fn odf_function(&self, odf_name: &str, data: Value) {
        match odf_name {
            "Dummy_Control" => {
                if let Some(array) = data.as_array() {
                    if let Some(first) = array.first() {
                        println!("{}", first);
                    }
                } else {
                    println!("{}", data);
                }
            }
            _ => {}
        }
    }

    fn on_register(&self, result: &RegistrationResult) {
        println!("Device name: {}", result.d_name);
    }
}

/// Helper function to sanitize DF names (replace - with _)
pub fn df_func_name(df_name: &str) -> String {
    df_name.replace('-', "_")
}

