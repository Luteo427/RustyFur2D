# AccessibilityServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AccessibilityServer.xml)

Серверный интерфейс для поддержки программ чтения с экрана.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-4468f34cc9a649"></a>

### `create_element(window_id: int, role: int) → RID`

Аргумент `role` · Перечисление `AccessibilityServer.AccessibilityRole`

Создает новый, пустой ресурс элемента доступности.
**Примечание:** Элемент доступности создается и освобождается автоматически для каждого [Node](type-Node.md). В общем случае эту функцию не следует вызывать вручную.

<a id="entry-18a7955a19c664"></a>

### `create_sub_element(parent_rid: RID, role: int, insert_pos: int = -1) → RID`

Аргумент `role` · Перечисление `AccessibilityServer.AccessibilityRole`

Создает новый пустой ресурс подэлемента доступности. Подэлементы могут использоваться для предоставления информации о доступности для объектов, которые не являются [Node](type-Node.md), таких как элементы списков, ячейки таблиц или пункты меню. Подэлементы автоматически освобождаются при освобождении родительского элемента или могут быть освобождены досрочно с помощью метода `free_element`.

<a id="entry-a14366244637bc"></a>

### `create_sub_text_edit_elements(parent_rid: RID, shaped_text: RID, min_height: float, insert_pos: int = -1, is_last_line: bool = false) → RID`

Создает новый пустой подэлемент доступности из буфера текста определенной формы. Подэлементы освобождаются автоматически при освобождении родительского элемента или могут быть освобождены досрочно с помощью метода `free_element`.
Если `is_last_line` имеет значение `true`, к содержимому текста не добавляется завершающая новая строка. Установите значение `true` для последней строки в многострочных текстовых полях и для однострочных текстовых полей.

<a id="entry-382e204cb04611"></a>

### `element_get_meta(id: RID) → Variant`

Модификаторы `const`

Возвращает метаданные элемента доступности `id`.

<a id="entry-f90874107df236"></a>

### `element_set_meta(id: RID, meta: Variant) → void`

Устанавливает метаданные элемента доступности `id` равными `meta`.

<a id="entry-b3d959fb7aba10"></a>

### `free_element(id: RID) → void`

Освобождает элемент доступности `id`, созданный методами `create_element`, `create_sub_element` или `create_sub_text_edit_elements`.

<a id="entry-7e72851bdc3c61"></a>

### `get_window_root(window_id: int) → RID`

Модификаторы `const`

Возвращает основной элемент доступности собственного окна ОС.

<a id="entry-8de0234b8f958b"></a>

### `has_element(id: RID) → bool`

Модификаторы `const`

Возвращает `true`, если `id` является допустимым элементом доступности.

<a id="entry-ca218b847d2b9b"></a>

### `is_supported() → bool`

[accessibility_server.h, строка 68](../source/servers/02209da2a09f58.html#f3)

Модификаторы `const`

Возвращает `true`, если данная реализация поддерживает программу чтения с экрана.

<a id="entry-c2be5c6c480dd1"></a>

### `set_window_focused(window_id: int, focused: bool) → void`

Устанавливает состояние фокуса окна для вспомогательных приложений.
**Примечание:** Этот метод реализован в Linux, macOS и Windows.
**Примечание:** Только для опытных пользователей! Объекты [Window](type-Window.md) вызывают этот метод автоматически.

<a id="entry-11a1180a17cf1d"></a>

### `set_window_rect(window_id: int, rect_out: Rect2, rect_in: Rect2) → void`

Устанавливает внешние (с украшениями) и внутренние (без украшений) границы окна для вспомогательных приложений.
**Примечание:** Этот метод реализован в Linux, macOS и Windows.
**Примечание:** Только для опытных пользователей! Объекты [Window](type-Window.md) вызывают этот метод автоматически.

<a id="entry-60b8d7e1d68a7a"></a>

### `update_add_action(id: RID, action: int, callable: Callable) → void`

Аргумент `action` · Перечисление `AccessibilityServer.AccessibilityAction`

Добавляет обратный вызов для действия доступности (действие, которое может быть выполнено с помощью специальной команды экранного диктора или кнопок на дисплее Брайля) и отмечает это действие как поддерживаемое. Обратный вызов действия получает один аргумент [Variant](type-Variant.md), значение которого зависит от типа действия.

<a id="entry-bee96cd252b067"></a>

### `update_add_child(id: RID, child_id: RID) → void`

Добавляет дочерний элемент доступности.
**Примечание:** Дочерние и подэлементы [Node](type-Node.md) добавляются в список дочерних элементов автоматически.

<a id="entry-cd2966b73da392"></a>

### `update_add_custom_action(id: RID, action_id: int, action_description: String) → void`

Добавляет поддержку для настраиваемого действия специальных возможностей. `action_id` передается как аргумент обратному вызову действия `ACTION_CUSTOM`.

<a id="entry-41a44c72150310"></a>

### `update_add_related_controls(id: RID, related_id: RID) → void`

Добавляет элемент, который контролируется данным элементом.

<a id="entry-6d43b574fca42c"></a>

### `update_add_related_described_by(id: RID, related_id: RID) → void`

Добавляет элемент, описывающий этот элемент.

<a id="entry-2419a230b24114"></a>

### `update_add_related_details(id: RID, related_id: RID) → void`

Добавляет элемент, детализирующий этот элемент.

<a id="entry-f28c54e72b8038"></a>

### `update_add_related_flow_to(id: RID, related_id: RID) → void`

Добавляет элемент, в который вливается данный элемент.

<a id="entry-dc2d58a1fe6d85"></a>

### `update_add_related_labeled_by(id: RID, related_id: RID) → void`

Добавляет элемент, маркирующий этот элемент.

<a id="entry-995886ef04fd70"></a>

### `update_add_related_radio_group(id: RID, related_id: RID) → void`

Добавляет элемент, который является частью той же радиогруппы.
**Примечание:** Этот метод следует вызывать для каждого элемента группы, используя все остальные элементы как `related_id`.

<a id="entry-0c341149e1744a"></a>

### `update_set_active_descendant(id: RID, other_id: RID) → void`

Добавляет элемент, который является активным потомком данного элемента.

<a id="entry-fdf520b6546284"></a>

### `update_set_background_color(id: RID, color: Color) → void`

Устанавливает цвет фона элемента.

<a id="entry-b617ec42312c25"></a>

### `update_set_bounds(id: RID, rect: Rect2) → void`

Устанавливает ограничивающую рамку элемента относительно положения узла.

<a id="entry-fc80b6dba9d2cd"></a>

### `update_set_braille_label(id: RID, name: String) → void`

Устанавливает метку доступности элемента для брайлевского дисплея.

<a id="entry-affdf15f717b81"></a>

### `update_set_braille_role_description(id: RID, description: String) → void`

Задает описание роли доступности элемента для дисплея Брайля.

<a id="entry-589c50bcef8867"></a>

### `update_set_checked(id: RID, checekd: bool) → void`

Устанавливает состояние проверки элемента.

<a id="entry-3e1b9e3cd03e24"></a>

### `update_set_classname(id: RID, classname: String) → void`

Задает имя класса элемента.

<a id="entry-1aca9459533768"></a>

### `update_set_color_value(id: RID, color: Color) → void`

Устанавливает значение цвета элемента.

<a id="entry-2134e847ae0140"></a>

### `update_set_description(id: RID, description: String) → void`

Устанавливает описание доступности элемента.

<a id="entry-7fdf31448dc8ed"></a>

### `update_set_error_message(id: RID, other_id: RID) → void`

Устанавливает элемент, содержащий сообщение об ошибке для этого элемента.

<a id="entry-86008b96e25bac"></a>

### `update_set_extra_info(id: RID, name: String) → void`

Устанавливает дополнительную информацию о доступности элемента, добавляемую к имени элемента.

<a id="entry-ed930638678ef6"></a>

### `update_set_flag(id: RID, flag: int, value: bool) → void`

Аргумент `flag` · Перечисление `AccessibilityServer.AccessibilityFlags`

Устанавливает флаг элемента.

<a id="entry-4a13c82b1c7f48"></a>

### `update_set_focus(id: RID) → void`

Устанавливает текущий элемент, находящийся в фокусе.

<a id="entry-af6fe7fb0861a7"></a>

### `update_set_foreground_color(id: RID, color: Color) → void`

Устанавливает цвет переднего плана элемента.

<a id="entry-d7fb71f81a52b0"></a>

### `update_set_in_page_link_target(id: RID, other_id: RID) → void`

Устанавливает цель элемента для ссылки.

<a id="entry-69c66b5fc640bf"></a>

### `update_set_language(id: RID, language: String) → void`

Устанавливает язык текста элемента.

<a id="entry-3e6091ae161163"></a>

### `update_set_list_item_count(id: RID, size: int) → void`

Устанавливает количество элементов в списке.

<a id="entry-bb775e50b0553f"></a>

### `update_set_list_item_expanded(id: RID, expanded: bool) → void`

Устанавливает развернутый статус элемента списка/дерева.

<a id="entry-ec6bcd4c61f5e2"></a>

### `update_set_list_item_index(id: RID, index: int) → void`

Устанавливает позицию элемента в списке.

<a id="entry-6d4f5dd7d74fa8"></a>

### `update_set_list_item_level(id: RID, level: int) → void`

Устанавливает иерархический уровень элемента в списке.

<a id="entry-4d156e48713cc4"></a>

### `update_set_list_item_selected(id: RID, selected: bool) → void`

Устанавливает статус выбранного элемента списка/дерева.

<a id="entry-9149e23cae460e"></a>

### `update_set_list_orientation(id: RID, vertical: bool) → void`

Задает ориентацию элементов списка.

<a id="entry-83544520f811d2"></a>

### `update_set_live(id: RID, live: int) → void`

Аргумент `live` · Перечисление `AccessibilityServer.AccessibilityLiveMode`

Устанавливает приоритет обновлений региона в реальном времени.

<a id="entry-7463bdae0fdeb7"></a>

### `update_set_member_of(id: RID, group_id: RID) → void`

Устанавливает элемент как член группы.

<a id="entry-add425b587c2e9"></a>

### `update_set_name(id: RID, name: String) → void`

Устанавливает имя доступности элемента.

<a id="entry-267a49f7d0e51c"></a>

### `update_set_next_on_line(id: RID, other_id: RID) → void`

Устанавливает следующий элемент в строке.

<a id="entry-e38eb914bdd8a8"></a>

### `update_set_num_jump(id: RID, jump: float) → void`

Устанавливает скачок числового значения.

<a id="entry-3a24924957e479"></a>

### `update_set_num_range(id: RID, min: float, max: float) → void`

Устанавливает диапазон числовых значений.

<a id="entry-caf2fbd47e14f3"></a>

### `update_set_num_step(id: RID, step: float) → void`

Устанавливает шаг числового значения.

<a id="entry-8ec54750ab6264"></a>

### `update_set_num_value(id: RID, position: float) → void`

Устанавливает числовое значение.

<a id="entry-43d38a75361b58"></a>

### `update_set_placeholder(id: RID, placeholder: String) → void`

Устанавливает текст-заполнитель.

<a id="entry-5310e02bacf672"></a>

### `update_set_popup_type(id: RID, popup: int) → void`

Аргумент `popup` · Перечисление `AccessibilityServer.AccessibilityPopupType`

Устанавливает тип всплывающего окна для всплывающих кнопок.

<a id="entry-68390ed68fb6d5"></a>

### `update_set_previous_on_line(id: RID, other_id: RID) → void`

Устанавливает предыдущий элемент в строке.

<a id="entry-d69dd434085c6c"></a>

### `update_set_role(id: RID, role: int) → void`

Аргумент `role` · Перечисление `AccessibilityServer.AccessibilityRole`

Устанавливает роль доступности элемента.

<a id="entry-4d90efaad6d607"></a>

### `update_set_role_description(id: RID, description: String) → void`

Устанавливает текст описания роли доступности элемента.

<a id="entry-9df52b4d5db215"></a>

### `update_set_scroll_x(id: RID, position: float) → void`

Устанавливает положение полосы прокрутки по оси x.

<a id="entry-a8f7ca03780cda"></a>

### `update_set_scroll_x_range(id: RID, min: float, max: float) → void`

Устанавливает диапазон полосы прокрутки x.

<a id="entry-e13290c5ea19d3"></a>

### `update_set_scroll_y(id: RID, position: float) → void`

Устанавливает положение полосы прокрутки по оси Y.

<a id="entry-9289464dbe1ed3"></a>

### `update_set_scroll_y_range(id: RID, min: float, max: float) → void`

Устанавливает диапазон прокрутки по оси Y.

<a id="entry-2b64ad19e839dd"></a>

### `update_set_shortcut(id: RID, shortcut: String) → void`

Задает список сочетаний клавиш, используемых элементом.

<a id="entry-d03007cc6c4a7f"></a>

### `update_set_state_description(id: RID, description: String) → void`

Устанавливает понятное человеку описание текущего отмеченного состояния.

<a id="entry-ee5d62f9f335dd"></a>

### `update_set_table_cell_position(id: RID, row_index: int, column_index: int) → void`

Устанавливает положение ячейки в таблице.

<a id="entry-a7c54ec1ae5929"></a>

### `update_set_table_cell_span(id: RID, row_span: int, column_span: int) → void`

Устанавливает диапазон строк/столбцов ячеек.

<a id="entry-09dccc02c641ae"></a>

### `update_set_table_column_count(id: RID, count: int) → void`

Задает количество столбцов в таблице.

<a id="entry-f7276c567e6117"></a>

### `update_set_table_column_index(id: RID, index: int) → void`

Устанавливает положение столбца.

<a id="entry-7dc037ed29f7f1"></a>

### `update_set_table_row_count(id: RID, count: int) → void`

Устанавливает количество строк в таблице.

<a id="entry-64c2be105c8f38"></a>

### `update_set_table_row_index(id: RID, index: int) → void`

Устанавливает положение строки в таблице.

<a id="entry-d260eeb61cd434"></a>

### `update_set_text_align(id: RID, align: int) → void`

Аргумент `align` · Перечисление `HorizontalAlignment`

Устанавливает выравнивание текста элемента.

<a id="entry-3b4f993162cbda"></a>

### `update_set_text_decorations(id: RID, underline: bool, strikethrough: bool, overline: bool, color: Color = Color(0, 0, 0, 1)) → void`

Устанавливает подчеркивание/надчеркивание/зачеркивание текста.

<a id="entry-8304f7373dd93f"></a>

### `update_set_text_orientation(id: RID, vertical: bool) → void`

Устанавливает ориентацию текста.

<a id="entry-cd86d6f1da0413"></a>

### `update_set_text_selection(id: RID, text_start_id: RID, start_char: int, text_end_id: RID, end_char: int) → void`

Устанавливает выделение текста в текстовом поле. `text_start_id` и `text_end_id` должны быть элементами, созданными методом `create_sub_text_edit_elements`. Смещения символов указываются относительно соответствующего элемента.

<a id="entry-628ff04ae611a6"></a>

### `update_set_tooltip(id: RID, tooltip: String) → void`

Устанавливает текст подсказки.

<a id="entry-bfbff01126ff0c"></a>

### `update_set_transform(id: RID, transform: Transform2D) → void`

Устанавливает 2D-преобразование элемента.

<a id="entry-491a083f2651c0"></a>

### `update_set_url(id: RID, url: String) → void`

Устанавливает URL-адрес ссылки.

<a id="entry-98d2378d0912b3"></a>

### `update_set_value(id: RID, value: String) → void`

Устанавливает текстовое значение элемента.

## Константы и перечисления

<a id="entry-5ff29ecbfb3aa9"></a>

### `ROLE_UNKNOWN`

Значение `0` · Перечисление `AccessibilityRole`

Неизвестная или пользовательская роль.

<a id="entry-861287fe3525b4"></a>

### `ROLE_DEFAULT_BUTTON`

Значение `1` · Перечисление `AccessibilityRole`

Элемент кнопки диалога по умолчанию.

<a id="entry-22e3bd80ba2149"></a>

### `ROLE_AUDIO`

Значение `2` · Перечисление `AccessibilityRole`

Элемент аудиоплеера.

<a id="entry-4659e30fe98921"></a>

### `ROLE_VIDEO`

Значение `3` · Перечисление `AccessibilityRole`

Элемент видеоплеера.

<a id="entry-264a14448878ec"></a>

### `ROLE_STATIC_TEXT`

Значение `4` · Перечисление `AccessibilityRole`

Нередактируемая текстовая метка.

<a id="entry-ad2e5b88db449e"></a>

### `ROLE_CONTAINER`

Значение `5` · Перечисление `AccessibilityRole`

Элемент контейнера. Элементы с этой ролью используются для внутренней структуры и игнорируются программами чтения с экрана.

<a id="entry-39e52c09e1bd6a"></a>

### `ROLE_PANEL`

Значение `6` · Перечисление `AccessibilityRole`

Элемент панельного контейнера.

<a id="entry-0a19d1436d2d1a"></a>

### `ROLE_BUTTON`

Значение `7` · Перечисление `AccessibilityRole`

Элемент кнопки.

<a id="entry-5b414ba87b5be6"></a>

### `ROLE_LINK`

Значение `8` · Перечисление `AccessibilityRole`

Элемент ссылки.

<a id="entry-230eaf2b0dc6d9"></a>

### `ROLE_CHECK_BOX`

Значение `9` · Перечисление `AccessibilityRole`

Элемент флажка.

<a id="entry-82669289072c84"></a>

### `ROLE_RADIO_BUTTON`

Значение `10` · Перечисление `AccessibilityRole`

Элемент радиокнопки.

<a id="entry-53f0923c149690"></a>

### `ROLE_CHECK_BUTTON`

Значение `11` · Перечисление `AccessibilityRole`

Элемент check кнопки.

<a id="entry-ddfb8343fc532f"></a>

### `ROLE_SCROLL_BAR`

Значение `12` · Перечисление `AccessibilityRole`

Элемент полосы прокрутки.

<a id="entry-ee2ca21578d1a4"></a>

### `ROLE_SCROLL_VIEW`

Значение `13` · Перечисление `AccessibilityRole`

Элемент контейнера прокрутки.

<a id="entry-6d8b569e8dca1c"></a>

### `ROLE_SPLITTER`

Значение `14` · Перечисление `AccessibilityRole`

Элемент ручки разделителя контейнера.

<a id="entry-c43d1bfb11d3df"></a>

### `ROLE_SLIDER`

Значение `15` · Перечисление `AccessibilityRole`

Элемент слайдера.

<a id="entry-319f0820b5f502"></a>

### `ROLE_SPIN_BUTTON`

Значение `16` · Перечисление `AccessibilityRole`

Элемент спин-бокса.

<a id="entry-6ac2399487ccb3"></a>

### `ROLE_PROGRESS_INDICATOR`

Значение `17` · Перечисление `AccessibilityRole`

Элемент индикатора прогресса.

<a id="entry-9ce2bb1981ecc4"></a>

### `ROLE_TEXT_FIELD`

Значение `18` · Перечисление `AccessibilityRole`

Редактируемый элемент текстового поля.

<a id="entry-d026e71e873c37"></a>

### `ROLE_MULTILINE_TEXT_FIELD`

Значение `19` · Перечисление `AccessibilityRole`

Многострочный редактируемый элемент текстового поля.

<a id="entry-402e5e5d2c869c"></a>

### `ROLE_COLOR_PICKER`

Значение `20` · Перечисление `AccessibilityRole`

Элемент выбора цвета.

<a id="entry-278daefcf5f785"></a>

### `ROLE_TABLE`

Значение `21` · Перечисление `AccessibilityRole`

Элемент таблицы.

<a id="entry-1e6c2c842d2530"></a>

### `ROLE_CELL`

Значение `22` · Перечисление `AccessibilityRole`

Элемент ячейки таблицы/дерева.

<a id="entry-f5e636811f650a"></a>

### `ROLE_ROW`

Значение `23` · Перечисление `AccessibilityRole`

Элемент строки таблицы/дерева.

<a id="entry-000cabeca430d4"></a>

### `ROLE_ROW_GROUP`

Значение `24` · Перечисление `AccessibilityRole`

Элемент группы строк таблицы/дерева.

<a id="entry-bdf30f6a03926e"></a>

### `ROLE_ROW_HEADER`

Значение `25` · Перечисление `AccessibilityRole`

Элемент заголовка строки таблицы/дерева.

<a id="entry-06c896daeed16c"></a>

### `ROLE_COLUMN_HEADER`

Значение `26` · Перечисление `AccessibilityRole`

Элемент заголовка столбца таблицы/дерева.

<a id="entry-b0c0376c870240"></a>

### `ROLE_TREE`

Значение `27` · Перечисление `AccessibilityRole`

Элемент древовидной структуры (Tree view).

<a id="entry-4c23d34a8917fc"></a>

### `ROLE_TREE_ITEM`

Значение `28` · Перечисление `AccessibilityRole`

Элемент древовидной структуры (Tree view item).

<a id="entry-566e1c8fd4014e"></a>

### `ROLE_LIST`

Значение `29` · Перечисление `AccessibilityRole`

Элемент списка.

<a id="entry-b14d70a6525dab"></a>

### `ROLE_LIST_ITEM`

Значение `30` · Перечисление `AccessibilityRole`

Элемент списка Item.

<a id="entry-2bd492b4a07988"></a>

### `ROLE_LIST_BOX`

Значение `31` · Перечисление `AccessibilityRole`

Элемент представления списка.

<a id="entry-69988a5d02363e"></a>

### `ROLE_LIST_BOX_OPTION`

Значение `32` · Перечисление `AccessibilityRole`

Элемент списка представлений Item.

<a id="entry-14f16008571f38"></a>

### `ROLE_TAB_BAR`

Значение `33` · Перечисление `AccessibilityRole`

Элемент панели вкладок Bar.

<a id="entry-b0e25ee99f0fb9"></a>

### `ROLE_TAB`

Значение `34` · Перечисление `AccessibilityRole`

Элемент панели вкладок Item.

<a id="entry-8925e2305d05b4"></a>

### `ROLE_TAB_PANEL`

Значение `35` · Перечисление `AccessibilityRole`

Элемент панели вкладок.

<a id="entry-49f248412ffbb4"></a>

### `ROLE_MENU_BAR`

Значение `36` · Перечисление `AccessibilityRole`

Элемент строки меню.

<a id="entry-f4b6203a291bb4"></a>

### `ROLE_MENU`

Значение `37` · Перечисление `AccessibilityRole`

Элемент всплывающего меню.

<a id="entry-e554c7c9a58ea9"></a>

### `ROLE_MENU_ITEM`

Значение `38` · Перечисление `AccessibilityRole`

Элемент всплывающего меню Item.

<a id="entry-271f5871b24a5a"></a>

### `ROLE_MENU_ITEM_CHECK_BOX`

Значение `39` · Перечисление `AccessibilityRole`

Элемент кнопки проверки всплывающего меню.

<a id="entry-0072523a4cdca8"></a>

### `ROLE_MENU_ITEM_RADIO`

Значение `40` · Перечисление `AccessibilityRole`

Элемент переключателя всплывающего меню.

<a id="entry-50961f0884eae0"></a>

### `ROLE_IMAGE`

Значение `41` · Перечисление `AccessibilityRole`

Элемент изображения.

<a id="entry-80782999c02cc0"></a>

### `ROLE_WINDOW`

Значение `42` · Перечисление `AccessibilityRole`

Элемент окна.

<a id="entry-cfd34e7c8d2f73"></a>

### `ROLE_TITLE_BAR`

Значение `43` · Перечисление `AccessibilityRole`

Встроенный элемент заголовка окна.

<a id="entry-14f34e97f7125c"></a>

### `ROLE_DIALOG`

Значение `44` · Перечисление `AccessibilityRole`

Элемент диалогового окна.

<a id="entry-81d9d2de91a05c"></a>

### `ROLE_TOOLTIP`

Значение `45` · Перечисление `AccessibilityRole`

Элемент подсказки.

<a id="entry-015e7518e171ba"></a>

### `ROLE_REGION`

Значение `46` · Перечисление `AccessibilityRole`

Региональный/ориентиральный элемент. Программы чтения с экрана могут перемещаться между регионами, используя навигацию по ориентирам.

<a id="entry-c2b4e5acac27d4"></a>

### `ROLE_TEXT_RUN`

Значение `47` · Перечисление `AccessibilityRole`

Unifor text run.
Примечание: Эта роль используется для внутренних текстовых элементов и не должна назначаться узлам.

<a id="entry-32125f3bac3590"></a>

### `POPUP_MENU`

Значение `0` · Перечисление `AccessibilityPopupType`

Всплывающее меню.

<a id="entry-4a1b46277eac64"></a>

### `POPUP_LIST`

Значение `1` · Перечисление `AccessibilityPopupType`

Всплывающий список.

<a id="entry-c7f311495a20aa"></a>

### `POPUP_TREE`

Значение `2` · Перечисление `AccessibilityPopupType`

Всплывающее древовидное представление.

<a id="entry-d53efff393f194"></a>

### `POPUP_DIALOG`

Значение `3` · Перечисление `AccessibilityPopupType`

Всплывающий диалог.

<a id="entry-a876987b38c3bc"></a>

### `FLAG_HIDDEN`

Значение `0` · Перечисление `AccessibilityFlags`

Элемент скрыт для инструментов специальных возможностей.

<a id="entry-d75555b1d41dcd"></a>

### `FLAG_MULTISELECTABLE`

Значение `1` · Перечисление `AccessibilityFlags`

Элемент поддерживает выбор нескольких элементов.

<a id="entry-a259386d9c9006"></a>

### `FLAG_REQUIRED`

Значение `2` · Перечисление `AccessibilityFlags`

Элемент требует ввода данных пользователем.

<a id="entry-48c99a751cb8bc"></a>

### `FLAG_VISITED`

Значение `3` · Перечисление `AccessibilityFlags`

Элемент — посещенная ссылка.

<a id="entry-086b2b346ff5e2"></a>

### `FLAG_BUSY`

Значение `4` · Перечисление `AccessibilityFlags`

Содержимое элемента не готово (например, загрузка).

<a id="entry-b4ffb424966c83"></a>

### `FLAG_MODAL`

Значение `5` · Перечисление `AccessibilityFlags`

Элемент представляет собой модальное окно.

<a id="entry-0e5b2449a475cf"></a>

### `FLAG_TOUCH_PASSTHROUGH`

Значение `6` · Перечисление `AccessibilityFlags`

Элемент позволяет передавать касания, когда программа чтения с экрана находится в режиме сенсорного исследования.

<a id="entry-517d318c1481b3"></a>

### `FLAG_READONLY`

Значение `7` · Перечисление `AccessibilityFlags`

Элемент представляет собой текстовое поле с выбираемым, но доступным только для чтения текстом.

<a id="entry-f7f65189c8b9ad"></a>

### `FLAG_DISABLED`

Значение `8` · Перечисление `AccessibilityFlags`

Элемент отключен.

<a id="entry-711ecdd33cc756"></a>

### `FLAG_CLIPS_CHILDREN`

Значение `9` · Перечисление `AccessibilityFlags`

Элемент обрезает потомков.

<a id="entry-809b4329b23263"></a>

### `ACTION_CLICK`

Значение `0` · Перечисление `AccessibilityAction`

Действие одинарного щелчка, аргумент обратного вызова не задан.

<a id="entry-7cd1fb3f4e2232"></a>

### `ACTION_FOCUS`

Значение `1` · Перечисление `AccessibilityAction`

Действие фокуса, аргумент обратного вызова не задан.

<a id="entry-5241319e45c5bc"></a>

### `ACTION_BLUR`

Значение `2` · Перечисление `AccessibilityAction`

Действие размытия, аргумент обратного вызова не задан.

<a id="entry-2e762820d2f8da"></a>

### `ACTION_COLLAPSE`

Значение `3` · Перечисление `AccessibilityAction`

Свернуть действие, аргумент обратного вызова не задан.

<a id="entry-7bf325811c363c"></a>

### `ACTION_EXPAND`

Значение `4` · Перечисление `AccessibilityAction`

Действие Развернуть, аргумент обратного вызова не задан.

<a id="entry-67fde4725e2c75"></a>

### `ACTION_DECREMENT`

Значение `5` · Перечисление `AccessibilityAction`

Действие уменьшения, аргумент обратного вызова не задан.

<a id="entry-e934c3283b3a60"></a>

### `ACTION_INCREMENT`

Значение `6` · Перечисление `AccessibilityAction`

Действие приращения/увеличения, аргумент обратного вызова не задан.

<a id="entry-7a71a058fa5c21"></a>

### `ACTION_HIDE_TOOLTIP`

Значение `7` · Перечисление `AccessibilityAction`

Действие скрыть подсказки, аргумент обратного вызова не задан.

<a id="entry-bb45a19bb5f103"></a>

### `ACTION_SHOW_TOOLTIP`

Значение `8` · Перечисление `AccessibilityAction`

Действие показать подсказки, аргумент обратного вызова не задан.

<a id="entry-ce9513a0813dc5"></a>

### `ACTION_SET_TEXT_SELECTION`

Значение `9` · Перечисление `AccessibilityAction`

Установить действие выделения текста, аргумент обратного вызова установлен на [Dictionary](type-Dictionary.md) со следующими ключами:
- `"start_element"` элемент доступности начала выделения.
- `"start_char"` смещение символа относительно элемента доступности начала выделения.
- `"end_element"` элемент доступности конца выделения.
- `"end_char"` смещение символа относительно элемента доступности конца выделения.

<a id="entry-99340af40dc012"></a>

### `ACTION_REPLACE_SELECTED_TEXT`

Значение `10` · Перечисление `AccessibilityAction`

Действие «Заменить текст», аргументу обратного вызова присваивается значение [String](type-String.md) с заменяющим текстом.

<a id="entry-45784495e08d53"></a>

### `ACTION_SCROLL_BACKWARD`

Значение `11` · Перечисление `AccessibilityAction`

Действие прокрутки назад, аргумент обратного вызова не задан.

<a id="entry-01b848dca89678"></a>

### `ACTION_SCROLL_DOWN`

Значение `12` · Перечисление `AccessibilityAction`

Действие прокрутки вниз, аргументу обратного вызова присваивается значение `AccessibilityScrollUnit`.

<a id="entry-cfce808d72e649"></a>

### `ACTION_SCROLL_FORWARD`

Значение `13` · Перечисление `AccessibilityAction`

Действие прокрутки вперед, аргумент обратного вызова не задан.

<a id="entry-be808ef2c65998"></a>

### `ACTION_SCROLL_LEFT`

Значение `14` · Перечисление `AccessibilityAction`

Действие прокрутки влево, аргументу обратного вызова присвоено значение `AccessibilityScrollUnit`.

<a id="entry-313a306731226d"></a>

### `ACTION_SCROLL_RIGHT`

Значение `15` · Перечисление `AccessibilityAction`

Действие прокрутки вправо, аргументу обратного вызова присвоено значение `AccessibilityScrollUnit`.

<a id="entry-27e9570c21d988"></a>

### `ACTION_SCROLL_UP`

Значение `16` · Перечисление `AccessibilityAction`

Действие прокрутки вверх, аргумент обратного вызова установлен на `AccessibilityScrollUnit`.

<a id="entry-a66ac8579edbea"></a>

### `ACTION_SCROLL_INTO_VIEW`

Значение `17` · Перечисление `AccessibilityAction`

Прокрутка в действие представления, аргументу обратного вызова присвоено значение `AccessibilityScrollHint`.

<a id="entry-5dfad147554003"></a>

### `ACTION_SCROLL_TO_POINT`

Значение `18` · Перечисление `AccessibilityAction`

Прокрутите до действия, аргумент обратного вызова устанавливается на [Vector2](type-Vector2.md) с относительными координатами точек.

<a id="entry-0d55fab93d9d2f"></a>

### `ACTION_SET_SCROLL_OFFSET`

Значение `19` · Перечисление `AccessibilityAction`

Задайте действие смещения прокрутки, аргументу обратного вызова присваивается значение [Vector2](type-Vector2.md) со смещением прокрутки.

<a id="entry-6d84ac5ff843c7"></a>

### `ACTION_SET_VALUE`

Значение `20` · Перечисление `AccessibilityAction`

Действие «Установить значение», аргументу обратного вызова присваивается значение [String](type-String.md) или число с новым значением.

<a id="entry-53e31fc36dd618"></a>

### `ACTION_SHOW_CONTEXT_MENU`

Значение `21` · Перечисление `AccessibilityAction`

Действие показать контекстного меню, аргумент обратного вызова не задан.

<a id="entry-6743d8b114a320"></a>

### `ACTION_CUSTOM`

Значение `22` · Перечисление `AccessibilityAction`

Пользовательское действие, аргумент обратного вызова задается равным целочисленному идентификатору действия.

<a id="entry-66b19b695a1fe0"></a>

### `LIVE_OFF`

Значение `0` · Перечисление `AccessibilityLiveMode`

Указывает, что обновления для текущего региона не должны отображаться.

<a id="entry-99154d64b58a22"></a>

### `LIVE_POLITE`

Значение `1` · Перечисление `AccessibilityLiveMode`

Указывает, что обновления активной области должны быть представлены при следующей возможности (например, в конце произнесения текущего предложения).

<a id="entry-9c275d7682b2bc"></a>

### `LIVE_ASSERTIVE`

Значение `2` · Перечисление `AccessibilityLiveMode`

Указывает, что обновления в активном регионе имеют наивысший приоритет и должны быть представлены немедленно.

<a id="entry-18565bc5761118"></a>

### `SCROLL_UNIT_ITEM`

Значение `0` · Перечисление `AccessibilityScrollUnit`

Величина прокрутки. Отдельный элемент списка, строка текста.

<a id="entry-adbc6d292b0dfd"></a>

### `SCROLL_UNIT_PAGE`

Значение `1` · Перечисление `AccessibilityScrollUnit`

Величина прокрутки. Одна страница.

<a id="entry-4b98125567fa3d"></a>

### `SCROLL_HINT_TOP_LEFT`

Значение `0` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Верхний левый край контейнера прокрутки.

<a id="entry-fe25824fd3426b"></a>

### `SCROLL_HINT_BOTTOM_RIGHT`

Значение `1` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Нижний правый край контейнера прокрутки.

<a id="entry-b4383ae0821479"></a>

### `SCROLL_HINT_TOP_EDGE`

Значение `2` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Верхний край контейнера прокрутки.

<a id="entry-cf36d461e8f497"></a>

### `SCROLL_HINT_BOTTOM_EDGE`

Значение `3` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Нижний край контейнера прокрутки.

<a id="entry-44e5909f780a4c"></a>

### `SCROLL_HINT_LEFT_EDGE`

Значение `4` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Левый край контейнера прокрутки.

<a id="entry-e6fe23f6a79d9e"></a>

### `SCROLL_HINT_RIGHT_EDGE`

Значение `5` · Перечисление `AccessibilityScrollHint`

Предпочтительное положение прокручиваемого узла. Правый край контейнера прокрутки.

## Реализация в исходниках

- [servers/display/accessibility_server.cpp](../source/servers/29bc57591f0521.html)
- [servers/display/accessibility_server.h](../source/servers/02209da2a09f58.html)
