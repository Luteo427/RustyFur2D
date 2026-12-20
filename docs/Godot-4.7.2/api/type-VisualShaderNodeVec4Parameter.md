# VisualShaderNodeVec4Parameter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVec4Parameter.xml)

Параметр 4D-вектора, который будет использоваться в графе визуального шейдера.

Переведено в `uniform vec4` на языке шейдеров.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7d9574b45cc375"></a>

### `default_value`

Тип `Vector4` · Запись `set_default_value` · Чтение `get_default_value` · По умолчанию `Vector4(0, 0, 0, 0)`

Значение по умолчанию, назначаемое в шейдере.

<a id="entry-8af48e735961a0"></a>

### `default_value_enabled`

Тип `bool` · Запись `set_default_value_enabled` · Чтение `is_default_value_enabled` · По умолчанию `false`

Позволяет использовать `default_value`.

## Дополнительные методы в дампе Windows

<a id="entry-becf82d3feb64c"></a>

### `set_default_value_enabled(enabled: bool) → void`

[visual_shader_nodes.cpp, строка 6211](../source/modules/da1c5bf4357422.html#f794)

Записывает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3c040644649ea"></a>

### `is_default_value_enabled() → bool`

[visual_shader_nodes.cpp, строка 6216](../source/modules/da1c5bf4357422.html#f795)

Возвращает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-95906ac6572319"></a>

### `set_default_value(value: Vector4) → void`

[visual_shader_nodes.cpp, строка 6220](../source/modules/da1c5bf4357422.html#f796)

Записывает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fe65eefa7b5d84"></a>

### `get_default_value() → Vector4`

[visual_shader_nodes.cpp, строка 6225](../source/modules/da1c5bf4357422.html#f797)

Возвращает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
