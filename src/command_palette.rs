use crate::{app::App, model::Dock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action { Minimal, Pet, HoldOpen, Settings, Calendar, FocusToggle, Mute, RefreshWeather, RefreshQuota, Dock(Dock), DismissNotice }

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Entry { Page(usize), Action(Action), Clip(usize) }

#[derive(Clone, Debug, Default)]
pub(crate) struct Palette { pub open: bool, pub query: String, pub selected: usize, pub(crate) focus: bool }

/// 一行结果：entry 用于执行，label/hint 用于显示和匹配。
pub(crate) struct Row { pub entry: Entry, pub label: String, pub hint: String }

pub(crate) const MAX_ROWS: usize = 12;

impl Palette {
    pub(crate) fn open(&mut self) { self.open = true; self.query.clear(); self.selected = 0; self.focus = true; }
    pub(crate) fn close(&mut self) { self.open = false; self.query.clear(); self.selected = 0; self.focus = false; }
    /// 空查询返回前 MAX_ROWS 条（插入顺序）；非空时按 label 再按 hint 做不区分大小写的子串匹配，保持插入顺序。
    pub(crate) fn results(&self, app: &App) -> Vec<Row> {
        let mut rows = Vec::new();
        for page in app.navigation_pages() {
            rows.push(Row { entry: Entry::Page(page), label: app.navigation_page_name(page).to_owned(), hint: crate::tr!("页面", "Page").to_owned() });
        }
        let actions = [Action::Minimal, Action::Pet, Action::HoldOpen, Action::Settings, Action::Calendar, Action::FocusToggle, Action::Mute, Action::RefreshWeather, Action::RefreshQuota, Action::Dock(Dock::Top), Action::Dock(Dock::Bottom), Action::Dock(Dock::Left), Action::Dock(Dock::Right), Action::DismissNotice];
        for action in actions {
            rows.push(Row { entry: Entry::Action(action), label: action_label(action), hint: crate::tr!("操作", "Action").to_owned() });
        }
        for (index, item) in app.clipboard.lock().items.iter().take(20).enumerate() {
            let label: String = item.text.chars().map(|c| if c.is_control() { ' ' } else { c }).take(60).collect();
            rows.push(Row { entry: Entry::Clip(index), label, hint: crate::tr!("剪贴板", "Clipboard").to_owned() });
        }
        let query = self.query.trim().to_lowercase();
        if query.is_empty() { rows.truncate(MAX_ROWS); return rows; }
        rows.into_iter().filter(|row| row.label.to_lowercase().contains(&query) || row.hint.to_lowercase().contains(&query)).take(MAX_ROWS).collect()
    }
    pub(crate) fn move_selection(&mut self, delta: i32, len: usize) {
        if len == 0 { self.selected = 0; return; }
        self.selected = (self.selected as i32 + delta).rem_euclid(len as i32) as usize;
    }
}

fn action_label(action: Action) -> String {
    match action {
        Action::Minimal => format!("{}{}", crate::tr!("极简模式", "Minimal mode"), crate::tr!("：切换", "toggle")),
        Action::Pet => crate::tr!("吉祥物", "Mascot").into(),
        Action::HoldOpen => crate::tr!("保持展开", "Keep expanded").into(),
        Action::Settings => crate::tr!("打开设置", "Open settings").into(),
        Action::Calendar => crate::tr!("打开日程", "Open calendar").into(),
        Action::FocusToggle => crate::tr!("开始／暂停专注", "Start / pause focus").into(),
        Action::Mute => crate::tr!("静音切换", "Toggle mute").into(),
        Action::RefreshWeather => crate::tr!("刷新天气", "Refresh weather").into(),
        Action::RefreshQuota => crate::tr!("刷新 AI 额度", "Refresh AI usage").into(),
        Action::Dock(dock) => crate::tr!("停靠：{}", "Dock: {}"; dock.label()),
        Action::DismissNotice => crate::tr!("关闭当前提醒", "Dismiss current notice").into(),
    }
}
