# VisualShaderNodeBooleanParameter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeBooleanParameter.xml)

Логический параметр, который будет использоваться в графе визуального шейдера.

Переводится как `uniform bool` на языке шейдеров.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7d9574b45cc375"></a>

### `default_value`

Тип `bool` · Запись `set_default_value` · Чтение `get_default_value` · По умолчанию `false`

Значение по умолчанию, назначаемое в шейдере.

<a id="entry-8af48e735961a0"></a>

### `default_value_enabled`

Тип `bool` · Запись `set_default_value_enabled` · Чтение `is_default_value_enabled` · По умолчанию `false`

Позволяет использовать `default_value`.

## Дополнительные методы в дампе Windows

<a id="entry-becf82d3feb64c"></a>

### `set_default_value_enabled(enabled: bool) → void`

[visual_shader_nodes.cpp, строка 5787](../source/modules/da1c5bf4357422.html#f715)

Записывает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3c040644649ea"></a>

### `is_default_value_enabled() → bool`

[visual_shader_nodes.cpp, строка 5795](../source/modules/da1c5bf4357422.html#f716)

Возвращает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a6c9653645d706"></a>

### `set_default_value(value: bool) → void`

[visual_shader_nodes.cpp, строка 5799](../source/modules/da1c5bf4357422.html#f717)

Записывает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f83ebbbc84ade6"></a>

### `get_default_value() → bool`

[visual_shader_nodes.cpp, строка 5807](../source/modules/da1c5bf4357422.html#f718)

Возвращает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
