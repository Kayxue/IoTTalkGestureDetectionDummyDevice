# 📹 OpenCV 手勢偵測裝置 (OpenCV Gesture Detector Device)

## 📱 裝置說明

這個裝置使用 **OpenCV 0.97.2** 和電腦鏡頭進行**真實的手勢偵測**，並將結果傳送到 IoTtalk 伺服器。

### 手勢類型
- **1** = 手往上揮 👆 (Hand swipe UP) - 手在畫面上半部
- **0** = 手往下揮 👇 (Hand swipe DOWN) - 手在畫面下半部

### 技術特色
- ✅ 使用電腦鏡頭即時偵測
- ✅ 運動偵測演算法
- ✅ 視覺化介面（可看到攝像頭畫面）
- ✅ 2秒冷卻時間避免重複偵測
- ✅ 自動降級到模擬模式（如果沒有鏡頭）

## 🔧 配置說明 (在 `src/sa.rs` 中)

```rust
device_model: "GestureDetector"
IDF_list: ["Gesture"]
ODF_list: []
exec_interval: 1 秒
```

### 伺服器設定
- **ServerURL**: `https://class.iottalk.tw`
- **MQTT_broker**: `iot.iottalk.tw`
- **MQTT_port**: `8883` (使用 TLS 加密)

## 🚀 執行方式

### 方法 1: 直接執行
```bash
cd /Users/kay/Desktop/dummy_device/Dummy_Device_IoTtalk_v1_rust
cargo run --release --bin dai
```

### 方法 2: 執行編譯好的二進制檔
```bash
./target/release/dai
```

### 方法 3: 使用 Agent 監控（推薦用於生產環境）
```bash
export SERVER_URL="https://class.iottalk.tw"
cargo run --release --bin agent
```

## 📊 運作方式

### OpenCV 實時偵測
使用 OpenCV 進行**真實的手勢偵測**：

1. **攝像頭初始化**
   - 自動開啟預設攝像頭（索引 0）
   - 設定解析度為 640x480

2. **運動偵測演算法**
   - 將畫面轉為灰階
   - 使用高斯模糊降噪
   - 計算與前一幀的差異
   - 二值化處理
   - 膨脹操作填補空洞
   - 尋找輪廓

3. **手勢判斷**
   - 找出最大輪廓（假設為手）
   - 計算質心位置
   - 判斷在畫面上半部 → 輸出 1（向上）
   - 判斷在畫面下半部 → 輸出 0（向下）

4. **視覺化反饋**
   - 顯示攝像頭即時畫面
   - 在手的位置繪製綠點
   - 顯示偵測到的手勢（UP/DOWN）

### 備援模式
如果攝像頭無法開啟，會自動切換到**模擬模式**：
- 每 3 秒隨機產生一個手勢
- 仍可正常與 IoTtalk 伺服器通訊

### 輸出範例
```
📹 正在初始化攝像頭...
📹 Initializing camera...

✅ 攝像頭初始化成功！
✅ Camera initialized successfully!

💡 提示：在攝像頭前向上或向下揮手
💡 Tip: Wave your hand up or down in front of the camera

[2025-12-17 19:00:00] Create control threading
[2025-12-17 19:00:00] Register successfully. https://class.iottalk.tw

╔═════════════════════════════════════════════════╗
║    📹 OpenCV 手勢偵測裝置已註冊              ║
║    OpenCV Gesture Detector Registered        ║
╠═════════════════════════════════════════════════╣
║ 裝置名稱: 68bd.GestureDetector               ║
║ 伺服器: https://class.iottalk.tw             ║
╠═════════════════════════════════════════════════╣
║ 使用方式:                                       ║
║   📹 在攝像頭前揮手                             ║
║   👆 手放在畫面上半部 → 送出 1 (向上)          ║
║   👇 手放在畫面下半部 → 送出 0 (向下)          ║
╠═════════════════════════════════════════════════╣
║ 技術說明:                                       ║
║   • 使用運動偵測追蹤手部                        ║
║   • 根據手的位置判斷方向                        ║
║   • 冷卻時間 2 秒避免重複偵測                   ║
║   • 會顯示攝像頭視窗                            ║
╠═════════════════════════════════════════════════╣
║ 手勢說明:                                       ║
║   1 = 手往上揮 👆 (Hand swipe UP)              ║
║   0 = 手往下揮 👇 (Hand swipe DOWN)            ║
╚═════════════════════════════════════════════════╝

🚀 開始偵測手勢... (Starting gesture detection...)
🎥 攝像頭視窗已開啟，您可以看到即時畫面

🔼 偵測到：手往上揮 (Hand swipe UP) 📹
🔽 偵測到：手往下揮 (Hand swipe DOWN) 📹
🔼 偵測到：手往上揮 (Hand swipe UP) 📹
...
```

您會看到一個視窗顯示攝像頭畫面，並在偵測到手勢時：
- 在手的位置顯示綠色圓點
- 在畫面左上角顯示 "UP (1)" 或 "DOWN (0)"

## ⚙️ 系統需求

### macOS
OpenCV 需要先安裝（如果尚未安裝）：

```bash
# 使用 Homebrew 安裝 OpenCV
brew install opencv

# 或使用 MacPorts
sudo port install opencv4
```

### Linux (Ubuntu/Debian)
```bash
sudo apt-get update
sudo apt-get install libopencv-dev clang libclang-dev
```

### Windows
```bash
# 使用 chocolatey
choco install opencv

# 或下載預編譯版本
# https://opencv.org/releases/
```

## 🎮 使用技巧

### 獲得最佳偵測效果：

1. **光線充足**
   - 確保環境光線良好
   - 避免背光

2. **手勢清晰**
   - 在攝像頭前緩慢揮手
   - 手放在畫面上半部（向上）或下半部（向下）
   - 保持手勢至少 0.5 秒

3. **背景簡單**
   - 最好有單色背景
   - 避免背景有大量移動物體

4. **調整參數**（進階）
   - 修改 `motion_threshold` (預設 25.0)
   - 修改最小面積閾值（預設 3000.0）
   - 調整冷卻時間（預設 2 秒）

## 🔧 進階客製化

### 調整偵測參數

在 `src/sa.rs` 的 `GestureDetector::new()` 中：

```rust
Self {
    camera,
    prev_frame_gray: Arc::new(Mutex::new(None)),
    last_gesture_time: Arc::new(Mutex::new(std::time::Instant::now())),
    gesture_cooldown: std::time::Duration::from_secs(2),  // 冷卻時間
    motion_threshold: 25.0,  // 運動偵測閾值（越小越敏感）
}
```

### 調整面積閾值

在 `analyze_motion()` 函數中：

```rust
// 如果面積太小，忽略（可能是噪音）
if max_area < 3000.0 {  // 調整這個值
    return None;
}
```

### 調整判斷區域

在 `analyze_motion()` 函數中：

```rust
let gesture = if cy < middle_y - 80 {  // 調整 80 這個值
    Some(1)  // 向上
} else if cy > middle_y + 80 {  // 調整 80 這個值
    Some(0)  // 向下
} else {
    None  // 中間區域不判斷
}
```

## 📝 程式碼結構

```
src/sa.rs
├── SaConfig (配置)
│   └── default() - 裝置設定
├── GestureDetector (手勢偵測裝置)
│   ├── new() - 建立新實例
│   ├── detect_gesture() - 偵測手勢 (⭐ 在這裡接入真實偵測)
│   ├── idf_function() - 傳送手勢資料
│   ├── odf_function() - 接收控制 (未使用)
│   └── on_register() - 註冊完成時的回調
└── SpecializedApp trait - 裝置介面
```

## 🎯 IoTtalk 伺服器設定

在 IoTtalk 網頁介面中：

1. 確保有 `GestureDetector` 裝置模型
2. 該模型需要有 `Gesture` 輸入特徵 (IDF)
3. 執行此程式後，裝置會自動註冊

## 🛠️ 除錯

### 查看詳細日誌
```bash
RUST_LOG=debug cargo run --release --bin dai
```

### 常見問題

**Q: 裝置無法註冊？**
- 檢查網路連線
- 確認伺服器 URL 正確
- 確認伺服器上有 `GestureDetector` 裝置模型

**Q: MQTT 連線失敗？**
- 檢查 MQTT broker 地址
- 確認使用 port 8883 (TLS)
- 檢查帳號密碼

**Q: 想改成 HTTP 模式？**
在 `src/sa.rs` 中設定：
```rust
mqtt_broker: None,  // 設為 None 就會使用 HTTP
```

## 📚 更多資訊

- 詳細說明: `README.md`
- 快速開始: `QUICKSTART.md`
- Python 比較: `COMPARISON.md`

## 🤝 客製化

要客製化裝置行為，請修改：
- `src/sa.rs` - 裝置配置和邏輯
- `src/bin/dai.rs` - 主程式入口

---

**建立日期**: 2025-12-17  
**版本**: 2.0.0  
**狀態**: ✅ 已完成 OpenCV 真實偵測實作  
**OpenCV 版本**: 0.97.2

