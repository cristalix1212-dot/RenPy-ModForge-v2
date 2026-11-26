use eframe::egui::{self, RichText};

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

    egui::Window::new("🎓 Обучение")
        .id(egui::Id::new("tutorial_window"))
        .collapsible(false)
        .resizable(false)
        .default_width(520.0)
        .show(ctx, |ui| {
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
            ui.add_space(8.0);
            ui.label(
                RichText::new(title)
                    .family(display_family())
                    .size(20.0)
                    .color(theme.text_color()),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(body)
                    .size(12.0)
                    .color(theme.text_color()),
            );
            ui.add_space(12.0);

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
                if controls::toolbar_button(ui, "Закрыть", theme, true).clicked() {
                    close = true;
                }
            });
        });

    if close {
        app.tutorial_open = false;
    }
}
