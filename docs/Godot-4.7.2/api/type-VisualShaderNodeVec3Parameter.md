# VisualShaderNodeVec3Parameter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVec3Parameter.xml)

Параметр [Vector3](type-Vector3.md), который будет использоваться в графе визуального шейдера.

Переведено в `uniform vec3` на языке шейдеров.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7d9574b45cc375"></a>

### `default_value`

Тип `Vector3` · Запись `set_default_value` · Чтение `get_default_value` · По умолчанию `Vector3(0, 0, 0)`

Значение по умолчанию, назначаемое в шейдере.

<a id="entry-8af48e735961a0"></a>

### `default_value_enabled`

Тип `bool` · Запись `set_default_value_enabled` · Чтение `is_default_value_enabled` · По умолчанию `false`

Позволяет использовать `default_value`.

## Дополнительные методы в дампе Windows

<a id="entry-becf82d3feb64c"></a>

### `set_default_value_enabled(enabled: bool) → void`

[visual_shader_nodes.cpp, строка 6108](../source/modules/da1c5bf4357422.html#f774)

Записывает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3c040644649ea"></a>

### `is_default_value_enabled() → bool`

[visual_shader_nodes.cpp, строка 6113](../source/modules/da1c5bf4357422.html#f775)

Возвращает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-382cd9fe046449"></a>

### `set_default_value(value: Vector3) → void`

[visual_shader_nodes.cpp, строка 6117](../source/modules/da1c5bf4357422.html#f776)

Записывает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f4e7e9e39263f3"></a>

### `get_default_value() → Vector3`

[visual_shader_nodes.cpp, строка 6122](../source/modules/da1c5bf4357422.html#f777)

Возвращает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
