//! End-to-end verification that the interactive TSX Demo Gallery (`gallery/App.tsx`)
//! compiles against `nsh-oreui` + `nsh-base`, renders cleanly, and executes full demo flows.

use std::path::Path;

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

#[test]
fn gallery_tsx_compiles_and_renders_on_desktop_and_mobile() {
    let sets = vec![nsh_base::registry(), nsh_oreui::registry()];
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("gallery/App.tsx");
    let bundle =
        nsh_testing::compile_tsx(&entry, &sets).expect("gallery/App.tsx failed to compile");

    for os in [Os::Windows, Os::Ios] {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(1160.0), px(780.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ui_sets: vec![nsh_base::registry(), nsh_oreui::registry()],
            ..EngineConfig::new(bundle.clone())
        };
        config.environment.os = os;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
    }
}

#[test]
fn gallery_tsx_click_switches_tab_and_toggles_controls() {
    let sets = vec![nsh_base::registry(), nsh_oreui::registry()];
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("gallery/App.tsx");
    let bundle = nsh_testing::compile_tsx(&entry, &sets).unwrap();
    let mut config = EngineConfig {
        viewport: Viewport::new(px(1160.0), px(780.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ui_sets: vec![nsh_base::registry(), nsh_oreui::registry()],
        ..EngineConfig::new(bundle)
    };
    config.environment.os = Os::Windows;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();

    // Play Hub demo: verify CalloutBanner + ListItem + InputLegend + Realms DetailedCard + Create World dialog.
    assert!(
        app.screen()
            .layout("text:Bedrock 1.27 OreUI 规范已对齐")
            .unwrap()
            .is_some(),
        "CalloutBanner must render on Play Hub"
    );
    assert!(
        app.screen().layout("text:选择 / 确认").unwrap().is_some(),
        "InputLegend with Keycap hints must render at bottom of Gallery"
    );
    let world_card = app.screen().layout("text:新世界").unwrap().unwrap();
    assert!(
        !world_card.clipped,
        "Play Hub world cards must not be clipped!"
    );

    app.press("text:Realms").unwrap();
    app.settle();
    assert!(app.screen().layout("text:加入 Realm").unwrap().is_some());
    assert!(
        app.screen()
            .layout("text:樱花山谷 · 精选模板")
            .unwrap()
            .is_some(),
        "DetailedCard templates must render on Realms tab"
    );

    // Zero Layout Shift verification: "加入 Realm" -> "正在连接..." must keep exact button width/height
    // AND must not shift the neighboring "邀请好友" button horizontally.
    let join_id_before = app
        .screen()
        .press_target("text:加入 Realm")
        .unwrap()
        .unwrap();
    let invite_id_before = app.screen().press_target("text:邀请好友").unwrap().unwrap();
    let nodes_before = app.screen().layout_nodes();
    let join_before = nodes_before
        .iter()
        .find(|n| n.id == join_id_before)
        .unwrap()
        .bounds;
    let invite_before = nodes_before
        .iter()
        .find(|n| n.id == invite_id_before)
        .unwrap()
        .bounds;

    app.press("text:加入 Realm").unwrap();
    app.settle();
    assert!(app.screen().layout("text:正在连接...").unwrap().is_some());

    let join_id_after = app
        .screen()
        .press_target("text:正在连接...")
        .unwrap()
        .unwrap();
    let invite_id_after = app.screen().press_target("text:邀请好友").unwrap().unwrap();
    let nodes_after = app.screen().layout_nodes();
    let join_after = nodes_after
        .iter()
        .find(|n| n.id == join_id_after)
        .unwrap()
        .bounds;
    let invite_after = nodes_after
        .iter()
        .find(|n| n.id == invite_id_after)
        .unwrap()
        .bounds;
    assert!(
        (join_before.size.width.0 - join_after.size.width.0).abs() <= 0.5
            && (join_before.size.height.0 - join_after.size.height.0).abs() <= 0.5,
        "State transition '加入 Realm' -> '正在连接...' must keep identical width & height (before={:.1}x{:.1}, after={:.1}x{:.1})",
        join_before.size.width.0,
        join_before.size.height.0,
        join_after.size.width.0,
        join_after.size.height.0,
    );
    assert!(
        (invite_before.origin.x.0 - invite_after.origin.x.0).abs() <= 0.5,
        "Neighbor '邀请好友' must not shift horizontally on state toggle (before.x={:.1}, after.x={:.1})",
        invite_before.origin.x.0,
        invite_after.origin.x.0,
    );
    app.press("text:正在连接...").unwrap();
    app.settle();

    app.press("text:服务器").unwrap();
    app.settle();

    app.press("text:创建新世界").unwrap();
    app.settle();
    assert!(app.screen().layout("text:立即创建").unwrap().is_some());
    app.press("text:取消").unwrap();
    app.settle();
    app.fast_forward(std::time::Duration::from_millis(200))
        .unwrap();
    app.settle();

    // Switch to World Settings demo: SegmentedControl, TextFieldWithButton, Select, Switch, Checkbox, Radio.
    app.press("text:世界设置").unwrap();
    app.settle();
    assert!(
        app.screen().layout("text:随机种子").unwrap().is_some(),
        "TextFieldWithButton joined action button must render on World Settings"
    );
    app.press("text:随机种子").unwrap();
    app.settle();
    app.press("text:好友的好友").unwrap();
    app.press("text:自动保存").unwrap();
    app.press("text:允许作弊").unwrap();
    app.press("text:教育版特性").unwrap();
    app.settle();
    let trigger_target_id = app.screen().press_target("text:survival").unwrap().unwrap();
    let trigger_bounds = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.id == trigger_target_id)
        .unwrap()
        .bounds;

    app.press("text:survival").unwrap();
    app.settle();
    assert!(
        app.screen().layout("text:creative").unwrap().is_some(),
        "Clicking Select trigger must open dropdown options"
    );

    // Verify Select dropdown matches `preview.html` `.ore-dropdown-list` & Bedrock 1.27 flush focus ring:
    // 1. Trigger outer `nsh_base::button` includes 2pt (`1u`) flush outer focus ring around visible border;
    //    dropdown outer border aligns flush with trigger's visible border (`+2pt`), so MenuItem sits at `+6pt`.
    // 2. Every MenuItem button stretches full inner width (`trigger_visible_width - 8pt` = `trigger.width - 12pt`).
    // 3. Every MenuItem row height matches the Select trigger's inner face height (`trigger_visible_height - 8pt` = `trigger.height - 12pt`).
    let open_nodes = app.screen().layout_nodes();
    let creative_id = app.screen().press_target("text:creative").unwrap().unwrap();
    let creative_bounds = open_nodes
        .iter()
        .find(|n| n.id == creative_id)
        .unwrap()
        .bounds;
    assert!(
        (creative_bounds.origin.x.0 - (trigger_bounds.origin.x.0 + 6.0)).abs() <= 1.0,
        "MenuItem left ({:.1}) must align inside visible trigger border + 4pt ({:.1})",
        creative_bounds.origin.x.0,
        trigger_bounds.origin.x.0 + 6.0
    );
    assert!(
        (creative_bounds.size.width.0 - (trigger_bounds.size.width.0 - 12.0)).abs() <= 1.0,
        "MenuItem width ({:.1}) must span visible trigger inner width ({:.1})",
        creative_bounds.size.width.0,
        trigger_bounds.size.width.0 - 12.0
    );
    assert!(
        (creative_bounds.size.height.0 - (trigger_bounds.size.height.0 - 12.0)).abs() <= 1.0,
        "MenuItem row height ({:.1}) must match Select trigger inner height ({:.1})",
        creative_bounds.size.height.0,
        trigger_bounds.size.height.0 - 12.0
    );
    assert!(
        creative_bounds.origin.y.0 >= trigger_bounds.origin.y.0
            && creative_bounds.origin.y.0 <= trigger_bounds.origin.y.0 + 80.0,
        "Dropdown must cover trigger in-place from top:0 (creative.y={:.1}, trigger.y={:.1})",
        creative_bounds.origin.y.0,
        trigger_bounds.origin.y.0
    );

    app.press("text:creative").unwrap();
    app.settle();
    assert!(
        app.screen().layout("text:adventure").unwrap().is_none(),
        "Selecting an item must close the Select dropdown"
    );
    assert!(
        app.screen().layout("text:creative").unwrap().is_some(),
        "Select trigger must display newly chosen value"
    );

    // Switch to Action Lab demo: click HERO BUTTON and verify counter increments + isLoading zero layout shift.
    app.press("text:动作与状态").unwrap();
    app.settle();
    assert!(app.screen().layout("text:累计点击: 0").unwrap().is_some());
    app.press("text:HERO BUTTON").unwrap();
    app.settle();
    assert!(
        app.screen().layout("text:累计点击: 1").unwrap().is_some(),
        "Clicking HERO BUTTON must increment counter"
    );
    let sm_id = app
        .screen()
        .press_target("text:Small (sm)")
        .unwrap()
        .unwrap();
    let sm_before = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.id == sm_id)
        .unwrap()
        .bounds;
    app.press("text:加载中模拟").unwrap();
    app.settle();
    let sm_after = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.id == sm_id)
        .unwrap()
        .bounds;
    assert!(
        (sm_before.size.width.0 - sm_after.size.width.0).abs() <= 0.5
            && (sm_before.size.height.0 - sm_after.size.height.0).abs() <= 0.5,
        "Button isLoading toggle must not change width or height (before={:.1}x{:.1}, after={:.1}x{:.1})",
        sm_before.size.width.0,
        sm_before.size.height.0,
        sm_after.size.width.0,
        sm_after.size.height.0,
    );
    app.press("text:加载中模拟").unwrap();
    app.settle();

    // Switch to Overlays & Navigation demo: open Friends Drawer, toggle Accordion twice, and confirm delete dialog.
    app.press("text:弹窗与导航").unwrap();
    app.settle();
    assert!(
        app.screen()
            .layout("text:15 Year Party Supplies")
            .unwrap()
            .is_some()
    );
    app.press("text:好友抽屉 (3 在线)").unwrap();
    app.settle();
    assert!(
        app.screen().layout("text:Alex_Builder").unwrap().is_some(),
        "Clicking Friends Drawer button must open slide-over Drawer with ListItem + Avatar"
    );
    app.press("text:关闭抽屉").unwrap();
    app.settle();
    // Drawer plays its 220ms reverse slide-out exit animation before unmounting.
    app.fast_forward(std::time::Duration::from_millis(260))
        .unwrap();
    app.settle();
    assert!(
        app.screen().layout("text:Alex_Builder").unwrap().is_none(),
        "Drawer must unmount cleanly once its 220ms exit slide animation finishes"
    );
    assert!(
        app.screen()
            .layout("text:暂无待处理邀请")
            .unwrap()
            .is_some(),
        "EmptyState inside empty accordion must render"
    );
    app.press("text:打开引导气泡").unwrap();
    app.settle();
    assert!(
        app.screen().layout("text:知道了").unwrap().is_some(),
        "Clicking Bubble trigger must open anchored popover with footer button"
    );
    app.press("text:知道了").unwrap();
    app.settle();
    app.press("text:已拥有").unwrap();
    app.settle();
    app.press("text:已拥有").unwrap();
    app.settle();
    assert!(
        app.screen()
            .layout("text:15 Year Party Supplies")
            .unwrap()
            .is_some(),
        "Accordion content must remain mounted after collapsing and re-expanding!"
    );
    app.press("text:删除世界...").unwrap();
    app.settle();
    // Verify Modal body text renders visibly AND footer buttons stack full-width (1 button per row for gamepad).
    let body_text = app
        .screen()
        .layout("text:此操作将永久移除本地存档与备份文件，无法撤销。按 Esc 键可取消并自动恢复按钮焦点。")
        .unwrap()
        .expect("Dialog lazy body text must be rendered visibly");
    assert!(
        body_text.bounds.size.height.0 > 10.0,
        "Dialog body text must have positive height ({:.1})",
        body_text.bounds.size.height.0
    );
    let confirm_id = app.screen().press_target("text:确认删除").unwrap().unwrap();
    let cancel_id = app.screen().press_target("text:取消").unwrap().unwrap();
    let dlg_nodes = app.screen().layout_nodes();
    let confirm_bounds = dlg_nodes
        .iter()
        .find(|n| n.id == confirm_id)
        .unwrap()
        .bounds;
    let cancel_bounds = dlg_nodes.iter().find(|n| n.id == cancel_id).unwrap().bounds;
    assert!(
        cancel_bounds.origin.y.0 >= confirm_bounds.origin.y.0 + confirm_bounds.size.height.0 - 1.0,
        "Modal footer buttons must stack on separate rows for gamepad navigation (confirm.y={:.1}, h={:.1}, cancel.y={:.1})",
        confirm_bounds.origin.y.0,
        confirm_bounds.size.height.0,
        cancel_bounds.origin.y.0,
    );
    assert!(
        (confirm_bounds.size.width.0 - cancel_bounds.size.width.0).abs() <= 1.0
            && confirm_bounds.size.width.0 >= 360.0,
        "Modal stacked buttons must span full modal inner width (confirm.w={:.1}, cancel.w={:.1})",
        confirm_bounds.size.width.0,
        cancel_bounds.size.width.0,
    );
    app.press("text:确认删除").unwrap();
    app.settle();
    // Dialog plays its 160ms centered scale-down & scrim fade-out exit before unmounting.
    app.fast_forward(std::time::Duration::from_millis(200))
        .unwrap();
    app.settle();
    assert!(
        app.screen()
            .layout("text:确认删除世界？")
            .unwrap()
            .is_none(),
        "Dialog must unmount cleanly once its 160ms exit animation finishes"
    );

    // Re-open Dialog a 2nd time AFTER full unmount to verify lazy children & description still render cleanly.
    app.press("text:删除世界...").unwrap();
    app.settle();
    assert!(
        app.screen()
            .layout("text:此操作将永久移除本地存档与备份文件，无法撤销。按 Esc 键可取消并自动恢复按钮焦点。")
            .unwrap()
            .is_some(),
        "Dialog lazy body text must remain visible when reopened a second time"
    );
    app.press("text:取消").unwrap();
    app.settle();
    app.fast_forward(std::time::Duration::from_millis(200))
        .unwrap();
    app.settle();

    // Verify official Bedrock Achievement Detail Dialog (start header + leading + split footer).
    app.press("text:成就详情弹窗").unwrap();
    app.settle();
    assert!(
        app.screen().layout("text:出击时间到！").unwrap().is_some(),
        "Achievement detail modal body must render"
    );
    assert!(
        app.screen().layout("text:玩家分数").unwrap().is_some(),
        "Achievement detail modal split metadata footer must render"
    );
    app.press("text:设为进行中").unwrap();
    app.settle();
    app.fast_forward(std::time::Duration::from_millis(200))
        .unwrap();
    app.settle();

    // Verify official Bedrock Headerless Promo Dialog (no header bar, centered CTA).
    app.press("text:宣传弹窗 (无顶栏)").unwrap();
    app.settle();
    assert!(
        app.screen()
            .layout("text:Marketplace Pass 订阅现已推出！")
            .unwrap()
            .is_some(),
        "Headerless promo modal content must render"
    );
    app.press("text:了解更多").unwrap();
    app.settle();
    app.fast_forward(std::time::Duration::from_millis(200))
        .unwrap();
    app.settle();

    // Switch to Feedback & Data demo: verify ProgressBar, Rating, and DescriptionList/StatItem render.
    app.press("text:反馈与数据").unwrap();
    app.settle();
    assert!(
        app.screen()
            .layout("text:正在下载材质包… 59%")
            .unwrap()
            .is_some()
    );
    assert!(
        app.screen().layout("text:玩家分数").unwrap().is_some()
            && app.screen().layout("text:G 10").unwrap().is_some(),
        "DescriptionList & StatItem must render metadata rows"
    );
    assert!(
        app.screen()
            .layout("text:当前评分: 4.0 ★")
            .unwrap()
            .is_some(),
        "Rating component must render with initial score"
    );
    for btn_sel in ["text:-15%", "text:+15%", "text:重置"] {
        let b = app.screen().layout(btn_sel).unwrap().unwrap();
        let right = b.bounds.origin.x.0 + b.bounds.size.width.0;
        assert!(
            right <= 1160.0,
            "{btn_sel} overflows viewport right edge ({right:.1} > 1160.0)"
        );
    }
    app.press("text:+15%").unwrap();
    app.settle();
    assert!(
        app.screen()
            .layout("text:正在下载材质包… 74%")
            .unwrap()
            .is_some()
    );
}

#[test]
fn gallery_hit_targets_cover_rendered_controls() {
    let sets = vec![nsh_base::registry(), nsh_oreui::registry()];
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("gallery/App.tsx");
    let bundle = nsh_testing::compile_tsx(&entry, &sets).unwrap();
    let mut config = EngineConfig {
        viewport: Viewport::new(px(1160.0), px(780.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ui_sets: vec![nsh_base::registry(), nsh_oreui::registry()],
        ..EngineConfig::new(bundle)
    };
    config.environment.os = Os::Windows;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();

    let nodes = app.screen().layout_nodes();
    for sel in [
        "text:开始游戏",
        "text:世界设置",
        "text:动作与状态",
        "text:世界",
        "text:Realms",
        "text:服务器",
        "text:创建新世界",
        "text:导入世界",
        "text:PLAY NOW",
        "text:DUNGEONS",
    ] {
        let text_layout = app.screen().layout(sel).unwrap().unwrap();
        let target_id = app.screen().press_target(sel).unwrap();
        let target_node = target_id.and_then(|id| nodes.iter().find(|n| n.id == id));
        let tb = text_layout.bounds;
        let target = target_node.unwrap_or_else(|| panic!("Missing press_target for {sel}"));
        let cx = tb.origin.x.0 + tb.size.width.0 * 0.5;
        let cy = tb.origin.y.0 + tb.size.height.0 * 0.5;
        let rb = target.bounds;
        assert!(
            cx >= rb.origin.x.0
                && cx <= rb.origin.x.0 + rb.size.width.0
                && cy >= rb.origin.y.0
                && cy <= rb.origin.y.0 + rb.size.height.0,
            "{sel} text center ({cx:.1},{cy:.1}) is outside its press_target bounds ({:.1},{:.1},{:.1}x{:.1})",
            rb.origin.x.0,
            rb.origin.y.0,
            rb.size.width.0,
            rb.size.height.0,
        );
    }
}
