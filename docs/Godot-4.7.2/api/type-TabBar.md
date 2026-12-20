# TabBar

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TabBar.xml)

Элемент управления, представляющий собой горизонтальную панель с вкладками.

Элемент управления, который предоставляет горизонтальную панель с вкладками. Похож на [TabContainer](type-TabContainer.md), но отвечает только за отрисовку вкладок, не взаимодействуя с дочерними элементами.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-0569fce3767881"></a>

### `add_tab(title: String = "", icon: Texture2D = null) → void`

[tab_bar.cpp, строка 1407](../source/scene/3f5a01c14c6577.html#f53)

Добавляет новую вкладку.

<a id="entry-c3157b6f4fdcce"></a>

### `clear_tabs() → void`

[tab_bar.cpp, строка 1434](../source/scene/3f5a01c14c6577.html#f54)

Очищает все вкладки.

<a id="entry-4b66039468c240"></a>

### `ensure_tab_visible(idx: int) → void`

[tab_bar.cpp, строка 1979](../source/scene/3f5a01c14c6577.html#f76)

Перемещает вид прокрутки, чтобы сделать вкладку видимой.

<a id="entry-0e5678f905a988"></a>

### `get_offset_buttons_visible() → bool`

[tab_bar.cpp, строка 922](../source/scene/3f5a01c14c6577.html#f24)

Модификаторы `const`

Возвращает `true`, если кнопки смещения (те, которые появляются, когда недостаточно места для всех вкладок) видны.

<a id="entry-ed83c15051316d"></a>

### `get_previous_tab() → int`

[tab_bar.cpp, строка 857](../source/scene/3f5a01c14c6577.html#f16)

Модификаторы `const`

Возвращает индекс предыдущей активной вкладки.

<a id="entry-fe8f2a7dd2425a"></a>

### `get_tab_button_icon(tab_idx: int) → Texture2D`

[tab_bar.cpp, строка 1163](../source/scene/3f5a01c14c6577.html#f47)

Модификаторы `const`

Возвращает значок для правой кнопки вкладки с индексом `tab_idx` или `null`, если у правой кнопки нет значка.

<a id="entry-86716f127321ee"></a>

### `get_tab_icon(tab_idx: int) → Texture2D`

[tab_bar.cpp, строка 1024](../source/scene/3f5a01c14c6577.html#f34)

Модификаторы `const`

Возвращает значок для вкладки с индексом `tab_idx` или `null`, если у вкладки нет значка.

<a id="entry-8e668fc4262594"></a>

### `get_tab_icon_max_width(tab_idx: int) → int`

[tab_bar.cpp, строка 1048](../source/scene/3f5a01c14c6577.html#f36)

Модификаторы `const`

Возвращает максимально допустимую ширину значка для вкладки с индексом `tab_idx`.

<a id="entry-e4555339d99020"></a>

### `get_tab_idx_at_point(point: Vector2) → int`

[tab_bar.cpp, строка 1729](../source/scene/3f5a01c14c6577.html#f64)

Модификаторы `const`

Возвращает индекс вкладки в локальных координатах `point`. Возвращает `-1`, если точка находится за пределами границ элемента управления или если в запрошенной позиции нет вкладки.

<a id="entry-9ddcc25572fb4c"></a>

### `get_tab_language(tab_idx: int) → String`

[tab_bar.cpp, строка 1000](../source/scene/3f5a01c14c6577.html#f32)

Модификаторы `const`

Возвращает код языка заголовка вкладки.

<a id="entry-2cdcc6808be2bc"></a>

### `get_tab_metadata(tab_idx: int) → Variant`

[tab_bar.cpp, строка 1139](../source/scene/3f5a01c14c6577.html#f45)

Модификаторы `const`

Возвращает значение метаданных, заданное для вкладки с индексом `tab_idx`, используя `set_tab_metadata`. Если ранее метаданные не были заданы, по умолчанию возвращается `null`.

<a id="entry-95613408511c5c"></a>

### `get_tab_offset() → int`

[tab_bar.cpp, строка 918](../source/scene/3f5a01c14c6577.html#f23)

Модификаторы `const`

Возвращает количество скрытых вкладок, смещенных влево.

<a id="entry-d7c2ad989042fb"></a>

### `get_tab_rect(tab_idx: int) → Rect2`

[tab_bar.cpp, строка 2029](../source/scene/3f5a01c14c6577.html#f77)

Модификаторы `const`

Возвращает [Rect2](type-Rect2.md) вкладки с локальным положением и размером.

<a id="entry-77fbdbd67d1489"></a>

### `get_tab_text_direction(tab_idx: int) → int`

[tab_bar.cpp, строка 976](../source/scene/3f5a01c14c6577.html#f30)

Модификаторы `const`

Перечисление результата `Control.TextDirection`

Возвращает базовое направление написания текста заголовка вкладки.

<a id="entry-04ef8e69072ee1"></a>

### `get_tab_title(tab_idx: int) → String`

[tab_bar.cpp, строка 947](../source/scene/3f5a01c14c6577.html#f26)

Модификаторы `const`

Возвращает заголовок вкладки по индексу `tab_idx`.

<a id="entry-143e0cb9d7b7b5"></a>

### `get_tab_tooltip(tab_idx: int) → String`

[tab_bar.cpp, строка 958](../source/scene/3f5a01c14c6577.html#f28)

Модификаторы `const`

Возвращает текст всплывающей подсказки вкладки с индексом `tab_idx`.

<a id="entry-1a8865f7962592"></a>

### `is_tab_disabled(tab_idx: int) → bool`

[tab_bar.cpp, строка 1104](../source/scene/3f5a01c14c6577.html#f41)

Модификаторы `const`

Возвращает `true`, если вкладка с индексом `tab_idx` отключена.

<a id="entry-1b6b28f03a8122"></a>

### `is_tab_hidden(tab_idx: int) → bool`

[tab_bar.cpp, строка 1129](../source/scene/3f5a01c14c6577.html#f43)

Модификаторы `const`

Возвращает `true`, если вкладка с индексом `tab_idx` скрыта.

<a id="entry-d4b212c3ad9f87"></a>

### `move_tab(from: int, to: int) → void`

[tab_bar.cpp, строка 1818](../source/scene/3f5a01c14c6577.html#f71)

Перемещает вкладку из `from` в `to`.

<a id="entry-fb8dc865f62994"></a>

### `remove_tab(tab_idx: int) → void`

[tab_bar.cpp, строка 1458](../source/scene/3f5a01c14c6577.html#f55)

Удаляет вкладку с индексом `tab_idx`.

<a id="entry-f975d855800c68"></a>

### `select_next_available() → bool`

[tab_bar.cpp, строка 902](../source/scene/3f5a01c14c6577.html#f21)

Выбирает первую доступную вкладку с большим индексом, чем выбранная в данный момент. Возвращает `true`, если выбор вкладки изменился.

<a id="entry-d79d7398a2aaed"></a>

### `select_previous_available() → bool`

[tab_bar.cpp, строка 894](../source/scene/3f5a01c14c6577.html#f20)

Выбирает первую доступную вкладку с индексом ниже текущего выбранного. Возвращает `true`, если выбор вкладки изменился.

<a id="entry-56a1d09104c9af"></a>

### `set_tab_button_icon(tab_idx: int, icon: Texture2D) → void`

[tab_bar.cpp, строка 1144](../source/scene/3f5a01c14c6577.html#f46)

Устанавливает `icon` для кнопки вкладки с индексом `tab_idx` (расположенной справа, перед кнопкой закрытия), делая ее видимой и нажимаемой (см. `tab_button_pressed`). Присвоение ей значения `null` скроет кнопку.

<a id="entry-31c2f704828263"></a>

### `set_tab_disabled(tab_idx: int, disabled: bool) → void`

[tab_bar.cpp, строка 1084](../source/scene/3f5a01c14c6577.html#f40)

Если `disabled` равен `true`, отключает вкладку с индексом `tab_idx`, делая ее неинтерактивной.

<a id="entry-2a73a103ff098b"></a>

### `set_tab_hidden(tab_idx: int, hidden: bool) → void`

[tab_bar.cpp, строка 1109](../source/scene/3f5a01c14c6577.html#f42)

Если `hidden` равен `true`, скрывает вкладку с индексом `tab_idx`, заставляя ее исчезнуть из области вкладок.

<a id="entry-4a934b78ac1380"></a>

### `set_tab_icon(tab_idx: int, icon: Texture2D) → void`

[tab_bar.cpp, строка 1005](../source/scene/3f5a01c14c6577.html#f33)

Устанавливает `icon` для вкладки с индексом `tab_idx`.

<a id="entry-29c25a5446d52a"></a>

### `set_tab_icon_max_width(tab_idx: int, width: int) → void`

[tab_bar.cpp, строка 1029](../source/scene/3f5a01c14c6577.html#f35)

Устанавливает максимально допустимую ширину значка для вкладки с индексом `tab_idx`. Это ограничение применяется поверх размера значка по умолчанию и поверх `icon_max_width`. Высота регулируется в соответствии с соотношением значка.

<a id="entry-8cf20fcaa25bcb"></a>

### `set_tab_language(tab_idx: int, language: String) → void`

[tab_bar.cpp, строка 981](../source/scene/3f5a01c14c6577.html#f31)

Устанавливает языковой код заголовка вкладки с индексом `tab_idx` равным `language`. Это используется для алгоритмов переноса строк и формирования текста. Если `language` пустое значение, используется текущая локаль.

<a id="entry-23163790e811b8"></a>

### `set_tab_metadata(tab_idx: int, metadata: Variant) → void`

[tab_bar.cpp, строка 1134](../source/scene/3f5a01c14c6577.html#f44)

Устанавливает значение метаданных для вкладки с индексом `tab_idx`, которое можно получить позже с помощью `get_tab_metadata`.

<a id="entry-4240c53d926542"></a>

### `set_tab_text_direction(tab_idx: int, direction: int) → void`

[tab_bar.cpp, строка 963](../source/scene/3f5a01c14c6577.html#f29)

Аргумент `direction` · Перечисление `Control.TextDirection`

Устанавливает направление написания заголовка вкладки.

<a id="entry-89aaf4d4581341"></a>

### `set_tab_title(tab_idx: int, title: String) → void`

[tab_bar.cpp, строка 926](../source/scene/3f5a01c14c6577.html#f25)

Устанавливает `title` для вкладки с индексом `tab_idx`.

<a id="entry-70be3ca2c99d9d"></a>

### `set_tab_tooltip(tab_idx: int, tooltip: String) → void`

[tab_bar.cpp, строка 952](../source/scene/3f5a01c14c6577.html#f27)

Устанавливает `tooltip` для вкладки с индексом `tab_idx`.
**Примечание:** По умолчанию, если `tooltip` пуст и текст вкладки обрезан (не все символы помещаются во вкладку), заголовок будет отображаться как всплывающая подсказка. Чтобы скрыть всплывающую подсказку, назначьте `" "` в качестве текста `tooltip`.

## Свойства

<a id="entry-73491bde82b2b4"></a>

### `clip_tabs`

Тип `bool` · Запись `set_clip_tabs` · Чтение `get_clip_tabs` · По умолчанию `true`

Если `true`, вкладки, выходящие за пределы ширины этого узла, будут скрыты, отображая вместо этого две кнопки навигации. В противном случае минимальный размер этого узла обновляется так, чтобы все вкладки были видны.

<a id="entry-0f003e0a775c6e"></a>

### `close_with_middle_mouse`

Тип `bool` · Запись `set_close_with_middle_mouse` · Чтение `get_close_with_middle_mouse` · По умолчанию `true`

Если `true`, то щелчок средней кнопкой мыши по вкладке вызовет сигнал `tab_close_pressed`.

<a id="entry-31e0da4323080f"></a>

### `current_tab`

Тип `int` · Запись `set_current_tab` · Чтение `get_current_tab` · По умолчанию `-1`

Индекс текущей выбранной вкладки. Значение `-1` означает, что вкладка не выбрана, и может быть установлено только тогда, когда `deselect_enabled` равно `true` или если все вкладки скрыты или отключены.

<a id="entry-acc0052ce60cff"></a>

### `deselect_enabled`

Тип `bool` · Запись `set_deselect_enabled` · Чтение `get_deselect_enabled` · По умолчанию `false`

Если `true`, все вкладки могут быть отменены, так что ни одна вкладка не будет выбрана. Щелкните по текущей вкладке, чтобы отменить ее выбор.

<a id="entry-82d1297f7e2696"></a>

### `drag_to_rearrange_enabled`

Тип `bool` · Запись `set_drag_to_rearrange_enabled` · Чтение `get_drag_to_rearrange_enabled` · По умолчанию `false`

Если `true`, вкладки можно переставлять перетаскиванием мыши.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для TabBar.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-11b36bb2ec3e0c"></a>

### `max_tab_width`

Тип `int` · Запись `set_max_tab_width` · Чтение `get_max_tab_width` · По умолчанию `0`

Устанавливает максимальную ширину, которой должны быть ограничены все вкладки. Неограниченно, если установлено значение `0`.

<a id="entry-1876aa56438458"></a>

### `scroll_to_selected`

Тип `bool` · Запись `set_scroll_to_selected` · Чтение `get_scroll_to_selected` · По умолчанию `true`

Если `true`, смещение вкладки будет изменено, чтобы сохранить видимой текущую выбранную вкладку.

<a id="entry-0885386b115d07"></a>

### `scrolling_enabled`

Тип `bool` · Запись `set_scrolling_enabled` · Чтение `get_scrolling_enabled` · По умолчанию `true`

если `true`, колесо прокрутки мыши можно использовать для навигации по прокручиваемому виду.

<a id="entry-eb89b09423a516"></a>

### `select_with_rmb`

Тип `bool` · Запись `set_select_with_rmb` · Чтение `get_select_with_rmb` · По умолчанию `false`

Если `true`, позволяет выбрать вкладку правой кнопкой мыши.

<a id="entry-4bee6b50b1abaa"></a>

### `switch_on_drag_hover`

Тип `bool` · Запись `set_switch_on_drag_hover` · Чтение `get_switch_on_drag_hover` · По умолчанию `true`

Если `true`, то при наведении курсора на вкладку во время перетаскивания элемента произойдет переключение на эту вкладку. При наведении курсора на другую вкладку для изменения ее порядка это не сработает. Задержка при этом определяется параметром `hover_switch_wait_msec`.

<a id="entry-8cdefc8cf4e8f9"></a>

### `tab_alignment`

Тип `int` · Запись `set_tab_alignment` · Чтение `get_tab_alignment` · Перечисление `TabBar.AlignmentMode` · По умолчанию `0`

Горизонтальное выравнивание вкладок.

<a id="entry-90c466b68dbd54"></a>

### `tab_close_display_policy`

Тип `int` · Запись `set_tab_close_display_policy` · Чтение `get_tab_close_display_policy` · Перечисление `TabBar.CloseButtonDisplayPolicy` · По умолчанию `0`

Когда на вкладках появится кнопка закрытия.

<a id="entry-264c59c48081a6"></a>

### `tab_count`

Тип `int` · Запись `set_tab_count` · Чтение `get_tab_count` · По умолчанию `0`

Количество вкладок, находящихся в данный момент на панели.

<a id="entry-a398d728b1e979"></a>

### `tab_{index}/disabled`

Тип `bool` · По умолчанию `false`

Если `true`, вкладка с `index` отключена.
**Примечание:** `index` находится в диапазоне `0 .. tab_count - 1`.

<a id="entry-ac57ef987d4b0b"></a>

### `tab_{index}/icon`

Тип `Texture2D`

Если `true`, вкладка с `index` скрыта.
**Примечание:** `index` находится в диапазоне `0 .. tab_count - 1`.

<a id="entry-44a1f64d19584f"></a>

### `tab_{index}/title`

Тип `String` · По умолчанию `""`

Текст заголовка вкладки с `index`.
**Примечание:** `index` находится в диапазоне `0 .. tab_count - 1`.

<a id="entry-d15147a585d5b7"></a>

### `tab_{index}/tooltip`

Тип `String` · По умолчанию `""`

Текст всплывающей подсказки для вкладки с `index`.
**Примечание:** `index` находится в диапазоне `0 .. tab_count - 1`.

<a id="entry-2c24e8a55de24d"></a>

### `tabs_rearrange_group`

Тип `int` · Запись `set_tabs_rearrange_group` · Чтение `get_tabs_rearrange_group` · По умолчанию `-1`

[TabBar](type-TabBar.md) с одинаковым идентификатором группы перестановки позволят перетаскивать вкладки между ними. Включите перетаскивание с помощью `drag_to_rearrange_enabled`.
Установка этого значения в `-1` отключит перестановку между [TabBar](type-TabBar.md).

## Элементы темы

<a id="entry-c61bcde624ce84"></a>

### `drop_mark_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет модуляции для значка `drop_mark`.

<a id="entry-376ca23ecf43dc"></a>

### `font_disabled_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 0.5)`

Цвет шрифта отключенных вкладок.

<a id="entry-89da1e6ad4a101"></a>

### `font_hovered_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

Цвет шрифта вкладки, на которую в данный момент наведен курсор. Не применяется к выбранной вкладке.

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок контура текста названия вкладки.

<a id="entry-b53d2ecfe190c8"></a>

### `font_selected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

Цвет шрифта текущей выбранной вкладки.

<a id="entry-38c567e58bc449"></a>

### `font_unselected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.7, 0.7, 0.7, 1)`

Цвет шрифта остальных, невыбранных вкладок.

<a id="entry-f6e98f194aed67"></a>

### `icon_disabled_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет значков отключенных вкладок.

<a id="entry-3389c4496af3dd"></a>

### `icon_hovered_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет значка текущей вкладки, на которую наведен курсор. Не применяется к выбранной вкладке.

<a id="entry-642ab3f91c355c"></a>

### `icon_selected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет значка текущей выбранной вкладки.

<a id="entry-528ba86cdf5822"></a>

### `icon_unselected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет значков других, невыбранных вкладок.

<a id="entry-47216ba98442fd"></a>

### `h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное разделение между элементами внутри вкладок.

<a id="entry-41da17644d53a3"></a>

### `hover_switch_wait_msec`

Категория темы `constant` · Тип `int` · По умолчанию `500`

При перетаскивании элементов это количество миллисекунд, которое нужно подождать перед переключением вкладки.

<a id="entry-d1083dd6a8371f"></a>

### `icon_max_width`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Максимально допустимая ширина значка вкладки. Это ограничение применяется поверх размера значка по умолчанию, но до значения, установленного с помощью `set_tab_icon_max_width`. Высота регулируется в соответствии с соотношением значка.

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста вкладки.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* больше значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-8238da8b786a68"></a>

### `tab_separation`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Пространство между вкладками на панели вкладок.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

Шрифт, используемый для отображения названий вкладок.

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта названий вкладок.

<a id="entry-2562fcbe0c6ea9"></a>

### `close`

Категория темы `icon` · Тип `Texture2D`

Значок для кнопки закрытия (см. `tab_close_display_policy`).

<a id="entry-dc37a095f5f754"></a>

### `decrement`

Категория темы `icon` · Тип `Texture2D`

Значок для кнопки со стрелкой влево, которая появляется, когда вкладок слишком много, чтобы поместиться в ширину контейнера. Когда кнопка отключена (т.е. видна первая вкладка), она выглядит полупрозрачной.

<a id="entry-593efd4d72e386"></a>

### `decrement_highlight`

Категория темы `icon` · Тип `Texture2D`

Значок для кнопки со стрелкой влево, которая появляется, когда вкладок слишком много, чтобы поместиться в ширину контейнера. Используется, когда на кнопку наведен курсор.

<a id="entry-1cda050c85c041"></a>

### `drop_mark`

Категория темы `icon` · Тип `Texture2D`

Значок, показывающий, куда будет помещена перетаскиваемая вкладка (см. `drag_to_rearrange_enabled`).

<a id="entry-7adaad799266d4"></a>

### `increment`

Категория темы `icon` · Тип `Texture2D`

Значок для кнопки со стрелкой вправо, которая появляется, когда вкладок слишком много, чтобы вписаться в ширину контейнера. Когда кнопка отключена (т.е. видна последняя вкладка), она становится полупрозрачной.

<a id="entry-6fe1289d083e40"></a>

### `increment_highlight`

Категория темы `icon` · Тип `Texture2D`

Значок для кнопки со стрелкой вправо, которая появляется, когда вкладок слишком много, чтобы поместиться в ширину контейнера. Используется, когда на кнопку наведен курсор.

<a id="entry-e95e42e4f6eec0"></a>

### `button_highlight`

Категория темы `style` · Тип `StyleBox`

Фон вкладки и кнопок закрытия при наведении на них курсора.

<a id="entry-104245b8ee53cd"></a>

### `button_pressed`

Категория темы `style` · Тип `StyleBox`

Фон вкладки и кнопки закрытия при нажатии.

<a id="entry-d5bca9e20a4370"></a>

### `tab_disabled`

Категория темы `style` · Тип `StyleBox`

Стиль отключенных вкладок.

<a id="entry-94102d568cd3f1"></a>

### `tab_focus`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется, когда [TabBar](type-TabBar.md) находится в фокусе. `tab_focus` [StyleBox](type-StyleBox.md) отображается *над* базовой [StyleBox](type-StyleBox.md) выбранной вкладки, поэтому следует использовать частично прозрачный [StyleBox](type-StyleBox.md), чтобы базовый [StyleBox](type-StyleBox.md) оставался видимым. [StyleBox](type-StyleBox.md) представляющий контур или подчеркивание, хорошо подходит для этой цели. Чтобы отключить визуальный эффект фокуса, назначьте ресурс [StyleBoxEmpty](type-StyleBoxEmpty.md). Обратите внимание, что отключение визуального эффекта фокуса навредит удобству использования навигации с помощью клавиатуры/контроллера, поэтому это не рекомендуется по соображениям доступности.

<a id="entry-f37b1dec002c42"></a>

### `tab_hovered`

Категория темы `style` · Тип `StyleBox`

Стиль текущей наведенной вкладки. Не применяется к выбранной вкладке.
**Примечание:** Этот стиль будет отрисован с той же шириной, что и `tab_unselected` как минимум.

<a id="entry-7312d7b2c22ea6"></a>

### `tab_selected`

Категория темы `style` · Тип `StyleBox`

Стиль текущей выбранной вкладки.

<a id="entry-c9b75aeca47ffb"></a>

### `tab_unselected`

Категория темы `style` · Тип `StyleBox`

Стиль остальных, невыбранных вкладок.

## Сигналы

<a id="entry-ae2b78ed5e471d"></a>

### `active_tab_rearranged(idx_to: int)`

Выдается, когда активная вкладка перестраивается с помощью перетаскивания мышью. См. `drag_to_rearrange_enabled`.

<a id="entry-c6ea8788509224"></a>

### `tab_button_pressed(tab: int)`

Вызывается при нажатии правой кнопки вкладки. См. `set_tab_button_icon`.

<a id="entry-5e9b379b9853c3"></a>

### `tab_changed(tab: int)`

Возникает при переключении на другую вкладку.

<a id="entry-91125eb57040d6"></a>

### `tab_clicked(tab: int)`

Выдается при нажатии на вкладку, даже если это текущая вкладка.

<a id="entry-bd6b8cbf6761e4"></a>

### `tab_close_pressed(tab: int)`

Генерируется при нажатии кнопки закрытия вкладки или, если параметр `close_with_middle_mouse` имеет значение `true`, при щелчке средней кнопкой мыши по вкладке.
**Примечание:** Вкладки не закрываются автоматически; это поведение необходимо запрограммировать вручную. Например:



```gdscript
$TabBar.tab_close_pressed.connect($TabBar.remove_tab)
```




```csharp
GetNode<TabBar>("TabBar").TabClosePressed += GetNode<TabBar>("TabBar").RemoveTab;
```

<a id="entry-ee9391529ade7b"></a>

### `tab_hovered(tab: int)`

Выдается при наведении указателя мыши на вкладку.

<a id="entry-db6e77cf22bd1e"></a>

### `tab_rmb_clicked(tab: int)`

Вызывается при щелчке правой кнопкой мыши по вкладке.

<a id="entry-eff6cef43828a5"></a>

### `tab_selected(tab: int)`

Испускается при выборе вкладки с помощью щелчка, направленного ввода или скрипта, даже если это текущая вкладка.

## Константы и перечисления

<a id="entry-05eb597e58de06"></a>

### `ALIGNMENT_LEFT`

Значение `0` · Перечисление `AlignmentMode`

Выравнивает вкладки по левому краю.

<a id="entry-64c44f27f00fd4"></a>

### `ALIGNMENT_CENTER`

Значение `1` · Перечисление `AlignmentMode`

Выравнивает вкладки посередине.

<a id="entry-ac8288a040cd86"></a>

### `ALIGNMENT_RIGHT`

Значение `2` · Перечисление `AlignmentMode`

Выравнивает вкладки по правому краю.

<a id="entry-cf06e6ebf1e11b"></a>

### `ALIGNMENT_MAX`

Значение `3` · Перечисление `AlignmentMode`

Представляет размер перечисления `AlignmentMode`.

<a id="entry-e40bc8fb9709b3"></a>

### `CLOSE_BUTTON_SHOW_NEVER`

Значение `0` · Перечисление `CloseButtonDisplayPolicy`

Никогда не показывать кнопки закрытия.

<a id="entry-1b8221c281828f"></a>

### `CLOSE_BUTTON_SHOW_ACTIVE_ONLY`

Значение `1` · Перечисление `CloseButtonDisplayPolicy`

Показывать кнопку закрытия только на активной в данный момент вкладке.

<a id="entry-7a3ca7b5d3104b"></a>

### `CLOSE_BUTTON_SHOW_ALWAYS`

Значение `2` · Перечисление `CloseButtonDisplayPolicy`

Показывать кнопку закрытия на всех вкладках.

<a id="entry-fdc6cdf148abf8"></a>

### `CLOSE_BUTTON_MAX`

Значение `3` · Перечисление `CloseButtonDisplayPolicy`

Представляет размер перечисления `CloseButtonDisplayPolicy`.

## Дополнительные методы в дампе Windows

<a id="entry-1b56c32a1cdd1a"></a>

### `set_tab_count(count: int) → void`

[tab_bar.cpp, строка 765](../source/scene/3f5a01c14c6577.html#f12)

Записывает значение свойства `tab_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f9e93558d87031"></a>

### `get_tab_count() → int`

[tab_bar.cpp, строка 817](../source/scene/3f5a01c14c6577.html#f13)

Возвращает значение свойства `tab_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-03212a8a69a3e0"></a>

### `set_current_tab(tab_idx: int) → void`

[tab_bar.cpp, строка 821](../source/scene/3f5a01c14c6577.html#f14)

Записывает значение свойства `current_tab`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ce7c3590ae78fe"></a>

### `get_current_tab() → int`

[tab_bar.cpp, строка 853](../source/scene/3f5a01c14c6577.html#f15)

Возвращает значение свойства `current_tab`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-28b36e570bfe26"></a>

### `set_tab_alignment(alignment: enum::TabBar.AlignmentMode) → void`

[tab_bar.cpp, строка 1773](../source/scene/3f5a01c14c6577.html#f66)

Записывает значение свойства `tab_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d90603b0327a55"></a>

### `get_tab_alignment() → enum::TabBar.AlignmentMode`

[tab_bar.cpp, строка 1786](../source/scene/3f5a01c14c6577.html#f67)

Возвращает значение свойства `tab_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b91961c986d8a2"></a>

### `set_clip_tabs(clip_tabs: bool) → void`

[tab_bar.cpp, строка 1790](../source/scene/3f5a01c14c6577.html#f68)

Записывает значение свойства `clip_tabs`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9a729212ec1a3d"></a>

### `get_clip_tabs() → bool`

[tab_bar.cpp, строка 1810](../source/scene/3f5a01c14c6577.html#f69)

Возвращает значение свойства `clip_tabs`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cb82abffe752f3"></a>

### `set_close_with_middle_mouse(enabled: bool) → void`

[tab_bar.cpp, строка 2039](../source/scene/3f5a01c14c6577.html#f78)

Записывает значение свойства `close_with_middle_mouse`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1f4eec6ad4a3c"></a>

### `get_close_with_middle_mouse() → bool`

[tab_bar.cpp, строка 2043](../source/scene/3f5a01c14c6577.html#f79)

Возвращает значение свойства `close_with_middle_mouse`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-31ff07ae780891"></a>

### `set_tab_close_display_policy(policy: enum::TabBar.CloseButtonDisplayPolicy) → void`

[tab_bar.cpp, строка 2047](../source/scene/3f5a01c14c6577.html#f80)

Записывает значение свойства `tab_close_display_policy`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-232c3ef4be13e8"></a>

### `get_tab_close_display_policy() → enum::TabBar.CloseButtonDisplayPolicy`

[tab_bar.cpp, строка 2066](../source/scene/3f5a01c14c6577.html#f81)

Возвращает значение свойства `tab_close_display_policy`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3d62cbff4d73db"></a>

### `set_max_tab_width(width: int) → void`

[tab_bar.cpp, строка 2070](../source/scene/3f5a01c14c6577.html#f82)

Записывает значение свойства `max_tab_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dee3131dd2e1bc"></a>

### `get_max_tab_width() → int`

[tab_bar.cpp, строка 2089](../source/scene/3f5a01c14c6577.html#f83)

Возвращает значение свойства `max_tab_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2f252f04eaafeb"></a>

### `set_scrolling_enabled(enabled: bool) → void`

[tab_bar.cpp, строка 2093](../source/scene/3f5a01c14c6577.html#f84)

Записывает значение свойства `scrolling_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-143639ab21d8ea"></a>

### `get_scrolling_enabled() → bool`

[tab_bar.cpp, строка 2097](../source/scene/3f5a01c14c6577.html#f85)

Возвращает значение свойства `scrolling_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79e7e78370ecd9"></a>

### `set_drag_to_rearrange_enabled(enabled: bool) → void`

[tab_bar.cpp, строка 2101](../source/scene/3f5a01c14c6577.html#f86)

Записывает значение свойства `drag_to_rearrange_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b29999cb3735a2"></a>

### `get_drag_to_rearrange_enabled() → bool`

[tab_bar.cpp, строка 2105](../source/scene/3f5a01c14c6577.html#f87)

Возвращает значение свойства `drag_to_rearrange_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb3ab31a55e565"></a>

### `set_switch_on_drag_hover(enabled: bool) → void`

[tab_bar.cpp, строка 2128](../source/scene/3f5a01c14c6577.html#f92)

Записывает значение свойства `switch_on_drag_hover`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-da359a08c7e596"></a>

### `get_switch_on_drag_hover() → bool`

[tab_bar.cpp, строка 2132](../source/scene/3f5a01c14c6577.html#f93)

Возвращает значение свойства `switch_on_drag_hover`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-234d8d64b06bca"></a>

### `set_tabs_rearrange_group(group_id: int) → void`

[tab_bar.cpp, строка 2109](../source/scene/3f5a01c14c6577.html#f88)

Записывает значение свойства `tabs_rearrange_group`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ef7b0ec7070635"></a>

### `get_tabs_rearrange_group() → int`

[tab_bar.cpp, строка 2113](../source/scene/3f5a01c14c6577.html#f89)

Возвращает значение свойства `tabs_rearrange_group`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7569e3dc026d03"></a>

### `set_scroll_to_selected(enabled: bool) → void`

[tab_bar.cpp, строка 2117](../source/scene/3f5a01c14c6577.html#f90)

Записывает значение свойства `scroll_to_selected`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-168f726bb93db3"></a>

### `get_scroll_to_selected() → bool`

[tab_bar.cpp, строка 2124](../source/scene/3f5a01c14c6577.html#f91)

Возвращает значение свойства `scroll_to_selected`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dc17d80d7c09b4"></a>

### `set_select_with_rmb(enabled: bool) → void`

[tab_bar.cpp, строка 2136](../source/scene/3f5a01c14c6577.html#f94)

Записывает значение свойства `select_with_rmb`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cf9fd29428fd67"></a>

### `get_select_with_rmb() → bool`

[tab_bar.cpp, строка 2140](../source/scene/3f5a01c14c6577.html#f95)

Возвращает значение свойства `select_with_rmb`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-00d973da0ad366"></a>

### `set_deselect_enabled(enabled: bool) → void`

[tab_bar.cpp, строка 2144](../source/scene/3f5a01c14c6577.html#f96)

Записывает значение свойства `deselect_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea24d471fd3bbc"></a>

### `get_deselect_enabled() → bool`

[tab_bar.cpp, строка 2154](../source/scene/3f5a01c14c6577.html#f97)

Возвращает значение свойства `deselect_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/tab_bar.cpp](../source/scene/3f5a01c14c6577.html)
- [scene/gui/tab_bar.h](../source/scene/d110a48c1c505e.html)
