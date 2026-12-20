# VisualShaderNodeIntParameter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeIntParameter.xml)

Узел визуального шейдера для параметра шейдера (uniform) типа [int](type-int.md).

[VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) типа [int](type-int.md). Предлагает дополнительную настройку для диапазона допустимых значений.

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

<a id="entry-0bb474e1ce13a8"></a>

### `enum_names`

Тип `PackedStringArray` · Запись `set_enum_names` · Чтение `get_enum_names` · По умолчанию `PackedStringArray()`

Имена, используемые для перечисления, выбираются в редакторе. `hint` должна быть `HINT_ENUM`, чтобы это вступило в силу.

<a id="entry-7f8045a8bfe3c2"></a>

### `hint`

Тип `int` · Запись `set_hint` · Чтение `get_hint` · Перечисление `VisualShaderNodeIntParameter.Hint` · По умолчанию `0`

Подсказка диапазона этого узла. Используйте ее для настройки допустимого диапазона параметров.

<a id="entry-ffba26e92f16ff"></a>

### `max`

Тип `int` · Запись `set_max` · Чтение `get_max` · По умолчанию `100`

Максимальное значение, которое может принимать этот параметр. `hint` должен быть либо `HINT_RANGE`, либо `HINT_RANGE_STEP`, чтобы это вступило в силу.

<a id="entry-70b3b8e2b4aec1"></a>

### `min`

Тип `int` · Запись `set_min` · Чтение `get_min` · По умолчанию `0`

Минимальное значение, которое может принимать этот параметр. `hint` должен быть либо `HINT_RANGE`, либо `HINT_RANGE_STEP`, чтобы это вступило в силу.

<a id="entry-589dd38e5c32b1"></a>

### `step`

Тип `int` · Запись `set_step` · Чтение `get_step` · По умолчанию `1`

Шаг между значениями параметра. Заставляет параметр быть кратным заданному значению. `hint` должен быть `HINT_RANGE_STEP`, чтобы это вступило в силу.

## Константы и перечисления

<a id="entry-3dff9c9866883b"></a>

### `HINT_NONE`

Значение `0` · Перечисление `Hint`

Параметр не будет ограничивать свое значение.

<a id="entry-c560d4ee05328c"></a>

### `HINT_RANGE`

Значение `1` · Перечисление `Hint`

Значение параметра должно находиться в указанном диапазоне `min`/`max`.

<a id="entry-fe8e47be680f12"></a>

### `HINT_RANGE_STEP`

Значение `2` · Перечисление `Hint`

Значение параметра должно находиться в указанном диапазоне с заданным `step` между значениями.

<a id="entry-fb3e52628d5166"></a>

### `HINT_ENUM`

Значение `3` · Перечисление `Hint`

Параметр использует перечисление для связывания предустановленных значений с именами в редакторе.

<a id="entry-498a7326331b94"></a>

### `HINT_MAX`

Значение `4` · Перечисление `Hint`

Представляет размер перечисления `Hint`.

## Дополнительные методы в дампе Windows

<a id="entry-4f2c761cfac5c3"></a>

### `set_hint(hint: enum::VisualShaderNodeIntParameter.Hint) → void`

[visual_shader_nodes.cpp, строка 5495](../source/modules/da1c5bf4357422.html#f669)

Записывает значение свойства `hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d7d22e8592e51e"></a>

### `get_hint() → enum::VisualShaderNodeIntParameter.Hint`

[visual_shader_nodes.cpp, строка 5504](../source/modules/da1c5bf4357422.html#f670)

Возвращает значение свойства `hint`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9063d64bcc7681"></a>

### `set_min(value: int) → void`

[visual_shader_nodes.cpp, строка 5508](../source/modules/da1c5bf4357422.html#f671)

Записывает значение свойства `min`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3505e5eebaaeb1"></a>

### `get_min() → int`

[visual_shader_nodes.cpp, строка 5516](../source/modules/da1c5bf4357422.html#f672)

Возвращает значение свойства `min`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-880b1bde4b0c11"></a>

### `set_max(value: int) → void`

[visual_shader_nodes.cpp, строка 5520](../source/modules/da1c5bf4357422.html#f673)

Записывает значение свойства `max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9811907e59705e"></a>

### `get_max() → int`

[visual_shader_nodes.cpp, строка 5528](../source/modules/da1c5bf4357422.html#f674)

Возвращает значение свойства `max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f483986de98d8d"></a>

### `set_step(value: int) → void`

[visual_shader_nodes.cpp, строка 5532](../source/modules/da1c5bf4357422.html#f675)

Записывает значение свойства `step`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0cdac71a9cb03f"></a>

### `get_step() → int`

[visual_shader_nodes.cpp, строка 5540](../source/modules/da1c5bf4357422.html#f676)

Возвращает значение свойства `step`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b79249d7ed9878"></a>

### `set_enum_names(names: PackedStringArray) → void`

[visual_shader_nodes.cpp, строка 5544](../source/modules/da1c5bf4357422.html#f677)

Записывает значение свойства `enum_names`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f79f4ad79cf3d3"></a>

### `get_enum_names() → PackedStringArray`

[visual_shader_nodes.cpp, строка 5552](../source/modules/da1c5bf4357422.html#f678)

Возвращает значение свойства `enum_names`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-becf82d3feb64c"></a>

### `set_default_value_enabled(enabled: bool) → void`

[visual_shader_nodes.cpp, строка 5556](../source/modules/da1c5bf4357422.html#f679)

Записывает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3c040644649ea"></a>

### `is_default_value_enabled() → bool`

[visual_shader_nodes.cpp, строка 5564](../source/modules/da1c5bf4357422.html#f680)

Возвращает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fe1ecfef37a611"></a>

### `set_default_value(value: int) → void`

[visual_shader_nodes.cpp, строка 5568](../source/modules/da1c5bf4357422.html#f681)

Записывает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e7b82cadef5cb1"></a>

### `get_default_value() → int`

[visual_shader_nodes.cpp, строка 5576](../source/modules/da1c5bf4357422.html#f682)

Возвращает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
