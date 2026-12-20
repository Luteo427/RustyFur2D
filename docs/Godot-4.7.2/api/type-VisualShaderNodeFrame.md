# VisualShaderNodeFrame

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeResizableBase](type-VisualShaderNodeResizableBase.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeFrame.xml)

Рамка, к которой можно прикрепить другие узлы визуального шейдера для лучшей организации.

Прямоугольная рамка, которую можно использовать для группировки узлов визуального шейдера для улучшения организации.
Узлы, прикрепленные к рамке, будут перемещаться вместе с ней при ее перетаскивании, и она может автоматически изменять размер, чтобы охватить все прикрепленные узлы.
Ее заголовок, описание и цвет можно настроить.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-2ef4c29ae996ef"></a>

### `add_attached_node(node: int) → void`

[visual_shader.cpp, строка 4704](../source/modules/e5cf25a250a153.html#f230)

Добавляет узел в список узлов, прикрепленных к фрейму. Не следует вызывать напрямую, вместо этого используйте метод `VisualShader.attach_node_to_frame`.

<a id="entry-891d00d7ca5990"></a>

### `remove_attached_node(node: int) → void`

[visual_shader.cpp, строка 4708](../source/modules/e5cf25a250a153.html#f231)

Удаляет узел из списка узлов, прикрепленных к фрейму. Не следует вызывать напрямую, вместо этого используйте метод `VisualShader.detach_node_from_frame`.

## Свойства

<a id="entry-0edc91f2494022"></a>

### `attached_nodes`

Тип `PackedInt32Array` · Запись `set_attached_nodes` · Чтение `get_attached_nodes` · По умолчанию `PackedInt32Array()`

Список узлов, прикрепленных к фрейму.

<a id="entry-81b7ffddfac5cd"></a>

### `autoshrink`

Тип `bool` · Запись `set_autoshrink_enabled` · Чтение `is_autoshrink_enabled` · По умолчанию `true`

Если `true`, рамка автоматически изменит размер, чтобы охватить все прикрепленные узлы.

<a id="entry-2e39762075fbd9"></a>

### `tint_color`

Тип `Color` · Запись `set_tint_color` · Чтение `get_tint_color` · По умолчанию `Color(0.3, 0.3, 0.3, 0.75)`

Цвет рамки, когда `tint_color_enabled` равен `true`.

<a id="entry-68c22e3f401cfc"></a>

### `tint_color_enabled`

Тип `bool` · Запись `set_tint_color_enabled` · Чтение `is_tint_color_enabled` · По умолчанию `false`

Если `true`, рамка будет окрашена в цвет, указанный в `tint_color`.

<a id="entry-bec99cf984c07b"></a>

### `title`

Тип `String` · Запись `set_title` · Чтение `get_title` · По умолчанию `"Title"`

Название узла.

## Дополнительные методы в дампе Windows

<a id="entry-7efff8fb9d0e4d"></a>

### `set_title(title: String) → void`

[visual_shader.cpp, строка 4668](../source/modules/e5cf25a250a153.html#f221)

Записывает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6c759ba4d234c"></a>

### `get_title() → String`

[visual_shader.cpp, строка 4672](../source/modules/e5cf25a250a153.html#f222)

Возвращает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-67fe11d9ad0bc2"></a>

### `set_tint_color_enabled(enable: bool) → void`

[visual_shader.cpp, строка 4676](../source/modules/e5cf25a250a153.html#f223)

Записывает значение свойства `tint_color_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-10b45ab0073320"></a>

### `is_tint_color_enabled() → bool`

[visual_shader.cpp, строка 4680](../source/modules/e5cf25a250a153.html#f224)

Возвращает значение свойства `tint_color_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b2266623c0863d"></a>

### `set_tint_color(color: Color) → void`

[visual_shader.cpp, строка 4684](../source/modules/e5cf25a250a153.html#f225)

Записывает значение свойства `tint_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5b84c6442766ad"></a>

### `get_tint_color() → Color`

[visual_shader.cpp, строка 4688](../source/modules/e5cf25a250a153.html#f226)

Возвращает значение свойства `tint_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6fb9219f8f4f1c"></a>

### `set_autoshrink_enabled(enable: bool) → void`

[visual_shader.cpp, строка 4692](../source/modules/e5cf25a250a153.html#f227)

Записывает значение свойства `autoshrink`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-597b91501d7046"></a>

### `is_autoshrink_enabled() → bool`

[visual_shader.cpp, строка 4696](../source/modules/e5cf25a250a153.html#f228)

Возвращает значение свойства `autoshrink`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d7b7316f01b24"></a>

### `set_attached_nodes(attached_nodes: PackedInt32Array) → void`

[visual_shader.cpp, строка 4712](../source/modules/e5cf25a250a153.html#f232)

Записывает значение свойства `attached_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-897c24aaf4e61e"></a>

### `get_attached_nodes() → PackedInt32Array`

[visual_shader.cpp, строка 4719](../source/modules/e5cf25a250a153.html#f233)

Возвращает значение свойства `attached_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
- [modules/visual_shader/visual_shader.h](../source/modules/d97ec04b4ad085.html)
