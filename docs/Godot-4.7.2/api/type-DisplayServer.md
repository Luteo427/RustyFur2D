# DisplayServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/DisplayServer.xml)

Серверный интерфейс для низкоуровневого управления окнами.

[DisplayServer](type-DisplayServer.md) обрабатывает все, что связано с управлением окнами. Он отделен от [OS](type-OS.md), поскольку одна операционная система может поддерживать несколько серверов отображения.
**Режим Headless:** Запуск движка с `--headless` [аргументом командной строки](../manual/tutorials/editor/command_line_tutorial.html) отключает все функции рендеринга и управления окнами. Большинство функций из [DisplayServer](type-DisplayServer.md) в этом случае будут возвращать фиктивные значения.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-a7b550765e0677"></a>

### `accessibility_create_element(window_id: int, role: int) → RID`

[display_server.cpp, строка 646](../source/servers/741d8a4750127a.html#f94)

Аргумент `role` · Перечисление `DisplayServer.AccessibilityRole`

Создает новый, пустой ресурс элемента доступности.
**Примечание:** Элемент доступности создается и освобождается автоматически для каждого [Node](type-Node.md). В общем случае эту функцию не следует вызывать вручную.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-bea84cf7714d6e"></a>

### `accessibility_create_sub_element(parent_rid: RID, role: int, insert_pos: int = -1) → RID`

[display_server.cpp, строка 654](../source/servers/741d8a4750127a.html#f95)

Аргумент `role` · Перечисление `DisplayServer.AccessibilityRole`

Создает новый, пустой ресурс подэлемента доступности. Подэлементы могут использоваться для предоставления информации о доступности для объектов, которые не являются [Node](type-Node.md), таких как элементы списка, ячейки таблицы или пункты меню. Подэлементы освобождаются автоматически при освобождении родительского элемента или могут быть освобождены заранее с помощью метода `accessibility_free_element`.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-b74f49e42d46c9"></a>

### `accessibility_create_sub_text_edit_elements(parent_rid: RID, shaped_text: RID, min_height: float, insert_pos: int = -1, is_last_line: bool = false) → RID`

[display_server.cpp, строка 662](../source/servers/741d8a4750127a.html#f96)

Создает новый пустой подэлемент доступности из буфера текста определенной формы. Подэлементы освобождаются автоматически при освобождении родительского элемента или могут быть освобождены досрочно с помощью метода `accessibility_free_element`.
Если `is_last_line` имеет значение `true`, к содержимому текста не добавляется завершающая новая строка. Установите значение `true` для последней строки в многострочных текстовых полях и для однострочных текстовых полей.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-b0ef46b2e648eb"></a>

### `accessibility_element_get_meta(id: RID) → Variant`

[display_server.cpp, строка 690](../source/servers/741d8a4750127a.html#f100)

Модификаторы `const`

Возвращает метаданные элемента доступности `id`.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-a2eb3dee05810f"></a>

### `accessibility_element_set_meta(id: RID, meta: Variant) → void`

[display_server.cpp, строка 684](../source/servers/741d8a4750127a.html#f99)

Устанавливает метаданные элемента доступности `id` равными `meta`.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-29bcdf07168893"></a>

### `accessibility_free_element(id: RID) → void`

[display_server.cpp, строка 678](../source/servers/741d8a4750127a.html#f98)

Освобождает элемент доступности `id`, созданный с помощью `accessibility_create_element`, `accessibility_create_sub_element` или `accessibility_create_sub_text_edit_elements`.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-8cb344f377a1fe"></a>

### `accessibility_get_window_root(window_id: int) → RID`

[display_server.cpp, строка 710](../source/servers/741d8a4750127a.html#f103)

Модификаторы `const`

Возвращает основной элемент доступности собственного окна ОС.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-53350d8a5ade2c"></a>

### `accessibility_has_element(id: RID) → bool`

[display_server.cpp, строка 670](../source/servers/741d8a4750127a.html#f97)

Модификаторы `const`

Возвращает `true`, если `id` является допустимым элементом доступности.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-311e9f6e6f95cb"></a>

### `accessibility_screen_reader_active() → int`

[display_server.h, строка 554](../source/servers/9b43d077856ab0.html#f43)

Модификаторы `const`

Возвращает `1`, если активна программа чтения с экрана, брайлевский дисплей или другое вспомогательное приложение, `0` в противном случае. Возвращает `-1`, если статус неизвестен.
**Примечание:** Этот метод реализован в Linux, macOS и Windows.
**Примечание:** Инструменты отладки специальных возможностей, такие как Accessibility Insights для Windows, Accessibility Inspector (macOS) или AT-SPI Browser (Linux/BSD), не считаются вспомогательными приложениями и не повлияют на это значение. Чтобы протестировать свой проект с помощью этих инструментов, установите `ProjectSettings.accessibility/general/accessibility_support` в `1`.

<a id="entry-06d87086efd43f"></a>

### `accessibility_set_window_focused(window_id: int, focused: bool) → void`

[display_server.cpp, строка 724](../source/servers/741d8a4750127a.html#f105)

Устанавливает состояние фокуса окна для вспомогательных приложений.
**Примечание:** Этот метод реализован в Linux, macOS и Windows.
**Примечание:** Только для опытных пользователей! Объекты [Window](type-Window.md) вызывают этот метод автоматически.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-7587c83fe37a01"></a>

### `accessibility_set_window_rect(window_id: int, rect_out: Rect2, rect_in: Rect2) → void`

[display_server.cpp, строка 718](../source/servers/741d8a4750127a.html#f104)

Устанавливает внешние (с украшениями) и внутренние (без украшений) границы окна для вспомогательных приложений.
**Примечание:** Этот метод реализован в Linux, macOS и Windows.
**Примечание:** Только для опытных пользователей! Объекты [Window](type-Window.md) вызывают этот метод автоматически.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-127f6167912d77"></a>

### `accessibility_should_increase_contrast() → int`

[display_server.h, строка 551](../source/servers/9b43d077856ab0.html#f40)

Модификаторы `const`

Возвращает `1`, если следует использовать высококонтрастную тему пользовательского интерфейса, в противном случае `0`. Возвращает `-1`, если статус неизвестен.
**Примечание:** Этот метод реализован в Linux (X11/Wayland, GNOME), macOS и Windows.

<a id="entry-a6e04c2bd920e9"></a>

### `accessibility_should_reduce_animation() → int`

[display_server.h, строка 552](../source/servers/9b43d077856ab0.html#f41)

Модификаторы `const`

Возвращает `1`, если мигание, мерцание и другой движущийся контент, который может вызвать припадки у пользователей с фоточувствительной эпилепсией, следует отключить, в противном случае — `0`. Возвращает `-1`, если статус неизвестен.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-f7500843513c84"></a>

### `accessibility_should_reduce_transparency() → int`

[display_server.h, строка 553](../source/servers/9b43d077856ab0.html#f42)

Модификаторы `const`

Возвращает `1`, если фоновые изображения, прозрачность и другие функции, которые могут уменьшить контраст между передним планом и фоном, должны быть отключены, `0` в противном случае. Возвращает `-1`, если статус неизвестен.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-664f68133d5c29"></a>

### `accessibility_update_add_action(id: RID, action: int, callable: Callable) → void`

[display_server.cpp, строка 880](../source/servers/741d8a4750127a.html#f131)

Аргумент `action` · Перечисление `DisplayServer.AccessibilityAction`

Добавляет обратный вызов для действия доступности (действие, которое может быть выполнено с помощью специальной команды экранного диктора или кнопок на дисплее Брайля) и отмечает это действие как поддерживаемое. Обратный вызов действия получает один аргумент [Variant](type-Variant.md), значение которого зависит от типа действия.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-af48db35644356"></a>

### `accessibility_update_add_child(id: RID, child_id: RID) → void`

[display_server.cpp, строка 796](../source/servers/741d8a4750127a.html#f117)

Добавляет дочерний элемент доступности.
**Примечание:** Дочерние и подэлементы [Node](type-Node.md) добавляются в список дочерних элементов автоматически.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-c19a06b3b7579a"></a>

### `accessibility_update_add_custom_action(id: RID, action_id: int, action_description: String) → void`

[display_server.cpp, строка 886](../source/servers/741d8a4750127a.html#f132)

Добавляет поддержку для настраиваемого действия специальных возможностей. `action_id` передается как аргумент обратному вызову действия `ACTION_CUSTOM`.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-ceb89cc9aa3e15"></a>

### `accessibility_update_add_related_controls(id: RID, related_id: RID) → void`

[display_server.cpp, строка 802](../source/servers/741d8a4750127a.html#f118)

Добавляет элемент, который контролируется данным элементом.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-efa9c604597e91"></a>

### `accessibility_update_add_related_described_by(id: RID, related_id: RID) → void`

[display_server.cpp, строка 814](../source/servers/741d8a4750127a.html#f120)

Добавляет элемент, описывающий этот элемент.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-723d609ea6398f"></a>

### `accessibility_update_add_related_details(id: RID, related_id: RID) → void`

[display_server.cpp, строка 808](../source/servers/741d8a4750127a.html#f119)

Добавляет элемент, детализирующий этот элемент.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-d688554a176e14"></a>

### `accessibility_update_add_related_flow_to(id: RID, related_id: RID) → void`

[display_server.cpp, строка 820](../source/servers/741d8a4750127a.html#f121)

Добавляет элемент, в который вливается данный элемент.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-1918bdc0776315"></a>

### `accessibility_update_add_related_labeled_by(id: RID, related_id: RID) → void`

[display_server.cpp, строка 826](../source/servers/741d8a4750127a.html#f122)

Добавляет элемент, маркирующий этот элемент.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-abd00edf75c742"></a>

### `accessibility_update_add_related_radio_group(id: RID, related_id: RID) → void`

[display_server.cpp, строка 832](../source/servers/741d8a4750127a.html#f123)

Добавляет элемент, который является частью той же радиогруппы.
**Примечание:** Этот метод следует вызывать для каждого элемента группы, используя все остальные элементы как `related_id`.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-8c788580f40d4d"></a>

### `accessibility_update_set_active_descendant(id: RID, other_id: RID) → void`

[display_server.cpp, строка 838](../source/servers/741d8a4750127a.html#f124)

Добавляет элемент, который является активным потомком данного элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-972a8c6d86951b"></a>

### `accessibility_update_set_background_color(id: RID, color: Color) → void`

[display_server.cpp, строка 1102](../source/servers/741d8a4750127a.html#f168)

Устанавливает цвет фона элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-a2d1e09584365c"></a>

### `accessibility_update_set_bounds(id: RID, rect: Rect2) → void`

[display_server.cpp, строка 784](../source/servers/741d8a4750127a.html#f115)

Устанавливает ограничивающую рамку элемента относительно положения узла.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-6555c98831c363"></a>

### `accessibility_update_set_checked(id: RID, checekd: bool) → void`

[display_server.cpp, строка 964](../source/servers/741d8a4750127a.html#f145)

Устанавливает состояние проверки элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-807fc45a04fc74"></a>

### `accessibility_update_set_classname(id: RID, classname: String) → void`

[display_server.cpp, строка 1042](../source/servers/741d8a4750127a.html#f158)

Задает имя класса элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-f2cfc8f2878b46"></a>

### `accessibility_update_set_color_value(id: RID, color: Color) → void`

[display_server.cpp, строка 1096](../source/servers/741d8a4750127a.html#f167)

Устанавливает значение цвета элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-d6c0d9efc8f5e4"></a>

### `accessibility_update_set_description(id: RID, description: String) → void`

[display_server.cpp, строка 760](../source/servers/741d8a4750127a.html#f111)

Устанавливает описание доступности элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-413ae8eab85d89"></a>

### `accessibility_update_set_error_message(id: RID, other_id: RID) → void`

[display_server.cpp, строка 868](../source/servers/741d8a4750127a.html#f129)

Устанавливает элемент, содержащий сообщение об ошибке для этого элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-b592e8464cb87c"></a>

### `accessibility_update_set_extra_info(id: RID, name: String) → void`

[display_server.cpp, строка 766](../source/servers/741d8a4750127a.html#f112)

Устанавливает дополнительную информацию о доступности элемента, добавляемую к имени элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-ed1f953bfe780a"></a>

### `accessibility_update_set_flag(id: RID, flag: int, value: bool) → void`

[display_server.cpp, строка 1036](../source/servers/741d8a4750127a.html#f157)

Аргумент `flag` · Перечисление `DisplayServer.AccessibilityFlags`

Устанавливает флаг элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-4874a9a3e5f6cc"></a>

### `accessibility_update_set_focus(id: RID) → void`

[display_server.cpp, строка 704](../source/servers/741d8a4750127a.html#f102)

Устанавливает текущий элемент, находящийся в фокусе.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-19da05c562e58c"></a>

### `accessibility_update_set_foreground_color(id: RID, color: Color) → void`

[display_server.cpp, строка 1108](../source/servers/741d8a4750127a.html#f169)

Устанавливает цвет переднего плана элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-74307e7a34e4d3"></a>

### `accessibility_update_set_in_page_link_target(id: RID, other_id: RID) → void`

[display_server.cpp, строка 862](../source/servers/741d8a4750127a.html#f128)

Устанавливает цель элемента для ссылки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-d95552f4c941e6"></a>

### `accessibility_update_set_language(id: RID, language: String) → void`

[display_server.cpp, строка 1054](../source/servers/741d8a4750127a.html#f160)

Устанавливает язык текста элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-a81b62b3a87a61"></a>

### `accessibility_update_set_list_item_count(id: RID, size: int) → void`

[display_server.cpp, строка 928](../source/servers/741d8a4750127a.html#f139)

Устанавливает количество элементов в списке.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-1d4f90cd84b476"></a>

### `accessibility_update_set_list_item_expanded(id: RID, expanded: bool) → void`

[display_server.cpp, строка 952](../source/servers/741d8a4750127a.html#f143)

Устанавливает развернутый статус элемента списка/дерева.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-d7e389ee5d6c7f"></a>

### `accessibility_update_set_list_item_index(id: RID, index: int) → void`

[display_server.cpp, строка 934](../source/servers/741d8a4750127a.html#f140)

Устанавливает позицию элемента в списке.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-3be08e5722f44a"></a>

### `accessibility_update_set_list_item_level(id: RID, level: int) → void`

[display_server.cpp, строка 940](../source/servers/741d8a4750127a.html#f141)

Устанавливает иерархический уровень элемента в списке.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-0fea20129c24d9"></a>

### `accessibility_update_set_list_item_selected(id: RID, selected: bool) → void`

[display_server.cpp, строка 946](../source/servers/741d8a4750127a.html#f142)

Устанавливает статус выбранного элемента списка/дерева.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-f0147f49299712"></a>

### `accessibility_update_set_list_orientation(id: RID, vertical: bool) → void`

[display_server.cpp, строка 1066](../source/servers/741d8a4750127a.html#f162)

Задает ориентацию элементов списка.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-a45568d60d71b1"></a>

### `accessibility_update_set_live(id: RID, live: int) → void`

[display_server.cpp, строка 874](../source/servers/741d8a4750127a.html#f130)

Аргумент `live` · Перечисление `DisplayServer.AccessibilityLiveMode`

Устанавливает приоритет обновлений региона в реальном времени.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-3ad49915d5d335"></a>

### `accessibility_update_set_member_of(id: RID, group_id: RID) → void`

[display_server.cpp, строка 856](../source/servers/741d8a4750127a.html#f127)

Устанавливает элемент как член группы.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-bea14ef254cb96"></a>

### `accessibility_update_set_name(id: RID, name: String) → void`

[display_server.cpp, строка 754](../source/servers/741d8a4750127a.html#f110)

Устанавливает имя доступности элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-fa3025e7bb0f29"></a>

### `accessibility_update_set_next_on_line(id: RID, other_id: RID) → void`

[display_server.cpp, строка 844](../source/servers/741d8a4750127a.html#f125)

Устанавливает следующий элемент в строке.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-9c953cc47f32ba"></a>

### `accessibility_update_set_num_jump(id: RID, jump: float) → void`

[display_server.cpp, строка 988](../source/servers/741d8a4750127a.html#f149)

Устанавливает скачок числового значения.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-d3f10c3b2fe17e"></a>

### `accessibility_update_set_num_range(id: RID, min: float, max: float) → void`

[display_server.cpp, строка 976](../source/servers/741d8a4750127a.html#f147)

Устанавливает диапазон числовых значений.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-cd6012a7f6c9e2"></a>

### `accessibility_update_set_num_step(id: RID, step: float) → void`

[display_server.cpp, строка 982](../source/servers/741d8a4750127a.html#f148)

Устанавливает шаг числового значения.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-6520b5a2e21c9a"></a>

### `accessibility_update_set_num_value(id: RID, position: float) → void`

[display_server.cpp, строка 970](../source/servers/741d8a4750127a.html#f146)

Устанавливает числовое значение.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-7253277dbed6ab"></a>

### `accessibility_update_set_placeholder(id: RID, placeholder: String) → void`

[display_server.cpp, строка 1048](../source/servers/741d8a4750127a.html#f159)

Устанавливает текст-заполнитель.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-80b3ff92ff2dd7"></a>

### `accessibility_update_set_popup_type(id: RID, popup: int) → void`

[display_server.cpp, строка 958](../source/servers/741d8a4750127a.html#f144)

Аргумент `popup` · Перечисление `DisplayServer.AccessibilityPopupType`

Устанавливает тип всплывающего окна для всплывающих кнопок.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-bebbe290b113f2"></a>

### `accessibility_update_set_previous_on_line(id: RID, other_id: RID) → void`

[display_server.cpp, строка 850](../source/servers/741d8a4750127a.html#f126)

Устанавливает предыдущий элемент в строке.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-00ad7e83647b5e"></a>

### `accessibility_update_set_role(id: RID, role: int) → void`

[display_server.cpp, строка 748](../source/servers/741d8a4750127a.html#f109)

Аргумент `role` · Перечисление `DisplayServer.AccessibilityRole`

Устанавливает роль доступности элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-631032456e70fe"></a>

### `accessibility_update_set_role_description(id: RID, description: String) → void`

[display_server.cpp, строка 1084](../source/servers/741d8a4750127a.html#f165)

Устанавливает текст описания роли доступности элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-93acd2b2faf21a"></a>

### `accessibility_update_set_scroll_x(id: RID, position: float) → void`

[display_server.cpp, строка 994](../source/servers/741d8a4750127a.html#f150)

Устанавливает положение полосы прокрутки по оси x.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-e52a858995b9fa"></a>

### `accessibility_update_set_scroll_x_range(id: RID, min: float, max: float) → void`

[display_server.cpp, строка 1000](../source/servers/741d8a4750127a.html#f151)

Устанавливает диапазон полосы прокрутки x.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-461b4f93044c78"></a>

### `accessibility_update_set_scroll_y(id: RID, position: float) → void`

[display_server.cpp, строка 1006](../source/servers/741d8a4750127a.html#f152)

Устанавливает положение полосы прокрутки по оси Y.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-4f335c8100560f"></a>

### `accessibility_update_set_scroll_y_range(id: RID, min: float, max: float) → void`

[display_server.cpp, строка 1012](../source/servers/741d8a4750127a.html#f153)

Устанавливает диапазон прокрутки по оси Y.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-dae3d706cea70a"></a>

### `accessibility_update_set_shortcut(id: RID, shortcut: String) → void`

[display_server.cpp, строка 1072](../source/servers/741d8a4750127a.html#f163)

Задает список сочетаний клавиш, используемых элементом.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-632901d6d157fd"></a>

### `accessibility_update_set_state_description(id: RID, description: String) → void`

[display_server.cpp, строка 1090](../source/servers/741d8a4750127a.html#f166)

Устанавливает понятное человеку описание текущего отмеченного состояния.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-d7231186583224"></a>

### `accessibility_update_set_table_cell_position(id: RID, row_index: int, column_index: int) → void`

[display_server.cpp, строка 916](../source/servers/741d8a4750127a.html#f137)

Устанавливает положение ячейки в таблице.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-f8de2bfc7ec646"></a>

### `accessibility_update_set_table_cell_span(id: RID, row_span: int, column_span: int) → void`

[display_server.cpp, строка 922](../source/servers/741d8a4750127a.html#f138)

Устанавливает диапазон строк/столбцов ячеек.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-70ff4aebb01fac"></a>

### `accessibility_update_set_table_column_count(id: RID, count: int) → void`

[display_server.cpp, строка 898](../source/servers/741d8a4750127a.html#f134)

Задает количество столбцов в таблице.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-7b3e26f7c53355"></a>

### `accessibility_update_set_table_column_index(id: RID, index: int) → void`

[display_server.cpp, строка 910](../source/servers/741d8a4750127a.html#f136)

Устанавливает положение столбца.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-6fa84ec9e14e9a"></a>

### `accessibility_update_set_table_row_count(id: RID, count: int) → void`

[display_server.cpp, строка 892](../source/servers/741d8a4750127a.html#f133)

Устанавливает количество строк в таблице.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-2f0d6523a763cd"></a>

### `accessibility_update_set_table_row_index(id: RID, index: int) → void`

[display_server.cpp, строка 904](../source/servers/741d8a4750127a.html#f135)

Устанавливает положение строки в таблице.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-6524b07b9b0dfd"></a>

### `accessibility_update_set_text_align(id: RID, align: int) → void`

[display_server.cpp, строка 1024](../source/servers/741d8a4750127a.html#f155)

Аргумент `align` · Перечисление `HorizontalAlignment`

Устанавливает выравнивание текста элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-7135b936fd8d8a"></a>

### `accessibility_update_set_text_decorations(id: RID, underline: bool, strikethrough: bool, overline: bool) → void`

[display_server.cpp, строка 1018](../source/servers/741d8a4750127a.html#f154)

Устанавливает подчеркивание/надчеркивание/зачеркивание текста.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-6cd1fb9dea569f"></a>

### `accessibility_update_set_text_orientation(id: RID, vertical: bool) → void`

[display_server.cpp, строка 1060](../source/servers/741d8a4750127a.html#f161)

Устанавливает ориентацию текста.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-83bb6b5c723ea9"></a>

### `accessibility_update_set_text_selection(id: RID, text_start_id: RID, start_char: int, text_end_id: RID, end_char: int) → void`

[display_server.cpp, строка 1030](../source/servers/741d8a4750127a.html#f156)

Устанавливает выделение текста в текстовое поле. `text_start_id` и `text_end_id` должны быть элементами, созданными `accessibility_create_sub_text_edit_elements`. Смещения символов указаны относительно соответствующего элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-fb153d85bb31d2"></a>

### `accessibility_update_set_tooltip(id: RID, tooltip: String) → void`

[display_server.cpp, строка 778](../source/servers/741d8a4750127a.html#f114)

Устанавливает текст подсказки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-f650d894303b57"></a>

### `accessibility_update_set_transform(id: RID, transform: Transform2D) → void`

[display_server.cpp, строка 790](../source/servers/741d8a4750127a.html#f116)

Устанавливает 2D-преобразование элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-fefc191fdeb1c2"></a>

### `accessibility_update_set_url(id: RID, url: String) → void`

[display_server.cpp, строка 1078](../source/servers/741d8a4750127a.html#f164)

Устанавливает URL-адрес ссылки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-37a0c59ff69f5b"></a>

### `accessibility_update_set_value(id: RID, value: String) → void`

[display_server.cpp, строка 772](../source/servers/741d8a4750127a.html#f113)

Устанавливает текстовое значение элемента.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-f847f2bc8a973f"></a>

### `beep() → void`

[display_server.cpp, строка 1201](../source/servers/741d8a4750127a.html#f189)

Модификаторы `const`

Воспроизводит звуковой сигнал из операционной системы, если это возможно. Поскольку он исходит от ОС, звуковой сигнал будет слышен, даже если приложение отключено. Он также может быть отключен для всей ОС пользователем.
**Примечание:** Этот метод реализован в macOS, Linux (X11/Wayland) и Windows.

<a id="entry-41fff49d944eb9"></a>

### `clipboard_get() → String`

[display_server.cpp, строка 547](../source/servers/741d8a4750127a.html#f73)

Модификаторы `const`

Возвращает буфер обмена пользователя в виде строки, если это возможно.

<a id="entry-2de3f3c4db2563"></a>

### `clipboard_get_image() → Image`

[display_server.cpp, строка 551](../source/servers/741d8a4750127a.html#f74)

Модификаторы `const`

Возвращает содержимое буфера обмена пользователя в виде изображения, если это возможно.
**Примечание:** Этот метод использует скопированные пиксельные данные, например, из программы для редактирования изображений или веб-браузера, а не файл изображения, скопированный из проводника.

<a id="entry-dccf93c2abe02b"></a>

### `clipboard_get_primary() → String`

[display_server.cpp, строка 567](../source/servers/741d8a4750127a.html#f78)

Модификаторы `const`

Возвращает [основной](https://unix.stackexchange.com/questions/139191/whats-the-difference-between-primary-selection-and-clipboard-buffer) буфер обмена пользователя в виде строки, если это возможно. Это буфер обмена, который устанавливается, когда пользователь выделяет текст в любом приложении, а не при нажатии `Ctrl + C`. Затем данные буфера обмена можно вставить, щелкнув среднюю кнопку мыши в любом приложении, которое поддерживает механизм основного буфера обмена.
**Примечание:** Этот метод реализован только в Linux (X11/Wayland).

<a id="entry-34e6ad778e96c7"></a>

### `clipboard_has() → bool`

[display_server.cpp, строка 555](../source/servers/741d8a4750127a.html#f75)

Модификаторы `const`

Возвращает `true`, если в буфере обмена пользователя есть текстовое содержимое.

<a id="entry-245239fcd73ea3"></a>

### `clipboard_has_image() → bool`

[display_server.cpp, строка 559](../source/servers/741d8a4750127a.html#f76)

Модификаторы `const`

Возвращает `true`, если в буфере обмена пользователя есть изображение.

<a id="entry-e09ac3b0f138eb"></a>

### `clipboard_set(clipboard: String) → void`

[display_server.cpp, строка 543](../source/servers/741d8a4750127a.html#f72)

Устанавливает содержимое буфера обмена пользователя в соответствии с заданной строкой.

<a id="entry-a46824a909d1d9"></a>

### `clipboard_set_primary(clipboard_primary: String) → void`

[display_server.cpp, строка 563](../source/servers/741d8a4750127a.html#f77)

Устанавливает содержимое буфера обмена пользователя [основного](https://unix.stackexchange.com/questions/139191/whats-the-difference-between-primary-selection-and-clipboard-buffer) на указанную строку. Это буфер обмена, который устанавливается, когда пользователь выделяет текст в любом приложении, а не при нажатии `Ctrl + C`. Затем данные буфера обмена можно вставить, щелкнув среднюю кнопку мыши в любом приложении, которое поддерживает механизм основного буфера обмена.
**Примечание:** Этот метод реализован только в Linux (X11/Wayland).

<a id="entry-6aa4ee2ddd7888"></a>

### `color_picker(callback: Callable) → bool`

[display_server.cpp, строка 1234](../source/servers/741d8a4750127a.html#f198)

Отображает собственный выбор цвета ОС.
Обратные вызовы имеют следующие аргументы: `status: bool, color: Color`.
**Примечание:** Этот метод реализован, если сервер отображения имеет функцию `FEATURE_NATIVE_COLOR_PICKER`.
**Примечание:** Этот метод реализован только в Linux (X11/Wayland).

<a id="entry-8c92119cb47ec2"></a>

### `create_status_indicator(icon: Texture2D, tooltip: String, callback: Callable) → int`

[display_server.cpp, строка 1257](../source/servers/741d8a4750127a.html#f204)

Создает новый индикатор состояния приложения с указанным значком, подсказкой и обратным вызовом активации.
`callback` должен принимать два аргумента: нажатую кнопку мыши (одну из констант `MouseButton`) и позицию щелчка в координатах экрана (a [Vector2i](type-Vector2i.md)).

<a id="entry-1b8a52584b5067"></a>

### `cursor_get_shape() → int`

[display_server.cpp, строка 1146](../source/servers/741d8a4750127a.html#f177)

Модификаторы `const`

Перечисление результата `DisplayServer.CursorShape`

Возвращает форму курсора мыши по умолчанию, установленную `cursor_set_shape`.

<a id="entry-6cd5fc588bc790"></a>

### `cursor_set_custom_image(cursor: Resource, shape: int = 0, hotspot: Vector2 = Vector2(0, 0)) → void`

[display_server.cpp, строка 1150](../source/servers/741d8a4750127a.html#f178)

Аргумент `shape` · Перечисление `DisplayServer.CursorShape`

Устанавливает пользовательское изображение курсора мыши для заданного параметра `shape`. Это означает, что операционная система пользователя и тема курсора мыши больше не будут влиять на его внешний вид.
Параметр `cursor` может быть либо [Texture2D](type-Texture2D.md), либо [Image](type-Image.md), и его размер не должен превышать 256×256 для корректного отображения. При желании параметр `hotspot` может быть установлен для смещения положения изображения относительно точки щелчка. По умолчанию `hotspot` устанавливается в верхний левый угол изображения. См. также `cursor_set_shape`.
**Примечание:** В веб-среде вызов этого метода каждый кадр может привести к мерцанию курсора.

<a id="entry-69e76c202e54d7"></a>

### `cursor_set_shape(shape: int) → void`

[display_server.cpp, строка 1142](../source/servers/741d8a4750127a.html#f176)

Аргумент `shape` · Перечисление `DisplayServer.CursorShape`

Устанавливает форму курсора мыши по умолчанию. Внешний вид курсора будет зависеть от операционной системы пользователя и темы курсора мыши. См. также `cursor_get_shape` и `cursor_set_custom_image`.

<a id="entry-770af5072ad17a"></a>

### `delete_status_indicator(id: int) → void`

[display_server.cpp, строка 1283](../source/servers/741d8a4750127a.html#f210)

Удаляет индикатор состояния приложения.

<a id="entry-94f8c51684ead0"></a>

### `dialog_input_text(title: String, description: String, existing_text: String, callback: Callable) → int`

[display_server.cpp, строка 1186](../source/servers/741d8a4750127a.html#f186)

Перечисление результата `Error`

Показывает диалоговое окно ввода текста, которое использует собственный стиль операционной системы. `callback` должен принимать один параметр [String](type-String.md), содержащий содержимое текстового поля.
**Примечание:** Этот метод реализуется, если сервер отображения имеет функцию `FEATURE_NATIVE_DIALOG_INPUT`. Поддерживаемые платформы включают macOS, Windows и Android.

<a id="entry-6f2f446d3f137f"></a>

### `dialog_show(title: String, description: String, buttons: PackedStringArray, callback: Callable) → int`

[display_server.cpp, строка 1181](../source/servers/741d8a4750127a.html#f185)

Перечисление результата `Error`

Показывает текстовый диалог, который использует собственный стиль операционной системы. `callback` должен принимать один параметр [int](type-int.md), который соответствует индексу нажатой кнопки.
**Примечание:** Этот метод реализуется, если сервер отображения имеет функцию `FEATURE_NATIVE_DIALOG`. Поддерживаемые платформы включают macOS, Windows и Android.

<a id="entry-d02293b8560271"></a>

### `enable_for_stealing_focus(process_id: int) → void`

[display_server.cpp, строка 1158](../source/servers/741d8a4750127a.html#f180)

Позволяет `process_id` PID украсть фокус из этого окна. Другими словами, это отключает защиту операционной системы от украденного фокуса для указанного PID.
**Примечание:** Этот метод реализован только в Windows.

<a id="entry-9d8d58edfd34cb"></a>

### `file_dialog_show(title: String, current_directory: String, filename: String, show_hidden: bool, mode: int, filters: PackedStringArray, callback: Callable, parent_window_id: int = 0) → int`

[display_server.cpp, строка 1191](../source/servers/741d8a4750127a.html#f187)

Перечисление результата `Error`

Аргумент `mode` · Перечисление `DisplayServer.FileDialogMode`

Отображает встроенный диалог ОС для выбора файлов или каталогов в файловой системе.
Каждая строка фильтра в массиве `filters` должна быть отформатирована следующим образом: `*.png,*.jpg,*.jpeg;Image Files;image/png,image/jpeg`. Текст описания фильтра является необязательным и может быть опущен. Рекомендуется указывать как расширение файла, так и MIME-тип. См. также `FileDialog.filters`.
Обратные вызовы имеют следующие аргументы: `status: bool, selected_paths: PackedStringArray, selected_filter_index: int`. **На Android** третий аргумент обратного вызова (`selected_filter_index`) всегда равен `0`.
**Примечание:** Этот метод реализован, если сервер отображения имеет функцию `FEATURE_NATIVE_DIALOG_FILE`. Поддерживаемые платформы: Linux (X11/Wayland), Windows, macOS и Android.
**Примечание:** Параметр `current_directory` может быть проигнорирован.
**Примечание:** Встроенные диалоговые окна выбора файлов и диалоговые окна выбора файлов Windows поддерживают только расширения файлов, в то время как диалоговые окна выбора файлов Android, Linux и macOS также поддерживают типы MIME.
**Примечание:** На Android и Linux параметр `show_hidden` игнорируется.
**Примечание:** На Android и macOS у нативных диалоговых окон выбора файлов нет заголовка.
**Примечание:** На macOS изолированные приложения сохраняют закладки с ограниченным доступом для сохранения доступа к открытым папкам в нескольких сеансах. Используйте `OS.get_granted_permissions`, чтобы получить список сохраненных закладок.
**Примечание:** На Android этот метод использует Android Storage Access Framework (SAF).
Выбор файла возвращает URI вместо пути к файловой системе. Этот URI можно передать напрямую в [FileAccess](type-FileAccess.md) для выполнения операций чтения/записи.
При использовании `FILE_DIALOG_MODE_OPEN_DIR` возвращается URI дерева, предоставляющий полный доступ к выбранному каталогу. Операции с файлами внутри этого каталога можно выполнять, передавая путь в формате `treeUri#relative/path/to/file` в [FileAccess](type-FileAccess.md).
Чтобы избежать повторного открытия выбора файла после каждого перезапуска приложения, можно получить постоянное разрешение URI следующим образом:



```gdscript
val uri = "content://com.android..." # URI выбранного файла или папки.
val persist = true # Установите значение false, чтобы освободить постоянное разрешение.
var android_runtime = Engine.get_singleton("AndroidRuntime")
android_runtime.updatePersistableUriPermission(uri, persist)
```



Разрешение на сохранение URI остается действительным при перезапуске приложения, если каталог не перемещен, не переименован и не удален.

<a id="entry-3bfd8c9265594e"></a>

### `file_dialog_with_options_show(title: String, current_directory: String, root: String, filename: String, show_hidden: bool, mode: int, filters: PackedStringArray, options: Dictionary[], callback: Callable, parent_window_id: int = 0) → int`

[display_server.cpp, строка 1196](../source/servers/741d8a4750127a.html#f188)

Перечисление результата `Error`

Аргумент `mode` · Перечисление `DisplayServer.FileDialogMode`

Отображает встроенный диалог ОС для выбора файлов или каталогов в файловой системе с дополнительными параметрами, выбираемыми пользователем.
Каждая строка фильтра в массиве `filters` должна быть отформатирована следующим образом: `*.png,*.jpg,*.jpeg;Image Files;image/png,image/jpeg`. Текст описания фильтра является необязательным и может быть опущен. Рекомендуется указывать как расширение файла, так и MIME-тип. См. также `FileDialog.filters`.
`options` — это массив [Dictionary](type-Dictionary.md) со следующими ключами:
- `"name"` — имя параметра [String](type-String.md).
- `"values"` — [PackedStringArray](type-PackedStringArray.md) значений. Если пусто, используется логический параметр (флажок).
- `"default"` — индекс выбранного параметра по умолчанию ([int](type-int.md)) или логическое значение по умолчанию ([bool](type-bool.md)).
Функции обратного вызова имеют следующие аргументы: `status: bool, selected_paths: PackedStringArray, selected_filter_index: int, selected_option: Dictionary`.
**Примечание:** Этот метод реализуется, если сервер отображения имеет функцию `FEATURE_NATIVE_DIALOG_FILE_EXTRA`. Поддерживаемые платформы включают Linux (X11/Wayland), Windows и macOS.
**Примечание:** Параметр `current_directory` может быть проигнорирован.
**Примечание:** Встроенные диалоговые окна выбора файлов и диалоговые окна выбора файлов Windows поддерживают только расширения файлов, в то время как диалоговые окна выбора файлов Android, Linux и macOS также поддерживают типы MIME.
**Примечание:** В Linux (X11) параметр `show_hidden` игнорируется.
**Примечание:** В macOS собственные диалоговые окна выбора файлов не имеют заголовка.
**Примечание:** В macOS изолированные приложения сохраняют закладки с ограничениями безопасности, чтобы обеспечить доступ к открытым папкам в нескольких сеансах. Используйте `OS.get_granted_permissions`, чтобы получить список сохраненных закладок.

<a id="entry-eb78636bfae559"></a>

### `force_process_and_drop_events() → void`

[display_server.cpp, строка 1238](../source/servers/741d8a4750127a.html#f199)

Запускает обработку оконного менеджера, игнорируя все [InputEvent](type-InputEvent.md). См. также `process_events`.
**Примечание:** Этот метод реализован в Windows и macOS.

<a id="entry-724575ee5a0df1"></a>

### `get_accent_color() → Color`

[display_server.h, строка 230](../source/servers/9b43d077856ab0.html#f3)

Модификаторы `const`

Возвращает акцентный цвет темы ОС. Возвращает `Color(0, 0, 0, 0)`, если акцентный цвет неизвестен.
**Примечание:** Этот метод реализован в macOS, Windows, Android и Linux (X11/Wayland).

<a id="entry-8a151807fbb0e6"></a>

### `get_base_color() → Color`

[display_server.h, строка 231](../source/servers/9b43d077856ab0.html#f4)

Модификаторы `const`

Возвращает базовый цвет темы ОС (фон элемента управления по умолчанию). Возвращает `Color(0, 0, 0, 0)`, если базовый цвет неизвестен.
**Примечание:** Этот метод реализован в macOS, Windows и Android.

<a id="entry-2a742a0f1a9c96"></a>

### `get_display_cutouts() → Rect2[]`

[display_server.h, строка 309](../source/servers/9b43d077856ab0.html#f11)

Модификаторы `const`

Возвращает [Array](type-Array.md) из [Rect2](type-Rect2.md), каждый из которых является ограничивающим прямоугольником для выреза или выемки дисплея. Это нефункциональные области на экранах от края до края, используемые камерами и датчиками. Возвращает пустой массив, если устройство не имеет вырезов. См. также `get_display_safe_area`.
**Примечание:** В настоящее время реализовано только на Android. Другие платформы вернут пустой массив, даже если у них есть вырезы или выемки дисплея.

<a id="entry-3ad2b58b82f8a7"></a>

### `get_display_safe_area() → Rect2i`

[display_server.h, строка 310](../source/servers/9b43d077856ab0.html#f12)

Модификаторы `const`

Возвращает незатененную область дисплея, где должны отображаться интерактивные элементы управления. См. также `get_display_cutouts`.
**Примечание:** В настоящее время реализовано только на Android и iOS. На других платформах в качестве резервного варианта будет возвращен `screen_get_usable_rect(SCREEN_OF_MAIN_WINDOW)`. См. также `screen_get_usable_rect`.

<a id="entry-f0e5255f494abc"></a>

### `get_keyboard_focus_screen() → int`

[display_server.h, строка 335](../source/servers/9b43d077856ab0.html#f14)

Модификаторы `const`

Возвращает индекс экрана, содержащего окно с фокусом клавиатуры, или основного экрана, если нет окна с фокусом.
**Примечание:** Этот метод реализован в Linux/X11, macOS и Windows. На других платформах этот метод всегда возвращает основной экран.

<a id="entry-9efaa408af96c8"></a>

### `get_name() → String`

Модификаторы `const`

Возвращает имя [DisplayServer](type-DisplayServer.md), который в данный момент используется. Большинство операционных систем имеют только один [DisplayServer](type-DisplayServer.md), но Linux имеет доступ к нескольким [DisplayServer](type-DisplayServer.md) (в настоящее время X11 и Wayland).
Имена встроенных серверов отображения: `Windows`, `macOS`, `X11` (Linux), `Wayland` (Linux), `Android`, `iOS`, `web` (HTML5) и `headless` (при запуске с `--headless` [аргументом командной строки](../manual/tutorials/editor/command_line_tutorial.html)).

<a id="entry-59f15c9d341896"></a>

### `get_primary_screen() → int`

Модификаторы `const`

Возвращает индекс основного экрана.
**Примечание:** Этот метод реализован в Linux/X11, macOS и Windows. На других платформах этот метод всегда возвращает `0`.

<a id="entry-baeef8e6152705"></a>

### `get_screen_count() → int`

Модификаторы `const`

Возвращает количество доступных дисплеев.
**Примечание:** Этот метод реализован в Linux (X11 и Wayland), macOS и Windows. На других платформах этот метод всегда возвращает `1`.

<a id="entry-fb53169a57799e"></a>

### `get_screen_from_rect(rect: Rect2) → int`

[display_server.cpp, строка 595](../source/servers/741d8a4750127a.html#f85)

Модификаторы `const`

Возвращает индекс экрана, который больше всего перекрывается с указанным прямоугольником. Возвращает `INVALID_SCREEN`, если прямоугольник не перекрывается ни с одним экраном или не имеет области.

<a id="entry-5f17e4702ae68b"></a>

### `get_swap_cancel_ok() → bool`

[display_server.cpp, строка 1154](../source/servers/741d8a4750127a.html#f179)

Возвращает `true`, если позиции кнопок **OK** и **Cancel** поменяны местами в диалогах. Это включено по умолчанию в Windows для соблюдения соглашений интерфейса и может быть переключено путем изменения `ProjectSettings.gui/common/swap_cancel_ok`.
**Примечание:** Это не влияет на собственные диалоги, такие как те, которые порождаются `DisplayServer.dialog_show`.

<a id="entry-cc14fa21134f75"></a>

### `get_window_at_screen_position(position: Vector2i) → int`

Модификаторы `const`

Возвращает идентификатор окна на указанном экране `position` (в пикселях). В многомониторных установках положение экрана относительно области виртуального рабочего стола. В многомониторных установках с различными разрешениями экрана или ориентациями начало координат может располагаться за пределами любого дисплея, например:


```
* (0, 0)        +-------+
                |       |
+-------------+ |       |
|             | |       |
|             | |       |
+-------------+ +-------+
```

<a id="entry-2e5fc47749de77"></a>

### `get_window_list() → PackedInt32Array`

Модификаторы `const`

Возвращает список идентификаторов окон Godot, принадлежащих этому процессу.
**Примечание:** Собственные диалоги не включены в этот список.

<a id="entry-4965ee6dabd140"></a>

### `global_menu_add_check_item(menu_root: String, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[display_server.cpp, строка 105](../source/servers/741d8a4750127a.html#f3)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый отмечаемый элемент с текстом `label` в глобальное меню с идентификатором `menu_root`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно может быть определен `accelerator`, представляющий собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Вызываемые объекты `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые объекты, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован только в macOS.
**Поддерживаемые идентификаторы системного меню:**


```
"_main" - Main меню (macOS).
"_dock" - Dock popup меню (macOS).
"_apple" - Apple меню (macOS, пользовательские элементы, добавленные ранее "Services").
"_window" - Window меню (macOS, пользовательские элементы добавлены после "Bring All to Front").
"_help" - Help меню (macOS).
```

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-b6ee4a55f9690c"></a>

### `global_menu_add_icon_check_item(menu_root: String, icon: Texture2D, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[display_server.cpp, строка 117](../source/servers/741d8a4750127a.html#f5)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый отмечаемый элемент с текстом `label` и значком `icon` в глобальное меню с идентификатором `menu_root`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно может быть определен `accelerator`, представляющий собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Вызываемые объекты `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые объекты, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован только в macOS.
**Поддерживаемые идентификаторы системного меню:**


```
"_main" - Main меню (macOS).
"_dock" - Dock popup меню (macOS).
"_apple" - Apple меню (macOS, пользовательские элементы, добавленные ранее "Services").
"_window" - Window меню (macOS, пользовательские элементы добавлены после "Bring All to Front").
"_help" - Help меню (macOS).
```

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-73d8dfa7c927b9"></a>

### `global_menu_add_icon_item(menu_root: String, icon: Texture2D, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[display_server.cpp, строка 111](../source/servers/741d8a4750127a.html#f4)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый элемент с текстом `label` и значком `icon` в глобальное меню с идентификатором `menu_root`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно может быть определен `accelerator`, представляющий собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Вызываемые объекты `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые объекты, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован только в macOS.
**Поддерживаемые идентификаторы системного меню:**


```
"_main" - Main меню (macOS).
"_dock" - Dock popup меню (macOS).
"_apple" - Apple меню (macOS, пользовательские элементы, добавленные ранее "Services").
"_window" - Window меню (macOS, пользовательские элементы добавлены после "Bring All to Front").
"_help" - Help меню (macOS).
```

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-5a9b1a57cf6537"></a>

### `global_menu_add_icon_radio_check_item(menu_root: String, icon: Texture2D, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[display_server.cpp, строка 129](../source/servers/741d8a4750127a.html#f7)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый элемент с возможностью радио-отметки с текстом `label` и значком `icon` в глобальное меню с идентификатором `menu_root`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно может быть определен `accelerator`, представляющий собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Элементы, которые можно отмечать радиокнопками, просто отображают галочку, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную. См. `global_menu_set_item_checked` для получения дополнительной информации о том, как им управлять.
**Примечание:** Вызываемые объекты `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые объекты, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован только в macOS.
**Поддерживаемые идентификаторы системных меню:**


```
"_main" - Main меню (macOS).
"_dock" - Dock popup меню (macOS).
"_apple" - Apple меню (macOS, пользовательские элементы, добавленные ранее "Services").
"_window" - Window меню (macOS, пользовательские элементы добавлены после "Bring All to Front").
"_help" - Help меню (macOS).
```

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-47269de4387099"></a>

### `global_menu_add_item(menu_root: String, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[display_server.cpp, строка 99](../source/servers/741d8a4750127a.html#f2)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый элемент с текстом `label` в глобальное меню с идентификатором `menu_root`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно может быть определен `accelerator`, представляющий собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Вызываемые объекты `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые объекты, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован только в macOS.
**Поддерживаемые идентификаторы системного меню:**


```
"_main" - Main меню (macOS).
"_dock" - Dock popup меню (macOS).
"_apple" - Apple меню (macOS, пользовательские элементы, добавленные ранее "Services").
"_window" - Window меню (macOS, пользовательские элементы добавлены после "Bring All to Front").
"_help" - Help menu (macOS).
```

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-1b551e08dcee91"></a>

### `global_menu_add_multistate_item(menu_root: String, label: String, max_states: int, default_state: int, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[display_server.cpp, строка 135](../source/servers/741d8a4750127a.html#f8)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый элемент с текстом `label` в глобальное меню с идентификатором `menu_root`.
В отличие от обычных двоичных элементов, элементы с несколькими состояниями могут иметь более двух состояний, как определено `max_states`. Каждое нажатие или активация элемента увеличит состояние на единицу. Значение по умолчанию определяется `default_state`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Необязательно может быть определен `accelerator`, представляющий собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** По умолчанию нет указания на текущее состояние элемента, его следует изменить вручную.
**Примечание:** Вызываемые объекты `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые объекты, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован только в macOS.
**Поддерживаемые идентификаторы системных меню:**


```
"_main" - Main меню (macOS).
"_dock" - Dock popup меню (macOS).
"_apple" - Apple меню (macOS, пользовательские элементы, добавленные ранее "Services").
"_window" - Window меню (macOS, пользовательские элементы добавлены после "Bring All to Front").
"_help" - Help меню (macOS).
```

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-1b668240eb68e0"></a>

### `global_menu_add_radio_check_item(menu_root: String, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[display_server.cpp, строка 123](../source/servers/741d8a4750127a.html#f6)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый радио-отмечаемый элемент с текстом `label` в глобальное меню с идентификатором `menu_root`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно может быть определен `accelerator`, представляющий собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Элементы, которые можно отмечать радиокнопками, просто отображают галочку, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную. См. `global_menu_set_item_checked` для получения дополнительной информации о том, как им управлять.
**Примечание:** Вызываемые объекты `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые объекты, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован только в macOS.
**Поддерживаемые идентификаторы системных меню:**


```
"_main" - Main menu (macOS).
"_dock" - Dock popup menu (macOS).
"_apple" - Apple menu (macOS, custom items added before "Services").
"_window" - Window menu (macOS, custom items added after "Bring All to Front").
"_help" - Help menu (macOS).
```

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-858d867f1ece1e"></a>

### `global_menu_add_separator(menu_root: String, index: int = -1) → int`

[display_server.cpp, строка 154](../source/servers/741d8a4750127a.html#f11)

Добавляет разделитель между элементами в глобальное меню с идентификатором `menu_root`. Разделители также занимают индекс.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
**Примечание:** Этот метод реализован только в macOS.
**Поддерживаемые идентификаторы системных меню:**


```
"_main" - Main menu (macOS).
"_dock" - Dock popup menu (macOS).
"_apple" - Apple menu (macOS, custom items added before "Services").
"_window" - Window menu (macOS, custom items added after "Bring All to Front").
"_help" - Help menu (macOS).
```

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-636718de3d1361"></a>

### `global_menu_add_submenu_item(menu_root: String, label: String, submenu: String, index: int = -1) → int`

[display_server.cpp, строка 148](../source/servers/741d8a4750127a.html#f10)

Добавляет элемент, который будет действовать как подменю глобального меню `menu_root`. Аргумент `submenu` — это идентификатор корня глобального меню, который будет отображаться при щелчке по элементу.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
**Примечание:** Этот метод реализован только в macOS.
**Поддерживаемые идентификаторы системных меню:**


```
"_main" - Main menu (macOS).
"_dock" - Dock popup menu (macOS).
"_apple" - Apple menu (macOS, custom items added before "Services").
"_window" - Window menu (macOS, custom items added after "Bring All to Front").
"_help" - Help menu (macOS).
```

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-28aefa5ea8bbbd"></a>

### `global_menu_clear(menu_root: String) → void`

[display_server.cpp, строка 390](../source/servers/741d8a4750127a.html#f49)

Удаляет все элементы из глобального меню с идентификатором `menu_root`.
**Примечание:** Этот метод реализован только в macOS.
**Поддерживаемые идентификаторы системных меню:**


```
"_main" - Main menu (macOS).
"_dock" - Dock popup menu (macOS).
"_apple" - Apple menu (macOS, custom items added before "Services").
"_window" - Window menu (macOS, custom items added after "Bring All to Front").
"_help" - Help menu (macOS).
```

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-b0ac9869cd8aa5"></a>

### `global_menu_get_item_accelerator(menu_root: String, idx: int) → int`

[display_server.cpp, строка 246](../source/servers/741d8a4750127a.html#f25)

Модификаторы `const`

Перечисление результата `Key`

Возвращает ускоритель элемента по индексу `idx`. Ускорители — это специальные комбинации клавиш, которые активируют элемент, независимо от того, какой элемент управления находится в фокусе.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-199c341d6daaa4"></a>

### `global_menu_get_item_callback(menu_root: String, idx: int) → Callable`

[display_server.cpp, строка 208](../source/servers/741d8a4750127a.html#f20)

Модификаторы `const`

Возвращает обратный вызов элемента с индексом `idx`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-a804a48403df53"></a>

### `global_menu_get_item_count(menu_root: String) → int`

[display_server.cpp, строка 378](../source/servers/741d8a4750127a.html#f47)

Модификаторы `const`

Возвращает количество элементов в глобальном меню с идентификатором `menu_root`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-54379ed9a401f9"></a>

### `global_menu_get_item_icon(menu_root: String, idx: int) → Texture2D`

[display_server.cpp, строка 282](../source/servers/741d8a4750127a.html#f31)

Модификаторы `const`

Возвращает значок элемента с индексом `idx`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-d9db1e27b82d36"></a>

### `global_menu_get_item_indentation_level(menu_root: String, idx: int) → int`

[display_server.cpp, строка 288](../source/servers/741d8a4750127a.html#f32)

Модификаторы `const`

Возвращает горизонтальное смещение элемента по указанному `idx`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-3c440518e8be21"></a>

### `global_menu_get_item_index_from_tag(menu_root: String, tag: Variant) → int`

[display_server.cpp, строка 166](../source/servers/741d8a4750127a.html#f13)

Модификаторы `const`

Возвращает индекс элемента с указанным `tag`. Индексы автоматически назначаются каждому элементу движком и не могут быть установлены вручную.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-fab36506a548a6"></a>

### `global_menu_get_item_index_from_text(menu_root: String, text: String) → int`

[display_server.cpp, строка 160](../source/servers/741d8a4750127a.html#f12)

Модификаторы `const`

Возвращает индекс элемента с указанным `text`. Индексы автоматически назначаются каждому элементу движком и не могут быть установлены вручную.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-4111aed8052c06"></a>

### `global_menu_get_item_key_callback(menu_root: String, idx: int) → Callable`

[display_server.cpp, строка 214](../source/servers/741d8a4750127a.html#f21)

Модификаторы `const`

Возвращает обратный вызов ускорителя элемента по индексу `idx`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-a4b0f0553e79c9"></a>

### `global_menu_get_item_max_states(menu_root: String, idx: int) → int`

[display_server.cpp, строка 276](../source/servers/741d8a4750127a.html#f30)

Модификаторы `const`

Возвращает количество состояний элемента с несколькими состояниями. Подробности см. в `global_menu_add_multistate_item`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-95e523e7bc1412"></a>

### `global_menu_get_item_state(menu_root: String, idx: int) → int`

[display_server.cpp, строка 270](../source/servers/741d8a4750127a.html#f29)

Модификаторы `const`

Возвращает состояние элемента с несколькими состояниями. Подробности см. в `global_menu_add_multistate_item`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-ec4dee72422ef7"></a>

### `global_menu_get_item_submenu(menu_root: String, idx: int) → String`

[display_server.cpp, строка 232](../source/servers/741d8a4750127a.html#f24)

Модификаторы `const`

Возвращает идентификатор подменю элемента с индексом `idx`. Подробнее о том, как добавить подменю, см. в `global_menu_add_submenu_item`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-328389b74606ae"></a>

### `global_menu_get_item_tag(menu_root: String, idx: int) → Variant`

[display_server.cpp, строка 220](../source/servers/741d8a4750127a.html#f22)

Модификаторы `const`

Возвращает метаданные указанного элемента, которые могут быть любого типа. Вы можете задать их с помощью `global_menu_set_item_tag`, который обеспечивает простой способ назначения контекстных данных элементам.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-2840752ce64920"></a>

### `global_menu_get_item_text(menu_root: String, idx: int) → String`

[display_server.cpp, строка 226](../source/servers/741d8a4750127a.html#f23)

Модификаторы `const`

Возвращает текст элемента по индексу `idx`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-7a03000968e8c5"></a>

### `global_menu_get_item_tooltip(menu_root: String, idx: int) → String`

[display_server.cpp, строка 264](../source/servers/741d8a4750127a.html#f28)

Модификаторы `const`

Возвращает подсказку, связанную с указанным индексом `idx`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-3b430f8646791d"></a>

### `global_menu_get_system_menu_roots() → Dictionary`

[display_server.cpp, строка 401](../source/servers/741d8a4750127a.html#f50)

Модификаторы `const`

Возвращает словарь поддерживаемых идентификаторов и имен системных меню.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-271c12339baa56"></a>

### `global_menu_is_item_checkable(menu_root: String, idx: int) → bool`

[display_server.cpp, строка 196](../source/servers/741d8a4750127a.html#f18)

Модификаторы `const`

Возвращает `true`, если элемент с индексом `idx` можно отметить каким-либо образом, например, если у него есть флажок или переключатель.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-652d6f3ed24138"></a>

### `global_menu_is_item_checked(menu_root: String, idx: int) → bool`

[display_server.cpp, строка 190](../source/servers/741d8a4750127a.html#f17)

Модификаторы `const`

Возвращает `true`, если отмечен элемент с индексом `idx`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-8c866ff3afd226"></a>

### `global_menu_is_item_disabled(menu_root: String, idx: int) → bool`

[display_server.cpp, строка 252](../source/servers/741d8a4750127a.html#f26)

Модификаторы `const`

Возвращает `true`, если элемент с индексом `idx` отключен. Когда он отключен, его нельзя выбрать или вызвать его действие.
См. `global_menu_set_item_disabled` для получения дополнительной информации о том, как отключить элемент.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-5ae9d2bd4f8b25"></a>

### `global_menu_is_item_hidden(menu_root: String, idx: int) → bool`

[display_server.cpp, строка 258](../source/servers/741d8a4750127a.html#f27)

Модификаторы `const`

Возвращает `true`, если элемент с индексом `idx` скрыт.
См. `global_menu_set_item_hidden` для получения дополнительной информации о том, как скрыть элемент.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-4c43412ccac6a7"></a>

### `global_menu_is_item_radio_checkable(menu_root: String, idx: int) → bool`

[display_server.cpp, строка 202](../source/servers/741d8a4750127a.html#f19)

Модификаторы `const`

Возвращает `true`, если элемент с индексом `idx` имеет возможность отмечать в стиле переключателя.
**Примечание:** Это чисто косметическое действие; необходимо добавить логику для отметки/снятия отметки элементов в группах переключателей.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-65118cc29c4aae"></a>

### `global_menu_remove_item(menu_root: String, idx: int) → void`

[display_server.cpp, строка 384](../source/servers/741d8a4750127a.html#f48)

Удаляет элемент с индексом `idx` из глобального меню `menu_root`.
**Примечание:** Индексы элементов после удаленного элемента будут смещены на единицу.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-c34e9d80864531"></a>

### `global_menu_set_item_accelerator(menu_root: String, idx: int, keycode: int) → void`

[display_server.cpp, строка 330](../source/servers/741d8a4750127a.html#f39)

Аргумент `keycode` · Перечисление `Key`

Устанавливает акселератор элемента с индексом `idx`. `keycode` может быть одним `Key` или комбинацией `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-a47b2e32c80328"></a>

### `global_menu_set_item_callback(menu_root: String, idx: int, callback: Callable) → void`

[display_server.cpp, строка 172](../source/servers/741d8a4750127a.html#f14)

Устанавливает обратный вызов элемента с индексом `idx`. Обратный вызов срабатывает при нажатии элемента.
**Примечание:** Вызываемый `callback` должен принимать ровно один параметр Variant, параметр, переданный в вызываемый, будет значением, переданным параметру `tag` при создании элемента меню.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-96462f147d559f"></a>

### `global_menu_set_item_checkable(menu_root: String, idx: int, checkable: bool) → void`

[display_server.cpp, строка 300](../source/servers/741d8a4750127a.html#f34)

Устанавливает, есть ли у элемента с индексом `idx` флажок. Если `false`, задает тип элемента как обычный текст.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-bdbdef930bff41"></a>

### `global_menu_set_item_checked(menu_root: String, idx: int, checked: bool) → void`

[display_server.cpp, строка 294](../source/servers/741d8a4750127a.html#f33)

Устанавливает статус checkstate элемента с индексом `idx`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-1b363522e15175"></a>

### `global_menu_set_item_disabled(menu_root: String, idx: int, disabled: bool) → void`

[display_server.cpp, строка 336](../source/servers/741d8a4750127a.html#f40)

Включает/отключает элемент с индексом `idx`. Когда он отключен, его нельзя выбрать и его действие нельзя вызвать.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-9724dc6f935b1d"></a>

### `global_menu_set_item_hidden(menu_root: String, idx: int, hidden: bool) → void`

[display_server.cpp, строка 342](../source/servers/741d8a4750127a.html#f41)

Скрывает/показывает элемент с индексом `idx`. Когда он скрыт, элемент не отображается в меню и его действие не может быть вызвано.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-88913109b6ad5d"></a>

### `global_menu_set_item_hover_callbacks(menu_root: String, idx: int, callback: Callable) → void`

[display_server.cpp, строка 178](../source/servers/741d8a4750127a.html#f15)

Устанавливает обратный вызов элемента с индексом `idx`. Обратный вызов срабатывает при наведении на элемент.
**Примечание:** Вызываемый `callback` должен принимать ровно один параметр Variant, параметр, переданный в вызываемый, будет значением, переданным параметру `tag` при создании элемента меню.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-a6b66fbc459c2c"></a>

### `global_menu_set_item_icon(menu_root: String, idx: int, icon: Texture2D) → void`

[display_server.cpp, строка 366](../source/servers/741d8a4750127a.html#f45)

Заменяет значок [Texture2D](type-Texture2D.md) указанного `idx`.
**Примечание:** Этот метод реализован только в macOS.
**Примечание:** Этот метод не поддерживается элементами меню "_dock" macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-a9e1c71cbcffc4"></a>

### `global_menu_set_item_indentation_level(menu_root: String, idx: int, level: int) → void`

[display_server.cpp, строка 372](../source/servers/741d8a4750127a.html#f46)

Устанавливает горизонтальное смещение элемента по указанному `idx`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-7ac8fd2ce89f72"></a>

### `global_menu_set_item_key_callback(menu_root: String, idx: int, key_callback: Callable) → void`

[display_server.cpp, строка 184](../source/servers/741d8a4750127a.html#f16)

Устанавливает обратный вызов элемента с индексом `idx`. Обратный вызов отправляется при активации его ускорителя.
**Примечание:** Вызываемый объект `key_callback` должен принимать ровно один параметр Variant, параметр, переданный в вызываемый объект, будет значением, переданным параметру `tag` при создании элемента меню.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-45b4f1bc465ae5"></a>

### `global_menu_set_item_max_states(menu_root: String, idx: int, max_states: int) → void`

[display_server.cpp, строка 360](../source/servers/741d8a4750127a.html#f44)

Устанавливает номер состояния элемента с несколькими состояниями. Подробности см. в `global_menu_add_multistate_item`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-062bbb299c422e"></a>

### `global_menu_set_item_radio_checkable(menu_root: String, idx: int, checkable: bool) → void`

[display_server.cpp, строка 306](../source/servers/741d8a4750127a.html#f35)

Устанавливает тип элемента с указанным индексом `idx` на радиокнопку. Если `false`, устанавливает тип элемента на обычный текст.
**Примечание:** Это чисто косметическое действие; необходимо добавить логику для установки/снятия отметок элементов в группах радиокнопок.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-8fac4ae44d4918"></a>

### `global_menu_set_item_state(menu_root: String, idx: int, state: int) → void`

[display_server.cpp, строка 354](../source/servers/741d8a4750127a.html#f43)

Устанавливает состояние элемента с несколькими состояниями. Подробности см. в `global_menu_add_multistate_item`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-03d501e86938e4"></a>

### `global_menu_set_item_submenu(menu_root: String, idx: int, submenu: String) → void`

[display_server.cpp, строка 324](../source/servers/741d8a4750127a.html#f38)

Устанавливает подменю элемента с индексом `idx`. Подменю — это идентификатор глобального корня меню, который будет показан при щелчке по элементу.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-600bd26adbae6f"></a>

### `global_menu_set_item_tag(menu_root: String, idx: int, tag: Variant) → void`

[display_server.cpp, строка 312](../source/servers/741d8a4750127a.html#f36)

Устанавливает метаданные элемента, которые могут быть любого типа. Позже вы можете получить их с помощью `global_menu_get_item_tag`, который предоставляет простой способ назначения контекстных данных элементам.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-64db97c197db63"></a>

### `global_menu_set_item_text(menu_root: String, idx: int, text: String) → void`

[display_server.cpp, строка 318](../source/servers/741d8a4750127a.html#f37)

Устанавливает текст элемента по индексу `idx`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-04952dbb071532"></a>

### `global_menu_set_item_tooltip(menu_root: String, idx: int, tooltip: String) → void`

[display_server.cpp, строка 348](../source/servers/741d8a4750127a.html#f42)

Устанавливает подсказку [String](type-String.md) элемента по указанному индексу `idx`.
**Примечание:** Этот метод реализован только в macOS.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-f728ea0894a782"></a>

### `global_menu_set_popup_callbacks(menu_root: String, open_callback: Callable, close_callback: Callable) → void`

[display_server.cpp, строка 141](../source/servers/741d8a4750127a.html#f9)

Регистрирует вызываемые объекты для испускания, когда меню собирается соответственно отобразиться или закрыться. Методы обратного вызова должны иметь "ноль" аргументов.

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-10455e07b6cb42"></a>

### `has_additional_outputs() → bool`

[display_server.h, строка 535](../source/servers/9b43d077856ab0.html#f35)

Модификаторы `const`

Возвращает `true`, если какие-либо дополнительные выходы были зарегистрированы с помощью `register_additional_output`.

<a id="entry-3dfd8c28d3a75b"></a>

### `has_feature(feature: int) → bool`

Модификаторы `const`

Аргумент `feature` · Перечисление `DisplayServer.Feature`

Возвращает `true`, если указанная `feature` поддерживается текущим [DisplayServer](type-DisplayServer.md), в противном случае `false`.

<a id="entry-c527d0eef89577"></a>

### `has_hardware_keyboard() → bool`

[display_server.cpp, строка 1138](../source/servers/741d8a4750127a.html#f175)

Модификаторы `const`

Возвращает `true`, если подключена аппаратная клавиатура.
**Примечание:** Этот метод реализован на Android и iOS. На других платформах этот метод всегда возвращает `true`.

<a id="entry-a3263279a9a785"></a>

### `help_set_search_callbacks(search_callback: Callable, action_callback: Callable) → void`

[display_server.cpp, строка 73](../source/servers/741d8a4750127a.html#f0)

Устанавливает собственные обратные вызовы поиска справочной системы.
`search_callback` имеет следующие аргументы: `String search_string, int result_limit` и возвращает [Dictionary](type-Dictionary.md) с парами «ключ, отображаемое имя» для результатов поиска. Вызывается, когда пользователь вводит поисковые термины в меню `Справка`.
`action_callback` имеет следующие аргументы: `String key`. Вызывается, когда пользователь выбирает результат поиска в меню `Справка`.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-cb14e158f9201b"></a>

### `ime_get_selection() → Vector2i`

[display_server.cpp, строка 1116](../source/servers/741d8a4750127a.html#f170)

Модификаторы `const`

Возвращает выделенный текст в строке композиции [Редактора методов ввода](https://en.wikipedia.org/wiki/Input_method), где компонент [Vector2i](type-Vector2i.md) `x` является позицией курсора, а `y` — длиной выделенного текста.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-4d39718992b8d3"></a>

### `ime_get_text() → String`

[display_server.cpp, строка 1120](../source/servers/741d8a4750127a.html#f171)

Модификаторы `const`

Возвращает строку композиции, содержащуюся в окне [Редактора метода ввода](https://en.wikipedia.org/wiki/Input_method).
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-f74170e2d74b0d"></a>

### `is_dark_mode() → bool`

[display_server.h, строка 229](../source/servers/9b43d077856ab0.html#f2)

Модификаторы `const`

Возвращает `true`, если ОС использует темный режим.
**Примечание:** Этот метод реализован на Android, iOS, macOS, Windows и Linux (X11/Wayland).

<a id="entry-03cb03d2bb0152"></a>

### `is_dark_mode_supported() → bool`

[display_server.h, строка 228](../source/servers/9b43d077856ab0.html#f1)

Модификаторы `const`

Возвращает `true`, если ОС поддерживает темный режим.
**Примечание:** Этот метод реализован на Android, iOS, macOS, Windows и Linux (X11/Wayland).

<a id="entry-2f6a4224ece5f9"></a>

### `is_in_pip_mode(window_id: int = 0) → bool`

[display_server.h, строка 538](../source/servers/9b43d077856ab0.html#f36)

Возвращает `true`, если приложение находится в режиме «картинка в картинке».
**Примечание:** Этот метод реализован на Android.

<a id="entry-e5bf6a85f4ea52"></a>

### `is_touchscreen_available() → bool`

[display_server.cpp, строка 583](../source/servers/741d8a4750127a.html#f82)

Модификаторы `const`

Возвращает `true`, если доступны события касания (Android или iOS), возможность обнаружена на веб-платформе или если `ProjectSettings.input_devices/pointing/emulate_touch_from_mouse` имеет значение `true`.

<a id="entry-6f26b6c81bd081"></a>

### `is_window_transparency_available() → bool`

[display_server.h, строка 488](../source/servers/9b43d077856ab0.html#f34)

Модификаторы `const`

Возвращает `true`, если фон окна можно сделать прозрачным. Этот метод возвращает `false`, если `ProjectSettings.display/window/per_pixel_transparency/allowed` установлен в `false`, или если прозрачность не поддерживается рендерером или композитором ОС.

<a id="entry-f8e3f7ca55556c"></a>

### `keyboard_get_current_layout() → int`

[display_server.cpp, строка 1208](../source/servers/741d8a4750127a.html#f191)

Модификаторы `const`

Возвращает индекс активной раскладки клавиатуры.
**Примечание:** Этот метод реализован в Linux (X11/Wayland), macOS и Windows.

<a id="entry-d9ab32785f8b3b"></a>

### `keyboard_get_keycode_from_physical(keycode: int) → int`

[display_server.cpp, строка 1223](../source/servers/741d8a4750127a.html#f195)

Модификаторы `const`

Перечисление результата `Key`

Аргумент `keycode` · Перечисление `Key`

Преобразует физический (US QWERTY) `keycode` в один из активной раскладки клавиатуры.
**Примечание:** Этот метод реализован в Linux (X11/Wayland), macOS и Windows.

<a id="entry-44d021b0ba5f7c"></a>

### `keyboard_get_label_from_physical(keycode: int) → int`

[display_server.cpp, строка 1227](../source/servers/741d8a4750127a.html#f196)

Модификаторы `const`

Перечисление результата `Key`

Аргумент `keycode` · Перечисление `Key`

Преобразует физический (US QWERTY) `keycode` в локализованную метку, напечатанную на клавише в активной раскладке клавиатуры.
**Примечание:** Этот метод реализован в Linux (X11/Wayland), macOS и Windows.

<a id="entry-2424f51348efa1"></a>

### `keyboard_get_layout_count() → int`

[display_server.cpp, строка 1204](../source/servers/741d8a4750127a.html#f190)

Модификаторы `const`

Возвращает количество раскладок клавиатуры.
**Примечание:** Этот метод реализован в Linux (X11/Wayland), macOS и Windows.

<a id="entry-93977959a86530"></a>

### `keyboard_get_layout_language(index: int) → String`

[display_server.cpp, строка 1215](../source/servers/741d8a4750127a.html#f193)

Модификаторы `const`

Возвращает код языка ISO-639/BCP-47 раскладки клавиатуры в позиции `index`.
**Примечание:** Этот метод реализован в Linux (X11/Wayland), macOS и Windows.

<a id="entry-9dabc25dabf34f"></a>

### `keyboard_get_layout_name(index: int) → String`

[display_server.cpp, строка 1219](../source/servers/741d8a4750127a.html#f194)

Модификаторы `const`

Возвращает локализованное имя раскладки клавиатуры в позиции `index`.
**Примечание:** Этот метод реализован в Linux (X11/Wayland), macOS и Windows.

<a id="entry-ef981c1c16cff1"></a>

### `keyboard_set_current_layout(index: int) → void`

[display_server.cpp, строка 1212](../source/servers/741d8a4750127a.html#f192)

Устанавливает активную раскладку клавиатуры.
**Примечание:** Этот метод реализован в Linux (X11/Wayland), macOS и Windows.

<a id="entry-0c3e6f9264868b"></a>

### `mouse_get_button_state() → int`

[display_server.cpp, строка 539](../source/servers/741d8a4750127a.html#f71)

Модификаторы `const`

Перечисление результата `MouseButtonMask`

Возвращает текущее состояние кнопок мыши (нажата ли каждая кнопка) в виде битовой маски. Если одновременно нажато несколько кнопок мыши, биты суммируются. Эквивалентно `Input.get_mouse_button_mask`.

<a id="entry-73c17ab7c5d087"></a>

### `mouse_get_mode() → int`

[display_server.cpp, строка 512](../source/servers/741d8a4750127a.html#f64)

Модификаторы `const`

Перечисление результата `DisplayServer.MouseMode`

Возвращает текущий режим мыши. См. также `mouse_set_mode`.

<a id="entry-2efdf34b445122"></a>

### `mouse_get_position() → Vector2i`

[display_server.cpp, строка 535](../source/servers/741d8a4750127a.html#f70)

Модификаторы `const`

Возвращает текущее положение курсора мыши в экранных координатах.

<a id="entry-f622bd1476bd22"></a>

### `mouse_set_mode(mouse_mode: int) → void`

[display_server.cpp, строка 508](../source/servers/741d8a4750127a.html#f63)

Аргумент `mouse_mode` · Перечисление `DisplayServer.MouseMode`

Устанавливает текущий режим мыши. См. также `mouse_get_mode`.

<a id="entry-53d33a6d06fe36"></a>

### `pip_mode_enter(window_id: int = 0) → void`

[display_server.h, строка 539](../source/servers/9b43d077856ab0.html#f37)

Переходит в режим «картинка в картинке».
**Примечание:** Этот метод реализован на Android.

<a id="entry-b9dc88d4ac1367"></a>

### `pip_mode_set_aspect_ratio(numerator: int, denominator: int, window_id: int = 0) → void`

[display_server.h, строка 540](../source/servers/9b43d077856ab0.html#f38)

Задает соотношение сторон для режима «картинка в картинке».
**Примечание:** Этот метод реализован на Android.

<a id="entry-cb60e4f11e649b"></a>

### `pip_mode_set_auto_enter_on_background(auto_enter_on_background: bool, window_id: int = 0) → void`

[display_server.h, строка 541](../source/servers/9b43d077856ab0.html#f39)

Указывает, следует ли автоматически включать режим «картинка в картинке», когда приложение переходит в фоновый режим.
**Примечание:** Этот метод реализован на Android.

<a id="entry-338457d40e8be8"></a>

### `process_events() → void`

Выполнить обработку оконного менеджера, включая очистку ввода. См. также `force_process_and_drop_events`, `Input.flush_buffered_events` и `Input.use_accumulated_input`.

<a id="entry-0baeaff4f97bb8"></a>

### `register_additional_output(object: Object) → void`

[display_server.cpp, строка 1354](../source/servers/741d8a4750127a.html#f227)

Регистрирует [Object](type-Object.md), представляющий дополнительный вывод, который также будет визуализирован, помимо обычных окон. [Object](type-Object.md) используется только как идентификатор, который позже может быть передан в `unregister_additional_output`. 
Это можно использовать, чтобы запретить Godot пропускать визуализацию, когда обычные окна не видны.

<a id="entry-920e2e10724673"></a>

### `screen_get_dpi(screen: int = -1) → int`

Модификаторы `const`

Возвращает плотность точек на дюйм указанного экрана. Возвращает значение по умолчанию, зависящее от платформы, если `screen` недействителен.
**Примечание:** В качестве `screen` можно использовать одну из следующих констант: `SCREEN_OF_MAIN_WINDOW`, `SCREEN_PRIMARY`, `SCREEN_WITH_MOUSE_FOCUS` или `SCREEN_WITH_KEYBOARD_FOCUS`.
**Примечание:** В macOS возвращаемое значение неточно, если используется дробный режим масштабирования дисплея.
**Примечание:** На устройствах Android фактические плотности экрана сгруппированы в шесть обобщенных плотностей:


```
ldpi - 120 dpi
   mdpi - 160 dpi
   hdpi - 240 dpi
  xhdpi - 320 dpi
 xxhdpi - 480 dpi
xxxhdpi - 640 dpi
```


**Примечание:** Этот метод реализован на Android, iOS, Linux (X11/Wayland), macOS, Web и Windows. На других платформах этот метод всегда возвращает `72`.

<a id="entry-9379a8335df00b"></a>

### `screen_get_image(screen: int = -1) → Image`

[display_server.h, строка 352](../source/servers/9b43d077856ab0.html#f17)

Модификаторы `const`

Возвращает снимок экрана `screen`. Возвращает `null`, если `screen` недействителен или [DisplayServer](type-DisplayServer.md) не удалось сделать снимок экрана.
**Примечание:** В качестве `screen` можно использовать одну из следующих констант: `SCREEN_OF_MAIN_WINDOW`, `SCREEN_PRIMARY`, `SCREEN_WITH_MOUSE_FOCUS` или `SCREEN_WITH_KEYBOARD_FOCUS`.
**Примечание:** Этот метод реализован в Linux (X11, за исключением XWayland), macOS и Windows. На других платформах этот метод всегда возвращает `null`.
**Примечание:** В macOS этот метод требует разрешения «Запись экрана». Если разрешение не предоставлено, этот метод возвращает снимок экрана, который не будет включать другие окна приложения или элементы ОС, не связанные с приложением.

<a id="entry-5e111dac080b8f"></a>

### `screen_get_image_rect(rect: Rect2i) → Image`

[display_server.h, строка 353](../source/servers/9b43d077856ab0.html#f18)

Модификаторы `const`

Возвращает снимок экрана области экрана, определенной `rect`. Возвращает `null`, если `rect` находится за пределами экрана или [DisplayServer](type-DisplayServer.md) не может сделать снимок экрана.
**Примечание:** Этот метод реализован в macOS и Windows. На других платформах этот метод всегда возвращает `null`.
**Примечание:** На macOS этот метод требует разрешения «Запись экрана». Если разрешение не предоставлено, этот метод возвращает снимок экрана, который не будет включать другие окна приложений или элементы ОС, не связанные с приложением.

<a id="entry-7aaba507cd34e9"></a>

### `screen_get_max_scale() → float`

[display_server.h, строка 342](../source/servers/9b43d077856ab0.html#f15)

Модификаторы `const`

Returns the greatest scale factor of all screens. See also `screen_get_scale`.
**Note:** On macOS, the returned value is `2.0` if there is at least one hiDPI (Retina) screen in the system, and `1.0` in all other cases.

<a id="entry-1ca7974642cb75"></a>

### `screen_get_orientation(screen: int = -1) → int`

[display_server.cpp, строка 575](../source/servers/741d8a4750127a.html#f80)

Модификаторы `const`

Перечисление результата `DisplayServer.ScreenOrientation`

Возвращает текущую ориентацию `screen`. См. также `screen_set_orientation`. Возвращает `SCREEN_LANDSCAPE`, если `screen` недействителен.
**Примечание:** В качестве `screen` можно использовать одну из следующих констант: `SCREEN_OF_MAIN_WINDOW`, `SCREEN_PRIMARY`, `SCREEN_WITH_MOUSE_FOCUS` или `SCREEN_WITH_KEYBOARD_FOCUS`.
**Примечание:** Этот метод реализован на Android и iOS. На других платформах этот метод всегда возвращает `SCREEN_LANDSCAPE`.

<a id="entry-b41d27b834beba"></a>

### `screen_get_pixel(position: Vector2i) → Color`

[display_server.h, строка 351](../source/servers/9b43d077856ab0.html#f16)

Модификаторы `const`

Возвращает цвет пикселя на заданном экране `position`. В многомониторных конфигурациях положение на экране определяется относительно области виртуального рабочего стола.
**Примечание:** Этот метод реализован в Linux (X11, за исключением XWayland), macOS и Windows. На других платформах этот метод всегда возвращает `Color(0, 0, 0, 1)`.
**Примечание:** В macOS для работы этого метода требуется разрешение «Запись экрана». Если разрешение не предоставлено, этот метод возвращает цвет из скриншота, который не будет включать другие окна приложений или элементы ОС, не связанные с приложением.

<a id="entry-49f6c4fd939e4a"></a>

### `screen_get_position(screen: int = -1) → Vector2i`

Модификаторы `const`

Возвращает позицию верхнего левого угла экрана в пикселях. Возвращает `Vector2i.ZERO`, если `screen` недействителен. В многомониторных конфигурациях позиция экрана относительна области виртуального рабочего стола. В многомониторных конфигурациях с разными разрешениями экрана или ориентациями начало координат может располагаться за пределами любого дисплея, например:


```
* (0, 0)        +-------+
                |       |
+-------------+ |       |
|             | |       |
|             | |       |
+-------------+ +-------+
```


См. также `screen_get_size`.
**Примечание:** В качестве `screen` можно использовать одну из следующих констант: `SCREEN_OF_MAIN_WINDOW`, `SCREEN_PRIMARY`, `SCREEN_WITH_MOUSE_FOCUS` или `SCREEN_WITH_KEYBOARD_FOCUS`.

<a id="entry-8a31634bb9a983"></a>

### `screen_get_refresh_rate(screen: int = -1) → float`

Модификаторы `const` · keywords `vsync`

Возвращает текущую частоту обновления указанного экрана. При включенной V-Sync возвращает максимальную частоту кадров, которую проект может эффективно достичь. Возвращает `-1.0`, если `screen` недействителен или [DisplayServer](type-DisplayServer.md) не может определить частоту обновления для указанного экрана.
Чтобы вернуться к частоте обновления по умолчанию в случае сбоя метода, попробуйте:


```
var refresh_rate = DisplayServer.screen_get_refresh_rate()
if refresh_rate < 0:
	refresh_rate = 60.0
```


**Примечание:** В качестве `screen` можно использовать одну из следующих констант: `SCREEN_OF_MAIN_WINDOW`, `SCREEN_PRIMARY`, `SCREEN_WITH_MOUSE_FOCUS` или `SCREEN_WITH_KEYBOARD_FOCUS`.
**Примечание:** Этот метод реализован на Android, iOS, macOS, Linux (X11 и Wayland) и Windows. На других платформах этот метод всегда возвращает `-1.0`.

<a id="entry-d289b96e3d321c"></a>

### `screen_get_scale(screen: int = -1) → float`

[display_server.cpp, строка 579](../source/servers/741d8a4750127a.html#f81)

Модификаторы `const`

Returns the scale factor of the specified screen by index. Returns `1.0` if `screen` is invalid. See also `screen_get_max_scale`.
**Note:** One of the following constants can be used as `screen`: `SCREEN_OF_MAIN_WINDOW`, `SCREEN_PRIMARY`, `SCREEN_WITH_MOUSE_FOCUS`, or `SCREEN_WITH_KEYBOARD_FOCUS`.
**Note:** On macOS, the returned value is `2.0` for hiDPI (Retina) screens, and `1.0` for all other cases.
**Note:** On Linux (Wayland), the returned value is accurate only when `screen` is `SCREEN_OF_MAIN_WINDOW`. Due to API limitations, passing a direct index will return a rounded-up integer, if the screen has a fractional scale (e.g. `1.25` would get rounded up to `2.0`).
**Note:** This method is implemented on Android, iOS, Web, macOS, and Linux (Wayland). On other platforms, this method always returns `1.0`.

<a id="entry-d08bf13e03c072"></a>

### `screen_get_size(screen: int = -1) → Vector2i`

Модификаторы `const`

Возвращает размер экрана в пикселях. См. также `screen_get_position` и `screen_get_usable_rect`. Возвращает `Vector2i.ZERO`, если `screen` недействителен.
**Примечание:** В качестве `screen` можно использовать одну из следующих констант: `SCREEN_OF_MAIN_WINDOW`, `SCREEN_PRIMARY`, `SCREEN_WITH_MOUSE_FOCUS` или `SCREEN_WITH_KEYBOARD_FOCUS`.

<a id="entry-eb136181d5b6fb"></a>

### `screen_get_usable_rect(screen: int = -1) → Rect2i`

Модификаторы `const`

Возвращает часть экрана, которая не закрыта строкой состояния, в пикселях. См. также `screen_get_size`.
**Примечание:** В качестве `screen` можно использовать одну из следующих констант: `SCREEN_OF_MAIN_WINDOW`, `SCREEN_PRIMARY`, `SCREEN_WITH_MOUSE_FOCUS` или `SCREEN_WITH_KEYBOARD_FOCUS`.
**Примечание:** Этот метод реализован в Linux/X11, macOS и Windows. На других платформах этот метод всегда возвращает `Rect2i(screen_get_position(screen), screen_get_size(screen))`.

<a id="entry-49fb0ca97392ec"></a>

### `screen_is_kept_on() → bool`

[display_server.cpp, строка 591](../source/servers/741d8a4750127a.html#f84)

Модификаторы `const`

Возвращает `true`, если экран никогда не должен выключаться мерами энергосбережения операционной системы. См. также `screen_set_keep_on`.

<a id="entry-55e9012fca2abc"></a>

### `screen_set_keep_on(enable: bool) → void`

[display_server.cpp, строка 587](../source/servers/741d8a4750127a.html#f83)

Устанавливает, должен ли экран никогда не выключаться мерами энергосбережения операционной системы. См. также `screen_is_kept_on`.

<a id="entry-082ad3fe2173c5"></a>

### `screen_set_orientation(orientation: int, screen: int = -1) → void`

[display_server.cpp, строка 571](../source/servers/741d8a4750127a.html#f79)

Аргумент `orientation` · Перечисление `DisplayServer.ScreenOrientation`

Устанавливает `orientation` `screen`. См. также `screen_get_orientation`.
**Примечание:** В качестве `screen` можно использовать одну из следующих констант: `SCREEN_OF_MAIN_WINDOW`, `SCREEN_PRIMARY`, `SCREEN_WITH_MOUSE_FOCUS` или `SCREEN_WITH_KEYBOARD_FOCUS`.
**Примечание:** Этот метод реализован на Android и iOS.
**Примечание:** В iOS этот метод не действует, если `ProjectSettings.display/window/handheld/orientation` не установлен на `SCREEN_SENSOR`.

<a id="entry-0bce51a1465cb1"></a>

### `set_hardware_keyboard_connection_change_callback(callable: Callable) → void`

[display_server.h, строка 233](../source/servers/9b43d077856ab0.html#f6)

Устанавливает функцию обратного вызова, которая должна вызываться при подключении или отключении аппаратной клавиатуры. Параметр `callable` должен принимать один аргумент [bool](type-bool.md), указывающий, подключена ли клавиатура (`true`) или отключена (`false`).
**Примечание:** Этот метод реализован только на Android.

<a id="entry-4e5610d742c193"></a>

### `set_icon(image: Image) → void`

[display_server.cpp, строка 1253](../source/servers/741d8a4750127a.html#f203)

Устанавливает значок приложения и значки всех окон с помощью [Image](type-Image.md). Чтобы использовать значки в собственном формате операционной системы, используйте `set_native_icon` вместо этого.
**Примечание:** Требуется поддержка `FEATURE_ICON`.

<a id="entry-a7e539057afb3c"></a>

### `set_native_icon(filename: String) → void`

[display_server.cpp, строка 1249](../source/servers/741d8a4750127a.html#f202)

Устанавливает значок окна (обычно отображается в верхнем левом углу) в формате *native* операционной системы. Файл в `filename` должен быть в формате `.ico` в Windows или `.icns` в macOS. Используя специально созданные значки `.ico` или `.icns`, `set_native_icon` позволяет указывать разные значки в зависимости от размера, в котором отображается значок. Этот размер определяется операционной системой и предпочтениями пользователя (включая коэффициент масштабирования дисплея). Чтобы использовать значки в других форматах, используйте вместо этого `set_icon`.
**Примечание:** Требуется поддержка `FEATURE_NATIVE_ICON`.

<a id="entry-b12188de5e81ce"></a>

### `set_system_theme_change_callback(callable: Callable) → void`

[display_server.h, строка 232](../source/servers/9b43d077856ab0.html#f5)

Устанавливает функцию обратного вызова, которая должна вызываться при изменении настроек темы системы. `callable` должен принимать ноль аргументов.
**Примечание:** Этот метод реализован на Android, iOS, macOS, Windows и Linux (X11/Wayland).

<a id="entry-e94557958203e7"></a>

### `show_emoji_and_symbol_picker() → void`

[display_server.cpp, строка 1231](../source/servers/741d8a4750127a.html#f197)

Модификаторы `const`

Открывает системный выбор эмодзи и символов.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-3213ead0d8cd13"></a>

### `status_indicator_get_rect(id: int) → Rect2`

[display_server.cpp, строка 1278](../source/servers/741d8a4750127a.html#f209)

Модификаторы `const`

Возвращает прямоугольник для заданного индикатора статуса `id` в экранных координатах. Если индикатор состояния не виден, возвращает пустой [Rect2](type-Rect2.md).
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-b86cc56b01a5f8"></a>

### `status_indicator_set_callback(id: int, callback: Callable) → void`

[display_server.cpp, строка 1274](../source/servers/741d8a4750127a.html#f208)

Устанавливает вызов активации индикатора состояния приложения. `callback` должен принимать два аргумента: [int](type-int.md) индекс кнопки мыши (одно из значений `MouseButton`) и [Vector2i](type-Vector2i.md) позиция щелчка в координатах экрана.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-7e6fd6d211a99b"></a>

### `status_indicator_set_icon(id: int, icon: Texture2D) → void`

[display_server.cpp, строка 1262](../source/servers/741d8a4750127a.html#f205)

Устанавливает значок индикатора состояния приложения.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-ebad1c052b03a4"></a>

### `status_indicator_set_menu(id: int, menu_rid: RID) → void`

[display_server.cpp, строка 1270](../source/servers/741d8a4750127a.html#f207)

Устанавливает собственное всплывающее меню индикатора состояния приложения.
**Примечание:** В macOS меню активируется любой кнопкой мыши. Его обратный вызов активации *не* срабатывает.
**Примечание:** В Windows меню активируется правой кнопкой мыши, выбором значка состояния и нажатием `Shift + F10` или клавиши приложения. Обратный вызов активации меню для других кнопок мыши по-прежнему срабатывает.
**Примечание:** Собственное всплывающее окно поддерживается только в том случае, если [NativeMenu](type-NativeMenu.md) поддерживает функцию `NativeMenu.FEATURE_POPUP_MENU`.

<a id="entry-4020c70ace5ffb"></a>

### `status_indicator_set_tooltip(id: int, tooltip: String) → void`

[display_server.cpp, строка 1266](../source/servers/741d8a4750127a.html#f206)

Устанавливает всплывающую подсказку индикатора состояния приложения.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-3e7bb8c2365519"></a>

### `tablet_get_current_driver() → String`

[display_server.h, строка 292](../source/servers/9b43d077856ab0.html#f9)

Модификаторы `const`

Возвращает имя текущего активного драйвера планшета.
**Примечание:** Этот метод реализован только в Windows.

<a id="entry-6c99fc4add1cb2"></a>

### `tablet_get_driver_count() → int`

[display_server.h, строка 290](../source/servers/9b43d077856ab0.html#f7)

Модификаторы `const`

Возвращает общее количество доступных драйверов планшета.
**Примечание:** Этот метод реализован только в Windows.

<a id="entry-597dbf7cd19238"></a>

### `tablet_get_driver_name(idx: int) → String`

[display_server.h, строка 291](../source/servers/9b43d077856ab0.html#f8)

Модификаторы `const`

Возвращает имя драйвера планшета для указанного индекса.
**Примечание:** Этот метод реализован только в Windows.

<a id="entry-1fc0e2405a92c3"></a>

### `tablet_set_current_driver(name: String) → void`

[display_server.h, строка 293](../source/servers/9b43d077856ab0.html#f10)

Установите имя активного драйвера планшета.
Поддерживаемые драйверы:
- `winink`: Windows Ink API, по умолчанию.
- `wintab`: Wacom Wintab API (требуется совместимый драйвер устройства).
- `dummy`: фиктивный драйвер, ввод с планшета отключен.
**Примечание:** Этот метод реализован только в Windows.

<a id="entry-5e7636b4ae5551"></a>

### `tts_get_voices() → Dictionary[]`

[display_server.cpp, строка 441](../source/servers/741d8a4750127a.html#f55)

Модификаторы `const`

Возвращает [Array](type-Array.md) словарей голосовой информации.
Каждый [Dictionary](type-Dictionary.md) содержит две записи [String](type-String.md):
- `name` — голосовое имя.
- `id` — голосовой идентификатор.
- `language` — код языка в формате `lang_Variant`. Часть `lang` — это 2- или 3-буквенный код на основе стандарта ISO-639 в нижнем регистре. Часть `Variant` — это строка, зависящая от движка, описывающая страну, регион или/и диалект.
Обратите внимание, что Godot зависит от системных библиотек для функциональности преобразования текста в речь. Эти библиотеки установлены по умолчанию в Windows и macOS, но не во всех дистрибутивах Linux. Если они отсутствуют, этот метод вернет пустой список. Это касается как пользователей Godot на Linux, так и конечных пользователей на Linux, запускающих игры Godot, использующие преобразование текста в речь.
**Примечание:** Этот метод реализован на Android, iOS, Web, Linux (X11/Wayland), macOS и Windows.

<a id="entry-70eb5038eedefa"></a>

### `tts_get_voices_for_language(language: String) → PackedStringArray`

[display_server.cpp, строка 446](../source/servers/741d8a4750127a.html#f56)

Модификаторы `const`

Возвращает [PackedStringArray](type-PackedStringArray.md) идентификаторов голоса для `language`.
**Примечание:** Этот метод реализован в Android, iOS, Web, Linux (X11/Wayland), macOS и Windows.

<a id="entry-fdfaae038ac68e"></a>

### `tts_is_paused() → bool`

[display_server.cpp, строка 428](../source/servers/741d8a4750127a.html#f52)

Модификаторы `const`

Возвращает `true`, если синтезатор находится в состоянии паузы.
**Примечание:** Этот метод реализован на Android, iOS, Web, Linux (X11/Wayland), macOS и Windows.

<a id="entry-fc37073c162871"></a>

### `tts_is_speaking() → bool`

[display_server.cpp, строка 423](../source/servers/741d8a4750127a.html#f51)

Модификаторы `const`

Возвращает `true`, если синтезатор генерирует речь или имеет ожидающие в очереди высказывания.
**Примечание:** Этот метод реализован на Android, iOS, Web, Linux (X11/Wayland), macOS и Windows.

<a id="entry-547832639a8f9c"></a>

### `tts_pause() → void`

[display_server.cpp, строка 433](../source/servers/741d8a4750127a.html#f53)

Переводит синтезатор в состояние паузы.
**Примечание:** Этот метод реализован на Android, iOS, Web, Linux (X11/Wayland), macOS и Windows.

<a id="entry-308c92f78eeb4c"></a>

### `tts_resume() → void`

[display_server.cpp, строка 437](../source/servers/741d8a4750127a.html#f54)

Возобновляет работу синтезатора, если он был приостановлен.
**Примечание:** Этот метод реализован на Android, iOS, Web, Linux (X11/Wayland), macOS и Windows.

<a id="entry-2b8a0741876df5"></a>

### `tts_set_utterance_callback(event: int, callable: Callable) → void`

[display_server.cpp, строка 466](../source/servers/741d8a4750127a.html#f59)

Аргумент `event` · Перечисление `DisplayServer.TTSUtteranceEvent`

Добавляет обратный вызов, который вызывается, когда высказывание началось, закончилось, отменено или достигло границы текста.
- Метод вызываемого объекта `TTS_UTTERANCE_STARTED`, `TTS_UTTERANCE_ENDED` и `TTS_UTTERANCE_CANCELED` должен принимать один параметр [int](type-int.md), идентификатор высказывания.
- Метод вызываемого объекта `TTS_UTTERANCE_BOUNDARY` должен принимать два параметра [int](type-int.md), индекс символа и идентификатор высказывания.
**Примечание:** Степень детализации обратных вызовов границы зависит от движка.
**Примечание:** Этот метод реализован на Android, iOS, Web, Linux (X11/Wayland), macOS и Windows.

<a id="entry-297a6dd2c94456"></a>

### `tts_speak(text: String, voice: String, volume: int = 50, pitch: float = 1.0, rate: float = 1.0, utterance_id: int = 0, interrupt: bool = false) → void`

[display_server.cpp, строка 458](../source/servers/741d8a4750127a.html#f57)

Добавляет высказывание в очередь. Если `interrupt` равно `true`, очередь очищается первой.
- `voice` идентификатор - одно из значений `"id"`, возвращаемых `tts_get_voices`, или одно из значений, возвращаемых `tts_get_voices_for_language`.
- `volume` диапазон от `0` (самый низкий) до `100` (самый высокий).
- `pitch` диапазон от `0.0` (самый низкий) до `2.0` (самый высокий), `1.0` - это высота тона по умолчанию для текущего голоса.
- `rate` варьируется от `0.1` (самый низкий) до `10.0` (самый высокий), `1.0` — это нормальная скорость речи. Другие значения действуют как процентное отношение.
- `utterance_id` передается как параметр в функции обратного вызова.
**Примечание:** В Windows и Linux (X11/Wayland) высказывание `text` может использовать разметку SSML. Поддержка SSML зависит от движка и голоса. Если движок не поддерживает SSML, следует удалить всю разметку XML перед вызовом `tts_speak`.
**Примечание:** Детализация высоты тона, скорости и громкости зависит от движка и голоса. Значения могут быть усечены.
**Примечание:** Этот метод реализован на Android, iOS, Web, Linux (X11/Wayland), macOS и Windows.

<a id="entry-0f4aa8d039a786"></a>

### `tts_stop() → void`

[display_server.cpp, строка 462](../source/servers/741d8a4750127a.html#f58)

Останавливает процесс синтеза и удаляет все фразы из очереди.
**Примечание:** Этот метод реализован на Android, iOS, Web, Linux (X11/Wayland), macOS и Windows.

<a id="entry-e8e7e00a97163e"></a>

### `unregister_additional_output(object: Object) → void`

[display_server.cpp, строка 1361](../source/servers/741d8a4750127a.html#f228)

Отменяет регистрацию [Object](type-Object.md), представляющего дополнительный выход, который был зарегистрирован с помощью `register_additional_output`.

<a id="entry-530f835d7ab1a9"></a>

### `virtual_keyboard_get_height() → int`

[display_server.cpp, строка 1133](../source/servers/741d8a4750127a.html#f174)

Модификаторы `const`

Возвращает высоту экранной клавиатуры в пикселях. Возвращает `0`, если клавиатура отсутствует или скрыта.
**Примечание:** На Android 7 и 8 высота клавиатуры может возвращать `0` при первом открытии клавиатуры в неиммерсивном режиме. В иммерсивном режиме такое поведение не наблюдается.

<a id="entry-7732098e620f4d"></a>

### `virtual_keyboard_hide() → void`

[display_server.cpp, строка 1128](../source/servers/741d8a4750127a.html#f173)

Скрывает виртуальную клавиатуру если она видима, иначе ничего не делает.

<a id="entry-5acd6c304a6ea1"></a>

### `virtual_keyboard_show(existing_text: String, position: Rect2 = Rect2(0, 0, 0, 0), type: int = 0, max_length: int = -1, cursor_start: int = -1, cursor_end: int = -1) → void`

[display_server.cpp, строка 1124](../source/servers/741d8a4750127a.html#f172)

Аргумент `type` · Перечисление `DisplayServer.VirtualKeyboardType`

Показывает виртуальную клавиатуру, если она есть на платформе.
Параметр `existing_text` полезен для реализации собственного [LineEdit](type-LineEdit.md) или [TextEdit](type-TextEdit.md), так как он сообщает виртуальной клавиатуре, какой текст уже был набран (виртуальная клавиатура использует его для автокоррекции и подсказок).
Параметр `position` — это экранное пространство [Rect2](type-Rect2.md) редактируемого текста.
Параметр `type` позволяет настроить, какой тип виртуальной клавиатуры показывать.
`max_length` ограничивает количество символов, которые можно ввести, если они отличаются от `-1`.
`cursor_start` может опционально определять текущую позицию текстового курсора, если `cursor_end` не установлен.
`cursor_start` и `cursor_end` могут опционально определять текущее выделение текста.
**Примечание:** Этот метод реализован на Android, iOS и в Web.

<a id="entry-3d43346f43c968"></a>

### `warp_mouse(position: Vector2i) → void`

[display_server.cpp, строка 532](../source/servers/741d8a4750127a.html#f69)

Устанавливает позицию курсора мыши в указанное `position` относительно начала координат в верхнем левом углу текущего окна диспетчера окон игры.
**Примечание:** `warp_mouse` поддерживается только в Windows, macOS и Linux (X11/Wayland). Он не действует на Android, iOS и Web.

<a id="entry-7d1b8af9a17c90"></a>

### `window_can_draw(window_id: int = 0) → bool`

Модификаторы `const`

Возвращает `true`, если что-либо может быть нарисовано в окне, указанном `window_id`, `false` в противном случае. Использование аргумента командной строки `--disable-render-loop` или headless-сборки вернет `false`.

<a id="entry-3017da4c65e092"></a>

### `window_get_active_popup() → int`

[display_server.h, строка 380](../source/servers/9b43d077856ab0.html#f19)

Модификаторы `const`

Возвращает ИД активного всплывающего окна, или `INVALID_WINDOW_ID` если такого окна нет.

<a id="entry-7fbcfd73dde062"></a>

### `window_get_attached_instance_id(window_id: int = 0) → int`

Модификаторы `const`

Возвращает `Object.get_instance_id` окна [Window](type-Window.md), к которому прикреплен `window_id`.

<a id="entry-f0631faf9db07f"></a>

### `window_get_current_screen(window_id: int = 0) → int`

Модификаторы `const`

Возвращает экран, на котором в данный момент расположено окно, указанное `window_id`. Если экран перекрывает несколько дисплеев, возвращается экран, на котором находится центр окна. См. также `window_set_current_screen`. Возвращает `INVALID_SCREEN`, если `window_id` недействителен.
**Примечание:** Этот метод реализован в Linux/X11, macOS и Windows. На других платформах этот метод всегда возвращает `0`.

<a id="entry-5e3190bb45c356"></a>

### `window_get_flag(flag: int, window_id: int = 0) → bool`

Модификаторы `const`

Аргумент `flag` · Перечисление `DisplayServer.WindowFlags`

Возвращает текущее значение `flag` указанного окна.

<a id="entry-ee0edfaa0d675c"></a>

### `window_get_hdr_output_current_max_luminance(window_id: int = 0) → float`

[display_server.cpp, строка 1339](../source/servers/741d8a4750127a.html#f223)

Модификаторы `const`

Когда метод `window_is_hdr_output_enabled` возвращает `true`, это возвращает текущую максимальную яркость в нитах (кд/м²) для вывода HDR окном, указанным `window_id`. Если максимальная яркость автоматически регулируется в зависимости от возможностей экрана, этот метод вернет это значение. В противном случае он вернет значение, установленное методом `window_set_hdr_output_max_luminance`. Это значение максимальной яркости используется при вычислении `window_get_output_max_linear_value`.
**Примечание:** Эта максимальная яркость может не соответствовать физическому поведению экрана, но всегда будет пропорционально корректной относительно `window_get_hdr_output_current_reference_luminance`.

**experimental** 

<a id="entry-470d0d3dd2577e"></a>

### `window_get_hdr_output_current_reference_luminance(window_id: int = 0) → float`

[display_server.cpp, строка 1327](../source/servers/741d8a4750127a.html#f220)

Модификаторы `const`

Когда `window_is_hdr_output_enabled` возвращает `true`, это возвращает текущую эталонную яркость белого цвета в нитах (кд/м²) для вывода HDR окном, указанным в `window_id`. Если эталонная яркость автоматически регулируется в соответствии с яркостью операционной системы, метод вернет это значение. В противном случае он вернет значение, установленное `window_set_hdr_output_reference_luminance`. Это значение эталонной яркости используется при вычислении `window_get_output_max_linear_value`.
**Примечание:** Эта эталонная яркость белого цвета может не соответствовать физическому поведению экрана, но всегда будет пропорционально корректной относительно `window_get_hdr_output_current_max_luminance`.

<a id="entry-2c1c69a7b2b2e2"></a>

### `window_get_hdr_output_max_luminance(window_id: int = 0) → float`

[display_server.cpp, строка 1335](../source/servers/741d8a4750127a.html#f222)

Модификаторы `const`

Возвращает максимальную яркость в нитах (кд/м²), установленную для вывода HDR окном, указанным в параметре `window_id`. Отрицательные значения указывают на то, что значение автоматически корректируется в зависимости от возможностей экрана. См. также `window_get_hdr_output_current_max_luminance`.

**experimental** 

<a id="entry-5fbd66f9c84e84"></a>

### `window_get_hdr_output_reference_luminance(window_id: int = 0) → float`

[display_server.cpp, строка 1323](../source/servers/741d8a4750127a.html#f219)

Модификаторы `const`

Возвращает эталонную яркость белого цвета в нитах (кд/м²), установленную для вывода HDR окном, указанным в `window_id`. Отрицательные значения указывают на то, что значение автоматически корректируется в соответствии с яркостью операционной системы. См. также `window_get_hdr_output_current_reference_luminance`.

<a id="entry-1e5c7d247cd12a"></a>

### `window_get_max_size(window_id: int = 0) → Vector2i`

Модификаторы `const`

Возвращает максимальный размер окна (в пикселях). См. также `window_set_max_size`.

<a id="entry-ef0b08391e63ba"></a>

### `window_get_min_size(window_id: int = 0) → Vector2i`

Модификаторы `const`

Возвращает минимальный размер окна (в пикселях). См. также `window_set_min_size`.

<a id="entry-8fce17b57bff57"></a>

### `window_get_mode(window_id: int = 0) → int`

Модификаторы `const`

Перечисление результата `DisplayServer.WindowMode`

Возвращает режим указанного окна.

<a id="entry-5b4b54e3c73365"></a>

### `window_get_native_handle(handle_type: int, window_id: int = 0) → int`

[display_server.cpp, строка 1287](../source/servers/741d8a4750127a.html#f211)

Модификаторы `const`

Аргумент `handle_type` · Перечисление `DisplayServer.HandleType`

Возвращает указатели внутренней структуры для использования в плагинах.
**Примечание:** Этот метод реализован в Android, Linux (X11/Wayland), macOS и Windows.

<a id="entry-a189ade65cce53"></a>

### `window_get_output_max_linear_value(window_id: int = 0) → float`

[display_server.cpp, строка 1343](../source/servers/741d8a4750127a.html#f224)

Модификаторы `const`

Возвращает максимальное значение линейных цветовых компонентов, которое может быть отображено для окна, указанного параметром `window_id`, независимо от вывода SDR или HDR. Возвращает `1.0`, если HDR не включен или не поддерживается. Если вывод HDR включен, это значение рассчитывается на основе `window_get_hdr_output_current_reference_luminance` и `window_get_hdr_output_current_max_luminance`. Сигнал `Window.output_max_linear_value_changed` будет испускаться всякий раз, когда это значение изменяется. Это значение используется тональным отображением и другими эффектами [Environment](type-Environment.md) для обеспечения отображения ярких цветов в диапазоне, который может быть отображен этим окном. Соответствует `Window.get_output_max_linear_value`.

<a id="entry-ac189e8eb75d77"></a>

### `window_get_popup_safe_rect(window: int) → Rect2i`

[display_server.h, строка 382](../source/servers/9b43d077856ab0.html#f21)

Модификаторы `const`

Возвращает ограничивающую рамку элемента управления или пункта меню, который использовался для открытия всплывающего окна, в системе координат экрана.

<a id="entry-ad69649771a8f1"></a>

### `window_get_position(window_id: int = 0) → Vector2i`

Модификаторы `const`

Возвращает положение клиентской области указанного окна на экране.

<a id="entry-6c60c22aa5f305"></a>

### `window_get_position_with_decorations(window_id: int = 0) → Vector2i`

Модификаторы `const`

Возвращает позицию указанного окна на экране, включая границы, нарисованные операционной системой. См. также `window_get_position`.

<a id="entry-f8a06f5c83d509"></a>

### `window_get_safe_title_margins(window_id: int = 0) → Vector3i`

[display_server.h, строка 467](../source/servers/9b43d077856ab0.html#f28)

Модификаторы `const`

Возвращает левые поля (`x`), правые поля (`y`) и высоту (`z`) заголовка, которые можно безопасно использовать (не содержат кнопок или других элементов), если установлен флаг `WINDOW_FLAG_EXTEND_TO_TITLE`.

<a id="entry-c55f607c2f6cc5"></a>

### `window_get_size(window_id: int = 0) → Vector2i`

Модификаторы `const`

Возвращает размер окна, указанного `window_id` (в пикселях), исключая границы, нарисованные операционной системой. Это также называется "клиентской областью". См. также `window_get_size_with_decorations`, `window_set_size` и `window_get_position`.

<a id="entry-8c58f8c43a5ad9"></a>

### `window_get_size_with_decorations(window_id: int = 0) → Vector2i`

Модификаторы `const`

Возвращает размер окна, указанного `window_id` (в пикселях), включая границы, нарисованные операционной системой. См. также `window_get_size`.

<a id="entry-5223b2c23db66d"></a>

### `window_get_title_size(title: String, window_id: int = 0) → Vector2i`

[display_server.h, строка 400](../source/servers/9b43d077856ab0.html#f22)

Модификаторы `const`

Возвращает предполагаемый размер заголовка окна (включая текст и кнопки окна) для окна, указанного `window_id` (в пикселях). Этот метод не изменяет заголовок окна.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-39abb5695606bd"></a>

### `window_get_vsync_mode(window_id: int = 0) → int`

[display_server.cpp, строка 1296](../source/servers/741d8a4750127a.html#f213)

Модификаторы `const`

Перечисление результата `DisplayServer.VSyncMode`

Возвращает режим вертикальной синхронизации (V-Sync) указанного окна.

<a id="entry-5df10d6dbc960b"></a>

### `window_is_focused(window_id: int = 0) → bool`

Модификаторы `const`

Возвращает `true`, если окно, указанное `window_id`, находится в фокусе.

<a id="entry-d272dbe67f64f3"></a>

### `window_is_hdr_output_enabled(window_id: int = 0) → bool`

[display_server.cpp, строка 1315](../source/servers/741d8a4750127a.html#f217)

Модификаторы `const`

Возвращает `true`, если для окна, указанного параметром `window_id`, в данный момент включен вывод HDR. Возвращаемое значение может динамически изменяться в зависимости от системных настроек, возможностей экрана и того, на каком экране в данный момент находится окно.

<a id="entry-08a9b18d5a4119"></a>

### `window_is_hdr_output_requested(window_id: int = 0) → bool`

[display_server.cpp, строка 1311](../source/servers/741d8a4750127a.html#f216)

Модификаторы `const`

Возвращает `true`, если для окна, указанного параметром `window_id`, запрошен вывод HDR. Соответствует `Window.hdr_output_requested`.

<a id="entry-fd97ee076b0bcd"></a>

### `window_is_hdr_output_supported(window_id: int = 0) → bool`

[display_server.cpp, строка 1301](../source/servers/741d8a4750127a.html#f214)

Модификаторы `const`

Возвращает `true`, если окно, указанное в `window_id`, поддерживает вывод HDR. Это зависит от платформы, возможностей экрана, системных настроек и экрана, на котором в данный момент отображается окно.

<a id="entry-4159c312621cf0"></a>

### `window_is_maximize_allowed(window_id: int = 0) → bool`

Модификаторы `const`

Возвращает `true`, если заданное окно можно развернуть (если кнопка разворота включена).

<a id="entry-33817b4e0fa94a"></a>

### `window_maximize_on_title_dbl_click() → bool`

[display_server.h, строка 476](../source/servers/9b43d077856ab0.html#f29)

Модификаторы `const`

Возвращает `true`, если двойной щелчок по заголовку окна должен развернуть его на весь экран.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-155a6e664e6ac9"></a>

### `window_minimize_on_title_dbl_click() → bool`

[display_server.h, строка 477](../source/servers/9b43d077856ab0.html#f30)

Модификаторы `const`

Возвращает `true`, если двойной щелчок по заголовку окна должен его свернуть.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-af649cc7df9045"></a>

### `window_move_to_foreground(window_id: int = 0) → void`

Перемещает окно, указанное параметром `window_id`, на передний план, чтобы оно было видно поверх других окон.

<a id="entry-3cc8286beeb83a"></a>

### `window_request_attention(window_id: int = 0) → void`

Заставляет окно, указанное `window_id`, запрашивать внимание, что материализуется заголовком окна и записью на панели задач, мигающими до тех пор, пока окно не будет сфокусировано. Обычно это не имеет видимого эффекта, если окно в данный момент сфокусировано. Точное поведение зависит от операционной системы.

<a id="entry-5251b5b6d0cfdb"></a>

### `window_request_hdr_output(enable: bool, window_id: int = 0) → void`

[display_server.cpp, строка 1305](../source/servers/741d8a4750127a.html#f215)

Если `enable` имеет значение `true`, запрашивается вывод HDR для окна, указанного параметром `window_id`. Окно будет автоматически переключаться между HDR и SDR при перемещении между экранами, изменении возможностей экрана или изменении системных настроек. Это внутренне принудительно включит `Viewport.use_hdr_2d` для основного [Viewport](type-Viewport.md). Для вывода HDR у всех остальных [SubViewport](type-SubViewport.md) [Window](type-Window.md) должно быть включено свойство `Viewport.use_hdr_2d`. Соответствует `Window.hdr_output_requested`.

<a id="entry-f4a4865e74e165"></a>

### `window_set_color(color: Color) → void`

[display_server.h, строка 481](../source/servers/9b43d077856ab0.html#f32)

Устанавливает цвет фона корневого окна.
**Примечание:** Этот метод реализован только на Android.

<a id="entry-b5bcd356c62bae"></a>

### `window_set_current_screen(screen: int, window_id: int = 0) → void`

Перемещает окно, указанное `window_id`, на указанный `screen`. См. также `window_get_current_screen`.
**Примечание:** В качестве `screen` можно использовать одну из следующих констант: `SCREEN_OF_MAIN_WINDOW`, `SCREEN_PRIMARY`, `SCREEN_WITH_MOUSE_FOCUS` или `SCREEN_WITH_KEYBOARD_FOCUS`.
**Примечание:** Этот метод реализован в Linux/X11, macOS и Windows.

<a id="entry-8f361c995f68ad"></a>

### `window_set_drop_files_callback(callback: Callable, window_id: int = 0) → void`

Устанавливает `callback`, который должен вызываться при перемещении файлов из файлового менеджера операционной системы в окно, указанное `window_id`. `callback` должен принимать один аргумент [PackedStringArray](type-PackedStringArray.md), который является списком перемещенных файлов.
**Предупреждение:** Только для опытных пользователей! Добавление такого обратного вызова в узел [Window](type-Window.md) переопределит его реализацию по умолчанию, что может привести к ошибкам.
**Примечание:** Этот метод реализован в Windows, macOS, Linux (X11/Wayland) и Web.

<a id="entry-0ac69792019b85"></a>

### `window_set_exclusive(window_id: int, exclusive: bool) → void`

[display_server.cpp, строка 624](../source/servers/741d8a4750127a.html#f89)

Если установлено значение `true`, это окно всегда будет оставаться поверх своего родительского окна, родительское окно будет игнорировать ввод, пока это окно открыто.
**Примечание:** В macOS исключительные окна ограничены тем же пространством (виртуальным рабочим столом или экраном), что и родительское окно.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-6522eea8625e60"></a>

### `window_set_flag(flag: int, enabled: bool, window_id: int = 0) → void`

Аргумент `flag` · Перечисление `DisplayServer.WindowFlags`

Включает или отключает указанный `flag` указанного окна.

<a id="entry-acdcbf8bd486fd"></a>

### `window_set_hdr_output_max_luminance(max_luminance: float, window_id: int = 0) → void`

[display_server.cpp, строка 1331](../source/servers/741d8a4750127a.html#f221)

Устанавливает максимальную яркость в нитах (кд/м²) для вывода HDR окном, указанным параметром `window_id`. Если `max_luminance` отрицательное значение, окно использует максимальную яркость экрана, сообщаемую операционной системой. По умолчанию эта яркость устанавливается на `-1.0` для каждого окна. Обычно это свойство следует оставлять со значением по умолчанию, но его можно дополнительно указать в настройках игры, чтобы игрок мог исправить неточную максимальную яркость, сообщаемую операционной системой. См. также `window_get_hdr_output_current_max_luminance` и `window_get_hdr_output_max_luminance`.
**Примечание:** Этот метод реализован только на macOS и Windows. На других платформах всегда будет использоваться максимальная яркость экрана, сообщаемая операционной системой.

**experimental** 

<a id="entry-b2231cfca7c283"></a>

### `window_set_hdr_output_reference_luminance(reference_luminance: float, window_id: int = 0) → void`

[display_server.cpp, строка 1319](../source/servers/741d8a4750127a.html#f218)

Устанавливает эталонную яркость белого цвета в нитах (кд/м²) для вывода HDR окном, указанным параметром `window_id`. Если `reference_luminance` отрицательное значение, окно автоматически подстраивается под яркость, заданную операционной системой. По умолчанию эта яркость устанавливается на `-1.0` для каждого окна. Обычно это свойство следует оставлять со значением по умолчанию, но его можно дополнительно отобразить как настройку «Яркость HDR» в игре, чтобы игрок мог регулировать яркость игры независимо от настроек устройства. См. также `window_get_hdr_output_current_reference_luminance` и `window_get_hdr_output_reference_luminance`.
**Примечание:** Этот метод реализован только в Windows. На других платформах всегда будет использоваться эталонная яркость, сообщаемая операционной системой.

<a id="entry-425617972d1fc7"></a>

### `window_set_icon(icon: Image, window_id: int = 0) → void`

[display_server.h, строка 449](../source/servers/9b43d077856ab0.html#f24)

Устанавливает значок окна (обычно отображается в верхнем левом углу) для окна, указанного параметром `window_id`.
**Примечание:** Этот метод реализован в Linux и Windows.

<a id="entry-85b0f8558d855c"></a>

### `window_set_ime_active(active: bool, window_id: int = 0) → void`

[display_server.cpp, строка 636](../source/servers/741d8a4750127a.html#f92)

Устанавливает, следует ли включать [Редактор методов ввода](https://en.wikipedia.org/wiki/Input_method) для окна, указанного `window_id`. См. также `window_set_ime_position`.

<a id="entry-bc2cc70388376f"></a>

### `window_set_ime_position(position: Vector2i, window_id: int = 0) → void`

[display_server.cpp, строка 640](../source/servers/741d8a4750127a.html#f93)

Устанавливает положение всплывающего окна [Редактора методов ввода](https://en.wikipedia.org/wiki/Input_method) для указанного `window_id`. Действует только в том случае, если `window_set_ime_active` был установлен на `true` для указанного `window_id`.

<a id="entry-7be886d5173b48"></a>

### `window_set_input_event_callback(callback: Callable, window_id: int = 0) → void`

Устанавливает `callback`, который должен быть вызван, когда любой [InputEvent](type-InputEvent.md) отправляется в окно, указанное `window_id`.
**Предупреждение:** Только для опытных пользователей! Добавление такого callback к узлу [Window](type-Window.md) переопределит его реализацию по умолчанию, что может привести к ошибкам.

<a id="entry-2ce4cb1a096c5d"></a>

### `window_set_input_text_callback(callback: Callable, window_id: int = 0) → void`

Устанавливает `callback`, который должен быть вызван при вводе текста с помощью виртуальной клавиатуры в окно, указанное `window_id`.
**Предупреждение:** Только для опытных пользователей! Добавление такого callback к узлу [Window](type-Window.md) переопределит его реализацию по умолчанию, что может привести к ошибкам.

<a id="entry-ca0c23ef8c5063"></a>

### `window_set_max_size(max_size: Vector2i, window_id: int = 0) → void`

Устанавливает максимальный размер окна, заданный `window_id` в пикселях. Обычно пользователь не сможет перетащить окно, чтобы сделать его больше указанного размера. См. также `window_get_max_size`.
**Примечание:** Рекомендуется изменить это значение с помощью `Window.max_size`.
**Примечание:** Используя сторонние инструменты, пользователи могут отключить ограничения геометрии окна и, таким образом, обойти это ограничение.

<a id="entry-e10718f3ec68f7"></a>

### `window_set_min_size(min_size: Vector2i, window_id: int = 0) → void`

Устанавливает минимальный размер для данного окна на `min_size` в пикселях. Обычно пользователь не сможет перетащить окно, чтобы сделать его меньше указанного размера. См. также `window_get_min_size`.
**Примечание:** Рекомендуется изменить это значение, используя `Window.min_size`.
**Примечание:** По умолчанию минимальное значение главного окна составляет `Vector2i(64, 64)`. Это предотвращает проблемы, которые могут возникнуть при изменении размера окна до почти нулевого размера.
**Примечание:** Используя сторонние инструменты, пользователи могут отключить ограничения геометрии окна и, таким образом, обойти это ограничение.

<a id="entry-392ac1c29bd3eb"></a>

### `window_set_mode(mode: int, window_id: int = 0) → void`

Аргумент `mode` · Перечисление `DisplayServer.WindowMode`

Устанавливает режим окна для указанного окна на `mode`.
**Примечание:** На Android установка его на `WINDOW_MODE_FULLSCREEN` или `WINDOW_MODE_EXCLUSIVE_FULLSCREEN` включит режим погружения.
**Примечание:** Установка окна на весь экран принудительно устанавливает флаг borderless на `true`, поэтому обязательно установите его обратно на `false`, когда он не нужен.

<a id="entry-055bc45c2d86be"></a>

### `window_set_mouse_passthrough(region: PackedVector2Array, window_id: int = 0) → void`

[display_server.cpp, строка 628](../source/servers/741d8a4750127a.html#f90)

Устанавливает многоугольную область окна, которая принимает события мыши. События мыши за пределами области будут переданы.
Передача пустого массива отключит поддержку сквозной передачи (все события мыши будут перехвачены окном, что является поведением по умолчанию).



```gdscript
# Задайте регион, используя узел Path2D.
DisplayServer.window_set_mouse_passthrough($Path2D.curve.get_baked_points())

# Задайте регион, используя узел Polygon2D.
DisplayServer.window_set_mouse_passthrough($Polygon2D.polygon)

# Сбросить регион до значений по умолчанию.
DisplayServer.window_set_mouse_passthrough([])
```




```csharp
// Задайте регион, используя узел Path2D.
DisplayServer.WindowSetMousePassthrough(GetNode<Path2D>("Path2D").Curve.GetBakedPoints());

// Задайте регион, используя узел Polygon2D.
DisplayServer.WindowSetMousePassthrough(GetNode<Polygon2D>("Polygon2D").Polygon);

// Сбросить регион до значений по умолчанию.
DisplayServer.WindowSetMousePassthrough([]);
```



**Примечание:** В Windows часть окна, которая находится за пределами области, не отрисовывается, тогда как в Linux (X11) и macOS — отрисовывается.
**Примечание:** Этот метод реализован в Linux (X11), macOS и Windows.

<a id="entry-809d20b1f3bc7d"></a>

### `window_set_popup_safe_rect(window: int, rect: Rect2i) → void`

[display_server.h, строка 381](../source/servers/9b43d077856ab0.html#f20)

Устанавливает ограничивающую рамку элемента управления или пункта меню, который использовался для открытия всплывающего окна, в системе координат экрана. Щелчок по этой области не закроет автоматически это всплывающее окно.

<a id="entry-a12679dc8d8cee"></a>

### `window_set_position(position: Vector2i, window_id: int = 0) → void`

Устанавливает позицию указанного окна на `position`. В многомониторных установках позиция экрана относительна области виртуального рабочего стола. В многомониторных установках с различными разрешениями экрана или ориентациями начало координат может располагаться за пределами любого дисплея, например:


```
* (0, 0)        +-------+
                |       |
+-------------+ |       |
|             | |       |
|             | |       |
+-------------+ +-------+
```


См. также `window_get_position` и `window_set_size`.
**Примечание:** Рекомендуется изменить это значение, используя `Window.position`.
**Примечание:** В Linux (Wayland): этот метод не является операцией.

<a id="entry-c6741435437a12"></a>

### `window_set_rect_changed_callback(callback: Callable, window_id: int = 0) → void`

Устанавливает `callback`, который будет вызван при перемещении или изменении размера окна, указанного `window_id`.
**Внимание:** Только для опытных пользователей! Добавление такого callback к узлу [Window](type-Window.md) переопределит его реализацию по умолчанию, что может привести к ошибкам.

<a id="entry-bcab43a6ac4f11"></a>

### `window_set_size(size: Vector2i, window_id: int = 0) → void`

Устанавливает размер указанного окна на `size` (в пикселях). См. также `window_get_size` и `window_get_position`.
**Примечание:** Рекомендуется изменить это значение, используя `Window.size`.

<a id="entry-7111cf0493a5f1"></a>

### `window_set_taskbar_progress_state(state: int, window_id: int = 0) → void`

[display_server.h, строка 460](../source/servers/9b43d077856ab0.html#f26)

Аргумент `state` · Перечисление `DisplayServer.ProgressState`

Устанавливает тип и состояние индикатора выполнения на значке панели задач/док-панели окна, указанного параметром `window_id`. См. `ProgressState` для получения информации о возможных значениях и поведении каждого режима.
**Примечание:** Этот метод реализован только в Windows и macOS.
**Примечание:** В macOS индикатор выполнения отображается только для главного окна.

<a id="entry-26f2f28de50524"></a>

### `window_set_taskbar_progress_value(value: float, window_id: int = 0) → void`

[display_server.h, строка 459](../source/servers/9b43d077856ab0.html#f25)

Создает индикатор выполнения (progress bar) на значке панели задач/док-панели окна, указанного параметром `window_id`, если он отсутствует, и устанавливает прогресс отображения значка.
Параметр `value` представляет собой относительное процентное значение, диапазон от `0.0` (минимальное) до `1.0` (максимальное).
**Примечание:** Этот метод реализован только в Windows и macOS.
**Примечание:** В macOS индикатор выполнения отображается только для главного окна.

<a id="entry-482f06a2b74149"></a>

### `window_set_title(title: String, window_id: int = 0) → void`

Устанавливает тутул данного окна `title`.
**Примечание:** Рекомендуется менять это значение через `Window.title`
**Примечание:** Избегайте изменения титула каждый кадр, так как это может негативно сказаться на производительность некоторых менеджеров окон. Постарайтесь менять титул окна не более несколько раз в секунду.

<a id="entry-c6a4d161c72532"></a>

### `window_set_transient(window_id: int, parent_window_id: int) → void`

Устанавливает окно как переходного родителя. Переходное окно будет уничтожено вместе со своим переходным родителем и вернет фокус к своему родителю при закрытии. Переходное окно отображается поверх неисключительного полноэкранного родительского окна. Переходные окна не могут переходить в полноэкранный режим.
**Примечание:** Рекомендуется изменить это значение, используя `Window.transient`.
**Примечание:** Поведение может отличаться в зависимости от платформы.

<a id="entry-77f214a763bf11"></a>

### `window_set_vsync_mode(vsync_mode: int, window_id: int = 0) → void`

[display_server.cpp, строка 1292](../source/servers/741d8a4750127a.html#f212)

Аргумент `vsync_mode` · Перечисление `DisplayServer.VSyncMode`

Устанавливает режим V-Sync для указанного окна. См. также `ProjectSettings.display/window/vsync/vsync_mode`.
В зависимости от платформы и используемого рендерера движок вернется к `VSYNC_ENABLED`, если нужный режим не поддерживается.
**Примечание:** Режимы V-Sync, отличные от `VSYNC_ENABLED`, поддерживаются только в методах рендеринга Forward+ и Mobile, но не Compatibility.

<a id="entry-f9358c1d07c8d4"></a>

### `window_set_window_buttons_offset(offset: Vector2i, window_id: int = 0) → void`

[display_server.h, строка 466](../source/servers/9b43d077856ab0.html#f27)

Если установлен флаг `WINDOW_FLAG_EXTEND_TO_TITLE`, установите смещение по центру первой кнопки заголовка.
**Примечание:** Этот флаг реализован только в macOS.

<a id="entry-b76e0b30aff7a2"></a>

### `window_set_window_event_callback(callback: Callable, window_id: int = 0) → void`

Устанавливает `callback`, который будет вызван при возникновении события в окне, указанном `window_id`.
**Предупреждение:** Только для опытных пользователей! Добавление такого callback к узлу [Window](type-Window.md) переопределит его реализацию по умолчанию, что может привести к ошибкам.

<a id="entry-19575137f50257"></a>

### `window_start_drag(window_id: int = 0) → void`

[display_server.h, строка 479](../source/servers/9b43d077856ab0.html#f31)

Начинает интерактивную операцию перетаскивания в окне с заданным `window_id`, используя текущую позицию мыши. Вызывайте этот метод при обработке нажатия кнопки мыши для имитации события нажатия в заголовке окна. Использование этого метода позволяет окну участвовать в переключении пространства, мозаичном размещении и других системных функциях.
**Примечание:** Этот метод реализован в Linux (X11/Wayland), macOS и Windows.

<a id="entry-0f483a09501644"></a>

### `window_start_resize(edge: int, window_id: int = 0) → void`

[display_server.h, строка 483](../source/servers/9b43d077856ab0.html#f33)

Аргумент `edge` · Перечисление `DisplayServer.WindowResizeEdge`

Запускает интерактивную операцию изменения размера окна с заданным `window_id`, используя текущую позицию мыши. Вызывайте этот метод при обработке нажатия кнопки мыши для имитации события нажатия на краю окна.
**Примечание:** Этот метод реализован в Linux (X11/Wayland), macOS и Windows.

## Сигналы

<a id="entry-9b668a7e68e059"></a>

### `orientation_changed(orientation: int)`

Генерируется при изменении ориентации устройства. `orientation` — это новая ориентация.
Возвращает `1` для портретной ориентации, `2` для альбомной и `0`, если ориентация не определена.
**Примечание:** Этот метод реализован на Android и iOS.

## Константы и перечисления

<a id="entry-f13611bbb9541b"></a>

### `FEATURE_GLOBAL_MENU`

Значение `0` · Перечисление `Feature`

Display server поддерживает глобальное меню. Это позволяет приложению отображать свои пункты меню в верхней панели операционной системы. **macOS**

**deprecated** Вместо этого используйте [NativeMenu](type-NativeMenu.md) или [PopupMenu](type-PopupMenu.md).

<a id="entry-2c904f26173c7e"></a>

### `FEATURE_SUBWINDOWS`

Значение `1` · Перечисление `Feature`

Дисплейный сервер поддерживает несколько окон, которые можно перемещать за пределы главного окна. **Windows, macOS, Linux (X11)**

<a id="entry-b8145974c1edf2"></a>

### `FEATURE_TOUCHSCREEN`

Значение `2` · Перечисление `Feature`

Сервер отображения поддерживает ввод с сенсорного экрана. **Windows, Linux (X11/Wayland), Android, iOS, Web**

<a id="entry-dd49c718e4fc84"></a>

### `FEATURE_MOUSE`

Значение `3` · Перечисление `Feature`

Дисплейный сервер поддерживает ввод с помощью мыши. **Windows, macOS, Linux (X11/Wayland), Android, Web**

<a id="entry-1b005330f14c47"></a>

### `FEATURE_MOUSE_WARP`

Значение `4` · Перечисление `Feature`

Дисплейный сервер поддерживает деформацию координат мыши, чтобы удерживать курсор мыши в пределах области, но зацикливается при достижении одного из краев. **Windows, macOS, Linux (X11/Wayland)**

<a id="entry-1ea777ac78af46"></a>

### `FEATURE_CLIPBOARD`

Значение `5` · Перечисление `Feature`

Display server поддерживает установку и получение данных буфера обмена. См. также `FEATURE_CLIPBOARD_PRIMARY`. **Windows, macOS, Linux (X11/Wayland), Android, iOS, Web**

<a id="entry-53799198f58fec"></a>

### `FEATURE_VIRTUAL_KEYBOARD`

Значение `6` · Перечисление `Feature`

Дисплейный сервер поддерживает отображение виртуальной клавиатуры при запросе ввода текста без физической клавиатуры. **Android, iOS, Web**

<a id="entry-77b7bfc2847816"></a>

### `FEATURE_CURSOR_SHAPE`

Значение `7` · Перечисление `Feature`

Дисплейный сервер поддерживает настройку формы курсора мыши, отличной от формы по умолчанию. **Windows, macOS, Linux (X11/Wayland), Android, Web**

<a id="entry-c0ce83bd302956"></a>

### `FEATURE_CUSTOM_CURSOR_SHAPE`

Значение `8` · Перечисление `Feature`

Дисплейный сервер поддерживает установку формы курсора мыши на пользовательское изображение. **Windows, macOS, Linux (X11/Wayland), Web**

<a id="entry-a773a7e63e3cfd"></a>

### `FEATURE_NATIVE_DIALOG`

Значение `9` · Перечисление `Feature`

Display server поддерживает создание текстовых диалогов с использованием собственного внешнего вида операционной системы. См. `dialog_show`. **Windows, macOS**

<a id="entry-5be703de9b35d1"></a>

### `FEATURE_IME`

Значение `10` · Перечисление `Feature`

Display server поддерживает [Редактор методов ввода](https://en.wikipedia.org/wiki/Input_method), который обычно используется для ввода китайского/японского/корейского текста. Это обрабатывается операционной системой, а не Godot. **Windows, macOS, Linux (X11)**

<a id="entry-5fec401c3439a6"></a>

### `FEATURE_WINDOW_TRANSPARENCY`

Значение `11` · Перечисление `Feature`

Дисплейный сервер поддерживает окна, которые могут использовать попиксельную прозрачность, чтобы сделать окна за ними частично или полностью видимыми. **Windows, macOS, Linux (X11/Wayland), Android**

<a id="entry-ecdf75ed90b713"></a>

### `FEATURE_HIDPI`

Значение `12` · Перечисление `Feature`

Display server поддерживает запрос масштабного коэффициента отображения операционной системы. Это позволяет автоматически определять hiDPI-дисплей *надежно*, а не угадывать на основе разрешения экрана и сообщенного DPI дисплея (что может быть ненадежным из-за сломанного EDID монитора). **Windows, Linux (Wayland), macOS**

<a id="entry-f0837ebe80bbbd"></a>

### `FEATURE_ICON`

Значение `13` · Перечисление `Feature`

Сервер отображения поддерживает изменение значка окна (обычно отображается в верхнем левом углу). **Windows, macOS, Linux (X11/Wayland)**
**Примечание:** Для использования в Wayland требуется, чтобы композитор реализовал протокол [xdg_toplevel_icon_v1](https://wayland.app/protocols/xdg-toplevel-icon-v1#xdg_toplevel_icon_v1), что есть не у всех композиторов. См. [xdg_toplevel_icon_v1#compositor-support](https://wayland.app/protocols/xdg-toplevel-icon-v1#compositor-support) для получения дополнительной информации о поддержке отдельных композиторов.

<a id="entry-5547b62f47666e"></a>

### `FEATURE_NATIVE_ICON`

Значение `14` · Перечисление `Feature`

Дисплейный сервер поддерживает изменение значка окна (обычно отображается в верхнем левом углу). **Windows, macOS**

<a id="entry-e82e64dbf9a991"></a>

### `FEATURE_ORIENTATION`

Значение `15` · Перечисление `Feature`

Дисплейный сервер поддерживает изменение ориентации экрана. **Android, iOS**

<a id="entry-0c331f8e749421"></a>

### `FEATURE_SWAP_BUFFERS`

Значение `16` · Перечисление `Feature`

Дисплейный сервер поддерживает статус V-Sync, который можно изменить со значения по умолчанию (которое принудительно включается на платформах, не поддерживающих эту функцию). **Windows, macOS, Linux (X11/Wayland)**

<a id="entry-b1df18c2261901"></a>

### `FEATURE_CLIPBOARD_PRIMARY`

Значение `18` · Перечисление `Feature`

Поддержка сервера отображения Основной буфер обмена может быть использован. Это буфер обмена, отличный от `FEATURE_CLIPBOARD`. **Linux (X11/Wayland)**

<a id="entry-a98722430156ee"></a>

### `FEATURE_TEXT_TO_SPEECH`

Значение `19` · Перечисление `Feature`

Display server поддерживает преобразование текста в речь. См. методы `tts_*`. **Windows, macOS, Linux (X11/Wayland), Android, iOS, Web**

<a id="entry-ac310ee3344a0b"></a>

### `FEATURE_EXTEND_TO_TITLE`

Значение `20` · Перечисление `Feature`

Display server поддерживает расширение содержимого окна до заголовка. См. `WINDOW_FLAG_EXTEND_TO_TITLE`. **macOS**

<a id="entry-9f8c8a4904dfa5"></a>

### `FEATURE_SCREEN_CAPTURE`

Значение `21` · Перечисление `Feature`

Дисплейный сервер поддерживает чтение пикселей экрана. См. `screen_get_pixel`.

<a id="entry-a88531e0c69151"></a>

### `FEATURE_STATUS_INDICATOR`

Значение `22` · Перечисление `Feature`

Дисплейный сервер поддерживает индикаторы состояния приложений.

<a id="entry-878ce2db15feea"></a>

### `FEATURE_NATIVE_HELP`

Значение `23` · Перечисление `Feature`

Дисплейный сервер поддерживает собственные обратные вызовы поиска справочной системы. См. `help_set_search_callbacks`.

<a id="entry-d21532fd20ee99"></a>

### `FEATURE_NATIVE_DIALOG_INPUT`

Значение `24` · Перечисление `Feature`

Display server поддерживает создание диалогов ввода текста с использованием собственного внешнего вида операционной системы. См. `dialog_input_text`. **Windows, macOS**

<a id="entry-cba222c19b741c"></a>

### `FEATURE_NATIVE_DIALOG_FILE`

Значение `25` · Перечисление `Feature`

Display server поддерживает создание диалогов для выбора файлов или каталогов с использованием собственного интерфейса операционной системы. См. `file_dialog_show`. **Windows, macOS, Linux (X11/Wayland), Android**

<a id="entry-fdc2c5a6290e24"></a>

### `FEATURE_NATIVE_DIALOG_FILE_EXTRA`

Значение `26` · Перечисление `Feature`

Дисплейный сервер поддерживает все функции `FEATURE_NATIVE_DIALOG_FILE`, с дополнительной функциональностью Options и собственным доступом к файлам диалога по путям `res://` и `user://`. См. `file_dialog_show` и `file_dialog_with_options_show`. **Windows, macOS, Linux (X11/Wayland)**

<a id="entry-292328c3492250"></a>

### `FEATURE_WINDOW_DRAG`

Значение `27` · Перечисление `Feature`

Дисплейный сервер поддерживает инициирование операций перетаскивания и изменения размера окна по требованию. См. `window_start_drag` и `window_start_resize`.

<a id="entry-742402fedd2ede"></a>

### `FEATURE_SCREEN_EXCLUDE_FROM_CAPTURE`

Значение `28` · Перечисление `Feature`

Дисплейный сервер поддерживает флаг окна `WINDOW_FLAG_EXCLUDE_FROM_CAPTURE`. **Windows, macOS**

<a id="entry-78e5f0ae6e17d2"></a>

### `FEATURE_WINDOW_EMBEDDING`

Значение `29` · Перечисление `Feature`

Дисплейный сервер поддерживает встраивание окна из другого процесса. **Windows, Linux (X11), macOS**

<a id="entry-6d726c2bb3cf2e"></a>

### `FEATURE_NATIVE_DIALOG_FILE_MIME`

Значение `30` · Перечисление `Feature`

Встроенный диалог выбора файлов поддерживает типы MIME в качестве фильтров.

<a id="entry-e642ab4d453e12"></a>

### `FEATURE_EMOJI_AND_SYMBOL_PICKER`

Значение `31` · Перечисление `Feature`

Дисплейный сервер поддерживает системные эмодзи и средство выбора символов. **Windows, macOS**

<a id="entry-2802ec83748ee2"></a>

### `FEATURE_NATIVE_COLOR_PICKER`

Значение `32` · Перечисление `Feature`

Дисплейный сервер поддерживает собственный выбор цвета. **Linux (X11/Wayland)**

<a id="entry-e62990cacfd09e"></a>

### `FEATURE_SELF_FITTING_WINDOWS`

Значение `33` · Перечисление `Feature`

Дисплейный сервер автоматически подгоняет всплывающие окна под границы экрана. Узлы окон не должны пытаться делать это самостоятельно.

<a id="entry-b3a6e94b0ef3ac"></a>

### `FEATURE_ACCESSIBILITY_SCREEN_READER`

Значение `34` · Перечисление `Feature`

Дисплейный сервер поддерживает взаимодействие с программой чтения с экрана или дисплеем Брайля. **Linux (X11/Wayland), macOS, Windows**

<a id="entry-215ced9d9ee2b8"></a>

### `FEATURE_HDR_OUTPUT`

Значение `35` · Перечисление `Feature`

Сервер отображения поддерживает вывод HDR. **Linux (Wayland), macOS, iOS, visionOS, Windows**

<a id="entry-6666fe3de649a4"></a>

### `FEATURE_PIP_MODE`

Значение `36` · Перечисление `Feature`

Сервер отображения поддерживает перевод приложения в режим «картинка в картинке». **Android**

<a id="entry-5ff29ecbfb3aa9"></a>

### `ROLE_UNKNOWN`

Значение `0` · Перечисление `AccessibilityRole`

Неизвестная или пользовательская роль.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-861287fe3525b4"></a>

### `ROLE_DEFAULT_BUTTON`

Значение `1` · Перечисление `AccessibilityRole`

Элемент кнопки диалога по умолчанию.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-22e3bd80ba2149"></a>

### `ROLE_AUDIO`

Значение `2` · Перечисление `AccessibilityRole`

Элемент аудиоплеера.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-4659e30fe98921"></a>

### `ROLE_VIDEO`

Значение `3` · Перечисление `AccessibilityRole`

Элемент видеоплеера.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-264a14448878ec"></a>

### `ROLE_STATIC_TEXT`

Значение `4` · Перечисление `AccessibilityRole`

Нередактируемая текстовая метка.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-ad2e5b88db449e"></a>

### `ROLE_CONTAINER`

Значение `5` · Перечисление `AccessibilityRole`

Элемент контейнера. Элементы с этой ролью используются для внутренней структуры и игнорируются программами чтения с экрана.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-39e52c09e1bd6a"></a>

### `ROLE_PANEL`

Значение `6` · Перечисление `AccessibilityRole`

Элемент панельного контейнера.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-0a19d1436d2d1a"></a>

### `ROLE_BUTTON`

Значение `7` · Перечисление `AccessibilityRole`

Элемент кнопки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-5b414ba87b5be6"></a>

### `ROLE_LINK`

Значение `8` · Перечисление `AccessibilityRole`

Элемент ссылки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-230eaf2b0dc6d9"></a>

### `ROLE_CHECK_BOX`

Значение `9` · Перечисление `AccessibilityRole`

Элемент флажка.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-82669289072c84"></a>

### `ROLE_RADIO_BUTTON`

Значение `10` · Перечисление `AccessibilityRole`

Элемент радиокнопки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-53f0923c149690"></a>

### `ROLE_CHECK_BUTTON`

Значение `11` · Перечисление `AccessibilityRole`

Элемент check кнопки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-ddfb8343fc532f"></a>

### `ROLE_SCROLL_BAR`

Значение `12` · Перечисление `AccessibilityRole`

Элемент полосы прокрутки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-ee2ca21578d1a4"></a>

### `ROLE_SCROLL_VIEW`

Значение `13` · Перечисление `AccessibilityRole`

Элемент контейнера прокрутки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-6d8b569e8dca1c"></a>

### `ROLE_SPLITTER`

Значение `14` · Перечисление `AccessibilityRole`

Элемент ручки разделителя контейнера.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-c43d1bfb11d3df"></a>

### `ROLE_SLIDER`

Значение `15` · Перечисление `AccessibilityRole`

Элемент слайдера.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-319f0820b5f502"></a>

### `ROLE_SPIN_BUTTON`

Значение `16` · Перечисление `AccessibilityRole`

Элемент спин-бокса.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-6ac2399487ccb3"></a>

### `ROLE_PROGRESS_INDICATOR`

Значение `17` · Перечисление `AccessibilityRole`

Элемент индикатора прогресса.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-9ce2bb1981ecc4"></a>

### `ROLE_TEXT_FIELD`

Значение `18` · Перечисление `AccessibilityRole`

Редактируемый элемент текстового поля.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-d026e71e873c37"></a>

### `ROLE_MULTILINE_TEXT_FIELD`

Значение `19` · Перечисление `AccessibilityRole`

Многострочный редактируемый элемент текстового поля.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-402e5e5d2c869c"></a>

### `ROLE_COLOR_PICKER`

Значение `20` · Перечисление `AccessibilityRole`

Элемент выбора цвета.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-278daefcf5f785"></a>

### `ROLE_TABLE`

Значение `21` · Перечисление `AccessibilityRole`

Элемент таблицы.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-1e6c2c842d2530"></a>

### `ROLE_CELL`

Значение `22` · Перечисление `AccessibilityRole`

Элемент ячейки таблицы/дерева.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-f5e636811f650a"></a>

### `ROLE_ROW`

Значение `23` · Перечисление `AccessibilityRole`

Элемент строки таблицы/дерева.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-000cabeca430d4"></a>

### `ROLE_ROW_GROUP`

Значение `24` · Перечисление `AccessibilityRole`

Элемент группы строк таблицы/дерева.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-bdf30f6a03926e"></a>

### `ROLE_ROW_HEADER`

Значение `25` · Перечисление `AccessibilityRole`

Элемент заголовка строки таблицы/дерева.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-06c896daeed16c"></a>

### `ROLE_COLUMN_HEADER`

Значение `26` · Перечисление `AccessibilityRole`

Элемент заголовка столбца таблицы/дерева.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-b0c0376c870240"></a>

### `ROLE_TREE`

Значение `27` · Перечисление `AccessibilityRole`

Элемент древовидной структуры (Tree view).

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-4c23d34a8917fc"></a>

### `ROLE_TREE_ITEM`

Значение `28` · Перечисление `AccessibilityRole`

Элемент древовидной структуры (Tree view item).

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-566e1c8fd4014e"></a>

### `ROLE_LIST`

Значение `29` · Перечисление `AccessibilityRole`

Элемент списка.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-b14d70a6525dab"></a>

### `ROLE_LIST_ITEM`

Значение `30` · Перечисление `AccessibilityRole`

Элемент списка Item.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-2bd492b4a07988"></a>

### `ROLE_LIST_BOX`

Значение `31` · Перечисление `AccessibilityRole`

Элемент представления списка.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-69988a5d02363e"></a>

### `ROLE_LIST_BOX_OPTION`

Значение `32` · Перечисление `AccessibilityRole`

Элемент списка представлений Item.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-14f16008571f38"></a>

### `ROLE_TAB_BAR`

Значение `33` · Перечисление `AccessibilityRole`

Элемент панели вкладок Bar.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-b0e25ee99f0fb9"></a>

### `ROLE_TAB`

Значение `34` · Перечисление `AccessibilityRole`

Элемент панели вкладок Item.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-8925e2305d05b4"></a>

### `ROLE_TAB_PANEL`

Значение `35` · Перечисление `AccessibilityRole`

Элемент панели вкладок.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-49f248412ffbb4"></a>

### `ROLE_MENU_BAR`

Значение `36` · Перечисление `AccessibilityRole`

Элемент строки меню.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-f4b6203a291bb4"></a>

### `ROLE_MENU`

Значение `37` · Перечисление `AccessibilityRole`

Элемент всплывающего меню.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-e554c7c9a58ea9"></a>

### `ROLE_MENU_ITEM`

Значение `38` · Перечисление `AccessibilityRole`

Элемент всплывающего меню Item.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-271f5871b24a5a"></a>

### `ROLE_MENU_ITEM_CHECK_BOX`

Значение `39` · Перечисление `AccessibilityRole`

Элемент кнопки проверки всплывающего меню.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-0072523a4cdca8"></a>

### `ROLE_MENU_ITEM_RADIO`

Значение `40` · Перечисление `AccessibilityRole`

Элемент переключателя всплывающего меню.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-50961f0884eae0"></a>

### `ROLE_IMAGE`

Значение `41` · Перечисление `AccessibilityRole`

Элемент изображения.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-80782999c02cc0"></a>

### `ROLE_WINDOW`

Значение `42` · Перечисление `AccessibilityRole`

Элемент окна.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-cfd34e7c8d2f73"></a>

### `ROLE_TITLE_BAR`

Значение `43` · Перечисление `AccessibilityRole`

Встроенный элемент заголовка окна.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-14f34e97f7125c"></a>

### `ROLE_DIALOG`

Значение `44` · Перечисление `AccessibilityRole`

Элемент диалогового окна.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-81d9d2de91a05c"></a>

### `ROLE_TOOLTIP`

Значение `45` · Перечисление `AccessibilityRole`

Элемент подсказки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-015e7518e171ba"></a>

### `ROLE_REGION`

Значение `46` · Перечисление `AccessibilityRole`

Региональный/ориентиральный элемент. Программы чтения с экрана могут перемещаться между регионами, используя навигацию по ориентирам.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-c2b4e5acac27d4"></a>

### `ROLE_TEXT_RUN`

Значение `47` · Перечисление `AccessibilityRole`

Unifor text run.
Примечание: Эта роль используется для внутренних текстовых элементов и не должна назначаться узлам.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-32125f3bac3590"></a>

### `POPUP_MENU`

Значение `0` · Перечисление `AccessibilityPopupType`

Всплывающее меню.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-4a1b46277eac64"></a>

### `POPUP_LIST`

Значение `1` · Перечисление `AccessibilityPopupType`

Всплывающий список.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-c7f311495a20aa"></a>

### `POPUP_TREE`

Значение `2` · Перечисление `AccessibilityPopupType`

Всплывающее древовидное представление.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-d53efff393f194"></a>

### `POPUP_DIALOG`

Значение `3` · Перечисление `AccessibilityPopupType`

Всплывающий диалог.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-a876987b38c3bc"></a>

### `FLAG_HIDDEN`

Значение `0` · Перечисление `AccessibilityFlags`

Элемент скрыт для инструментов специальных возможностей.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-d75555b1d41dcd"></a>

### `FLAG_MULTISELECTABLE`

Значение `1` · Перечисление `AccessibilityFlags`

Элемент поддерживает выбор нескольких элементов.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-a259386d9c9006"></a>

### `FLAG_REQUIRED`

Значение `2` · Перечисление `AccessibilityFlags`

Элемент требует ввода данных пользователем.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-48c99a751cb8bc"></a>

### `FLAG_VISITED`

Значение `3` · Перечисление `AccessibilityFlags`

Элемент — посещенная ссылка.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-086b2b346ff5e2"></a>

### `FLAG_BUSY`

Значение `4` · Перечисление `AccessibilityFlags`

Содержимое элемента не готово (например, загрузка).

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-b4ffb424966c83"></a>

### `FLAG_MODAL`

Значение `5` · Перечисление `AccessibilityFlags`

Элемент представляет собой модальное окно.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-0e5b2449a475cf"></a>

### `FLAG_TOUCH_PASSTHROUGH`

Значение `6` · Перечисление `AccessibilityFlags`

Элемент позволяет передавать касания, когда программа чтения с экрана находится в режиме сенсорного исследования.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-517d318c1481b3"></a>

### `FLAG_READONLY`

Значение `7` · Перечисление `AccessibilityFlags`

Элемент представляет собой текстовое поле с выбираемым, но доступным только для чтения текстом.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-f7f65189c8b9ad"></a>

### `FLAG_DISABLED`

Значение `8` · Перечисление `AccessibilityFlags`

Элемент отключен.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-711ecdd33cc756"></a>

### `FLAG_CLIPS_CHILDREN`

Значение `9` · Перечисление `AccessibilityFlags`

Элемент обрезает потомков.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-809b4329b23263"></a>

### `ACTION_CLICK`

Значение `0` · Перечисление `AccessibilityAction`

Действие одинарного щелчка, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-7cd1fb3f4e2232"></a>

### `ACTION_FOCUS`

Значение `1` · Перечисление `AccessibilityAction`

Действие фокуса, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-5241319e45c5bc"></a>

### `ACTION_BLUR`

Значение `2` · Перечисление `AccessibilityAction`

Действие размытия, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-2e762820d2f8da"></a>

### `ACTION_COLLAPSE`

Значение `3` · Перечисление `AccessibilityAction`

Свернуть действие, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-7bf325811c363c"></a>

### `ACTION_EXPAND`

Значение `4` · Перечисление `AccessibilityAction`

Действие Развернуть, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-67fde4725e2c75"></a>

### `ACTION_DECREMENT`

Значение `5` · Перечисление `AccessibilityAction`

Действие уменьшения, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-e934c3283b3a60"></a>

### `ACTION_INCREMENT`

Значение `6` · Перечисление `AccessibilityAction`

Действие приращения/увеличения, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-7a71a058fa5c21"></a>

### `ACTION_HIDE_TOOLTIP`

Значение `7` · Перечисление `AccessibilityAction`

Действие скрыть подсказки, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-bb45a19bb5f103"></a>

### `ACTION_SHOW_TOOLTIP`

Значение `8` · Перечисление `AccessibilityAction`

Действие показать подсказки, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-ce9513a0813dc5"></a>

### `ACTION_SET_TEXT_SELECTION`

Значение `9` · Перечисление `AccessibilityAction`

Установить действие выделения текста, аргумент обратного вызова установлен на [Dictionary](type-Dictionary.md) со следующими ключами:
- `"start_element"` элемент доступности начала выделения.
- `"start_char"` смещение символа относительно элемента доступности начала выделения.
- `"end_element"` элемент доступности конца выделения.
- `"end_char"` смещение символа относительно элемента доступности конца выделения.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-99340af40dc012"></a>

### `ACTION_REPLACE_SELECTED_TEXT`

Значение `10` · Перечисление `AccessibilityAction`

Действие «Заменить текст», аргументу обратного вызова присваивается значение [String](type-String.md) с заменяющим текстом.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-45784495e08d53"></a>

### `ACTION_SCROLL_BACKWARD`

Значение `11` · Перечисление `AccessibilityAction`

Действие прокрутки назад, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-01b848dca89678"></a>

### `ACTION_SCROLL_DOWN`

Значение `12` · Перечисление `AccessibilityAction`

Действие прокрутки вниз, аргументу обратного вызова присваивается значение `AccessibilityScrollUnit`.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-cfce808d72e649"></a>

### `ACTION_SCROLL_FORWARD`

Значение `13` · Перечисление `AccessibilityAction`

Действие прокрутки вперед, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-be808ef2c65998"></a>

### `ACTION_SCROLL_LEFT`

Значение `14` · Перечисление `AccessibilityAction`

Действие прокрутки влево, аргументу обратного вызова присвоено значение `AccessibilityScrollUnit`.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-313a306731226d"></a>

### `ACTION_SCROLL_RIGHT`

Значение `15` · Перечисление `AccessibilityAction`

Действие прокрутки вправо, аргументу обратного вызова присвоено значение `AccessibilityScrollUnit`.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-27e9570c21d988"></a>

### `ACTION_SCROLL_UP`

Значение `16` · Перечисление `AccessibilityAction`

Действие прокрутки вверх, аргумент обратного вызова установлен на `AccessibilityScrollUnit`.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-a66ac8579edbea"></a>

### `ACTION_SCROLL_INTO_VIEW`

Значение `17` · Перечисление `AccessibilityAction`

Прокрутка в действие представления, аргументу обратного вызова присвоено значение `AccessibilityScrollHint`.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-5dfad147554003"></a>

### `ACTION_SCROLL_TO_POINT`

Значение `18` · Перечисление `AccessibilityAction`

Прокрутите до действия, аргумент обратного вызова устанавливается на [Vector2](type-Vector2.md) с относительными координатами точек.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-0d55fab93d9d2f"></a>

### `ACTION_SET_SCROLL_OFFSET`

Значение `19` · Перечисление `AccessibilityAction`

Задайте действие смещения прокрутки, аргументу обратного вызова присваивается значение [Vector2](type-Vector2.md) со смещением прокрутки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-6d84ac5ff843c7"></a>

### `ACTION_SET_VALUE`

Значение `20` · Перечисление `AccessibilityAction`

Действие «Установить значение», аргументу обратного вызова присваивается значение [String](type-String.md) или число с новым значением.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-53e31fc36dd618"></a>

### `ACTION_SHOW_CONTEXT_MENU`

Значение `21` · Перечисление `AccessibilityAction`

Действие показать контекстного меню, аргумент обратного вызова не задан.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-6743d8b114a320"></a>

### `ACTION_CUSTOM`

Значение `22` · Перечисление `AccessibilityAction`

Пользовательское действие, аргумент обратного вызова задается равным целочисленному идентификатору действия.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-66b19b695a1fe0"></a>

### `LIVE_OFF`

Значение `0` · Перечисление `AccessibilityLiveMode`

Указывает, что обновления для текущего региона не должны отображаться.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-99154d64b58a22"></a>

### `LIVE_POLITE`

Значение `1` · Перечисление `AccessibilityLiveMode`

Указывает, что обновления активной области должны быть представлены при следующей возможности (например, в конце произнесения текущего предложения).

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-9c275d7682b2bc"></a>

### `LIVE_ASSERTIVE`

Значение `2` · Перечисление `AccessibilityLiveMode`

Указывает, что обновления в активном регионе имеют наивысший приоритет и должны быть представлены немедленно.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-18565bc5761118"></a>

### `SCROLL_UNIT_ITEM`

Значение `0` · Перечисление `AccessibilityScrollUnit`

Величина прокрутки. Отдельный элемент списка, строка текста.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-adbc6d292b0dfd"></a>

### `SCROLL_UNIT_PAGE`

Значение `1` · Перечисление `AccessibilityScrollUnit`

Величина прокрутки. Одна страница.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-4b98125567fa3d"></a>

### `SCROLL_HINT_TOP_LEFT`

Значение `0` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Верхний левый край контейнера прокрутки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-fe25824fd3426b"></a>

### `SCROLL_HINT_BOTTOM_RIGHT`

Значение `1` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Нижний правый край контейнера прокрутки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-b4383ae0821479"></a>

### `SCROLL_HINT_TOP_EDGE`

Значение `2` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Верхний край контейнера прокрутки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-cf36d461e8f497"></a>

### `SCROLL_HINT_BOTTOM_EDGE`

Значение `3` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Нижний край контейнера прокрутки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-44e5909f780a4c"></a>

### `SCROLL_HINT_LEFT_EDGE`

Значение `4` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Левый край контейнера прокрутки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-e6fe23f6a79d9e"></a>

### `SCROLL_HINT_RIGHT_EDGE`

Значение `5` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Правый край контейнера прокрутки.

**deprecated** Вместо этого используйте [AccessibilityServer](type-AccessibilityServer.md).

<a id="entry-75b61615b3cc4e"></a>

### `MOUSE_MODE_VISIBLE`

Значение `0` · Перечисление `MouseMode`

Делает курсор мыши видимым, если он скрыт.

<a id="entry-73026cbb7cb0f9"></a>

### `MOUSE_MODE_HIDDEN`

Значение `1` · Перечисление `MouseMode`

Делает курсор мыши скрытым, если он виден.

<a id="entry-a3397364dbb063"></a>

### `MOUSE_MODE_CAPTURED`

Значение `2` · Перечисление `MouseMode`

Захватывает мышь. Мышь будет скрыта, а ее положение зафиксировано в центре окна менеджера окон.
**Примечание:** Если вы хотите обрабатывать движение мыши в этом режиме, вам нужно использовать `InputEventMouseMotion.relative`.

<a id="entry-8f59f21c0b7714"></a>

### `MOUSE_MODE_CONFINED`

Значение `3` · Перечисление `MouseMode`

Ограничивает курсор мыши окном игры и делает его видимым.

<a id="entry-b5fe44f20f06bc"></a>

### `MOUSE_MODE_CONFINED_HIDDEN`

Значение `4` · Перечисление `MouseMode`

Ограничивает курсор мыши окном игры и делает его скрытым.

<a id="entry-671f2c520f8199"></a>

### `MOUSE_MODE_MAX`

Значение `5` · Перечисление `MouseMode`

Максимальное значение `MouseMode`.

<a id="entry-7c2eb53f0ddbbe"></a>

### `INVALID_SCREEN`

Значение `-1`

ID Идентификатор, который ссылается на экран, который не существует. Возвращается некоторыми методами [DisplayServer](type-DisplayServer.md), если ни один экран не соответствует запрошенному результату.

<a id="entry-9b35e798fe6ab2"></a>

### `SCREEN_WITH_MOUSE_FOCUS`

Значение `-4`

Представляет экран, содержащий указатель мыши.
**Примечание:** В Android, iOS, Web и Linux (Wayland) эта константа всегда представляет экран с индексом `0`.

<a id="entry-462832e9da22b1"></a>

### `SCREEN_WITH_KEYBOARD_FOCUS`

Значение `-3`

Представляет экран, содержащий окно с фокусом клавиатуры.
**Примечание:** В Android, iOS, Web и Linux (Wayland) эта константа всегда представляет экран с индексом `0`.

<a id="entry-74684c0b6f465b"></a>

### `SCREEN_PRIMARY`

Значение `-2`

Представляет основной экран.
**Примечание:** В Android, iOS, Web и Linux (Wayland) эта константа всегда представляет экран с индексом `0`.

<a id="entry-0625419cc39abb"></a>

### `SCREEN_OF_MAIN_WINDOW`

Значение `-1`

Представляет экран, на котором расположено главное окно. Обычно это значение по умолчанию в функциях, позволяющих указать один из нескольких экранов.
**Примечание:** В Android, iOS, Web и Linux (Wayland) эта константа всегда представляет экран с индексом `0`.

<a id="entry-6844d36bd8ba28"></a>

### `MAIN_WINDOW_ID`

Значение `0`

Идентификатор главного окна, созданного движком, который можно передать методам, ожидающим `window_id`.

<a id="entry-4fa090f874a919"></a>

### `INVALID_WINDOW_ID`

Значение `-1`

Идентификатор, который ссылается на несуществующее окно. Возвращается некоторыми методами [DisplayServer](type-DisplayServer.md), если ни одно окно не соответствует запрошенному результату.

<a id="entry-7c2198cc0528d0"></a>

### `INVALID_INDICATOR_ID`

Значение `-1`

Идентификатор, ссылающийся на несуществующий индикатор состояния приложения.

<a id="entry-faa0fcef542748"></a>

### `SCREEN_LANDSCAPE`

Значение `0` · Перечисление `ScreenOrientation`

По умолчанию альбомная ориентация.

<a id="entry-6c6a1467183c7f"></a>

### `SCREEN_PORTRAIT`

Значение `1` · Перечисление `ScreenOrientation`

Портретная ориентация по умолчанию.

<a id="entry-4963b363e40f8a"></a>

### `SCREEN_REVERSE_LANDSCAPE`

Значение `2` · Перечисление `ScreenOrientation`

Обратная альбомная ориентация (вверх ногами).

<a id="entry-e4650d2b2570b5"></a>

### `SCREEN_REVERSE_PORTRAIT`

Значение `3` · Перечисление `ScreenOrientation`

Обратная портретная ориентация (вверх ногами).

<a id="entry-321bb7ba4932d5"></a>

### `SCREEN_SENSOR_LANDSCAPE`

Значение `4` · Перечисление `ScreenOrientation`

Автоматическая альбомная ориентация (по умолчанию или обратная в зависимости от датчика).

<a id="entry-1388bc6c3b9876"></a>

### `SCREEN_SENSOR_PORTRAIT`

Значение `5` · Перечисление `ScreenOrientation`

Автоматическая портретная ориентация (по умолчанию или обратная в зависимости от датчика).

<a id="entry-732b374257965d"></a>

### `SCREEN_SENSOR`

Значение `6` · Перечисление `ScreenOrientation`

Автоматическая альбомная или портретная ориентация (по умолчанию или обратная в зависимости от датчика).

<a id="entry-60062704bc397f"></a>

### `KEYBOARD_TYPE_DEFAULT`

Значение `0` · Перечисление `VirtualKeyboardType`

Текстовая виртуальная клавиатура по умолчанию.

<a id="entry-2dc5654efd4d86"></a>

### `KEYBOARD_TYPE_MULTILINE`

Значение `1` · Перечисление `VirtualKeyboardType`

Многострочная виртуальная клавиатура.

<a id="entry-13572985e2a417"></a>

### `KEYBOARD_TYPE_NUMBER`

Значение `2` · Перечисление `VirtualKeyboardType`

Виртуальная цифровая клавиатура, полезная для ввода ПИН-кода.

<a id="entry-e64331a000d825"></a>

### `KEYBOARD_TYPE_NUMBER_DECIMAL`

Значение `3` · Перечисление `VirtualKeyboardType`

Виртуальная цифровая клавиатура, полезная для ввода дробных чисел.

<a id="entry-304a3d0d08024b"></a>

### `KEYBOARD_TYPE_PHONE`

Значение `4` · Перечисление `VirtualKeyboardType`

Виртуальная клавиатура для набора номера телефона.

<a id="entry-7910c8e6768966"></a>

### `KEYBOARD_TYPE_EMAIL_ADDRESS`

Значение `5` · Перечисление `VirtualKeyboardType`

Виртуальная клавиатура с дополнительными клавишами для облегчения ввода адресов электронной почты.

<a id="entry-ef162afa6a4e23"></a>

### `KEYBOARD_TYPE_PASSWORD`

Значение `6` · Перечисление `VirtualKeyboardType`

Виртуальная клавиатура для ввода пароля. На большинстве платформ это должно отключить автозаполнение и автоматическую капитализацию.
**Примечание:** Это не поддерживается в Web. Вместо этого это ведет себя идентично `KEYBOARD_TYPE_DEFAULT`.

<a id="entry-5b793b98b69bbb"></a>

### `KEYBOARD_TYPE_URL`

Значение `7` · Перечисление `VirtualKeyboardType`

Виртуальная клавиатура с дополнительными клавишами для облегчения ввода URL-адресов.

<a id="entry-62cee24ca3b15b"></a>

### `CURSOR_ARROW`

Значение `0` · Перечисление `CursorShape`

Форма курсора-стрелки. Это значение по умолчанию, когда не указывается ничего, что переопределяет курсор мыши, например [LineEdit](type-LineEdit.md) или [TextEdit](type-TextEdit.md).

<a id="entry-8a6938ad659011"></a>

### `CURSOR_IBEAM`

Значение `1` · Перечисление `CursorShape`

Форма курсора I-beam. Используется по умолчанию при наведении на элемент управления, принимающий текстовый ввод, например [LineEdit](type-LineEdit.md) или [TextEdit](type-TextEdit.md).

<a id="entry-6ad2da280f1e0b"></a>

### `CURSOR_POINTING_HAND`

Значение `2` · Перечисление `CursorShape`

Форма указующего курсора руки. Используется по умолчанию при наведении на [LinkButton](type-LinkButton.md) или тег URL в [RichTextLabel](type-RichTextLabel.md).

<a id="entry-429292f1c5e7e1"></a>

### `CURSOR_CROSS`

Значение `3` · Перечисление `CursorShape`

Курсор-перекрестие. Он предназначен для отображения, когда пользователю необходимо точно навести курсор на элемент, например, на инструмент выделения прямоугольника или на палитру цветов.

<a id="entry-8cd0e9ad257691"></a>

### `CURSOR_WAIT`

Значение `4` · Перечисление `CursorShape`

Курсор ожидания. В большинстве тем курсора это отображает вращающийся значок *рядом* со стрелкой. Предназначено для использования в неблокирующих операциях (когда пользователь может делать что-то еще в данный момент). См. также `CURSOR_BUSY`.

<a id="entry-41ba345d96029e"></a>

### `CURSOR_BUSY`

Значение `5` · Перечисление `CursorShape`

Курсор ожидания. В большинстве тем курсора это *заменяет* стрелку на вращающийся значок. Предназначено для использования при блокировке операций (когда пользователь не может сделать ничего другого в данный момент). См. также `CURSOR_WAIT`.

<a id="entry-1637da5347e233"></a>

### `CURSOR_DRAG`

Значение `6` · Перечисление `CursorShape`

Перетаскивание курсора руки. Отображается во время операций перетаскивания. См. также `CURSOR_CAN_DROP`.

<a id="entry-ee6df80f317665"></a>

### `CURSOR_CAN_DROP`

Значение `7` · Перечисление `CursorShape`

Курсор «Можно отпустить». Отображается во время операций перетаскивания, если навести курсор на [Control](type-Control.md), который может принять событие перетаскивания. В большинстве тем курсора отображается перетаскивающая рука с символом стрелки рядом с ней. См. также `CURSOR_DRAG`.

<a id="entry-f0112ba2517ed0"></a>

### `CURSOR_FORBIDDEN`

Значение `8` · Перечисление `CursorShape`

Запрещенный курсор. Отображается во время операций перетаскивания, если наведенный [Control](type-Control.md) не может принять событие перетаскивания.

<a id="entry-28ebfffe7ed75f"></a>

### `CURSOR_VSIZE`

Значение `9` · Перечисление `CursorShape`

Курсор изменения вертикального размера. Предназначен для отображения при наведении [Control](type-Control.md) можно изменять размер по вертикали с помощью мыши. См. также `CURSOR_VSPLIT`.

<a id="entry-9f6c0d9c26452e"></a>

### `CURSOR_HSIZE`

Значение `10` · Перечисление `CursorShape`

Курсор изменения размера по горизонтали. Предназначен для отображения при наведении [Control](type-Control.md) можно изменять размер по горизонтали с помощью мыши. См. также `CURSOR_HSPLIT`.

<a id="entry-f4484dceeb1f9d"></a>

### `CURSOR_BDIAGSIZE`

Значение `11` · Перечисление `CursorShape`

Вторичный диагональный курсор изменения размера (сверху справа/снизу слева). Предназначен для отображения при наведении [Control](type-Control.md) можно изменять размер по обеим осям одновременно с помощью мыши.

<a id="entry-464313268ae307"></a>

### `CURSOR_FDIAGSIZE`

Значение `12` · Перечисление `CursorShape`

Главный диагональный курсор изменения размера (сверху слева/снизу справа). Предназначен для отображения при наведении [Control](type-Control.md) можно изменять размер по обеим осям одновременно с помощью мыши.

<a id="entry-a52c59ac91a9b5"></a>

### `CURSOR_MOVE`

Значение `13` · Перечисление `CursorShape`

Переместить курсор. Предназначено для отображения при наведении [Control](type-Control.md) и может перемещаться с помощью мыши.

<a id="entry-bce44004d8f2a5"></a>

### `CURSOR_VSPLIT`

Значение `14` · Перечисление `CursorShape`

Вертикальный разделенный курсор. Отображается при наведении на [Control](type-Control.md) с разделителями, которые можно изменять по вертикали с помощью мыши, например, [VSplitContainer](type-VSplitContainer.md). В некоторых темах курсора этот курсор может иметь тот же вид, что и `CURSOR_VSIZE`.

<a id="entry-56435ab3f8c17b"></a>

### `CURSOR_HSPLIT`

Значение `15` · Перечисление `CursorShape`

Горизонтальный разделенный курсор. Отображается при наведении на [Control](type-Control.md) с разделителями, которые можно изменять по горизонтали с помощью мыши, например, [HSplitContainer](type-HSplitContainer.md). В некоторых темах курсора этот курсор может иметь тот же вид, что и `CURSOR_HSIZE`.

<a id="entry-e626df33995fe0"></a>

### `CURSOR_HELP`

Значение `16` · Перечисление `CursorShape`

Курсор справки. В большинстве тем курсора это отображает значок вопросительного знака вместо курсора мыши. Предназначено для использования, когда пользователь запросил справку по следующему элементу, который будет нажат.

<a id="entry-559b150ffdc52f"></a>

### `CURSOR_MAX`

Значение `17` · Перечисление `CursorShape`

Представляет размер перечисления `CursorShape`.

<a id="entry-baeb6457f38dd7"></a>

### `FILE_DIALOG_MODE_OPEN_FILE`

Значение `0` · Перечисление `FileDialogMode`

Собственный диалог выбора файла позволяет выбрать один и только один файл.

<a id="entry-523e7e24c92060"></a>

### `FILE_DIALOG_MODE_OPEN_FILES`

Значение `1` · Перечисление `FileDialogMode`

Собственный файловый диалог позволяет выбрать несколько файлов.

<a id="entry-88d5d9cf7d0661"></a>

### `FILE_DIALOG_MODE_OPEN_DIR`

Значение `2` · Перечисление `FileDialogMode`

Собственный диалог файлов позволяет выбрать только каталог, не позволяя выбрать какой-либо файл.

<a id="entry-58be2849e14084"></a>

### `FILE_DIALOG_MODE_OPEN_ANY`

Значение `3` · Перечисление `FileDialogMode`

Собственный файловый диалог позволяет выбрать один файл или каталог.

<a id="entry-e9ff485dc3f48f"></a>

### `FILE_DIALOG_MODE_SAVE_FILE`

Значение `4` · Перечисление `FileDialogMode`

Собственный диалог файлов выдаст предупреждение, если файл существует.

<a id="entry-68a44330ea8eeb"></a>

### `WINDOW_MODE_WINDOWED`

Значение `0` · Перечисление `WindowMode`

Оконный режим, т. е. [Window](type-Window.md) не занимает весь экран (если не установлен размер экрана).

<a id="entry-9d4882726497a1"></a>

### `WINDOW_MODE_MINIMIZED`

Значение `1` · Перечисление `WindowMode`

Режим минимизированного окна, т.е. [Window](type-Window.md) не отображается и недоступно в списке окон оконного менеджера. Обычно происходит при нажатии кнопки минимизации.

<a id="entry-17b6dd8b16e100"></a>

### `WINDOW_MODE_MAXIMIZED`

Значение `2` · Перечисление `WindowMode`

Режим развернутого окна, т. е. [Window](type-Window.md) займет всю область экрана, кроме панели задач, и по-прежнему будет отображать ее границы. Обычно это происходит при нажатии кнопки развертывания.

<a id="entry-b8ff40919af8eb"></a>

### `WINDOW_MODE_FULLSCREEN`

Значение `3` · Перечисление `WindowMode`

Полноэкранный режим с полной поддержкой многооконности.
Полноэкранное окно охватывает всю область отображения экрана и не имеет украшений. Видеорежим дисплея не изменяется.
**На Android:** Это включает режим погружения.
**На macOS:** Новый рабочий стол используется для отображения запущенного проекта.
**Примечание:** Независимо от платформы, включение полноэкранного режима изменит размер окна в соответствии с размером монитора. Поэтому убедитесь, что ваш проект поддерживает [несколько разрешений](../manual/tutorials/rendering/multiple_resolutions.html) при включении полноэкранного режима.

<a id="entry-d469a3d106c87e"></a>

### `WINDOW_MODE_EXCLUSIVE_FULLSCREEN`

Значение `4` · Перечисление `WindowMode`

Однооконный полноэкранный режим. Этот режим менее нагружает систему, но на данном экране одновременно может быть открыто только одно окно (открытие дочернего окна или переключение приложений запускает полноэкранный переход).
Полноэкранное окно занимает всю область экрана без рамки или декоративных элементов. Видеорежим дисплея не изменяется.
**Примечание:** Этот режим может не работать с программами для записи экрана.
**На Android:** Это включает режим погружения.
**На Windows:** В зависимости от видеодрайвера, полноэкранный переход может привести к кратковременному потемнению экрана.
**На macOS:** Для отображения запущенного проекта используется новый рабочий стол. Эксклюзивный полноэкранный режим предотвращает отображение Dock и меню при наведении указателя мыши на край экрана.
**На Linux (X11):** Эксклюзивный полноэкранный режим обходит композитора. 
**В Linux (Wayland):** Эквивалентно `WINDOW_MODE_FULLSCREEN`.
**Примечание:** Независимо от платформы, включение полноэкранного режима изменит размер окна в соответствии с размером монитора. Поэтому убедитесь, что ваш проект поддерживает [множественные разрешения](../manual/tutorials/rendering/multiple_resolutions.html) при включении полноэкранного режима.

<a id="entry-ef339ef79f6fdf"></a>

### `PROGRESS_STATE_NOPROGRESS`

Значение `0` · Перечисление `ProgressState`

Прекращает отображение прогресса и возвращает кнопку в нормальное состояние.

<a id="entry-78031a9299ca79"></a>

### `PROGRESS_STATE_INDETERMINATE`

Значение `1` · Перечисление `ProgressState`

Индикатор выполнения показывает неопределенный прогресс.
В Windows индикатор выполнения по умолчанию не увеличивается в размере, а циклически перемещается вдоль кнопки на панели задач.

<a id="entry-9c12a25ba0a854"></a>

### `PROGRESS_STATE_NORMAL`

Значение `2` · Перечисление `ProgressState`

Индикатор выполнения показывает прогресс в обычном режиме.

<a id="entry-b004c867a19dda"></a>

### `PROGRESS_STATE_ERROR`

Значение `3` · Перечисление `ProgressState`

Индикатор выполнения показывает, что произошла ошибка.
В Windows индикатор выполнения по умолчанию становится красным, указывая на ошибку, произошедшую в одном из окон, отображающих ход выполнения.

<a id="entry-9d43179d807249"></a>

### `PROGRESS_STATE_PAUSED`

Значение `4` · Перечисление `ProgressState`

Индикатор выполнения показывает, что процесс приостановлен.
В Windows индикатор выполнения по умолчанию становится желтым, указывая на то, что выполнение в одном из окон в данный момент остановлено, но пользователь может возобновить его.

<a id="entry-814fd3f9f595f9"></a>

### `WINDOW_FLAG_RESIZE_DISABLED`

Значение `0` · Перечисление `WindowFlags`

Размер окна нельзя изменить, перетаскивая его маркер изменения размера. Тем не менее, изменить размер окна можно с помощью метода `window_set_size`. Этот флаг игнорируется для полноэкранных окон.
**Примечание:** Этот флаг реализован в Linux (X11), macOS и Windows.

<a id="entry-e2ecdfb9c58522"></a>

### `WINDOW_FLAG_BORDERLESS`

Значение `1` · Перечисление `WindowFlags`

В окне отсутствует стандартная строка заголовка и другие элементы оформления. Этот флаг игнорируется для полноэкранных окон.
**Примечание:** Этот флаг реализован в Linux (X11/Wayland), macOS и Windows.

<a id="entry-799bd01a64be58"></a>

### `WINDOW_FLAG_ALWAYS_ON_TOP`

Значение `2` · Перечисление `WindowFlags`

Окно располагается поверх всех остальных окон. Этот флаг игнорируется для окон в полноэкранном режиме.
**Примечание:** Этот флаг реализован в Linux (X11), macOS и Windows.

<a id="entry-18c88adc24ddd9"></a>

### `WINDOW_FLAG_TRANSPARENT`

Значение `3` · Перечисление `WindowFlags`

Фон окна может быть прозрачным.
**Примечание:** Этот флаг не действует, если `is_window_transparency_available` возвращает `false`.
**Примечание:** Поддержка прозрачности реализована в Linux (X11/Wayland), macOS и Windows, но её доступность может зависеть от драйвера видеокарты, диспетчера отображения и возможностей компоновщика.
**Примечание:** Поддержка прозрачности реализована в Android, но её можно включить только через `ProjectSettings.display/window/per_pixel_transparency/allowed`. Этот флаг не действует в Android.

<a id="entry-27fdf9e8083d53"></a>

### `WINDOW_FLAG_NO_FOCUS`

Значение `4` · Перечисление `WindowFlags`

Окно не может быть сфокусировано. Окно без фокуса будет игнорировать весь ввод, кроме щелчков мыши.
**Примечание:** Этот флаг реализован в Linux (X11), macOS и Windows.

<a id="entry-b6686074e859de"></a>

### `WINDOW_FLAG_POPUP`

Значение `5` · Перечисление `WindowFlags`

Окно является частью меню или выпадающего списка [OptionButton](type-OptionButton.md). Этот флаг нельзя изменить, когда окно видимо. Активное всплывающее окно будет получать весь ввод целиком, не перехватывая фокус у родительского окна. Всплывающие окна автоматически закрываются, когда пользователи щелкают вне их или когда переключаются между приложениями. Для всплывающего окна необходимо установить временный родительский элемент (см. `window_set_transient`).
**Примечание:** Этот флаг реализован в Linux (X11/Wayland), macOS и Windows.

<a id="entry-ca05688d4d5165"></a>

### `WINDOW_FLAG_EXTEND_TO_TITLE`

Значение `6` · Перечисление `WindowFlags`

Содержимое окна расширяется до полного размера окна. В отличие от окна без границ, рамка остается нетронутой и может использоваться для изменения размера окна, строка заголовка прозрачна, но имеет кнопки свернуть/развернуть/закрыть.
Используйте `window_set_window_buttons_offset` для настройки смещения кнопок свернуть/развернуть/закрыть.
Используйте `window_get_safe_title_margins` для определения области под строкой заголовка, которая не закрыта украшениями.
**Примечание:** Этот флаг реализован только в macOS.

<a id="entry-c1aba624cfa866"></a>

### `WINDOW_FLAG_MOUSE_PASSTHROUGH`

Значение `7` · Перечисление `WindowFlags`

Все события мыши передаются в нижележащее окно того же приложения.
**Примечание:** Этот флаг реализован в Linux (X11), macOS и Windows.

<a id="entry-d5fb084561d1a8"></a>

### `WINDOW_FLAG_SHARP_CORNERS`

Значение `8` · Перечисление `WindowFlags`

Стиль окна переопределяется, что приводит к появлению острых углов.
**Примечание:** Этот флаг реализован только в Windows (11).

<a id="entry-1f73e8e0051e04"></a>

### `WINDOW_FLAG_EXCLUDE_FROM_CAPTURE`

Значение `9` · Перечисление `WindowFlags`

Окно исключается из снимков экрана, сделанных методами `screen_get_image`, `screen_get_image_rect` и `screen_get_pixel`.
**Примечание:** Этот флаг реализован в macOS и Windows (10, 20H1).
**Примечание:** Установка этого флага предотвратит захват изображения окна стандартными методами скриншотов, но **НЕ** гарантирует, что другие приложения не смогут сделать снимок. Его не следует использовать в качестве DRM-защиты или меры безопасности.

<a id="entry-7626e2ecfe5308"></a>

### `WINDOW_FLAG_POPUP_WM_HINT`

Значение `10` · Перечисление `WindowFlags`

Этот флаг указывает оконному менеджеру, что данное окно должно быть всплывающим окном, определяемым реализацией (обычно это плавающее, безрамочное, неперемещаемое и неподвижное дочернее окно).
**Примечание:** Этот флаг реализован в Linux (Wayland).

<a id="entry-be73b550f9d372"></a>

### `WINDOW_FLAG_MINIMIZE_DISABLED`

Значение `11` · Перечисление `WindowFlags`

Кнопка сворачивания окна отключена.
**Примечание:** Этот флаг реализован в Linux (X11), macOS и Windows.

<a id="entry-ca5319c2af6678"></a>

### `WINDOW_FLAG_MAXIMIZE_DISABLED`

Значение `12` · Перечисление `WindowFlags`

Кнопка развертывания окна отключена.
**Примечание:** Этот флаг реализован в Linux (X11), macOS и Windows.

<a id="entry-b02c6f1edef99e"></a>

### `WINDOW_FLAG_MAX`

Значение `13` · Перечисление `WindowFlags`

Представляет размер перечисления `WindowFlags`.

<a id="entry-32d5a29ca8aff4"></a>

### `WINDOW_EVENT_MOUSE_ENTER`

Значение `0` · Перечисление `WindowEvent`

Отправляется, когда указатель мыши попадает в окно.

<a id="entry-525678cc47773f"></a>

### `WINDOW_EVENT_MOUSE_EXIT`

Значение `1` · Перечисление `WindowEvent`

Отправляется, когда указатель мыши покидает окно.

<a id="entry-916f9f344a9ce1"></a>

### `WINDOW_EVENT_FOCUS_IN`

Значение `2` · Перечисление `WindowEvent`

Отправляется, когда окно получает фокус.

<a id="entry-7e43fc553bb3d9"></a>

### `WINDOW_EVENT_FOCUS_OUT`

Значение `3` · Перечисление `WindowEvent`

Отправляется, когда окно теряет фокус.

<a id="entry-1e09477f3022f9"></a>

### `WINDOW_EVENT_CLOSE_REQUEST`

Значение `4` · Перечисление `WindowEvent`

Отправляется, когда пользователь пытается закрыть окно (например, нажимает кнопку закрытия).

<a id="entry-0cad96ccda4da1"></a>

### `WINDOW_EVENT_GO_BACK_REQUEST`

Значение `5` · Перечисление `WindowEvent`

Отправляется при нажатии кнопки «Назад» на устройстве.
**Примечание:** Это событие реализовано только на Android.

<a id="entry-11ba21573c6b4f"></a>

### `WINDOW_EVENT_DPI_CHANGE`

Значение `6` · Перечисление `WindowEvent`

Отправляется, когда окно перемещается на дисплей с другим DPI или изменяется DPI дисплея.
**Примечание:** Этот флаг реализован только в macOS и Linux (Wayland).

<a id="entry-7070d5d3450996"></a>

### `WINDOW_EVENT_TITLEBAR_CHANGE`

Значение `7` · Перечисление `WindowEvent`

Отправляется при изменении оформления заголовка окна (например, установлена `WINDOW_FLAG_EXTEND_TO_TITLE` или окно перешло/вышло из полноэкранного режима).
**Примечание:** Этот флаг реализован только в macOS.

<a id="entry-6f1b257288bb58"></a>

### `WINDOW_EVENT_FORCE_CLOSE`

Значение `8` · Перечисление `WindowEvent`

Отправляется, когда окно было принудительно закрыто сервером отображения. Окно немедленно скроет и очистит все внутренние ссылки на отрисовку.
**Примечание:** Этот флаг реализован только в Linux (Wayland).

<a id="entry-b505c43b8acfbb"></a>

### `WINDOW_EVENT_OUTPUT_MAX_LINEAR_VALUE_CHANGED`

Значение `9` · Перечисление `WindowEvent`

Отправляется, когда изменяется максимальное линейное значение выходного сигнала, возвращаемое методом `Window.get_output_max_linear_value`.
Это происходит, когда вывод HDR включен или выключен, а также когда изменяются какие-либо значения яркости окна, отображаемые в режиме HDR, например, когда плеер регулирует яркость экрана или перемещает окно на другой экран.

<a id="entry-b705b25a002299"></a>

### `WINDOW_EDGE_TOP_LEFT`

Значение `0` · Перечисление `WindowResizeEdge`

Верхний левый край окна.

<a id="entry-8754ce862e950a"></a>

### `WINDOW_EDGE_TOP`

Значение `1` · Перечисление `WindowResizeEdge`

Верхний край окна.

<a id="entry-18155a5fd22f4e"></a>

### `WINDOW_EDGE_TOP_RIGHT`

Значение `2` · Перечисление `WindowResizeEdge`

Правый верхний край окна.

<a id="entry-c0e7646ea2ece2"></a>

### `WINDOW_EDGE_LEFT`

Значение `3` · Перечисление `WindowResizeEdge`

Левый край окна.

<a id="entry-7f86a77c7a9e4b"></a>

### `WINDOW_EDGE_RIGHT`

Значение `4` · Перечисление `WindowResizeEdge`

Правый край окна.

<a id="entry-4db2b91f51b9db"></a>

### `WINDOW_EDGE_BOTTOM_LEFT`

Значение `5` · Перечисление `WindowResizeEdge`

Нижний левый край окна.

<a id="entry-9b56fb7e591240"></a>

### `WINDOW_EDGE_BOTTOM`

Значение `6` · Перечисление `WindowResizeEdge`

Нижний край окна.

<a id="entry-cfdf1b23ba2c53"></a>

### `WINDOW_EDGE_BOTTOM_RIGHT`

Значение `7` · Перечисление `WindowResizeEdge`

Нижний правый угол окна.

<a id="entry-0654b56a363007"></a>

### `WINDOW_EDGE_MAX`

Значение `8` · Перечисление `WindowResizeEdge`

Представляет размер перечисления `WindowResizeEdge`.

<a id="entry-0d3b1fd941cb09"></a>

### `VSYNC_DISABLED`

Значение `0` · Перечисление `VSyncMode`

Вертикальная синхронизация отключена, это означает что движок будет пытаться обновлять кадры как можно чаще (из-за этого могут быть заметны разрывы изображения). Частота кадров неограничена (независимо от `Engine.max_fps`).

<a id="entry-1c0c58d1bb6fb6"></a>

### `VSYNC_ENABLED`

Значение `1` · Перечисление `VSyncMode`

Режим вертикальной синхронизации по умолчанию, изображение отображается только в интервалах вертикального гашения (разрывы не видны). Частота кадров ограничена частотой обновления монитора (независимо от `Engine.max_fps`).

<a id="entry-d155c482979ab4"></a>

### `VSYNC_ADAPTIVE`

Значение `2` · Перечисление `VSyncMode`

Ведет себя как `VSYNC_DISABLED`, когда частота кадров падает ниже частоты обновления экрана, чтобы уменьшить заикание (разрывы могут быть видны). В противном случае включается вертикальная синхронизация, чтобы избежать разрывов. Частота кадров ограничена частотой обновления монитора (независимо от `Engine.max_fps`). Ведет себя как `VSYNC_ENABLED` при использовании метода рендеринга Compatibility.

<a id="entry-8b0c66f49dbc34"></a>

### `VSYNC_MAILBOX`

Значение `3` · Перечисление `VSyncMode`

Отображает последнее изображение в очереди на интервалах вертикального гашения, при этом выполняется рендеринг других изображений (разрывы не видны). Частота кадров не ограничена (независимо от `Engine.max_fps`).
Хотя это и не гарантируется, изображения могут быть отрисованы максимально быстро, что может уменьшить задержку ввода (также называется режимом «Быстрой» вертикальной синхронизации). `VSYNC_MAILBOX` работает лучше всего, когда отрисовывается как минимум вдвое больше кадров, чем частота обновления дисплея. Ведет себя как `VSYNC_ENABLED` при использовании метода рендеринга совместимости.

<a id="entry-c3705c35bb1e46"></a>

### `DISPLAY_HANDLE`

Значение `0` · Перечисление `HandleType`

Дескриптор дисплея:
- Linux (X11): `X11::Display*` для дисплея.
- Linux (Wayland): `wl_display` для дисплея.
- Android: `EGLDisplay` для дисплея.

<a id="entry-6a6b0421444aa7"></a>

### `WINDOW_HANDLE`

Значение `1` · Перечисление `HandleType`

Дескриптор окна:
- Windows: `HWND` для окна.
- Linux (X11): `X11::Window*` для окна.
- Linux (Wayland): `wl_surface` для окна.
- macOS: `NSWindow*` для окна.
- iOS: `UIViewController*` для контроллера представления.
- Android: `jObject` для активности.

<a id="entry-a90be89e398dfb"></a>

### `WINDOW_VIEW`

Значение `2` · Перечисление `HandleType`

Вид окна:
- Windows: `HDC` для окна (только с Compatibility renderer).
- macOS: `NSView*` для основного вида окна.
- iOS: `UIView*` для основного вида окна.

<a id="entry-5a2f2119558c16"></a>

### `OPENGL_CONTEXT`

Значение `3` · Перечисление `HandleType`

Контекст OpenGL (только с Compatibility renderer):
- Windows: `HGLRC` для окна (собственный GL) или `EGLContext` для окна (ANGLE).
- Linux (X11): `GLXContext*` для окна.
- Linux (Wayland): `EGLContext` для окна.
- macOS: `NSOpenGLContext*` для окна (собственный GL) или `EGLContext` для окна (ANGLE).
- Android: `EGLContext` для окна.

<a id="entry-b8dd9db5a3ddaf"></a>

### `EGL_DISPLAY`

Значение `4` · Перечисление `HandleType`

- Windows: `EGLDisplay` для окна (ANGLE).
- macOS: `EGLDisplay` для окна (ANGLE).
- Linux (Wayland): `EGLDisplay` для окна.

<a id="entry-ae7604956ad77c"></a>

### `EGL_CONFIG`

Значение `5` · Перечисление `HandleType`

- Windows: `EGLConfig` для окна (ANGLE).
- macOS: `EGLConfig` для окна (ANGLE).
- Linux (Wayland): `EGLConfig` для окна.

<a id="entry-88fc44ccf2daba"></a>

### `GLX_VISUALID`

Значение `6` · Перечисление `HandleType`

GLX `VisualID` для окна.
**Примечание:** Доступно только в Linux при использовании X11.

<a id="entry-28d13357526b67"></a>

### `GLX_FBCONFIG`

Значение `7` · Перечисление `HandleType`

`GLXFBConfig` для окна.
**Примечание:** Доступно только в Linux при использовании X11.

<a id="entry-2022e9b4cfd281"></a>

### `TTS_UTTERANCE_STARTED`

Значение `0` · Перечисление `TTSUtteranceEvent`

Высказывания начали звучать.

<a id="entry-a0b83cfe60a456"></a>

### `TTS_UTTERANCE_ENDED`

Значение `1` · Перечисление `TTSUtteranceEvent`

Высказывание было успешно завершено.

<a id="entry-ee6f86befdfe7e"></a>

### `TTS_UTTERANCE_CANCELED`

Значение `2` · Перечисление `TTSUtteranceEvent`

Высказывание было отменено, или служба TTS не смогла его обработать.

<a id="entry-210c46ecb70670"></a>

### `TTS_UTTERANCE_BOUNDARY`

Значение `3` · Перечисление `TTSUtteranceEvent`

Высказывание достигло границы слова или предложения.

## Реализация в исходниках

- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
- [servers/display/display_server.compat.inc](../source/servers/9817c81968ec4a.html)
- [servers/display/display_server.cpp](../source/servers/741d8a4750127a.html)
- [servers/display/display_server.h](../source/servers/9b43d077856ab0.html)
