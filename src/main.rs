use wry::{
    application::{
        event::{Event, StartCause, WindowEvent},
        event_loop::{ControlFlow, EventLoop},
        window::WindowBuilder,
    },
    webview::WebViewBuilder,
};

#[cfg(target_os = "macos")]
mod macos {
    use block::{Block, ConcreteBlock};
    use cocoa::appkit::NSEventMask;
    use cocoa::base::{id, nil, YES};
    use cocoa::foundation::{NSAutoreleasePool, NSString};
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};

    pub fn setup_global_monitor(url: String) {
        unsafe {
            let pool = NSAutoreleasePool::new(nil);

            let workspace: id = msg_send![class!(NSWorkspace), sharedWorkspace];
            let notification_center: id = msg_send![workspace, notificationCenter];

            // Create block for event handling
            let block = ConcreteBlock::new(move |_note: id| {
                // Open URL on key press
                if let Ok(url) = url::Url::parse(&url) {
                    open::that(url.as_str()).ok();
                }
            })
            .copy();

            let notification_name =
                NSString::alloc(nil).init_str("NSWorkspaceDidActivateApplicationNotification");

            // Register observer
            let _: () = msg_send![notification_center,
                addObserverForName:notification_name
                object:nil
                queue:nil
                usingBlock:&*block
            ];

            // Setup event monitoring
            let event_mask =
                NSEventMask::NSKeyDownMask.bits() | NSEventMask::NSRightMouseDownMask.bits();

            let _: id = msg_send![
                class!(NSEvent),
                addGlobalMonitorForEventsMatchingMask:event_mask
                handler:&*block
            ];

            let _: () = msg_send![pool, release];
        }
    }
}

fn main() -> wry::Result<()> {
    // Создаем цикл событий
    let event_loop = EventLoop::new();

    // Создаем окно для WebView
    let window = WindowBuilder::new()
        .with_title("WebView Application")
        .with_decorations(true) // Оставляем базовые рамки для окна
        .with_resizable(true) // Возможность изменения размеров
        .with_inner_size(wry::application::dpi::LogicalSize::new(800.0, 600.0))
        .build(&event_loop)?;

    #[cfg(target_os = "macos")]
    {
        // URL для отображения
        let url = "https://ya.ru".to_string();
        macos::setup_global_monitor(url);
    }

    // Создаем WebView, который отображает веб-страницу
    let _webview = WebViewBuilder::new(window)?
        .with_url("https://chasepay.pro/trader")? // URL для загрузки в WebView
        .with_initialization_script(
            r#"
            // Вставляем стили максимально рано
            (function() {
                const earlyStyle = document.createElement('style');
                earlyStyle.innerHTML = `
                    /* Скрываем все элементы с логотипом */
                    div.flex.items-center.font-bold.tracking-tight {
                        display: none !important;
                        visibility: hidden !important;
                        opacity: 0 !important;
                        height: 0 !important;
                        overflow: hidden !important;
                    }

                    /* Скрываем лого на странице входа */
                    div.flex.flex-col.items-center.mb-6.md\\:mb-8 > div:first-child {
                        display: none !important;
                        visibility: hidden !important;
                        opacity: 0 !important;
                        height: 0 !important;
                        overflow: hidden !important;
                    }

                    /* Более агрессивное скрытие */
                    div:has(> span:first-child:not(:empty)) {
                        filter: blur(0);
                    }

                    div:has(> span:first-child:not(:empty)):has(> span:nth-child(2):not(:empty)):has(> span:nth-child(3):not(:empty)) {
                        display: none !important;
                    }
                `;
                if (document.head) {
                    document.head.insertBefore(earlyStyle, document.head.firstChild);
                } else {
                    document.documentElement.appendChild(earlyStyle);
                }
            })();

            // Отключаем доступ к локальной истории и другим функциям
            window.history.pushState = function() {};
            window.history.replaceState = function() {};

            // Скрываем лого сразу при загрузке
            (function() {
                // Создаем стиль для скрытия лого до его рендеринга
                const style = document.createElement('style');
                style.textContent = `
                    /* Скрываем sidebar лого */
                    body > div.min-h-screen.bg-white.dark\\:bg-\\[\\#0f0f0f\\] > div.mx-auto.max-w-\\[1920px\\].px-0.lg\\:px-6.xl\\:px-12.\\32xl\\:px-20 > div > div > div.hidden.md\\:flex.h-screen.w-64.sticky.top-0.bg-white.dark\\:bg-\\[\\#0f0f0f\\].border-r.border-gray-100.dark\\:border-\\[\\#29382f\\].flex-col > div.p-6.border-b.border-gray-100.dark\\:border-\\[\\#29382f\\] > div {
                        display: none !important;
                    }

                    /* Скрываем ВСЕ div которые содержат flex items-center font-bold tracking-tight */
                    div.flex.items-center.font-bold.tracking-tight {
                        display: none !important;
                    }

                    /* Дополнительные селекторы для всех вариантов */
                    div[class*="flex"][class*="items-center"][class*="font-bold"][class*="tracking-tight"] {
                        display: none !important;
                    }

                    /* Скрываем любой элемент который содержит CHA$E в структуре span-span-span */
                    div:has(> span:first-child:contains("CHA")) {
                        display: none !important;
                    }
                `;

                // Вставляем стили в самое начало head для максимального приоритета
                if (document.head.firstChild) {
                    document.head.insertBefore(style, document.head.firstChild);
                } else {
                    document.head.appendChild(style);
                }

                // Функция для скрытия логотипов динамически
                function hideLogo() {
                    // Находим все элементы которые содержат CHA$E
                    const logos = document.querySelectorAll('div.flex.items-center.font-bold.tracking-tight');
                    logos.forEach(logo => {
                        const text = logo.textContent;
                        if (text && text.includes('CHA') && text.includes('E')) {
                            logo.style.display = 'none';
                        }
                    });

                    // Скрываем лого на странице входа
                    const loginLogo = document.querySelector('div.flex.flex-col.items-center.mb-6.md\\:mb-8 > div');
                    if (loginLogo) {
                        loginLogo.style.display = 'none';
                    }
                }

                // Функция для переименования текста
                function renameText() {
                    // Функция для замены текста в элементе и его детях
                    function replaceInElement(element) {
                        if (element.nodeType === Node.TEXT_NODE) {
                            if (element.textContent.includes("БТ-Вход")) {
                                element.textContent = element.textContent.replace(/БТ-Вход/g, "Тейкер");
                            }
                        } else if (element.nodeType === Node.ELEMENT_NODE) {
                            // Проверяем атрибуты
                            if (element.hasAttribute('title') && element.title.includes("БТ-Вход")) {
                                element.title = element.title.replace(/БТ-Вход/g, "Тейкер");
                            }
                            if (element.hasAttribute('alt') && element.alt.includes("БТ-Вход")) {
                                element.alt = element.alt.replace(/БТ-Вход/g, "Тейкер");
                            }
                            if (element.hasAttribute('placeholder') && element.placeholder.includes("БТ-Вход")) {
                                element.placeholder = element.placeholder.replace(/БТ-Вход/g, "Тейкер");
                            }

                            // Рекурсивно обрабатываем детей
                            for (let child of element.childNodes) {
                                replaceInElement(child);
                            }
                        }
                    }

                    // Заменяем во всем документе
                    replaceInElement(document.body);

                    // Специально для React приложений - ищем в конкретных местах
                    document.querySelectorAll('span, button, a, div, p, h1, h2, h3, h4, h5, h6').forEach(el => {
                        if (el.textContent && el.textContent.includes("БТ-Вход")) {
                            const walker = document.createTreeWalker(
                                el,
                                NodeFilter.SHOW_TEXT,
                                null,
                                false
                            );

                            let node;
                            while (node = walker.nextNode()) {
                                if (node.textContent.includes("БТ-Вход")) {
                                    node.textContent = node.textContent.replace(/БТ-Вход/g, "Тейкер");
                                }
                            }
                        }
                    });
                }

                // Пытаемся переименовать и скрыть лого сразу
                renameText();
                hideLogo();

                // Также пытаемся когда DOM готов
                if (document.readyState === 'loading') {
                    document.addEventListener('DOMContentLoaded', function() {
                        renameText();
                        hideLogo();
                    });
                }

                // Используем MutationObserver для динамически загружаемого контента
                const observer = new MutationObserver(function(mutations) {
                    renameText();
                    hideLogo();
                });

                // Начинаем наблюдение когда body доступен
                if (document.body) {
                    observer.observe(document.body, {
                        childList: true,
                        subtree: true
                    });
                } else {
                    document.addEventListener('DOMContentLoaded', function() {
                        observer.observe(document.body, {
                            childList: true,
                            subtree: true
                        });
                    });
                }

                // Дополнительная проверка каждые 100мс в течение первых 2 секунд
                let checkCount = 0;
                const checkInterval = setInterval(function() {
                    renameText();
                    hideLogo();
                    checkCount++;
                    if (checkCount > 20) {
                        clearInterval(checkInterval);
                    }
                }, 100);
            })();
        "#,
        ) // Скрипт для отключения истории и скрытия лого
        .with_devtools(false) // Отключаем DevTools для безопасности
        .build()?;

    // Запуск event loop
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::NewEvents(StartCause::Init) => println!("Приложение инициализировано"),
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            _ => (),
        }
    })
}
