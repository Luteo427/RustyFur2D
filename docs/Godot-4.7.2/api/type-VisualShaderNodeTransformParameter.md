# VisualShaderNodeTransformParameter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeTransformParameter.xml)

Параметр [Transform3D](type-Transform3D.md) для использования в графе визуального шейдера.

Переведено в `uniform mat4` на языке шейдеров.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7d9574b45cc375"></a>

### `default_value`

Тип `Transform3D` · Запись `set_default_value` · Чтение `get_default_value` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Значение по умолчанию, назначаемое в шейдере.

<a id="entry-8af48e735961a0"></a>

### `default_value_enabled`

Тип `bool` · Запись `set_default_value_enabled` · Чтение `is_default_value_enabled` · По умолчанию `false`

Позволяет использовать `default_value`.

## Дополнительные методы в дампе Windows

<a id="entry-becf82d3feb64c"></a>

### `set_default_value_enabled(enabled: bool) → void`

[visual_shader_nodes.cpp, строка 6314](../source/modules/da1c5bf4357422.html#f814)

Записывает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3c040644649ea"></a>

### `is_default_value_enabled() → bool`

[visual_shader_nodes.cpp, строка 6319](../source/modules/da1c5bf4357422.html#f815)

Возвращает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3e63105827381"></a>

### `set_default_value(value: Transform3D) → void`

[visual_shader_nodes.cpp, строка 6323](../source/modules/da1c5bf4357422.html#f816)

Записывает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4458d2f7cbbb67"></a>

### `get_default_value() → Transform3D`

[visual_shader_nodes.cpp, строка 6328](../source/modules/da1c5bf4357422.html#f817)

Возвращает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
