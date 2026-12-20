# GraphFrame

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GraphElement](type-GraphElement.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GraphFrame.xml)

GraphFrame — это специальный [GraphElement](type-GraphElement.md), который можно использовать для организации других [GraphElement](type-GraphElement.md) внутри [GraphEdit](type-GraphEdit.md).

GraphFrame — это специальный [GraphElement](type-GraphElement.md), к которому могут быть присоединены другие [GraphElement](type-GraphElement.md). Его можно настроить на автоматическое изменение размера, чтобы охватить все присоединенные [GraphElement](type-GraphElement.md). Если рамка перемещена, все присоединенные [GraphElement](type-GraphElement.md) внутри нее также будут перемещены.
GraphFrame всегда хранится за слоем соединений, а другие [GraphElement](type-GraphElement.md) — внутри [GraphEdit](type-GraphEdit.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-84cd00ca85faaa"></a>

### `get_titlebar_hbox() → HBoxContainer`

[graph_frame.cpp, строка 266](../source/scene/8bfab82aae301e.html#f12)

Возвращает [HBoxContainer](type-HBoxContainer.md), используемый для строки заголовка, содержащий только [Label](type-Label.md) для отображения заголовка по умолчанию.
Это можно использовать для добавления пользовательских элементов управления в строку заголовка, таких как кнопки выбора или закрытия.

## Свойства

<a id="entry-4f156dc780f236"></a>

### `autoshrink_enabled`

Тип `bool` · Запись `set_autoshrink_enabled` · Чтение `is_autoshrink_enabled` · По умолчанию `true`

Если `true`, прямоугольник рамки будет автоматически скорректирован так, чтобы охватить все прикрепленные [GraphElement](type-GraphElement.md).

<a id="entry-3eb8024a3242b8"></a>

### `autoshrink_margin`

Тип `int` · Запись `set_autoshrink_margin` · Чтение `get_autoshrink_margin` · По умолчанию `40`

Поле вокруг присоединенных узлов, которое используется для расчета размера фрейма, когда `autoshrink_enabled` имеет значение `true`.

<a id="entry-24e87561b4e56e"></a>

### `drag_margin`

Тип `int` · Запись `set_drag_margin` · Чтение `get_drag_margin` · По умолчанию `16`

Поле внутри рамки, которое можно использовать для перетаскивания рамки.

<a id="entry-ae32592b096a0c"></a>

### `mouse_filter`

Тип `int` · Запись `set_mouse_filter` · Чтение `get_mouse_filter` · Переопределяет `Control` · Перечисление `Control.MouseFilter` · По умолчанию `0`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для GraphFrame.

Определяет, какие элементы управления смогут получать события ввода с помощью кнопки мыши через `_gui_input` и сигналы `mouse_entered` и `mouse_exited`. Также определяет, как эти события должны распространяться. См. константы, чтобы узнать, что делает каждая из них. Используйте `get_mouse_filter_with_override`, чтобы определить, может ли элемент управления получать ввод с помощью мыши, поскольку `mouse_behavior_recursive` также влияет на него.

<a id="entry-2e39762075fbd9"></a>

### `tint_color`

Тип `Color` · Запись `set_tint_color` · Чтение `get_tint_color` · По умолчанию `Color(0.3, 0.3, 0.3, 0.75)`

Цвет рамки, когда `tint_color_enabled` равен `true`.

<a id="entry-68c22e3f401cfc"></a>

### `tint_color_enabled`

Тип `bool` · Запись `set_tint_color_enabled` · Чтение `is_tint_color_enabled` · По умолчанию `false`

Если `true`, цвет оттенка будет использоваться для тонирования рамки.

<a id="entry-bec99cf984c07b"></a>

### `title`

Тип `String` · Запись `set_title` · Чтение `get_title` · По умолчанию `""`

Заголовок рамки.

## Элементы темы

<a id="entry-9b2fcd796ade4f"></a>

### `resizer_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

Цветовая модуляция, примененная к значку изменения размера.

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) по умолчанию используемый для фона [GraphFrame](type-GraphFrame.md).

<a id="entry-729f395d348693"></a>

### `panel_selected`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md), используемый для фона [GraphFrame](type-GraphFrame.md), когда он выбран.

<a id="entry-3c98bb5a225610"></a>

### `titlebar`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md), используемый для заголовка [GraphFrame](type-GraphFrame.md).

<a id="entry-51367ea1aa6f0b"></a>

### `titlebar_selected`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md), используемый для заголовка [GraphFrame](type-GraphFrame.md), когда он выбран.

## Сигналы

<a id="entry-f832b1681cf6b9"></a>

### `autoshrink_changed()`

Вызывается при изменении `autoshrink_enabled` или `autoshrink_margin`.

## Дополнительные методы в дампе Windows

<a id="entry-7efff8fb9d0e4d"></a>

### `set_title(title: String) → void`

[graph_frame.cpp, строка 222](../source/scene/8bfab82aae301e.html#f6)

Записывает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6c759ba4d234c"></a>

### `get_title() → String`

[graph_frame.cpp, строка 233](../source/scene/8bfab82aae301e.html#f7)

Возвращает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b9f5b9eeb157f8"></a>

### `set_autoshrink_enabled(shrink: bool) → void`

[graph_frame.cpp, строка 237](../source/scene/8bfab82aae301e.html#f8)

Записывает значение свойства `autoshrink_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-597b91501d7046"></a>

### `is_autoshrink_enabled() → bool`

[graph_frame.cpp, строка 248](../source/scene/8bfab82aae301e.html#f9)

Возвращает значение свойства `autoshrink_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7168201c9fcd9b"></a>

### `set_autoshrink_margin(autoshrink_margin: int) → void`

[graph_frame.cpp, строка 252](../source/scene/8bfab82aae301e.html#f10)

Записывает значение свойства `autoshrink_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-77ddc81b99e497"></a>

### `get_autoshrink_margin() → int`

[graph_frame.cpp, строка 262](../source/scene/8bfab82aae301e.html#f11)

Возвращает значение свойства `autoshrink_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fc88da83346acc"></a>

### `set_drag_margin(drag_margin: int) → void`

[graph_frame.cpp, строка 274](../source/scene/8bfab82aae301e.html#f14)

Записывает значение свойства `drag_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-855ab260ca963b"></a>

### `get_drag_margin() → int`

[graph_frame.cpp, строка 278](../source/scene/8bfab82aae301e.html#f15)

Возвращает значение свойства `drag_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-67fe11d9ad0bc2"></a>

### `set_tint_color_enabled(enable: bool) → void`

[graph_frame.cpp, строка 282](../source/scene/8bfab82aae301e.html#f16)

Записывает значение свойства `tint_color_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-10b45ab0073320"></a>

### `is_tint_color_enabled() → bool`

[graph_frame.cpp, строка 287](../source/scene/8bfab82aae301e.html#f17)

Возвращает значение свойства `tint_color_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b2266623c0863d"></a>

### `set_tint_color(color: Color) → void`

[graph_frame.cpp, строка 291](../source/scene/8bfab82aae301e.html#f18)

Записывает значение свойства `tint_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5b84c6442766ad"></a>

### `get_tint_color() → Color`

[graph_frame.cpp, строка 296](../source/scene/8bfab82aae301e.html#f19)

Возвращает значение свойства `tint_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/graph_frame.cpp](../source/scene/8bfab82aae301e.html)
