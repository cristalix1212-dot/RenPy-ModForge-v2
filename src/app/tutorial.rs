use eframe::egui::{
    self, vec2, Color32, Margin, RichText, Rounding, Stroke,
};

use crate::theme::{display_family, AppTheme};
use crate::widgets::controls;

use super::App;

const STEPS: [(&str, &str); 6] = [
    (
        "Ассеты",
        "Слева нажмите «Загрузить фон», «Загрузить спрайт», «Загрузить звук» или «Загрузить шрифт». \
         Импортированные файлы сразу попадают в проект. Первый фон автоматически создаёт шаг «Фон».",
    ),
    (
        "Персонажи",
        "В секции «Персонажи» нажмите «Добавить персонажа». Задайте имя, ID для Ren'Py, цвет реплик \
         и отметьте спрайты, которые принадлежат герою.",
    ),
    (
        "Сценарий",
        "В палитре шагов слева есть все функции: реплика, выбор, условие, переменная, случайность, \
         скример, музыка и стоп-музыка, фон, спрайт и собственный код Ren'Py. Вложенные ветки \
         добавляются из инспектора условия или случайности.",
    ),
    (
        "Интерфейс",
        "Переключите режим сверху: «Главное меню», «Окно диалогов» или «Настройки». Элементы можно \
         перетаскивать прямо по холсту, а точные координаты, цвета и прозрачность менять в инспекторе.",
    ),
    (
        "Проверка",
        "Нажмите «▶ Играть», чтобы пройти новеллу в плеере. Там работают печать текста, выборы, \
         условия, случайность, звук, сохранения в слоты 1–6 и кнопка «Назад».",
    ),
    (
        "Готово",
        "Сохраните проект в .modforge, откройте вкладку «Код» для просмотра генерации и сделайте \
         «Экспорт мода (.zip)». Для продолжения чужого проекта используйте «Импорт Ren'Py».",
    ),
];

pub(super) fn show(ctx: &egui::Context, app: &mut App, theme: &AppTheme) {
    if !app.tutorial_open {
        return;
    }
    let step = app.tutorial_step.min(STEPS.len() - 1);
    let (title, body) = STEPS[step];
    let mut close = false;

    egui::Window::new("Обучение")
        .id(egui::Id::new("tutorial_window"))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .default_width(560.0)
        .frame(
            egui::Frame::none()
                .fill(theme.panel_color())
                .stroke(Stroke::new(1.0_f32, theme.border_color()))
                .rounding(Rounding::same(12.0))
                .inner_margin(Margin::same(18.0))
                .shadow(egui::epaint::Shadow {
                    offset: vec2(0.0, 12.0),
                    blur: 32.0,
                    spread: 0.0,
                    color: Color32::from_black_alpha(130),
                }),
        )
        .show(ctx, |ui| {
            ui.set_width(540.0);
            ui.visuals_mut().override_text_color = Some(theme.text_color());
            ui.visuals_mut().extreme_bg_color = theme.input_color();
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);

            ui.horizontal(|ui| {
                ui.label(RichText::new("🎓").size(21.0));
                ui.label(
                    RichText::new("Обучение")
                        .family(display_family())
                        .size(20.0)
                        .color(theme.text_color()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if controls::toolbar_button(ui, "Закрыть", theme, true).clicked() {
                        close = true;
                    }
                });
            });
            ui.add_space(2.0);
            ui.label(
                RichText::new(format!("Шаг {} из {}", step + 1, STEPS.len()))
                    .size(10.0)
                    .color(theme.muted_color()),
            );
            ui.add(
                egui::ProgressBar::new((step + 1) as f32 / STEPS.len() as f32)
                    .desired_width(ui.available_width())
                    .fill(theme.accent_color()),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(title)
                    .family(display_family())
                    .size(22.0)
                    .color(theme.accent_color()),
            );

            egui::Frame::none()
                .fill(theme.input_color())
                .rounding(Rounding::same(8.0))
                .inner_margin(Margin::same(14.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::Label::new(
                            RichText::new(body)
                                .size(12.5)
                                .color(theme.text_color()),
                        )
                        .wrap(),
                    );
                });
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                if step > 0 && controls::toolbar_button(ui, "← Назад", theme, true).clicked() {
                    app.tutorial_step -= 1;
                }
                if step + 1 < STEPS.len() {
                    if controls::primary_button(ui, "Далее →", theme, true).clicked() {
                        app.tutorial_step += 1;
                    }
                } else if controls::primary_button(ui, "Начать работу", theme, true).clicked() {
                    close = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new("F1 — открыть обучение")
                            .size(9.5)
                            .color(theme.muted_color()),
                    );
                });
            });
        });

    if close {
        app.tutorial_open = false;
    }
}
