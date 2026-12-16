use eframe::egui;
use crate::db::Store;
use crate::model::{Priority, Task};
use chrono::{Local, NaiveDateTime, TimeZone};
use notify_rust::Notification;

#[derive(PartialEq)]
enum Page { Overview, Tasks, Projects, Finance, Payments }

pub struct TeokyApp {
    store: Store,
    tasks: Vec<Task>,
    page: Page,
    new_title: String,
    new_project: String,
    new_priority: Priority,
    new_due: String,
    show_completed: bool,
    filter_project: String,
    error: Option<String>,
    editing_task: Option<Task>,
    edit_title: String,
    edit_project: String,
    edit_priority: Priority,
    edit_due: String,
    projects: Vec<(String, String)>,
    project_name: String,
    project_description: String,
    editing_project: Option<String>,
    finance_kind: String,
    finance_amount: String,
    finance_category: String,
    finance_note: String,
    editing_transaction: Option<String>,
    edit_finance_kind: String,
    edit_finance_amount: String,
    edit_finance_category: String,
    edit_finance_note: String,
    finance_month: String,
    transactions: Vec<(String, String, f64, String, String, String)>,
    recurring: Vec<(String, String, f64, String, String, String, String, bool, Option<String>)>,
    payment_title: String,
    payment_amount: String,
    payment_category: String,
    payment_note: String,
    payment_due: String,
    payment_cadence: String,
    dock_expanded: bool,
    #[cfg(target_os = "windows")]
    desktop_capture: crate::desktop_capture::DesktopCapture,
    #[cfg(target_os = "windows")]
    desktop_scene: std::sync::Arc<std::sync::Mutex<crate::liquid_glass_renderer::SceneState>>,
    #[cfg(target_os = "windows")]
    glass_renderer: std::sync::Arc<crate::liquid_glass_renderer::RendererState>,
    #[cfg(target_os = "windows")]
    liquid_glass_enabled: bool,
    #[cfg(target_os = "windows")]
    glass_settings: crate::glass::LiquidGlassSettings,
    #[cfg(target_os = "windows")]
    native_d3d11: Option<crate::native_d3d11::NativeD3D11>,
    #[cfg(target_os = "windows")]
    native_d3d11_status: String,
}

impl TeokyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_style(&cc.egui_ctx);
        let store = Store::open().expect("Не удалось открыть локальную базу TEOKY");
        let tasks = store.list_tasks().unwrap_or_default();
        let projects = store.list_projects().unwrap_or_default();
        let transactions = store.list_transactions().unwrap_or_default();
        let recurring = store.list_recurring_payments().unwrap_or_default();
        #[cfg(target_os = "windows")]
        let desktop_capture = crate::desktop_capture::DesktopCapture::start();
        #[cfg(target_os = "windows")]
        let desktop_scene = std::sync::Arc::new(std::sync::Mutex::new(crate::liquid_glass_renderer::SceneState::default()));
        #[cfg(target_os = "windows")]
        let glass_renderer = std::sync::Arc::new(crate::liquid_glass_renderer::RendererState::default());
        #[cfg(target_os = "windows")]
        let (native_d3d11, native_d3d11_status) = match crate::native_d3d11::NativeD3D11::initialize() {
            Ok(renderer) => (Some(renderer), "D3D11 · HLSL READY".to_string()),
            Err(error) => (None, format!("D3D11 · {}", error)),
        };
        Self {
            store, tasks, page: Page::Overview, new_title: String::new(),
            new_project: String::new(), new_priority: Priority::Normal, new_due: String::new(),
            show_completed: false, filter_project: String::new(), error: None,
            editing_task: None, edit_title: String::new(), edit_project: String::new(),
            edit_priority: Priority::Normal, edit_due: String::new(),
            projects, project_name: String::new(), project_description: String::new(), editing_project: None,
            finance_kind: "Расход".into(), finance_amount: String::new(),
            finance_category: String::new(), finance_note: String::new(), transactions, recurring,
            editing_transaction: None, edit_finance_kind: "Расход".into(),
            edit_finance_amount: String::new(), edit_finance_category: String::new(),
            edit_finance_note: String::new(),
            finance_month: Local::now().format("%Y-%m").to_string(),
            payment_title: String::new(), payment_amount: String::new(),
            payment_category: String::new(), payment_note: String::new(),
            payment_due: Local::now().date_naive().format("%Y-%m-%d").to_string(),
            payment_cadence: "monthly".into(),
            dock_expanded: false,
            #[cfg(target_os = "windows")]
            desktop_capture,
            #[cfg(target_os = "windows")]
            desktop_scene,
            #[cfg(target_os = "windows")]
            glass_renderer,
            #[cfg(target_os = "windows")]
            liquid_glass_enabled: false,
            #[cfg(target_os = "windows")]
            glass_settings: crate::glass::LiquidGlassSettings::default(),
            #[cfg(target_os = "windows")]
            native_d3d11,
            #[cfg(target_os = "windows")]
            native_d3d11_status,
        }
    }

    #[cfg(target_os = "windows")]
    fn update_desktop_scene(&mut self, ctx: &egui::Context) {
        while let Ok(frame) = self.desktop_capture.try_recv() {
            if let Ok(mut scene) = self.desktop_scene.lock() {
                scene.latest = Some(std::sync::Arc::new(frame.clone()));
            }
            // Capture runs independently; request repaint while the live material is enabled.
            if self.liquid_glass_enabled {
                if let Some(renderer) = self.native_d3d11.as_mut() {
                    let settings = self.glass_settings;
                    let _ = renderer.create_shared_surface(frame.width as u32, frame.height as u32);
                    let values = [settings.lens, settings.radius, settings.lod, settings.bezier,
                        settings.brightness, settings.saturation, settings.chroma, settings.veil,
                        settings.specular, settings.shadow, settings.bulge];
                    if let Err(error) = renderer.render_scene(&frame.rgba, frame.width as u32, frame.height as u32, values) {
                        self.native_d3d11_status = format!("D3D11 render: {}", error);
                    } else {
                        match renderer.readback_rgba(frame.width as u32, frame.height as u32) {
                            Ok(rgba) => {
                                let mut processed = frame.clone();
                                processed.rgba = rgba;
                                processed.d3d11_processed = true;
                                if let Ok(mut scene) = self.desktop_scene.lock() {
                                    scene.latest = Some(std::sync::Arc::new(processed));
                                }
                                self.native_d3d11_status = "D3D11 · HLSL OUTPUT PRESENTED".into();
                            }
                            Err(error) => self.native_d3d11_status = format!("D3D11 readback: {}", error),
                        }
                    }
                }
                ctx.request_repaint();
            }
        }
    }

    fn reload(&mut self) {
        match self.store.list_tasks() {
            Ok(tasks) => self.tasks = tasks,
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn add_task(&mut self) {
        if self.new_title.trim().is_empty() { return; }
        let due = if self.new_due.trim().is_empty() { None } else {
            match NaiveDateTime::parse_from_str(self.new_due.trim(), "%Y-%m-%d %H:%M") {
                Ok(value) => match Local.from_local_datetime(&value).single() {
                    Some(local) => Some(local.to_rfc3339()),
                    None => { self.error = Some("Не удалось определить местное время дедлайна".into()); return; }
                },
                Err(_) => { self.error = Some("Дедлайн укажи в формате ГГГГ-ММ-ДД ЧЧ:ММ".into()); return; }
            }
        };
        match self.store.add_task(&self.new_title, &self.new_project, self.new_priority, due.as_deref()) {
            Ok(()) => {
                self.new_title.clear(); self.new_project.clear(); self.new_due.clear();
                self.new_priority = Priority::Normal; self.reload();
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("◈").size(25.0).color(egui::Color32::from_rgb(220, 224, 232)));
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("TEOKY").size(17.0).strong().color(egui::Color32::WHITE));
                ui.label(egui::RichText::new("CONTROL CENTER").size(9.0).color(egui::Color32::from_gray(145)));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new("● LOCAL").size(10.0).color(egui::Color32::from_rgb(110, 190, 145)));
                #[cfg(target_os = "windows")]
                ui.label(egui::RichText::new(if self.native_d3d11.is_some() { "● D3D11 READY" } else { "○ D3D11 OFF" }).size(9.0).color(egui::Color32::from_gray(155))).on_hover_text(&self.native_d3d11_status);
                #[cfg(target_os = "windows")]
                {
                    ui.separator();
                    if ui.small_button(if self.liquid_glass_enabled { "Стекло: ВКЛ" } else { "Стекло: ВЫКЛ" }).clicked() {
                        self.liquid_glass_enabled = !self.liquid_glass_enabled;
                        self.desktop_capture.set_enabled(self.liquid_glass_enabled);
                        if !self.liquid_glass_enabled {
                            if let Ok(mut scene) = self.desktop_scene.lock() { scene.latest = None; }
                        }
                    }
                }
            });
        });
        ui.add_space(12.0);
        ui.separator();
        #[cfg(target_os = "windows")]
        egui::CollapsingHeader::new("НАСТРОЙКИ СТЕКЛА")
            .default_open(false)
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Материал Liquid Glass").size(11.0).color(egui::Color32::from_gray(155)));
                ui.add(egui::Slider::new(&mut self.glass_settings.refraction, 0.0..=1.0).text("Преломление"));
                ui.add(egui::Slider::new(&mut self.glass_settings.blur_radius, 0.0..=8.0).text("Размытие"));
                ui.add(egui::Slider::new(&mut self.glass_settings.tint_strength, 0.0..=1.0).text("Тонировка"));
                ui.add(egui::Slider::new(&mut self.glass_settings.rim_strength, 0.0..=2.0).text("Кромка"));
                ui.add(egui::Slider::new(&mut self.glass_settings.ior, 0.0..=0.15).text("Оптическая кривизна"));
                ui.separator();
                ui.label(egui::RichText::new("Дополнительные параметры материала").size(10.0).color(egui::Color32::from_gray(145)));
                ui.add(egui::Slider::new(&mut self.glass_settings.lens, 0.0..=1.0).text("Lens / линза"));
                ui.add(egui::Slider::new(&mut self.glass_settings.radius, 0.0..=64.0).text("Radius / радиус"));
                ui.add(egui::Slider::new(&mut self.glass_settings.lod, 0.0..=4.0).text("LOD / детализация"));
                ui.add(egui::Slider::new(&mut self.glass_settings.bezier, 0.0..=1.0).text("Bezier / форма края"));
                ui.add(egui::Slider::new(&mut self.glass_settings.brightness, 0.0..=2.0).text("Brightness / яркость"));
                ui.add(egui::Slider::new(&mut self.glass_settings.saturation, 0.0..=2.0).text("Saturation / насыщенность"));
                ui.add(egui::Slider::new(&mut self.glass_settings.chroma, 0.0..=1.0).text("Chroma / хроматизм"));
                ui.add(egui::Slider::new(&mut self.glass_settings.veil, 0.0..=1.0).text("Veil / вуаль"));
                ui.add(egui::Slider::new(&mut self.glass_settings.specular, 0.0..=2.0).text("Specular / блик"));
                ui.add(egui::Slider::new(&mut self.glass_settings.shadow, 0.0..=1.0).text("Shadow / тень"));
                ui.add(egui::Slider::new(&mut self.glass_settings.bulge, 0.0..=1.0).text("Bulge / выпуклость"));
                self.glass_settings.clamp();
                self.glass_renderer.set_settings(self.glass_settings);
            });
    }

    fn nav(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (label, page) in [
                ("Обзор", Page::Overview), ("Задачи", Page::Tasks),
                ("Проекты", Page::Projects), ("Финансы", Page::Finance), ("Платежи", Page::Payments)
            ] {
                let selected = self.page == page;
                if ui.selectable_label(selected, label).clicked() { self.page = page; }
            }
        });
        ui.add_space(10.0);
    }

    fn overview(&mut self, ui: &mut egui::Ui) {
        let open = self.tasks.iter().filter(|t| !t.done).count();
        let done = self.tasks.iter().filter(|t| t.done).count();
        let overdue = self.tasks.iter().filter(|t| !t.done && t.due_at.as_ref()
            .and_then(|v| chrono::DateTime::parse_from_rfc3339(v).ok())
            .map(|v| v.with_timezone(&Local) < Local::now()).unwrap_or(false)).count();
        ui.label(egui::RichText::new("ТВОЯ ПАНЕЛЬ УПРАВЛЕНИЯ").size(10.0).color(egui::Color32::from_gray(145)));
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Держим фокус.").size(27.0).strong().color(egui::Color32::WHITE));
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            stat_card(ui, "АКТИВНЫЕ", &open.to_string(), egui::Color32::from_rgb(205, 210, 220));
            stat_card(ui, "ПРОСРОЧЕНО", &overdue.to_string(), egui::Color32::from_rgb(205, 190, 190));
            stat_card(ui, "ЗАВЕРШЕНО", &done.to_string(), egui::Color32::from_rgb(175, 184, 196));
        });
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Ближайшие дела").strong().size(16.0).color(egui::Color32::WHITE));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Все задачи →").clicked() { self.page = Page::Tasks; }
            });
        });
        ui.add_space(8.0);
        let tasks: Vec<Task> = self.tasks.iter().filter(|t| !t.done).take(4).cloned().collect();
        if tasks.is_empty() {
            empty_state(ui, "Пока всё чисто", "Добавь задачу — она появится здесь.");
        } else {
            for task in tasks { task_row(ui, &task); }
        }
    }

    fn tasks_page(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("ЗАДАЧИ").size(10.0).color(egui::Color32::from_gray(145)));
        ui.label(egui::RichText::new("Не теряем важное.").size(24.0).strong().color(egui::Color32::WHITE));
        ui.add_space(12.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label(egui::RichText::new("НОВАЯ ЗАДАЧА").size(10.0).color(egui::Color32::from_gray(155)));
            ui.add_space(5.0);
            ui.add(egui::TextEdit::singleline(&mut self.new_title).hint_text("Что нужно сделать?").desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("new_task_project")
                    .selected_text(if self.new_project.is_empty() { "Без проекта" } else { self.new_project.as_str() })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.new_project, String::new(), "Без проекта");
                        for (name, _) in &self.projects {
                            ui.selectable_value(&mut self.new_project, name.clone(), name);
                        }
                    });
                egui::ComboBox::from_id_salt("priority").selected_text(self.new_priority.label()).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.new_priority, Priority::Low, "Низкий");
                    ui.selectable_value(&mut self.new_priority, Priority::Normal, "Обычный");
                    ui.selectable_value(&mut self.new_priority, Priority::High, "Высокий");
                    ui.selectable_value(&mut self.new_priority, Priority::Urgent, "Срочно");
                });
            });
            ui.add(egui::TextEdit::singleline(&mut self.new_due).hint_text("Дедлайн: 2026-12-22 18:00 (необязательно)").desired_width(f32::INFINITY));
            let add = ui.add_sized([ui.available_width(), 34.0], egui::Button::new(egui::RichText::new("+  Добавить задачу").strong()));
            if add.clicked() { self.add_task(); }
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.show_completed, "Показывать выполненные");
            egui::ComboBox::from_id_salt("task_project_filter")
                .selected_text(if self.filter_project.is_empty() { "Все проекты" } else { self.filter_project.as_str() })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.filter_project, String::new(), "Все проекты");
                    for (name, _) in &self.projects {
                        ui.selectable_value(&mut self.filter_project, name.clone(), name);
                    }
                });
        });
        ui.add_space(4.0);

        let tasks = self.tasks.clone();
        let show_completed = self.show_completed;
        let filter_project = self.filter_project.clone();
        for task in tasks.iter().filter(|t| (show_completed || !t.done)
            && (filter_project.is_empty() || t.project == filter_project)) {
            ui.horizontal(|ui| {
                let mut checked = task.done;
                if ui.checkbox(&mut checked, "").changed() {
                    if let Err(e) = self.store.set_done(&task.id, checked) { self.error = Some(e.to_string()); }
                    self.reload();
                }
                ui.vertical(|ui| {
                    let color = if task.done { egui::Color32::from_gray(120) } else { egui::Color32::WHITE };
                    ui.label(if task.done { egui::RichText::new(&task.title).color(color).strikethrough() } else { egui::RichText::new(&task.title).color(color) });
                    let mut subtitle = if task.project.is_empty() { task.priority.label().to_string() } else { format!("{} · {}", task.project, task.priority.label()) };
                    if let Some(due) = &task.due_at {
                        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(due) { subtitle.push_str(&format!(" · до {}", dt.with_timezone(&Local).format("%d.%m %H:%M"))); }
                    }
                    ui.label(egui::RichText::new(subtitle).size(10.0).color(task.priority.color()));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Изменить").clicked() { self.begin_edit(task); }
                    if ui.small_button("×").clicked() {
                        if let Err(e) = self.store.delete_task(&task.id) { self.error = Some(e.to_string()); }
                        self.reload();
                    }
                });
            });
            ui.separator();
        }
    }

    fn begin_edit(&mut self, task: &Task) {
        self.editing_task = Some(task.clone());
        self.edit_title = task.title.clone();
        self.edit_project = task.project.clone();
        self.edit_priority = task.priority;
        self.edit_due = task.due_at.as_deref()
            .and_then(|v| chrono::DateTime::parse_from_rfc3339(v).ok())
            .map(|v| v.with_timezone(&Local).format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default();
    }

    fn save_edit(&mut self) {
        let Some(task) = self.editing_task.clone() else { return; };
        if self.edit_title.trim().is_empty() {
            self.error = Some("Название задачи не может быть пустым".into());
            return;
        }
        let due = if self.edit_due.trim().is_empty() { None } else {
            match NaiveDateTime::parse_from_str(self.edit_due.trim(), "%Y-%m-%d %H:%M") {
                Ok(value) => match Local.from_local_datetime(&value).single() {
                    Some(local) => Some(local.to_rfc3339()),
                    None => { self.error = Some("Не удалось определить местное время дедлайна".into()); return; }
                },
                Err(_) => { self.error = Some("Дедлайн укажи в формате ГГГГ-ММ-ДД ЧЧ:ММ".into()); return; }
            }
        };
        match self.store.update_task(&task.id, &self.edit_title, &self.edit_project, self.edit_priority, due.as_deref()) {
            Ok(()) => { self.editing_task = None; self.reload(); }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn check_due_notifications(&mut self) {
        let now = Local::now();
        for task in self.tasks.iter().filter(|t| !t.done) {
            let Some(due_raw) = &task.due_at else { continue; };
            let Ok(due) = chrono::DateTime::parse_from_rfc3339(due_raw) else { continue; };
            if due.with_timezone(&Local) > now { continue; }
            let should_notify = task.last_notified_at.as_ref().and_then(|v| chrono::DateTime::parse_from_rfc3339(v).ok())
                .map(|last| now.signed_duration_since(last.with_timezone(&Local)).num_minutes() >= 60).unwrap_or(true);
            if should_notify {
                let body = format!("{}{}", task.title, if task.project.is_empty() { String::new() } else { format!(" · {}", task.project) });
                if Notification::new().summary("TEOKY · задача просрочена").body(&body).show().is_ok() {
                    let _ = self.store.mark_notified(&task.id, &now.to_rfc3339());
                }
            }
        }
        self.check_recurring_payment_notifications();
        self.reload();
    }

    fn check_recurring_payment_notifications(&mut self) {
        let today = Local::now().date_naive();
        let now = Local::now();
        for (id, title, amount, _category, _note, due_raw, _cadence, active, last_notified) in self.recurring.clone() {
            if !active { continue; }
            let Ok(due) = chrono::NaiveDate::parse_from_str(&due_raw, "%Y-%m-%d") else { continue; };
            let days_left = (due - today).num_days();
            if days_left > 3 { continue; }

            let can_notify = last_notified.as_ref()
                .and_then(|v| chrono::DateTime::parse_from_rfc3339(v).ok())
                .map(|last| now.signed_duration_since(last.with_timezone(&Local)).num_hours() >= 24)
                .unwrap_or(true);
            if !can_notify { continue; }

            let (summary, body) = if days_left < 0 {
                ("TEOKY · платёж просрочен".to_string(),
                 format!("{title} · {amount:.2} ₽ · просрочка {} дн.", days_left.abs()))
            } else if days_left == 0 {
                ("TEOKY · платёж сегодня".to_string(), format!("{title} · {amount:.2} ₽"))
            } else {
                ("TEOKY · скоро платёж".to_string(), format!("{title} · {amount:.2} ₽ · через {days_left} дн."))
            };
            if Notification::new().summary(&summary).body(&body).show().is_ok() {
                let _ = self.store.mark_recurring_notified(&id, &now.to_rfc3339());
            }
        }
        // Refresh persisted notification timestamps so the same reminder is not
        // emitted again on every UI timer tick.
        self.reload_recurring();
    }

    fn projects_page(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("ПРОЕКТЫ").size(10.0).color(egui::Color32::from_gray(145)));
        ui.label(egui::RichText::new("Управление направлениями.").size(24.0).strong().color(egui::Color32::WHITE));
        ui.add_space(12.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label("НОВЫЙ ПРОЕКТ");
            ui.text_edit_singleline(&mut self.project_name);
            ui.text_edit_singleline(&mut self.project_description);
            if ui.button("+ Создать проект").clicked() {
                if self.project_name.trim().is_empty() {
                    self.error = Some("Укажи название проекта".into());
                } else {
                    match self.store.add_project(&self.project_name, &self.project_description) {
                        Ok(()) => { self.project_name.clear(); self.project_description.clear(); self.reload_projects(); }
                        Err(e) => self.error = Some(format!("Не удалось создать проект: {e}")),
                    }
                }
            }
        });
        ui.add_space(10.0);
        let projects = self.projects.clone();
        if projects.is_empty() { empty_state(ui, "Проектов пока нет", "Создай проект выше — его можно будет назначать задачам."); }
        for (name, description) in projects {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(&name).strong().color(egui::Color32::WHITE));
                        ui.label(egui::RichText::new(&description).size(10.0).color(egui::Color32::from_gray(145)));
                        let count = self.tasks.iter().filter(|t| t.project == name && !t.done).count();
                        ui.label(egui::RichText::new(format!("Активных задач: {count}")).size(10.0).color(egui::Color32::from_gray(130)));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Удалить").clicked() {
                            if let Err(e) = self.store.delete_project(&name) { self.error = Some(e.to_string()); }
                            self.reload_projects(); self.reload();
                        }
                        if ui.small_button("Изменить").clicked() {
                            self.editing_project = Some(name.clone());
                            self.project_name = name.clone();
                            self.project_description = description.clone();
                        }
                    });
                });
            });
        }
        if self.editing_project.is_some() {
            ui.add_space(8.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.label("РЕДАКТИРОВАНИЕ ПРОЕКТА");
                ui.text_edit_singleline(&mut self.project_name);
                ui.text_edit_singleline(&mut self.project_description);
                ui.horizontal(|ui| {
                    if ui.button("Сохранить").clicked() {
                        let old = self.editing_project.clone().unwrap();
                        match self.store.update_project(&old, &self.project_name, &self.project_description) {
                            Ok(()) => { self.editing_project = None; self.project_name.clear(); self.project_description.clear(); self.reload_projects(); self.reload(); }
                            Err(e) => self.error = Some(format!("Не удалось обновить проект: {e}")),
                        }
                    }
                    if ui.button("Отмена").clicked() { self.editing_project = None; self.project_name.clear(); self.project_description.clear(); }
                });
            });
        }
    }

    fn reload_projects(&mut self) {
        match self.store.list_projects() {
            Ok(items) => self.projects = items,
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn finance_page(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("ФИНАНСЫ").size(10.0).color(egui::Color32::from_gray(145)));
        ui.label(egui::RichText::new("Доходы и расходы.").size(24.0).strong().color(egui::Color32::WHITE));
        ui.add_space(12.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label("НОВАЯ ОПЕРАЦИЯ");
            egui::ComboBox::from_id_salt("finance_kind").selected_text(&self.finance_kind).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.finance_kind, "Расход".into(), "Расход");
                ui.selectable_value(&mut self.finance_kind, "Доход".into(), "Доход");
            });
            ui.text_edit_singleline(&mut self.finance_amount).on_hover_text("Сумма в рублях");
            ui.text_edit_singleline(&mut self.finance_category).on_hover_text("Категория");
            ui.text_edit_singleline(&mut self.finance_note).on_hover_text("Комментарий");
            if ui.button("+ Добавить операцию").clicked() {
                match self.finance_amount.trim().replace(',', ".").parse::<f64>() {
                    Ok(amount) if amount > 0.0 => {
                        let kind = if self.finance_kind == "Доход" { "income" } else { "expense" };
                        match self.store.add_transaction(kind, amount, &self.finance_category, &self.finance_note) {
                            Ok(()) => { self.finance_amount.clear(); self.finance_category.clear(); self.finance_note.clear(); self.reload_transactions(); }
                            Err(e) => self.error = Some(e.to_string()),
                        }
                    }
                    _ => self.error = Some("Введи корректную сумму больше нуля".into()),
                }
            }
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label("Месяц:");
            ui.text_edit_singleline(&mut self.finance_month).on_hover_text("Формат ГГГГ-ММ");
            if ui.small_button("Текущий").clicked() { self.finance_month = Local::now().format("%Y-%m").to_string(); }
        });
        let entries: Vec<_> = self.transactions.iter()
            .filter(|x| x.5.get(..7) == Some(self.finance_month.as_str()))
            .cloned().collect();
        let income: f64 = entries.iter().filter(|x| x.1 == "income").map(|x| x.2).sum();
        let expense: f64 = entries.iter().filter(|x| x.1 == "expense").map(|x| x.2).sum();
        ui.horizontal(|ui| {
            stat_card(ui, "ДОХОДЫ ЗА МЕСЯЦ", &format!("{income:.2} ₽"), egui::Color32::from_gray(220));
            stat_card(ui, "РАСХОДЫ ЗА МЕСЯЦ", &format!("{expense:.2} ₽"), egui::Color32::from_gray(185));
        });
        ui.label(egui::RichText::new(format!("Баланс за месяц: {:.2} ₽", income - expense)).strong().color(egui::Color32::WHITE));
        ui.add_space(8.0);
        let no_entries = entries.is_empty();
        for (id, kind, amount, category, note, date) in entries {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        let label = if kind == "income" { "Доход" } else { "Расход" };
                        ui.label(egui::RichText::new(format!("{label}: {amount:.2} ₽")).strong().color(egui::Color32::WHITE));
                        ui.label(egui::RichText::new(format!("{} · {}", category, note)).size(10.0).color(egui::Color32::from_gray(145)));
                        ui.label(egui::RichText::new(date).size(9.0).color(egui::Color32::from_gray(120)));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Удалить").clicked() {
                            if let Err(e) = self.store.delete_transaction(&id) { self.error = Some(e.to_string()); }
                            self.reload_transactions();
                        }
                        if ui.small_button("Изменить").clicked() {
                            self.editing_transaction = Some(id.clone());
                            self.edit_finance_kind = if kind == "income" { "Доход".into() } else { "Расход".into() };
                            self.edit_finance_amount = amount.to_string();
                            self.edit_finance_category = category.clone();
                            self.edit_finance_note = note.clone();
                        }
                    });
                });
            });
        }
        if no_entries { empty_state(ui, "Операций за этот месяц нет", "Добавь доход или расход либо выбери другой месяц."); }
    }

    fn reload_recurring(&mut self) {
        match self.store.list_recurring_payments() {
            Ok(items) => self.recurring = items,
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn payments_page(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("РЕГУЛЯРНЫЕ ПЛАТЕЖИ").size(10.0).color(egui::Color32::from_gray(145)));
        ui.label(egui::RichText::new("Не пропускаем обязательные платежи.").size(23.0).strong().color(egui::Color32::WHITE));
        ui.add_space(10.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label("НОВЫЙ ПЛАТЁЖ");
            ui.add(egui::TextEdit::singleline(&mut self.payment_title).hint_text("Например, кредит или аренда").desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.payment_amount).hint_text("Сумма ₽").desired_width(100.0));
                ui.add(egui::TextEdit::singleline(&mut self.payment_category).hint_text("Категория").desired_width(130.0));
            });
            ui.add(egui::TextEdit::singleline(&mut self.payment_note).hint_text("Комментарий (необязательно)").desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                ui.label("Следующая дата:");
                ui.add(egui::TextEdit::singleline(&mut self.payment_due).desired_width(115.0));
                egui::ComboBox::from_id_salt("payment_cadence").selected_text(
                    if self.payment_cadence == "weekly" { "Каждую неделю" } else { "Каждый месяц" }
                ).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.payment_cadence, "monthly".into(), "Каждый месяц");
                    ui.selectable_value(&mut self.payment_cadence, "weekly".into(), "Каждую неделю");
                });
            });
            ui.label(egui::RichText::new("Дата в формате ГГГГ-ММ-ДД. Платёж не списывается автоматически.").size(10.0).color(egui::Color32::from_gray(140)));
            if ui.button("+ Добавить регулярный платёж").clicked() {
                let amount = self.payment_amount.trim().replace(',', ".").parse::<f64>();
                let valid_date = chrono::NaiveDate::parse_from_str(self.payment_due.trim(), "%Y-%m-%d").is_ok();
                match amount {
                    Ok(value) if value > 0.0 && !self.payment_title.trim().is_empty() && valid_date => {
                        match self.store.add_recurring_payment(&self.payment_title, value, &self.payment_category, &self.payment_note, &self.payment_due, &self.payment_cadence) {
                            Ok(()) => {
                                self.payment_title.clear(); self.payment_amount.clear();
                                self.payment_category.clear(); self.payment_note.clear();
                                self.reload_recurring();
                            }
                            Err(e) => self.error = Some(e.to_string()),
                        }
                    }
                    _ => self.error = Some("Проверь название, сумму и дату платежа (ГГГГ-ММ-ДД)".into()),
                }
            }
        });
        ui.add_space(10.0);
        let payments = self.recurring.clone();
        if payments.is_empty() {
            empty_state(ui, "Регулярных платежей пока нет", "Добавь кредит, аренду или другую повторяющуюся оплату.");
        }
        for (id, title, amount, category, note, due, cadence, active, _last_notified) in payments {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(&title).strong().color(if active { egui::Color32::WHITE } else { egui::Color32::GRAY }));
                        let parsed_due = chrono::NaiveDate::parse_from_str(&due, "%Y-%m-%d").ok();
                        let today = Local::now().date_naive();
                        let status = if !active { "Приостановлен".to_string() }
                            else if let Some(date) = parsed_due {
                                let delta = (date - today).num_days();
                                if delta < 0 { format!("Просрочен на {} дн.", delta.abs()) }
                                else if delta == 0 { "Оплатить сегодня".into() }
                                else if delta <= 3 { format!("Через {delta} дн.") }
                                else { format!("Следующая дата: {due}") }
                            } else { format!("Дата: {due}") };
                        ui.label(egui::RichText::new(format!("{amount:.2} ₽ · {} · {status}", if cadence == "weekly" { "еженедельно" } else { "ежемесячно" })).size(11.0).color(if active && parsed_due.map(|d| d < today).unwrap_or(false) { egui::Color32::from_rgb(220, 170, 170) } else { egui::Color32::from_gray(170) }));
                        ui.label(egui::RichText::new(format!("{}{}", category, if note.is_empty() { String::new() } else { format!(" · {note}") })).size(10.0).color(egui::Color32::from_gray(135)));
                    });
                });
                ui.horizontal(|ui| {
                    if active && ui.button("Оплачено").clicked() {
                        let current = chrono::NaiveDate::parse_from_str(&due, "%Y-%m-%d");
                        match current {
                            Ok(date) => {
                                let next = if cadence == "weekly" {
                                    date.checked_add_signed(chrono::Duration::days(7))
                                } else {
                                    date.checked_add_months(chrono::Months::new(1))
                                };
                                if let Some(next_date) = next {
                                    match self.store.complete_recurring_payment(&id, &next_date.format("%Y-%m-%d").to_string(), &title, amount, &category, &note) {
                                        Ok(()) => { self.reload_recurring(); self.reload_transactions(); }
                                        Err(e) => self.error = Some(e.to_string()),
                                    }
                                } else { self.error = Some("Не удалось рассчитать следующую дату".into()); }
                            }
                            Err(_) => self.error = Some("В базе указана некорректная дата платежа".into()),
                        }
                    }
                    if ui.small_button(if active { "Приостановить" } else { "Возобновить" }).clicked() {
                        if let Err(e) = self.store.set_recurring_active(&id, !active) { self.error = Some(e.to_string()); }
                        self.reload_recurring();
                    }
                    if ui.small_button("Удалить").clicked() {
                        if let Err(e) = self.store.delete_recurring_payment(&id) { self.error = Some(e.to_string()); }
                        self.reload_recurring();
                    }
                });
            });
        }
    }

    fn reload_transactions(&mut self) {
        match self.store.list_transactions() {
            Ok(items) => self.transactions = items,
            Err(e) => self.error = Some(e.to_string()),
        }
    }

}

impl eframe::App for TeokyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(target_os = "windows")]
        apply_native_glass_backdrop();
        if ctx.input(|i| i.time) % 30.0 < 0.3 { self.check_due_notifications(); }
        // The old screenshot/readback renderer is deliberately disconnected.
        // It caused multi-second frame latency and displayed a flipped desktop image.
        if !self.dock_expanded {
            egui::CentralPanel::default()
                .frame(egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(19, 23, 31, 218))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(190, 210, 235, 70)))
                    .corner_radius(egui::CornerRadius::same(26))
                    .inner_margin(egui::Margin::symmetric(22, 14)))
                .show(ctx, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.label(egui::RichText::new("◈ TEOKY").size(19.0).strong().color(egui::Color32::WHITE));
                        ui.separator();
                        let active = self.tasks.iter().filter(|t| !t.done).count();
                        let overdue = self.tasks.iter().filter(|t| !t.done && t.due_at.as_ref()
                            .and_then(|v| chrono::DateTime::parse_from_rfc3339(v).ok())
                            .map(|v| v.with_timezone(&Local) < Local::now()).unwrap_or(false)).count();
                        ui.label(egui::RichText::new(format!("{active} активных")).size(14.0).color(egui::Color32::from_gray(225)));
                        if overdue > 0 {
                            ui.label(egui::RichText::new(format!("{overdue} просрочено")).size(13.0).color(egui::Color32::from_rgb(245, 165, 155)));
                        }
                        ui.separator();
                        let next: Vec<String> = self.tasks.iter().filter(|t| !t.done).take(2).map(|t| t.title.clone()).collect();
                        for title in next {
                            ui.add_sized([150.0, 30.0], egui::Label::new(egui::RichText::new(title).size(11.0).color(egui::Color32::from_gray(190))).truncate());
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Открыть  ↗").clicked() {
                                self.dock_expanded = true;
                                resize_dock(ctx, true);
                            }
                        });
                    });
                });
            return;
        }
        egui::TopBottomPanel::top("dock_collapse").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("TEOKY CONTROL").strong().color(egui::Color32::WHITE));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Свернуть в Dock").clicked() {
                        self.dock_expanded = false;
                        resize_dock(ctx, false);
                    }
                });
            });
        });
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(egui::Color32::from_rgba_unmultiplied(12, 14, 19, 42)).stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 30))).rounding(egui::Rounding::same(20.0)).inner_margin(egui::Margin::same(20.0)))
            .show(ctx, |ui| {
                self.header(ui);
                self.nav(ui);
                match self.page {
                    Page::Overview => self.overview(ui),
                    Page::Tasks => self.tasks_page(ui),
                    Page::Projects => self.projects_page(ui),
                    Page::Finance => self.finance_page(ui),
                    Page::Payments => self.payments_page(ui),
                }
                if let Some(error) = &self.error {
                    ui.add_space(8.0);
                    ui.colored_label(egui::Color32::LIGHT_RED, error);
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.separator();
                    ui.label(egui::RichText::new("TEOKY CONTROL  •  LOCAL FIRST  •  BUILD 1.6.0")
                        .size(9.0).color(egui::Color32::from_gray(100)));
                });
            });
        if self.editing_transaction.is_some() {
            egui::Window::new("Редактирование операции")
                .collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.set_min_width(320.0);
                    egui::ComboBox::from_id_salt("edit_finance_kind")
                        .selected_text(&self.edit_finance_kind).show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.edit_finance_kind, "Расход".into(), "Расход");
                            ui.selectable_value(&mut self.edit_finance_kind, "Доход".into(), "Доход");
                        });
                    ui.label("Сумма");
                    ui.text_edit_singleline(&mut self.edit_finance_amount);
                    ui.label("Категория");
                    ui.text_edit_singleline(&mut self.edit_finance_category);
                    ui.label("Комментарий");
                    ui.text_edit_singleline(&mut self.edit_finance_note);
                    ui.horizontal(|ui| {
                        if ui.button("Сохранить").clicked() {
                            if let Some(id) = self.editing_transaction.clone() {
                                match self.edit_finance_amount.trim().replace(',', ".").parse::<f64>() {
                                    Ok(amount) if amount > 0.0 => {
                                        let kind = if self.edit_finance_kind == "Доход" { "income" } else { "expense" };
                                        match self.store.update_transaction(&id, kind, amount, &self.edit_finance_category, &self.edit_finance_note) {
                                            Ok(()) => { self.editing_transaction = None; self.reload_transactions(); }
                                            Err(e) => self.error = Some(e.to_string()),
                                        }
                                    }
                                    _ => self.error = Some("Введи корректную сумму больше нуля".into()),
                                }
                            }
                        }
                        if ui.button("Отмена").clicked() { self.editing_transaction = None; }
                    });
                });
        }
        if self.editing_task.is_some() {
            egui::Window::new("Редактирование задачи")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.set_min_width(330.0);
                    ui.label("Название");
                    ui.text_edit_singleline(&mut self.edit_title);
                    ui.add_space(5.0);
                    ui.label("Проект");
                    egui::ComboBox::from_id_salt("edit_task_project")
                        .selected_text(if self.edit_project.is_empty() { "Без проекта" } else { self.edit_project.as_str() })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.edit_project, String::new(), "Без проекта");
                            for (name, _) in &self.projects {
                                ui.selectable_value(&mut self.edit_project, name.clone(), name);
                            }
                        });
                    ui.add_space(5.0);
                    ui.label("Приоритет");
                    egui::ComboBox::from_id_salt("edit_priority")
                        .selected_text(self.edit_priority.label())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.edit_priority, Priority::Low, "Низкий");
                            ui.selectable_value(&mut self.edit_priority, Priority::Normal, "Обычный");
                            ui.selectable_value(&mut self.edit_priority, Priority::High, "Высокий");
                            ui.selectable_value(&mut self.edit_priority, Priority::Urgent, "Срочно");
                        });
                    ui.add_space(5.0);
                    ui.label("Дедлайн (ГГГГ-ММ-ДД ЧЧ:ММ)");
                    ui.text_edit_singleline(&mut self.edit_due);
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Сохранить").clicked() { self.save_edit(); }
                        if ui.button("Отмена").clicked() { self.editing_task = None; }
                    });
                });
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
}

fn configure_style(ctx: &egui::Context) {
    // TEOKY Glass UI: inspired by Glass Dock's dark liquid-glass visual language.
    // egui's glow backend does not expose Glass Dock's native D3D11 refraction shader;
    // this layer recreates the material, edge highlights, contrast and interaction states.
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = true;

    // Deep graphite canvas behind the glass surfaces.
    style.visuals.panel_fill = egui::Color32::TRANSPARENT;
    style.visuals.window_fill = egui::Color32::from_rgba_unmultiplied(25, 28, 36, 218);
    style.visuals.extreme_bg_color = egui::Color32::from_rgba_unmultiplied(12, 14, 19, 190);
    style.visuals.faint_bg_color = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 9);

    // Glass material: soft translucent-looking graphite with a fine bright rim.
    style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgba_unmultiplied(226, 232, 244, 11);
    style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(
        1.0, egui::Color32::from_rgba_unmultiplied(235, 241, 255, 28));
    style.visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(215, 220, 230);

    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgba_unmultiplied(230, 236, 248, 13);
    style.visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(230, 236, 248, 6);
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(
        1.0, egui::Color32::from_rgba_unmultiplied(235, 241, 255, 24));
    style.visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(218, 223, 233);

    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgba_unmultiplied(240, 244, 255, 23);
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(
        1.0, egui::Color32::from_rgba_unmultiplied(245, 248, 255, 65));
    style.visuals.widgets.hovered.fg_stroke.color = egui::Color32::WHITE;

    style.visuals.widgets.active.bg_fill = egui::Color32::from_rgba_unmultiplied(245, 248, 255, 31);
    style.visuals.widgets.active.bg_stroke = egui::Stroke::new(
        1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 90));
    style.visuals.widgets.active.fg_stroke.color = egui::Color32::WHITE;

    style.visuals.widgets.open.bg_fill = egui::Color32::from_rgba_unmultiplied(240, 244, 255, 19);
    style.visuals.selection.bg_fill = egui::Color32::from_rgb(83, 91, 106);
    style.visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(205, 213, 228));

    style.visuals.window_stroke = egui::Stroke::new(
        1.0, egui::Color32::from_rgba_unmultiplied(245, 248, 255, 34));
    style.visuals.widgets.noninteractive.rounding = egui::Rounding::same(15.0);
    style.visuals.widgets.inactive.rounding = egui::Rounding::same(11.0);
    style.visuals.widgets.hovered.rounding = egui::Rounding::same(11.0);
    style.visuals.widgets.active.rounding = egui::Rounding::same(11.0);
    style.visuals.widgets.open.rounding = egui::Rounding::same(11.0);

    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(13.0, 8.0);
    style.spacing.window_margin = egui::Margin::same(18.0);
    style.animation_time = 0.16;
    ctx.set_style(style);
}

fn stat_card(ui: &mut egui::Ui, label: &str, value: &str, accent: egui::Color32) {
    egui::Frame::group(ui.style()).inner_margin(egui::Margin::symmetric(14.0, 12.0)).show(ui, |ui| {
        ui.set_min_width(150.0);
        ui.label(egui::RichText::new(label).size(9.0).strong().color(egui::Color32::from_gray(151)));
        ui.add_space(2.0);
        ui.label(egui::RichText::new(value).size(30.0).strong().color(accent));
    });
}

fn task_row(ui: &mut egui::Ui, task: &Task) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.colored_label(task.priority.color(), "●");
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(&task.title).color(egui::Color32::WHITE));
                if !task.project.is_empty() {
                    ui.label(egui::RichText::new(&task.project).size(10.0).color(egui::Color32::from_gray(140)));
                }
            });
        });
    });
}

fn empty_state(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(12.0);
            ui.label(egui::RichText::new("✦").size(24.0).color(egui::Color32::from_rgb(205, 210, 220)));
            ui.label(egui::RichText::new(title).strong().color(egui::Color32::WHITE));
            ui.label(egui::RichText::new(subtitle).size(11.0).color(egui::Color32::from_gray(145)));
            ui.add_space(12.0);
        });
    });
}


// Native Windows 11 glass backdrop. DWM supplies the live desktop blur behind
// the transparent egui window. This is intentionally separate from Glass Dock's
// custom D3D11 refraction shader, which is not part of this implementation.
#[cfg(target_os = "windows")]
fn apply_native_glass_backdrop() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::OnceLock;

    static APPLIED: OnceLock<AtomicBool> = OnceLock::new();
    let applied = APPLIED.get_or_init(|| AtomicBool::new(false));
    if applied.load(Ordering::Relaxed) {
        return;
    }

    use std::ffi::c_void;
    type Hwnd = *mut c_void;
    #[repr(C)]
    struct AccentPolicy {
        accent_state: i32,
        accent_flags: u32,
        gradient_color: u32,
        animation_id: u32,
    }
    #[repr(C)]
    struct WindowCompositionAttributeData {
        attribute: i32,
        data: *mut c_void,
        size: usize,
    }

    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> Hwnd;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(module_name: *const u16) -> Hwnd;
        fn GetProcAddress(module: Hwnd, proc_name: *const u8) -> *mut c_void;
    }
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: Hwnd, attribute: u32, value: *const c_void, size: u32) -> i32;
    }

    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;
    const DWMSBT_TRANSIENTWINDOW: u32 = 3;
    const DWMWCP_ROUND: u32 = 2;

    let title: Vec<u16> = "TEOKY Control Center".encode_utf16().chain(Some(0)).collect();
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    if hwnd.is_null() {
        return;
    }

    let dark = 1u32;
    let corners = DWMWCP_ROUND;
    let backdrop = DWMSBT_TRANSIENTWINDOW;
    let dark_hr = unsafe { DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as *const c_void, std::mem::size_of_val(&dark) as u32) };
    let _ = unsafe { DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corners as *const _ as *const c_void, std::mem::size_of_val(&corners) as u32) };
    let backdrop_hr = unsafe { DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, &backdrop as *const _ as *const c_void, std::mem::size_of_val(&backdrop) as u32) };

    // Older Windows 10/11 builds: fall back to the legacy Acrylic composition attribute.
    if dark_hr >= 0 && backdrop_hr < 0 {
        let mut policy = AccentPolicy {
            accent_state: 4, // ACCENT_ENABLE_ACRYLICBLURBEHIND
            accent_flags: 2,
            gradient_color: 0xCC17191F,
            animation_id: 0,
        };
        let mut data = WindowCompositionAttributeData {
            attribute: 19, // WCA_ACCENT_POLICY
            data: &mut policy as *mut _ as *mut c_void,
            size: std::mem::size_of::<AccentPolicy>(),
        };
        // SetWindowCompositionAttribute is exported by user32.dll but is not
        // available through every Windows SDK import library. Resolve it at runtime.
        let module_name: Vec<u16> = "user32.dll".encode_utf16().chain(Some(0)).collect();
        let proc_name = b"SetWindowCompositionAttribute\\0";
        let module = unsafe { GetModuleHandleW(module_name.as_ptr()) };
        if !module.is_null() {
            let address = unsafe { GetProcAddress(module, proc_name.as_ptr()) };
            if !address.is_null() {
                let set_composition: unsafe extern "system" fn(Hwnd, *mut WindowCompositionAttributeData) -> i32 =
                    unsafe { std::mem::transmute(address) };
                let _ = unsafe { set_composition(hwnd, &mut data) };
            }
        }
    }

    applied.store(true, Ordering::Relaxed);
}

#[cfg(target_os = "windows")]
fn resize_dock(ctx: &egui::Context, expanded: bool) {
    #[link(name = "user32")]
    extern "system" { fn GetSystemMetrics(index: i32) -> i32; }
    let (sw, sh) = unsafe { (GetSystemMetrics(0) as f32, GetSystemMetrics(1) as f32) };
    let (w, h) = if expanded { (560.0_f32, 680.0_f32) } else { (sw.min(1040.0), 104.0_f32) };
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2((sw-w)*0.5, sh-h)));
}
#[cfg(not(target_os = "windows"))]
fn resize_dock(ctx: &egui::Context, expanded: bool) {
    let (w,h) = if expanded {(560.0,680.0)} else {(1040.0,104.0)};
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w,h)));
}
