use global_hotkey::{
    GlobalHotKeyEvent,
    GlobalHotKeyManager,
    HotKeyState, // <-- 新增了 HotKeyState
    hotkey::{Code, HotKey, Modifiers},
};
use std::time::{Duration, Instant};
use tao::event_loop::{ControlFlow, EventLoopBuilder};

fn main() {
    let event_loop = EventLoopBuilder::new().build();
    let manager = GlobalHotKeyManager::new().unwrap();
    let hotkey_alt_q = HotKey::new(Some(Modifiers::ALT), Code::KeyQ);

    manager.register(hotkey_alt_q).unwrap();

    println!("✅ 快捷键服务已启动 (完美单次触发版)！");
    println!("👉 请尝试按下快捷键 [Alt + Q]");

    let receiver = GlobalHotKeyEvent::receiver();

    event_loop.run(move |_event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(50));

        if let Ok(event) = receiver.try_recv() {
            // 【核心修复】：增加了 event.state == HotKeyState::Pressed 的判断
            if event.id == hotkey_alt_q.id() && event.state == HotKeyState::Pressed {
                println!("🎯 捕捉到快捷键 Alt + Q！（仅在按下时触发这一次）");
            }
        }
    });
}
