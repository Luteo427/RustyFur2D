# GraphNode

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GraphElement](type-GraphElement.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GraphNode.xml)

Контейнер с портами подключения, представляющий узел в [GraphEdit](type-GraphEdit.md).

[GraphNode](type-GraphNode.md) позволяет создавать узлы для графика [GraphEdit](type-GraphEdit.md) с настраиваемым содержимым на основе его дочерних элементов управления. [GraphNode](type-GraphNode.md) является производным от [Container](type-Container.md) и отвечает за размещение своих дочерних элементов на экране. Это работает аналогично [VBoxContainer](type-VBoxContainer.md). Дочерние элементы, в свою очередь, предоставляют [GraphNode](type-GraphNode.md) так называемые слоты, каждый из которых может иметь порт подключения с любой стороны.
Каждый слот [GraphNode](type-GraphNode.md) определяется своим индексом и может предоставлять узлу до двух портов: один слева и один справа. По соглашению левый порт также называется **входным портом**, а правый порт называется **выходным портом**. Каждый порт можно включить и настроить индивидуально, используя разные типы и цвета. Тип — это произвольное значение, которое вы можете определить, используя собственные соображения. Родительский [GraphEdit](type-GraphEdit.md) будет получать эту информацию при каждом запросе на подключение и отключение.
Слоты можно настроить в доке инспектора, как только вы добавите хотя бы один дочерний [Control](type-Control.md). Свойства сгруппированы по индексу каждого слота в разделе «Slot».
**Примечание:** Хотя GraphNode настроен с использованием слотов и индексов слотов, соединения устанавливаются между портами, которые включены. Из-за этого [GraphEdit](type-GraphEdit.md) использует индекс порта, а не индекс слота. Вы можете использовать `get_input_port_slot` и `get_output_port_slot`, чтобы получить индекс слота из индекса порта.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-04cc2d906ed7d1"></a>

### `_draw_port(slot_index: int, position: Vector2i, left: bool, color: Color) → void`

Модификаторы `virtual`

Вызывается при рисовании порта GraphNode. Аргументы выбирают слот, входную или выходную сторону, позицию и цвет.

<a id="entry-e67fb14ff93097"></a>

### `clear_all_slots() → void`

[graph_node.cpp, строка 765](../source/scene/072f5bd5451588.html#f11)

Отключает все слоты GraphNode. Это удалит все порты ввода/вывода из GraphNode.

<a id="entry-3593d8bf639ac2"></a>

### `clear_slot(slot_index: int) → void`

[graph_node.cpp, строка 757](../source/scene/072f5bd5451588.html#f10)

Отключает слот с заданным `slot_index`. Это удалит соответствующий входной и выходной порт из GraphNode.

<a id="entry-c7ff82ab63092b"></a>

### `get_input_port_color(port_idx: int) → Color`

[graph_node.cpp, строка 1128](../source/scene/072f5bd5451588.html#f44)

Возвращает [Color](type-Color.md) входного порта с заданным `port_idx`.

<a id="entry-e025e92d660987"></a>

### `get_input_port_count() → int`

[graph_node.cpp, строка 1093](../source/scene/072f5bd5451588.html#f40)

Возвращает количество слотов с включенным входным портом.

<a id="entry-22fc297e08009e"></a>

### `get_input_port_position(port_idx: int) → Vector2`

[graph_node.cpp, строка 1109](../source/scene/072f5bd5451588.html#f42)

Возвращает позицию входного порта с заданным `port_idx`.

<a id="entry-9a6fbc34ccc26b"></a>

### `get_input_port_slot(port_idx: int) → int`

[graph_node.cpp, строка 1137](../source/scene/072f5bd5451588.html#f45)

Возвращает соответствующий индекс слота входного порта с заданным `port_idx`.

<a id="entry-18404e1bc05b16"></a>

### `get_input_port_type(port_idx: int) → int`

[graph_node.cpp, строка 1119](../source/scene/072f5bd5451588.html#f43)

Возвращает тип входного порта с заданным `port_idx`.

<a id="entry-c5a554d33b0577"></a>

### `get_output_port_color(port_idx: int) → Color`

[graph_node.cpp, строка 1165](../source/scene/072f5bd5451588.html#f48)

Возвращает [Color](type-Color.md) выходного порта с заданным `port_idx`.

<a id="entry-2b8d952b234334"></a>

### `get_output_port_count() → int`

[graph_node.cpp, строка 1101](../source/scene/072f5bd5451588.html#f41)

Возвращает количество слотов с включенным выходным портом.

<a id="entry-4c0ae432b449bd"></a>

### `get_output_port_position(port_idx: int) → Vector2`

[graph_node.cpp, строка 1146](../source/scene/072f5bd5451588.html#f46)

Возвращает позицию выходного порта с заданным `port_idx`.

<a id="entry-37eaffce82bb85"></a>

### `get_output_port_slot(port_idx: int) → int`

[graph_node.cpp, строка 1174](../source/scene/072f5bd5451588.html#f49)

Возвращает соответствующий индекс слота выходного порта с заданным `port_idx`.

<a id="entry-4b7aca3b6de34c"></a>

### `get_output_port_type(port_idx: int) → int`

[graph_node.cpp, строка 1156](../source/scene/072f5bd5451588.html#f47)

Возвращает тип выходного порта с заданным `port_idx`.

<a id="entry-b3cbeca0beb778"></a>

### `get_slot_color_left(slot_index: int) → Color`

[graph_node.cpp, строка 833](../source/scene/072f5bd5451588.html#f17)

Модификаторы `const`

Возвращает левый (входной) [Color](type-Color.md) слота с заданным `slot_index`.

<a id="entry-af93c508ee73f5"></a>

### `get_slot_color_right(slot_index: int) → Color`

[graph_node.cpp, строка 934](../source/scene/072f5bd5451588.html#f27)

Модификаторы `const`

Возвращает правый (выходной) [Color](type-Color.md) слота с заданным `slot_index`.

<a id="entry-ea35cd30e143c0"></a>

### `get_slot_custom_icon_left(slot_index: int) → Texture2D`

[graph_node.cpp, строка 854](../source/scene/072f5bd5451588.html#f19)

Модификаторы `const`

Возвращает левую (входную) пользовательскую [Texture2D](type-Texture2D.md) слота с заданным `slot_index`.

<a id="entry-a1b6ea8ae5f173"></a>

### `get_slot_custom_icon_right(slot_index: int) → Texture2D`

[graph_node.cpp, строка 955](../source/scene/072f5bd5451588.html#f29)

Модификаторы `const`

Возвращает правую (выходную) пользовательскую [Texture2D](type-Texture2D.md) слота с заданным `slot_index`.

<a id="entry-495b497bed96c9"></a>

### `get_slot_metadata_left(slot_index: int) → Variant`

[graph_node.cpp, строка 866](../source/scene/072f5bd5451588.html#f21)

Модификаторы `const`

Возвращает левые (входные) метаданные слота с заданным `slot_index`.

<a id="entry-580c8251054322"></a>

### `get_slot_metadata_right(slot_index: int) → Variant`

[graph_node.cpp, строка 967](../source/scene/072f5bd5451588.html#f31)

Модификаторы `const`

Возвращает правильные (выходные) метаданные слота с заданным `slot_index`.

<a id="entry-b70329a6770311"></a>

### `get_slot_type_left(slot_index: int) → int`

[graph_node.cpp, строка 812](../source/scene/072f5bd5451588.html#f15)

Модификаторы `const`

Возвращает левый (входной) тип слота с заданным `slot_index`.

<a id="entry-49318a9d95ae2f"></a>

### `get_slot_type_right(slot_index: int) → int`

[graph_node.cpp, строка 913](../source/scene/072f5bd5451588.html#f25)

Модификаторы `const`

Возвращает правильный (выходной) тип слота с заданным `slot_index`.

<a id="entry-84cd00ca85faaa"></a>

### `get_titlebar_hbox() → HBoxContainer`

[graph_node.cpp, строка 1217](../source/scene/072f5bd5451588.html#f53)

Возвращает [HBoxContainer](type-HBoxContainer.md), используемый для заголовка, содержащий только [Label](type-Label.md) для отображения заголовка по умолчанию. Это можно использовать для добавления пользовательских элементов управления в заголовок, например, кнопок выбора или закрытия.

<a id="entry-f88ed7a73c42f1"></a>

### `is_slot_draw_stylebox(slot_index: int) → bool`

[graph_node.cpp, строка 975](../source/scene/072f5bd5451588.html#f32)

Модификаторы `const`

Возвращает `true`, если отрисовывается фон [StyleBox](type-StyleBox.md) слота с заданным `slot_index`.

<a id="entry-0ef4bbcc504fc7"></a>

### `is_slot_enabled_left(slot_index: int) → bool`

[graph_node.cpp, строка 773](../source/scene/072f5bd5451588.html#f12)

Модификаторы `const`

Возвращает `true`, если включена левая (входная) сторона слота с заданным `slot_index`.

<a id="entry-70cde48eb9110b"></a>

### `is_slot_enabled_right(slot_index: int) → bool`

[graph_node.cpp, строка 874](../source/scene/072f5bd5451588.html#f22)

Модификаторы `const`

Возвращает `true`, если правая (выходная) сторона слота с заданным `slot_index` включена.

<a id="entry-952a9fc8b8a1c4"></a>

### `set_slot(slot_index: int, enable_left_port: bool, type_left: int, color_left: Color, enable_right_port: bool, type_right: int, color_right: Color, custom_icon_left: Texture2D = null, custom_icon_right: Texture2D = null, draw_stylebox: bool = true) → void`

[graph_node.cpp, строка 728](../source/scene/072f5bd5451588.html#f9)

Устанавливает свойства слота с заданным `slot_index`.
Если `enable_left_port`/`enable_right_port` равно `true`, появится порт, и слот можно будет подключить с этой стороны.
С `type_left`/`type_right` каждому порту можно назначить произвольный тип. Два порта можно подключить, если они имеют один и тот же тип или если соединение между их типами разрешено в родительском [GraphEdit](type-GraphEdit.md) (см. `GraphEdit.add_valid_connection_type`). Помните, что [GraphEdit](type-GraphEdit.md) имеет последнее слово в принятии соединения. Совместимость типов просто позволяет испускать сигнал `GraphEdit.connection_request`.
Порты можно дополнительно настраивать с помощью `color_left`/`color_right` и `custom_icon_left`/`custom_icon_right`. Параметр цвета добавляет оттенок к значку. Пользовательский значок может использоваться для переопределения точки порта по умолчанию.
Кроме того, `draw_stylebox` может использоваться для включения или отключения рисования фонового stylebox для каждого слота. См. `slot`.
Отдельные свойства также можно задать с помощью одного из методов `set_slot_*`.
**Примечание:** Этот метод задает только свойства слота. Чтобы создать сам слот, добавьте дочерний элемент, полученный от [Control](type-Control.md), к GraphNode.

<a id="entry-63fe59e3d184df"></a>

### `set_slot_color_left(slot_index: int, color: Color) → void`

[graph_node.cpp, строка 819](../source/scene/072f5bd5451588.html#f16)

Устанавливает [Color](type-Color.md) левой (входной) стороны слота с заданным `slot_index` на `color`.

<a id="entry-ae0984b4b24e22"></a>

### `set_slot_color_right(slot_index: int, color: Color) → void`

[graph_node.cpp, строка 920](../source/scene/072f5bd5451588.html#f26)

Устанавливает [Color](type-Color.md) правой (выходной) стороны слота с заданным `slot_index` на `color`.

<a id="entry-3c4942f73228ac"></a>

### `set_slot_custom_icon_left(slot_index: int, custom_icon: Texture2D) → void`

[graph_node.cpp, строка 840](../source/scene/072f5bd5451588.html#f18)

Устанавливает пользовательскую [Texture2D](type-Texture2D.md) левой (входной) стороны слота с заданным `slot_index` на `custom_icon`.

<a id="entry-7577ecfc03021f"></a>

### `set_slot_custom_icon_right(slot_index: int, custom_icon: Texture2D) → void`

[graph_node.cpp, строка 941](../source/scene/072f5bd5451588.html#f28)

Устанавливает пользовательскую [Texture2D](type-Texture2D.md) правой (выходной) стороны слота с заданным `slot_index` на `custom_icon`.

<a id="entry-82cbe0c4a1cc7a"></a>

### `set_slot_draw_stylebox(slot_index: int, enable: bool) → void`

[graph_node.cpp, строка 982](../source/scene/072f5bd5451588.html#f33)

Переключает фон [StyleBox](type-StyleBox.md) слота с заданным `slot_index`.

<a id="entry-db9b1ac0b7fbf4"></a>

### `set_slot_enabled_left(slot_index: int, enable: bool) → void`

[graph_node.cpp, строка 780](../source/scene/072f5bd5451588.html#f13)

Переключает левую (входную) сторону слота с заданным `slot_index`. Если `enable` равен `true`, порт появится на левой стороне, и слот можно будет подключить с этой стороны.

<a id="entry-140084fa16b87a"></a>

### `set_slot_enabled_right(slot_index: int, enable: bool) → void`

[graph_node.cpp, строка 881](../source/scene/072f5bd5451588.html#f23)

Переключает правую (выходную) сторону слота с заданным `slot_index`. Если `enable` равен `true`, порт появится на правой стороне, и слот можно будет подключить с этой стороны.

<a id="entry-41235c90cf85b5"></a>

### `set_slot_metadata_left(slot_index: int, value: Variant) → void`

[graph_node.cpp, строка 861](../source/scene/072f5bd5451588.html#f20)

Устанавливает пользовательские метаданные для левой (входной) стороны слота с заданным значением `slot_index` равным `value`.

<a id="entry-756590539d3321"></a>

### `set_slot_metadata_right(slot_index: int, value: Variant) → void`

[graph_node.cpp, строка 962](../source/scene/072f5bd5451588.html#f30)

Устанавливает пользовательские метаданные для правой (выходной) стороны слота с заданным значением `slot_index` равным `value`.

<a id="entry-27e99b9ae03d24"></a>

### `set_slot_type_left(slot_index: int, type: int) → void`

[graph_node.cpp, строка 796](../source/scene/072f5bd5451588.html#f14)

Устанавливает левый (входной) тип слота с заданным `slot_index` на `type`. Если значение отрицательное, все соединения будут запрещены для создания через пользовательский ввод.

<a id="entry-ac66ed1e207a7e"></a>

### `set_slot_type_right(slot_index: int, type: int) → void`

[graph_node.cpp, строка 897](../source/scene/072f5bd5451588.html#f24)

Устанавливает правильный (выходной) тип слота с заданным `slot_index` на `type`. Если значение отрицательное, все соединения будут запрещены для создания через пользовательский ввод.

## Свойства

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `3`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для GraphNode.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-b180713da313fa"></a>

### `ignore_invalid_connection_type`

Тип `bool` · Запись `set_ignore_invalid_connection_type` · Чтение `is_ignoring_valid_connection_type` · По умолчанию `false`

Если `true`, вы можете подключить порты с разными типами, даже если подключение не было явно разрешено в родительском [GraphEdit](type-GraphEdit.md).

<a id="entry-ae32592b096a0c"></a>

### `mouse_filter`

Тип `int` · Запись `set_mouse_filter` · Чтение `get_mouse_filter` · Переопределяет `Control` · Перечисление `Control.MouseFilter` · По умолчанию `0`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для GraphNode.

Определяет, какие элементы управления смогут получать события ввода с помощью кнопки мыши через `_gui_input` и сигналы `mouse_entered` и `mouse_exited`. Также определяет, как эти события должны распространяться. См. константы, чтобы узнать, что делает каждая из них. Используйте `get_mouse_filter_with_override`, чтобы определить, может ли элемент управления получать ввод с помощью мыши, поскольку `mouse_behavior_recursive` также влияет на него.

<a id="entry-ad80e96dbaf0e6"></a>

### `slots_focus_mode`

Тип `int` · Запись `set_slots_focus_mode` · Чтение `get_slots_focus_mode` · Перечисление `Control.FocusMode` · По умолчанию `3`

Определяет, как можно фокусировать слоты подключения.
- Если установлено значение `Control.FOCUS_CLICK`, соединения можно устанавливать только с помощью мыши.
- Если установлено значение `Control.FOCUS_ALL`, слоты также можно фокусировать с помощью действий ввода `ProjectSettings.input/ui_up` и `ProjectSettings.input/ui_down`, а также подключать с помощью действий ввода `ProjectSettings.input/ui_left` и `ProjectSettings.input/ui_right`.
- Если установлено значение `Control.FOCUS_ACCESSIBILITY`, действия ввода слотов доступны только при активном средстве чтения с экрана.

<a id="entry-bec99cf984c07b"></a>

### `title`

Тип `String` · Запись `set_title` · Чтение `get_title` · По умолчанию `""`

Текст, отображаемый в строке заголовка GraphNode.

## Элементы темы

<a id="entry-9b2fcd796ade4f"></a>

### `resizer_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

Цветовая модуляция, примененная к значку изменения размера.

<a id="entry-f59beb9c3763a1"></a>

### `port_h_offset`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Горизонтальное смещение портов.

<a id="entry-5e5e1e44c54883"></a>

### `separation`

Категория темы `constant` · Тип `int` · По умолчанию `2`

Вертикальное расстояние между портами.

<a id="entry-b26c4623ee7e4e"></a>

### `port`

Категория темы `icon` · Тип `Texture2D`

Значок, используемый для обозначения портов.

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

Фон по умолчанию для области слота [GraphNode](type-GraphNode.md).

<a id="entry-21344d354eaab8"></a>

### `panel_focus`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется, когда [GraphNode](type-GraphNode.md) находится в фокусе (при использовании со вспомогательными приложениями).

<a id="entry-729f395d348693"></a>

### `panel_selected`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md), используемый для области слота при выборе.

<a id="entry-7871152b626479"></a>

### `slot`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md), используемый для каждого слота [GraphNode](type-GraphNode.md).

<a id="entry-4309236c226c76"></a>

### `slot_selected`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется, когда слот находится в фокусе (при использовании со вспомогательными приложениями).

<a id="entry-3c98bb5a225610"></a>

### `titlebar`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md), используемый для заголовка [GraphNode](type-GraphNode.md).

<a id="entry-51367ea1aa6f0b"></a>

### `titlebar_selected`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md), используемый для заголовка [GraphNode](type-GraphNode.md), когда он выбран.

## Сигналы

<a id="entry-14aef21a3617f9"></a>

### `slot_sizes_changed()`

Генерируется, когда размер любого слота мог измениться.

<a id="entry-9869a8b8d4ea84"></a>

### `slot_updated(slot_index: int)`

Генерируется при обновлении любого слота GraphNode.

## Дополнительные методы в дампе Windows

<a id="entry-7efff8fb9d0e4d"></a>

### `set_title(title: String) → void`

[graph_node.cpp, строка 1202](../source/scene/072f5bd5451588.html#f51)

Записывает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6c759ba4d234c"></a>

### `get_title() → String`

[graph_node.cpp, строка 1213](../source/scene/072f5bd5451588.html#f52)

Возвращает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-58b9bd2d470337"></a>

### `set_ignore_invalid_connection_type(ignore: bool) → void`

[graph_node.cpp, строка 992](../source/scene/072f5bd5451588.html#f34)

Записывает значение свойства `ignore_invalid_connection_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0df8e6bc6e7d04"></a>

### `is_ignoring_valid_connection_type() → bool`

[graph_node.cpp, строка 996](../source/scene/072f5bd5451588.html#f35)

Возвращает значение свойства `ignore_invalid_connection_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a283021d136fac"></a>

### `set_slots_focus_mode(focus_mode: enum::Control.FocusMode) → void`

[graph_node.cpp, строка 1250](../source/scene/072f5bd5451588.html#f57)

Записывает значение свойства `slots_focus_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20eefe56b31c57"></a>

### `get_slots_focus_mode() → enum::Control.FocusMode`

[graph_node.cpp, строка 1263](../source/scene/072f5bd5451588.html#f58)

Возвращает значение свойства `slots_focus_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/graph_node.cpp](../source/scene/072f5bd5451588.html)
