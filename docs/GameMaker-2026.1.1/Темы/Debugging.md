# Debugging

[Все разделы](../Темы.md)

<a id="p-7fb3c4dc89b5"></a>

## Debugging Functions

При создании игры очень важно знать некоторые детали игровой механики в определенные моменты времени или иметь возможность вводить некоторые ключевые значения для некоторых функций, чтобы проверить различные методы и идеи для вашей игры.

Разделы страницы — Debug Functions (Basic), Input Recording &amp; Playback, The Debug Overlay, Debug Macros, Errors.

GameMaker обеспечивает для этого следующие функциональные возможности:

ПРИМЕЧАНИЕ Хотя эти функции могут работать на определенных платформах, они не должны использоваться для чего-либо иного, кроме отладки.

ПРИМЕЧАНИЕ: Дополнительная информация о том, как отключить игру, приведена в разделе «Отладчик».

Эти функции предназначены только для отладки и не должны использоваться в последней игре.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/Debugging.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/Debugging.htm)

<a id="p-856476a3391d"></a>

## The Debug Overlay

Debug Overlay — это накладка, которая показывает различные отладочные данные о вашей игре в реальном времени.

Разделы страницы — Dragging and Docking Windows, Debug, FPS, Log, Audio, Memory, Texture Groups, Texture, FlexPanel, DebugView, Views, Creating Debug Views, System, Keyboard &amp; Mouse Events, Function Reference, General, Controls, Keyboard &amp; Mouse.

Включает три следующих окна по умолчанию: FPS (открыто по умолчанию), Log, and Audio.

Доступ к Debug Overlay можно получить с помощью функций show_debug_overlay и show_debug_log, первая открывает накладку с открытым окном FPS, вторая с открытым окном журнала.

ПРИМЕЧАНИЕ На целевой платформе HTML5 не поддерживается &amp;quot; Накладная отладка &amp;quot; .

Выключатели текстуры и партии вершины не будут иметь нулевого значения и будут, как правило, показывать значения 2 или 3, поскольку даже с пустым помещением и без объектов GameMaker все еще не нужно рисовать и собирать вещи.

ПРИМЕЧАНИЕ, когда вы набираете команды в входе консоли, GameMaker продолжает вызывать события, основываясь на KeyboardIntroduction, который вы предоставляете, что означает, что ваша игра все еще получает вход.

ПРИМЕЧАНИЕ Все сценарии осуществляются в рамках глобального struct.

Здесь не следует добавлять круглые скобки. Если вы добавляете их здесь, как обычно, в GML Code году, функция не будет выполнена и линия Террористика: неизвестные команды будут показаны в выводе.

ВАЖНЕЙШИЙ, когда вы получите доступ к динамическим текстурам в разгруженном видетеле текстур, и все еще на диске, они будут загружаться в память и VRAM, чтобы их можно было отображать.

ПРИМЕЧАНИЕ Для отображения любого вида отладочного устройства необходимо предусмотреть настройку DebugView в меню Debug.

ВАЖНЕЙШИЕ переменные должны существовать в пределах struct или объект-образец, поскольку отладочный вид объявляется один раз, поэтому местные переменные не могут быть показаны.

Примечание: Регулятор отладки, созданный до создания секции, будет добавлен в новый раздел под названием "Дефак". Раздел отладки, созданный до создания просмотра отладки, будет добавлен к виде отладки "Дефак".

ПРИМЕЧАНИЕ Клавиатура считается "используемой" Debug Overlay, когда курсор находится на управлении текстовым ящиком и когда вы тянете окно (через щелчок и удерживая левую кнопку мыши).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/The_Debug_Overlay.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/The_Debug_Overlay.htm)

<a id="p-9835335e2044"></a>

## code_is_compiled

Эта функция будет возвращена true, если платформа будет компилироваться вне виртуальной машины, например для платформ YYC и JS.

[Сигнатура и параметры code_is_compiled](../API/Debugging.md#code_is_compiled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/code_is_compiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/code_is_compiled.htm)

<a id="p-a5a7e07832d6"></a>

## dbg_add_font_glyphs

Эта функция добавляет ряд символов из шрифта TTF, которые используются для текстового перевода в The Debug Overlay. Вы предлагаете шрифт как строку, которая должна присутствовать в встроенных файлах.

[Сигнатура и параметры dbg_add_font_glyphs](../API/Debugging.md#dbg_add_font_glyphs)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_add_font_glyphs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_add_font_glyphs.htm)

<a id="p-5c5ca6ab66bc"></a>

## dbg_button

Эта функция создает управление кнопкой в текущем отладочном разделе. Нажатие на кнопку выполняет функцию.

[Сигнатура и параметры dbg_button](../API/Debugging.md#dbg_button)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_button.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_button.htm)

<a id="p-c573af297bfa"></a>

## dbg_checkbox

Эта функция создает контрольный блок в текущем отладочном разделе.

[Сигнатура и параметры dbg_checkbox](../API/Debugging.md#dbg_checkbox)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_checkbox.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_checkbox.htm)

<a id="p-e198c3214b83"></a>

## dbg_colour

Эта функция создает контроль цвета в текущем отладочном участке.

[Сигнатура и параметры dbg_colour](../API/Debugging.md#dbg_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_colour.htm)

<a id="p-12d8873f3e84"></a>

## dbg_control_delete

Эта функция удаляет отладочный орган управления, например кнопку, ползунок, текстовый ящик и т.д. Он возвращает true, если управление было удалено в противном случае, он возвращает false.

[Сигнатура и параметры dbg_control_delete](../API/Debugging.md#dbg_control_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_control_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_control_delete.htm)

<a id="p-c5491cffa585"></a>

## dbg_control_exists

Эта функция возвращает, существует ли данный отладочный контроль.

[Сигнатура и параметры dbg_control_exists](../API/Debugging.md#dbg_control_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_control_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_control_exists.htm)

<a id="p-a49fea2b9f9b"></a>

## dbg_drop_down

Эта функция создает контроль падения для целого значения в текущем отладочном сечении.

[Сигнатура и параметры dbg_drop_down](../API/Debugging.md#dbg_drop_down)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_drop_down.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_drop_down.htm)

<a id="p-1fe95f82308f"></a>

## dbg_get_gamepad_input

Эта функция получает статус игрового контроллера в Debug Overlay.

[Сигнатура и параметры dbg_get_gamepad_input](../API/Debugging.md#dbg_get_gamepad_input)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_get_gamepad_input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_get_gamepad_input.htm)

<a id="p-0f45e1f90c99"></a>

## dbg_same_line

Эта функция указывает GameMaker, чтобы следующий отладочный орган управления был установлен на той же линии, что и текущий (если обе колонки являются едиными).

[Сигнатура и параметры dbg_same_line](../API/Debugging.md#dbg_same_line)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_same_line.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_same_line.htm)

<a id="p-a7078a259e9a"></a>

## dbg_section

Эта функция создает раздел в текущем виде и показывает его в The Debug Overlay. Отладочная секция группирует несколько отладочных устройств управления внутри отладочного обзора.

[Сигнатура и параметры dbg_section](../API/Debugging.md#dbg_section)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_section.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_section.htm)

<a id="p-0bcae294e054"></a>

## dbg_section_delete

Эта функция удаляет раздел отладки, который ранее был добавлен с dbg_section. Он возвращает true, если раздел был удален в противном случае, он возвращает false.

[Сигнатура и параметры dbg_section_delete](../API/Debugging.md#dbg_section_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_section_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_section_delete.htm)

<a id="p-8347e02baa43"></a>

## dbg_section_exists

Эта функция возвращает, существует ли данный отладочный контроль.

[Сигнатура и параметры dbg_section_exists](../API/Debugging.md#dbg_section_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_section_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_section_exists.htm)

<a id="p-7f7ee3e01940"></a>

## dbg_set_section

Данная функция устанавливает текущий раздел в раздел, который ранее был создан с использованием dbg_section. Любой новый механизм отладки будет создан в комплекте разделов с использованием этой функции.

[Сигнатура и параметры dbg_set_section](../API/Debugging.md#dbg_set_section)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_set_section.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_set_section.htm)

<a id="p-6a5cd421b561"></a>

## dbg_set_view

Эта функция устанавливает текущий вид на точку зрения, которая ранее была создана с использованием dbg_view. Любой новый отладочный механизм управления будет создан с помощью этой функции.

[Сигнатура и параметры dbg_set_view](../API/Debugging.md#dbg_set_view)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_set_view.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_set_view.htm)

<a id="p-a4f8023a09ce"></a>

## dbg_slider

Эта функция создает механизм управления скользящим устройством для реального значения в текущем отладочном сечении с минимальным и максимальным значением.

[Сигнатура и параметры dbg_slider](../API/Debugging.md#dbg_slider)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_slider.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_slider.htm)

<a id="p-648712b2a8e6"></a>

## dbg_slider_int

Эта функция создает регулятор скользящего устройства для целого реального значения в текущем отладочном сечении с минимальным и максимальным значением.

[Сигнатура и параметры dbg_slider_int](../API/Debugging.md#dbg_slider_int)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_slider_int.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_slider_int.htm)

<a id="p-206256fe809a"></a>

## dbg_sprite

Эта функция создает обзор спрайта изображения, на который сделана ссылка, с указанным индексом изображения в текущем отладочном сечении.

[Сигнатура и параметры dbg_sprite](../API/Debugging.md#dbg_sprite)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_sprite.htm)

<a id="p-7c03f5d4d55e"></a>

## dbg_sprite_button

Эта функция создает управление кнопками в текущем отладочном разделе, которое использует (части) спрайт. Нажатие на кнопку выполняет функцию.

[Сигнатура и параметры dbg_sprite_button](../API/Debugging.md#dbg_sprite_button)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_sprite_button.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_sprite_button.htm)

<a id="p-23ad27ee5f60"></a>

## dbg_text

Эта функция создает текстовую этикетку только для чтения в текущем отладочном разделе. Вы можете использовать это для объяснения окружающих органов управления.

[Сигнатура и параметры dbg_text](../API/Debugging.md#dbg_text)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_text.htm)

<a id="p-554710a892b3"></a>

## dbg_text_input

Эта функция создает текстовое поле в текущем отладочном разделе.

[Сигнатура и параметры dbg_text_input](../API/Debugging.md#dbg_text_input)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_text_input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_text_input.htm)

<a id="p-8b583daf809d"></a>

## dbg_text_separator

Эта функция добавляет горизонтальный тексторазделитель между органами управления.

[Сигнатура и параметры dbg_text_separator](../API/Debugging.md#dbg_text_separator)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_text_separator.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_text_separator.htm)

<a id="p-4c1c7b5586e2"></a>

## dbg_view

Эта функция создает просмотр отладки и показывает его в The Debug Overlay.

[Сигнатура и параметры dbg_view](../API/Debugging.md#dbg_view)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_view.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_view.htm)

<a id="p-57cf8e9b479b"></a>

## dbg_view_delete

Эта функция удаляет существующий просмотр отладки, созданный с использованием dbg_view. Она возвращает true, если вид был удален в противном случае, она возвращает false.

[Сигнатура и параметры dbg_view_delete](../API/Debugging.md#dbg_view_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_view_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_view_delete.htm)

<a id="p-6f636aeb2592"></a>

## dbg_view_exists

Эта функция возвращает, существует ли данный вид отладки, созданный с dbg_view.

[Сигнатура и параметры dbg_view_exists](../API/Debugging.md#dbg_view_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_view_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_view_exists.htm)

<a id="p-55247dd8cd2b"></a>

## dbg_watch

Эта функция создает часы для переменной в текущем отладочном разделе.

[Сигнатура и параметры dbg_watch](../API/Debugging.md#dbg_watch)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_watch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_watch.htm)

<a id="p-943b321e0575"></a>

## debug_event

Эта функция генерирует конкретное отладочное событие, которое будет показываться в Graph View of The Debugger, когда игра проходит в режиме Debug. Если вы требуете, чтобы сообщения отображались не в режиме отладки, используйте show_debug_message.

[Сигнатура и параметры debug_event](../API/Debugging.md#debug_event)

Разделы страницы — ResourceCounts, DumpMemory.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/debug_event.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/debug_event.htm)

<a id="p-ddfa05cbfda8"></a>

## debug_get_callstack

Эта функция генерирует множество строк как «звонок», где нынешний сценарий указан первым, а затем все остальные сценарии, которые были запущены для выполнения текущего сценария.

[Сигнатура и параметры debug_get_callstack](../API/Debugging.md#debug_get_callstack)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/debug_get_callstack.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/debug_get_callstack.htm)

<a id="p-d5ec88b15af5"></a>

## debug_input_playback

Эта функция повторяет ранее зарегистрированные данные.

[Сигнатура и параметры debug_input_playback](../API/Debugging.md#debug_input_playback)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/debug_input_playback.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/debug_input_playback.htm)

<a id="p-533f3cc4cd2a"></a>

## debug_input_record

Эта функция начинает регистрировать различные типы ввода.

[Сигнатура и параметры debug_input_record](../API/Debugging.md#debug_input_record)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| debug_input_filter_keyboard | — | Включить ввод клавиатуры |
| debug_input_filter_mouse | — | Включите ввод мыши |
| debug_input_filter_touch | — | Включить вход в прикосновение |
| filter | Debug Input Filter Constant | Стерва, сочетающая различные типы ввода для записи |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/debug_input_record.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/debug_input_record.htm)

<a id="p-848542abf44f"></a>

## debug_input_save

Эта функция прекращает запись ввода и сохраняет его в данном файле для последующего воспроизведения.

[Сигнатура и параметры debug_input_save](../API/Debugging.md#debug_input_save)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/debug_input_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/debug_input_save.htm)

<a id="p-6e47ab737a49"></a>

## debug_mode

Эта переменная считывает true, когда игра проходит в режиме отладки, и false, когда она играет как нормальная.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/debug_mode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/debug_mode.htm)

<a id="p-8aab2514f4a5"></a>

## exception_unhandled_handler

Функция служит для "захвата" сообщения ошибки по умолчанию GameMaker, когда происходит исключение во времени работы. Вы предлагаете метод или функцию, которые называются, когда происходит исключение, и его первым аргументом будет struct (известный как Структ исключения), содержащий информацию об исключении.

[Сигнатура и параметры exception_unhandled_handler](../API/Debugging.md#exception_unhandled_handler)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/exception_unhandled_handler.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/exception_unhandled_handler.htm)

<a id="p-03b40fa40421"></a>

## fps

Эта переменная считывает текущие FPS как целое значение.

В GameMaker году есть два основных способа, которые можно использовать для определения скорости игры.

Обратите внимание, что функция будет обновляться только один раз в каждой стадии игры и поэтому может показаться "перепрыгнуть" с одного значения на другое, но это вполне нормально.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/fps.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/fps.htm)

<a id="p-12f70d327850"></a>

## fps_real

Эта переменная считывает текущие реальные FPS как целое значение.

В GameMaker году есть два основных способа, которые можно использовать для определения скорости игры.

Обратите внимание, что функция будет обновляться только один раз в каждой стадии игры и поэтому может показаться "перепрыгнуть" с одного значения на другое, но это вполне нормально.

ПРИМЕЧАНИЕ к цели HTML5 вместо этого эта переменная возвращает кратную скорость обновления монитора, поскольку GameMaker должен полагаться на браузер для определения времени и отправки.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/fps_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/fps_real.htm)

<a id="p-f1ef954129c3"></a>

## get_integer

Это создает всплывающее окно с нажатием на сообщение, с кнопкой "Ok", и заставляет пользователя вводить целое значение. Функция возвращает набранное целое число или значение по умолчанию, если ничего не было введено.

[Сигнатура и параметры get_integer](../API/Debugging.md#get_integer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/get_integer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/get_integer.htm)

<a id="p-f8a96b555c42"></a>

## get_string

Это создает всплывающее окно с стандартным сообщением, с кнопкой под названием "Ok", которая побуждает пользователя вводить строку. Функция возвращает входные строки или значение по умолчанию, если ничего не было введено.

[Сигнатура и параметры get_string](../API/Debugging.md#get_string)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/get_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/get_string.htm)

<a id="p-1d9b89c830e9"></a>

## is_debug_overlay_open

Эта функция возвращает, открыта ли в настоящее время "Debug Overlay".

[Сигнатура и параметры is_debug_overlay_open](../API/Debugging.md#is_debug_overlay_open)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/is_debug_overlay_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/is_debug_overlay_open.htm)

<a id="p-689fbdfec1b0"></a>

## is_keyboard_used_debug_overlay

Эта функция возвращает true, если клавиатура используется Debug Overlay, или false, если нет.

[Сигнатура и параметры is_keyboard_used_debug_overlay](../API/Debugging.md#is_keyboard_used_debug_overlay)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/is_keyboard_used_debug_overlay.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/is_keyboard_used_debug_overlay.htm)

<a id="p-d4569505d177"></a>

## is_mouse_over_debug_overlay

Эта функция возвращает true, если мышь находится над окном отладки или гаджетом, или используется отладочным наложением каким-либо иным образом (т.е. при таскании окон).

[Сигнатура и параметры is_mouse_over_debug_overlay](../API/Debugging.md#is_mouse_over_debug_overlay)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/is_mouse_over_debug_overlay.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/is_mouse_over_debug_overlay.htm)

<a id="p-deed23f3e5f7"></a>

## show_debug_log

Эта функция открывает Debug Overlay только открытым окном журнала. Эта оплошность отключена по умолчанию.

[Сигнатура и параметры show_debug_log](../API/Debugging.md#show_debug_log)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_debug_log.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_debug_log.htm)

<a id="p-27d60a44e281"></a>

## show_debug_message

Эта функция показывает сообщение о отладке в Window и Debug Overlay в режиме работы.

[Сигнатура и параметры show_debug_message](../API/Debugging.md#show_debug_message)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_debug_message.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_debug_message.htm)

<a id="p-87cdc3b8303d"></a>

## show_debug_overlay

Эта функция сравнивает с Debug Overlay. Эта накладная отключена по умолчанию.

[Сигнатура и параметры show_debug_overlay](../API/Debugging.md#show_debug_overlay)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_debug_overlay.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_debug_overlay.htm)

<a id="p-4bfd8b6f8a44"></a>

## show_error

Эта функция будет показывать заказную строку как сообщение об ошибке.

[Сигнатура и параметры show_error](../API/Debugging.md#show_error)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_error.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_error.htm)

<a id="p-9cd964a50230"></a>

## show_message

Эта функция создает всплывающий ящик сообщений, который отображает указанную строчку и кнопку с надписью "Ok" для ее закрытия.

[Сигнатура и параметры show_message](../API/Debugging.md#show_message)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_message.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_message.htm)

<a id="p-56784b4f0d2f"></a>

## show_question

Эта функция создает всплывающий ящик сообщений с двумя кнопками для "Да" и "Нет". Она возвращает true или false в зависимости от того, какая из двух кнопок нажимает пользователь.

[Сигнатура и параметры show_question](../API/Debugging.md#show_question)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_question.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_question.htm)
