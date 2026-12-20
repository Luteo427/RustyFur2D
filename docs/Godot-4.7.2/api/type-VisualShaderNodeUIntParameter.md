# VisualShaderNodeUIntParameter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeUIntParameter.xml)

Узел визуального шейдера для параметра шейдера (uniform) типа unsigned [int](type-int.md).

[VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) типа unsigned (неподписанный) [int](type-int.md). Предлагает дополнительную настройку для диапазона допустимых значений.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7d9574b45cc375"></a>

### `default_value`

Тип `int` · Запись `set_default_value` · Чтение `get_default_value` · По умолчанию `0`

Значение этого параметра по умолчанию, которое будет использоваться, если не задано извне. `default_value_enabled` должен быть включен; в противном случае по умолчанию используется `0`.

<a id="entry-8af48e735961a0"></a>

### `default_value_enabled`

Тип `bool` · Запись `set_default_value_enabled` · Чтение `is_default_value_enabled` · По умолчанию `false`

Если `истина`, узел будет иметь пользовательское значение по умолчанию.

## Дополнительные методы в дампе Windows

<a id="entry-becf82d3feb64c"></a>

### `set_default_value_enabled(enabled: bool) → void`

[visual_shader_nodes.cpp, строка 5702](../source/modules/da1c5bf4357422.html#f699)

Записывает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3c040644649ea"></a>

### `is_default_value_enabled() → bool`

[visual_shader_nodes.cpp, строка 5710](../source/modules/da1c5bf4357422.html#f700)

Возвращает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fe1ecfef37a611"></a>

### `set_default_value(value: int) → void`

[visual_shader_nodes.cpp, строка 5714](../source/modules/da1c5bf4357422.html#f701)

Записывает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e7b82cadef5cb1"></a>

### `get_default_value() → int`

[visual_shader_nodes.cpp, строка 5722](../source/modules/da1c5bf4357422.html#f702)

Возвращает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
