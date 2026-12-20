# TabContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TabContainer.xml)

Контейнер, который создает вкладку для каждого дочернего элемента управления, отображая только элемент управления активной вкладки.

Упорядочивает дочерние элементы управления в виде вкладок, создавая вкладку для каждого из них. Соответствующий элемент управления активной вкладки становится видимым, а все остальные дочерние элементы управления скрываются. Игнорирует дочерние элементы, не являющиеся элементами управления.
**Примечание:** Отрисовка вкладок, на которые можно нажимать, обрабатывается этим узлом; [TabBar](type-TabBar.md) не требуется.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Containers](../manual/tutorials/ui/gui_containers.html)

## Методы

<a id="entry-7587bca9508000"></a>

### `get_current_tab_control() → Control`

[tab_container.cpp, строка 746](../source/scene/b799a8e0764327.html#f42)

Модификаторы `const`

Возвращает дочерний узел [Control](type-Control.md), расположенный по индексу активной вкладки.

<a id="entry-5192db895c61df"></a>

### `get_popup() → Popup`

[tab_container.cpp, строка 1124](../source/scene/b799a8e0764327.html#f79)

Модификаторы `const`

Возвращает экземпляр узла [Popup](type-Popup.md), если он уже был установлен с помощью `set_popup`.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `Window.visible`.

<a id="entry-ed83c15051316d"></a>

### `get_previous_tab() → int`

[tab_container.cpp, строка 705](../source/scene/b799a8e0764327.html#f36)

Модификаторы `const`

Возвращает индекс предыдущей активной вкладки.

<a id="entry-b2b74f6c94867a"></a>

### `get_tab_bar() → TabBar`

[tab_container.cpp, строка 684](../source/scene/b799a8e0764327.html#f32)

Модификаторы `const`

Возвращает [TabBar](type-TabBar.md), содержащийся в этом контейнере.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение или редактирование его вкладок может привести к сбою. Если вы хотите редактировать вкладки, используйте методы, предоставленные в [TabContainer](type-TabContainer.md).

<a id="entry-fe8f2a7dd2425a"></a>

### `get_tab_button_icon(tab_idx: int) → Texture2D`

[tab_container.cpp, строка 990](../source/scene/b799a8e0764327.html#f72)

Модификаторы `const`

Возвращает значок кнопки из вкладки с индексом `tab_idx`.

<a id="entry-509a34cb9cd4b9"></a>

### `get_tab_control(tab_idx: int) → Control`

[tab_container.cpp, строка 725](../source/scene/b799a8e0764327.html#f41)

Модификаторы `const`

Возвращает узел [Control](type-Control.md) из вкладки с индексом `tab_idx`.

<a id="entry-208d57fefdf232"></a>

### `get_tab_count() → int`

[tab_container.cpp, строка 688](../source/scene/b799a8e0764327.html#f33)

Модификаторы `const`

Возвращает количество вкладок.

<a id="entry-86716f127321ee"></a>

### `get_tab_icon(tab_idx: int) → Texture2D`

[tab_container.cpp, строка 904](../source/scene/b799a8e0764327.html#f62)

Модификаторы `const`

Возвращает [Texture2D](type-Texture2D.md) для вкладки с индексом `tab_idx` или `null`, если у вкладки нет [Texture2D](type-Texture2D.md).

<a id="entry-8e668fc4262594"></a>

### `get_tab_icon_max_width(tab_idx: int) → int`

[tab_container.cpp, строка 920](../source/scene/b799a8e0764327.html#f64)

Модификаторы `const`

Возвращает максимально допустимую ширину значка для вкладки с индексом `tab_idx`.

<a id="entry-e4555339d99020"></a>

### `get_tab_idx_at_point(point: Vector2) → int`

[tab_container.cpp, строка 750](../source/scene/b799a8e0764327.html#f43)

Модификаторы `const`

Возвращает индекс вкладки в локальных координатах `point`. Возвращает `-1`, если точка находится за пределами границ элемента управления или если в запрошенной позиции нет вкладки.

<a id="entry-04250f49d4423c"></a>

### `get_tab_idx_from_control(control: Control) → int`

[tab_container.cpp, строка 754](../source/scene/b799a8e0764327.html#f44)

Модификаторы `const`

Возвращает индекс вкладки, привязанной к заданному `control`. Элемент управления должен быть дочерним для [TabContainer](type-TabContainer.md).

<a id="entry-2cdcc6808be2bc"></a>

### `get_tab_metadata(tab_idx: int) → Variant`

[tab_container.cpp, строка 979](../source/scene/b799a8e0764327.html#f70)

Модификаторы `const`

Возвращает значение метаданных, заданное для вкладки с индексом `tab_idx`, используя `set_tab_metadata`. Если ранее метаданные не были заданы, по умолчанию возвращается `null`.

<a id="entry-04ef8e69072ee1"></a>

### `get_tab_title(tab_idx: int) → String`

[tab_container.cpp, строка 874](../source/scene/b799a8e0764327.html#f58)

Модификаторы `const`

Возвращает заголовок вкладки по индексу `tab_idx`. Заголовки вкладок по умолчанию соответствуют имени индексированного дочернего узла, но это можно переопределить с помощью `set_tab_title`.

<a id="entry-143e0cb9d7b7b5"></a>

### `get_tab_tooltip(tab_idx: int) → String`

[tab_container.cpp, строка 882](../source/scene/b799a8e0764327.html#f60)

Модификаторы `const`

Возвращает текст всплывающей подсказки вкладки с индексом `tab_idx`.

<a id="entry-1a8865f7962592"></a>

### `is_tab_disabled(tab_idx: int) → bool`

[tab_container.cpp, строка 944](../source/scene/b799a8e0764327.html#f66)

Модификаторы `const`

Возвращает `true`, если вкладка с индексом `tab_idx` отключена.

<a id="entry-1b6b28f03a8122"></a>

### `is_tab_hidden(tab_idx: int) → bool`

[tab_container.cpp, строка 971](../source/scene/b799a8e0764327.html#f68)

Модификаторы `const`

Возвращает `true`, если вкладка с индексом `tab_idx` скрыта.

<a id="entry-f975d855800c68"></a>

### `select_next_available() → bool`

[tab_container.cpp, строка 713](../source/scene/b799a8e0764327.html#f38)

Выбирает первую доступную вкладку с большим индексом, чем выбранная в данный момент. Возвращает `true`, если выбор вкладки изменился.

<a id="entry-d79d7398a2aaed"></a>

### `select_previous_available() → bool`

[tab_container.cpp, строка 709](../source/scene/b799a8e0764327.html#f37)

Выбирает первую доступную вкладку с индексом ниже текущего выбранного. Возвращает `true`, если выбор вкладки изменился.

<a id="entry-bcd6e3aa8c8cef"></a>

### `set_popup(popup: Node) → void`

[tab_container.cpp, строка 1088](../source/scene/b799a8e0764327.html#f78)

Если установлено на экземпляре узла [Popup](type-Popup.md), в правом верхнем углу [TabContainer](type-TabContainer.md) появляется значок всплывающего меню (установка его на `null` заставит его исчезнуть). Щелчок по нему развернет узел [Popup](type-Popup.md).

<a id="entry-56a1d09104c9af"></a>

### `set_tab_button_icon(tab_idx: int, icon: Texture2D) → void`

[tab_container.cpp, строка 983](../source/scene/b799a8e0764327.html#f71)

Устанавливает значок кнопки из вкладки с индексом `tab_idx`.

<a id="entry-31c2f704828263"></a>

### `set_tab_disabled(tab_idx: int, disabled: bool) → void`

[tab_container.cpp, строка 924](../source/scene/b799a8e0764327.html#f65)

Если `disabled` равен `true`, отключает вкладку с индексом `tab_idx`, делая ее неинтерактивной.

<a id="entry-2a73a103ff098b"></a>

### `set_tab_hidden(tab_idx: int, hidden: bool) → void`

[tab_container.cpp, строка 948](../source/scene/b799a8e0764327.html#f67)

Если `hidden` равен `true`, скрывает вкладку с индексом `tab_idx`, заставляя ее исчезнуть из области вкладок.

<a id="entry-4a934b78ac1380"></a>

### `set_tab_icon(tab_idx: int, icon: Texture2D) → void`

[tab_container.cpp, строка 886](../source/scene/b799a8e0764327.html#f61)

Устанавливает значок для вкладки с индексом `tab_idx`.

<a id="entry-29c25a5446d52a"></a>

### `set_tab_icon_max_width(tab_idx: int, width: int) → void`

[tab_container.cpp, строка 908](../source/scene/b799a8e0764327.html#f63)

Устанавливает максимально допустимую ширину значка для вкладки с индексом `tab_idx`. Это ограничение применяется поверх размера значка по умолчанию и поверх `icon_max_width`. Высота регулируется в соответствии с соотношением значка.

<a id="entry-23163790e811b8"></a>

### `set_tab_metadata(tab_idx: int, metadata: Variant) → void`

[tab_container.cpp, строка 975](../source/scene/b799a8e0764327.html#f69)

Устанавливает значение метаданных для вкладки с индексом `tab_idx`, которое можно получить позже с помощью `get_tab_metadata`.

<a id="entry-89aaf4d4581341"></a>

### `set_tab_title(tab_idx: int, title: String) → void`

[tab_container.cpp, строка 848](../source/scene/b799a8e0764327.html#f57)

Устанавливает пользовательский заголовок для вкладки с индексом `tab_idx` (заголовки вкладок по умолчанию соответствуют имени индексированного дочернего узла). Установите его обратно к имени дочернего узла, чтобы снова сделать вкладку по умолчанию.

<a id="entry-70be3ca2c99d9d"></a>

### `set_tab_tooltip(tab_idx: int, tooltip: String) → void`

[tab_container.cpp, строка 878](../source/scene/b799a8e0764327.html#f59)

Устанавливает пользовательский текст подсказки для вкладки с индексом `tab_idx`.
**Примечание:** По умолчанию, если `tooltip` пуст и текст вкладки обрезан (не все символы помещаются во вкладку), заголовок будет отображаться как подсказка. Чтобы скрыть подсказку, назначьте `" "` в качестве текста `tooltip`.

## Свойства

<a id="entry-119e18ea316755"></a>

### `all_tabs_in_front`

Тип `bool` · Запись `set_all_tabs_in_front` · Чтение `is_all_tabs_in_front`

Это ничего не делает.

**deprecated** Из-за внутренних изменений это больше ничего не делает, так как они всегда на переднем плане.

<a id="entry-73491bde82b2b4"></a>

### `clip_tabs`

Тип `bool` · Запись `set_clip_tabs` · Чтение `get_clip_tabs` · По умолчанию `true`

Если `true`, вкладки, выходящие за пределы ширины этого узла, будут скрыты, отображая вместо этого две кнопки навигации. В противном случае минимальный размер этого узла обновляется так, чтобы все вкладки были видны.

<a id="entry-31e0da4323080f"></a>

### `current_tab`

Тип `int` · Запись `set_current_tab` · Чтение `get_current_tab` · По умолчанию `-1`

Текущий индекс вкладки. При установке свойство `visible` узла [Control](type-Control.md) этого индекса устанавливается в `true`, а все остальные устанавливаются в `false`.
Значение `-1` означает, что вкладка не выбрана.

<a id="entry-acc0052ce60cff"></a>

### `deselect_enabled`

Тип `bool` · Запись `set_deselect_enabled` · Чтение `get_deselect_enabled` · По умолчанию `false`

Если `true`, все вкладки можно отменить, чтобы не было выбрано ни одной вкладки. Щелкните `current_tab`, чтобы отменить его выбор.
Если не выбрано ни одной вкладки, будет отображаться только заголовок вкладки.

<a id="entry-82d1297f7e2696"></a>

### `drag_to_rearrange_enabled`

Тип `bool` · Запись `set_drag_to_rearrange_enabled` · Чтение `get_drag_to_rearrange_enabled` · По умолчанию `false`

Если `true`, вкладки можно переставлять перетаскиванием мыши.

<a id="entry-4bee6b50b1abaa"></a>

### `switch_on_drag_hover`

Тип `bool` · Запись `set_switch_on_drag_hover` · Чтение `get_switch_on_drag_hover` · По умолчанию `true`

Если `true`, то при наведении курсора на вкладку во время перетаскивания элемента произойдет переключение на эту вкладку. При наведении курсора на другую вкладку для изменения ее порядка это не сработает.

<a id="entry-8cdefc8cf4e8f9"></a>

### `tab_alignment`

Тип `int` · Запись `set_tab_alignment` · Чтение `get_tab_alignment` · Перечисление `TabBar.AlignmentMode` · По умолчанию `0`

Позиция, в которой будут размещены вкладки.

<a id="entry-416bac81062e87"></a>

### `tab_focus_mode`

Тип `int` · Запись `set_tab_focus_mode` · Чтение `get_tab_focus_mode` · Перечисление `Control.FocusMode` · По умолчанию `2`

Режим доступа к фокусу для внутреннего узла [TabBar](type-TabBar.md).

<a id="entry-a398d728b1e979"></a>

### `tab_{index}/disabled`

Тип `bool` · По умолчанию `false`

Если `true`, вкладка с `index` отключена.
**Примечание:** `index` находится в диапазоне `0 .. get_tab_count() - 1`.

<a id="entry-ab7b703d7827fe"></a>

### `tab_{index}/hidden`

Тип `bool` · По умолчанию `false`

Если `true`, вкладка с `index` скрыта.
**Примечание:** `index` находится в диапазоне `0 .. get_tab_count() - 1`.

<a id="entry-ac57ef987d4b0b"></a>

### `tab_{index}/icon`

Тип `Texture2D`

Текст заголовка вкладки с `index`.
**Примечание:** `index` находится в диапазоне `0 .. get_tab_count() - 1`.

<a id="entry-44a1f64d19584f"></a>

### `tab_{index}/title`

Тип `String` · По умолчанию `""`

Текст всплывающей подсказки для вкладки с `index`.
**Примечание:** `index` находится в диапазоне `0 .. get_tab_count() - 1`.

<a id="entry-f08f0b4bf2957e"></a>

### `tabs_position`

Тип `int` · Запись `set_tabs_position` · Чтение `get_tabs_position` · Перечисление `TabContainer.TabPosition` · По умолчанию `0`

Горизонтальное выравнивание вкладок.

<a id="entry-2c24e8a55de24d"></a>

### `tabs_rearrange_group`

Тип `int` · Запись `set_tabs_rearrange_group` · Чтение `get_tabs_rearrange_group` · По умолчанию `-1`

[TabContainer](type-TabContainer.md) с одинаковым идентификатором группы перестановки позволят перетаскивать вкладки между ними. Включите перетаскивание с помощью `drag_to_rearrange_enabled`.
Установка этого значения в `-1` отключит перестановку между [TabContainer](type-TabContainer.md).

<a id="entry-1f672b65ccb63d"></a>

### `tabs_visible`

Тип `bool` · Запись `set_tabs_visible` · Чтение `are_tabs_visible` · По умолчанию `true`

Если `true`, вкладки видны. Если `false`, содержимое и заголовки вкладок скрыты.

<a id="entry-3dda595ea47086"></a>

### `use_hidden_tabs_for_min_size`

Тип `bool` · Запись `set_use_hidden_tabs_for_min_size` · Чтение `get_use_hidden_tabs_for_min_size` · По умолчанию `false`

Если `true`, то для скрытых дочерних узлов [Control](type-Control.md) в общем размере учитывается их минимальный размер, а не только текущий видимый размер.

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

<a id="entry-d1083dd6a8371f"></a>

### `icon_max_width`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Максимально допустимая ширина значка вкладки. Это ограничение применяется поверх размера значка по умолчанию, но до значения, установленного с помощью `TabBar.set_tab_icon_max_width`. Высота регулируется в соответствии с соотношением значка.

<a id="entry-2edf71452b7a76"></a>

### `icon_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Пробел между названием вкладки и ее значком.

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста вкладки.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* больше значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-d0fdf5dc3ce110"></a>

### `side_margin`

Категория темы `constant` · Тип `int` · По умолчанию `8`

Пространство слева или справа от панели вкладок, в соответствии с текущим `tab_alignment`.
Отступ игнорируется с `TabBar.ALIGNMENT_RIGHT`, если вкладки обрезаны (см. `clip_tabs`) или установлено всплывающее окно (см. `set_popup`). Отступ всегда игнорируется с `TabBar.ALIGNMENT_CENTER`.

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

<a id="entry-009ff8d4c41d3c"></a>

### `menu`

Категория темы `icon` · Тип `Texture2D`

Значок для кнопки меню (см. `set_popup`).

<a id="entry-e781f80f27090e"></a>

### `menu_highlight`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки меню (см. `set_popup`) при наведении на нее курсора.

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

Стиль заливки фона.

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

Стиль текущей вкладки, на которую наведен курсор.
**Примечание:** Этот стиль будет отрисован с той же шириной, что и `tab_unselected` как минимум.

<a id="entry-7312d7b2c22ea6"></a>

### `tab_selected`

Категория темы `style` · Тип `StyleBox`

Стиль текущей выбранной вкладки.

<a id="entry-c9b75aeca47ffb"></a>

### `tab_unselected`

Категория темы `style` · Тип `StyleBox`

Стиль остальных, невыбранных вкладок.

<a id="entry-3dfcb4fe5bc345"></a>

### `tabbar_background`

Категория темы `style` · Тип `StyleBox`

Стиль фоновой заливки области [TabBar](type-TabBar.md).

## Сигналы

<a id="entry-ae2b78ed5e471d"></a>

### `active_tab_rearranged(idx_to: int)`

Выдается, когда активная вкладка перестраивается с помощью перетаскивания мышью. См. `drag_to_rearrange_enabled`.

<a id="entry-48e54feb594c93"></a>

### `pre_popup_pressed()`

Вызывается при нажатии кнопки [Popup](type-Popup.md) в [TabContainer](type-TabContainer.md). Подробности см. в `set_popup`.

<a id="entry-c6ea8788509224"></a>

### `tab_button_pressed(tab: int)`

Вызывается, когда пользователь нажимает на значок кнопки на этой вкладке.

<a id="entry-5e9b379b9853c3"></a>

### `tab_changed(tab: int)`

Возникает при переключении на другую вкладку.

<a id="entry-91125eb57040d6"></a>

### `tab_clicked(tab: int)`

Выдается при нажатии на вкладку, даже если это текущая вкладка.

<a id="entry-ee9391529ade7b"></a>

### `tab_hovered(tab: int)`

Выдается при наведении указателя мыши на вкладку.

<a id="entry-eff6cef43828a5"></a>

### `tab_selected(tab: int)`

Испускается при выборе вкладки с помощью щелчка, направленного ввода или скрипта, даже если это текущая вкладка.

## Константы и перечисления

<a id="entry-557bdd62ccae45"></a>

### `POSITION_TOP`

Значение `0` · Перечисление `TabPosition`

Размещает панель вкладок вверху.

<a id="entry-73f9ccfd6fa1a5"></a>

### `POSITION_BOTTOM`

Значение `1` · Перечисление `TabPosition`

Размещает панель вкладок внизу. [StyleBox](type-StyleBox.md) панели вкладок будет перевернут по вертикали.

<a id="entry-29268cf79181f6"></a>

### `POSITION_MAX`

Значение `2` · Перечисление `TabPosition`

Представляет размер перечисления `TabPosition`.

## Дополнительные методы в дампе Windows

<a id="entry-03212a8a69a3e0"></a>

### `set_current_tab(tab_idx: int) → void`

[tab_container.cpp, строка 692](../source/scene/b799a8e0764327.html#f34)

Записывает значение свойства `current_tab`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ce7c3590ae78fe"></a>

### `get_current_tab() → int`

[tab_container.cpp, строка 701](../source/scene/b799a8e0764327.html#f35)

Возвращает значение свойства `current_tab`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-28b36e570bfe26"></a>

### `set_tab_alignment(alignment: enum::TabBar.AlignmentMode) → void`

[tab_container.cpp, строка 774](../source/scene/b799a8e0764327.html#f45)

Записывает значение свойства `tab_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d90603b0327a55"></a>

### `get_tab_alignment() → enum::TabBar.AlignmentMode`

[tab_container.cpp, строка 783](../source/scene/b799a8e0764327.html#f46)

Возвращает значение свойства `tab_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e9fbe1d09a013f"></a>

### `set_tabs_position(tabs_position: enum::TabContainer.TabPosition) → void`

[tab_container.cpp, строка 787](../source/scene/b799a8e0764327.html#f47)

Записывает значение свойства `tabs_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ec31907be3c23c"></a>

### `get_tabs_position() → enum::TabContainer.TabPosition`

[tab_container.cpp, строка 800](../source/scene/b799a8e0764327.html#f48)

Возвращает значение свойства `tabs_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b91961c986d8a2"></a>

### `set_clip_tabs(clip_tabs: bool) → void`

[tab_container.cpp, строка 812](../source/scene/b799a8e0764327.html#f51)

Записывает значение свойства `clip_tabs`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9a729212ec1a3d"></a>

### `get_clip_tabs() → bool`

[tab_container.cpp, строка 816](../source/scene/b799a8e0764327.html#f52)

Возвращает значение свойства `clip_tabs`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b1cf06c0f47d36"></a>

### `set_tabs_visible(visible: bool) → void`

[tab_container.cpp, строка 820](../source/scene/b799a8e0764327.html#f53)

Записывает значение свойства `tabs_visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f8764d30a23ba0"></a>

### `are_tabs_visible() → bool`

[tab_container.cpp, строка 832](../source/scene/b799a8e0764327.html#f54)

Возвращает значение свойства `tabs_visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8c2a7bf2522514"></a>

### `set_all_tabs_in_front(is_front: bool) → void`

[tab_container.cpp, строка 837](../source/scene/b799a8e0764327.html#f55)

Записывает значение свойства `all_tabs_in_front`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6301f669531901"></a>

### `is_all_tabs_in_front() → bool`

[tab_container.cpp, строка 843](../source/scene/b799a8e0764327.html#f56)

Возвращает значение свойства `all_tabs_in_front`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb3ab31a55e565"></a>

### `set_switch_on_drag_hover(enabled: bool) → void`

[tab_container.cpp, строка 1140](../source/scene/b799a8e0764327.html#f80)

Записывает значение свойства `switch_on_drag_hover`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-da359a08c7e596"></a>

### `get_switch_on_drag_hover() → bool`

[tab_container.cpp, строка 1144](../source/scene/b799a8e0764327.html#f81)

Возвращает значение свойства `switch_on_drag_hover`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79e7e78370ecd9"></a>

### `set_drag_to_rearrange_enabled(enabled: bool) → void`

[tab_container.cpp, строка 1148](../source/scene/b799a8e0764327.html#f82)

Записывает значение свойства `drag_to_rearrange_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b29999cb3735a2"></a>

### `get_drag_to_rearrange_enabled() → bool`

[tab_container.cpp, строка 1152](../source/scene/b799a8e0764327.html#f83)

Возвращает значение свойства `drag_to_rearrange_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-234d8d64b06bca"></a>

### `set_tabs_rearrange_group(group_id: int) → void`

[tab_container.cpp, строка 1156](../source/scene/b799a8e0764327.html#f84)

Записывает значение свойства `tabs_rearrange_group`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ef7b0ec7070635"></a>

### `get_tabs_rearrange_group() → int`

[tab_container.cpp, строка 1160](../source/scene/b799a8e0764327.html#f85)

Возвращает значение свойства `tabs_rearrange_group`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0549601a1e0b7b"></a>

### `set_use_hidden_tabs_for_min_size(enabled: bool) → void`

[tab_container.cpp, строка 1164](../source/scene/b799a8e0764327.html#f86)

Записывает значение свойства `use_hidden_tabs_for_min_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a224449f77fbc"></a>

### `get_use_hidden_tabs_for_min_size() → bool`

[tab_container.cpp, строка 1174](../source/scene/b799a8e0764327.html#f87)

Возвращает значение свойства `use_hidden_tabs_for_min_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cc615e9990a60e"></a>

### `set_tab_focus_mode(focus_mode: enum::Control.FocusMode) → void`

[tab_container.cpp, строка 804](../source/scene/b799a8e0764327.html#f49)

Записывает значение свойства `tab_focus_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bd5649c29db69a"></a>

### `get_tab_focus_mode() → enum::Control.FocusMode`

[tab_container.cpp, строка 808](../source/scene/b799a8e0764327.html#f50)

Возвращает значение свойства `tab_focus_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-00d973da0ad366"></a>

### `set_deselect_enabled(enabled: bool) → void`

[tab_container.cpp, строка 717](../source/scene/b799a8e0764327.html#f39)

Записывает значение свойства `deselect_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea24d471fd3bbc"></a>

### `get_deselect_enabled() → bool`

[tab_container.cpp, строка 721](../source/scene/b799a8e0764327.html#f40)

Возвращает значение свойства `deselect_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/tab_container.cpp](../source/scene/b799a8e0764327.html)
- [scene/gui/tab_container.h](../source/scene/7d6782ac3d9f8e.html)
