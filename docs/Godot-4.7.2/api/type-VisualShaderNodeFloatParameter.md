# VisualShaderNodeFloatParameter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeParameter](type-VisualShaderNodeParameter.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeFloatParameter.xml)

Скалярный параметр с плавающей точкой, который будет использоваться в графе визуального шейдера.

Переводится как `uniform float` на языке шейдеров.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7d9574b45cc375"></a>

### `default_value`

Тип `float` · Запись `set_default_value` · Чтение `get_default_value` · По умолчанию `0.0`

Значение по умолчанию, назначаемое в шейдере.

<a id="entry-8af48e735961a0"></a>

### `default_value_enabled`

Тип `bool` · Запись `set_default_value_enabled` · Чтение `is_default_value_enabled` · По умолчанию `false`

Позволяет использовать `default_value`.

<a id="entry-7f8045a8bfe3c2"></a>

### `hint`

Тип `int` · Запись `set_hint` · Чтение `get_hint` · Перечисление `VisualShaderNodeFloatParameter.Hint` · По умолчанию `0`

Подсказка, применяемая к униформе, которая управляет значениями, которые она может принимать при установке через Инспектор.

<a id="entry-ffba26e92f16ff"></a>

### `max`

Тип `float` · Запись `set_max` · Чтение `get_max` · По умолчанию `1.0`

Минимальное значение для подсказок диапазона. Используется, если `hint` установлен на `HINT_RANGE` или `HINT_RANGE_STEP`.

<a id="entry-70b3b8e2b4aec1"></a>

### `min`

Тип `float` · Запись `set_min` · Чтение `get_min` · По умолчанию `0.0`

Максимальное значение для подсказок диапазона. Используется, если `hint` установлен на `HINT_RANGE` или `HINT_RANGE_STEP`.

<a id="entry-589dd38e5c32b1"></a>

### `step`

Тип `float` · Запись `set_step` · Чтение `get_step` · По умолчанию `0.1`

Значение шага (приращения) для подсказки диапазона с шагом. Используется, если `hint` установлен в `HINT_RANGE_STEP`.

## Константы и перечисления

<a id="entry-3dff9c9866883b"></a>

### `HINT_NONE`

Значение `0` · Перечисление `Hint`

Нет подсказки.

<a id="entry-c560d4ee05328c"></a>

### `HINT_RANGE`

Значение `1` · Перечисление `Hint`

Подсказка диапазона для скалярного значения, которая ограничивает возможные входные значения между `min` и `max`. Переводится как `hint_range(min, max)` в коде шейдера.

<a id="entry-fe8e47be680f12"></a>

### `HINT_RANGE_STEP`

Значение `2` · Перечисление `Hint`

Подсказка диапазона для скалярного значения с шагом, которая ограничивает возможные входные значения между `min` и `max` с шагом (приращением) `step`). Переводится как `hint_range(min, max, step)` в коде шейдера.

<a id="entry-498a7326331b94"></a>

### `HINT_MAX`

Значение `3` · Перечисление `Hint`

Представляет размер перечисления `Hint`.

## Дополнительные методы в дампе Windows

<a id="entry-2fd4d72eacfa9b"></a>

### `set_hint(hint: enum::VisualShaderNodeFloatParameter.Hint) → void`

[visual_shader_nodes.cpp, строка 5280](../source/modules/da1c5bf4357422.html#f641)

Записывает значение свойства `hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ac31bebd360cca"></a>

### `get_hint() → enum::VisualShaderNodeFloatParameter.Hint`

[visual_shader_nodes.cpp, строка 5289](../source/modules/da1c5bf4357422.html#f642)

Возвращает значение свойства `hint`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3642506e3263b0"></a>

### `set_min(value: float) → void`

[visual_shader_nodes.cpp, строка 5293](../source/modules/da1c5bf4357422.html#f643)

Записывает значение свойства `min`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-782bd7ffe9a79c"></a>

### `get_min() → float`

[visual_shader_nodes.cpp, строка 5301](../source/modules/da1c5bf4357422.html#f644)

Возвращает значение свойства `min`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f8fd86d0a63abd"></a>

### `set_max(value: float) → void`

[visual_shader_nodes.cpp, строка 5305](../source/modules/da1c5bf4357422.html#f645)

Записывает значение свойства `max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32f027d6cf184b"></a>

### `get_max() → float`

[visual_shader_nodes.cpp, строка 5313](../source/modules/da1c5bf4357422.html#f646)

Возвращает значение свойства `max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-48fc369fc6929d"></a>

### `set_step(value: float) → void`

[visual_shader_nodes.cpp, строка 5317](../source/modules/da1c5bf4357422.html#f647)

Записывает значение свойства `step`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d10f1ce50fee30"></a>

### `get_step() → float`

[visual_shader_nodes.cpp, строка 5325](../source/modules/da1c5bf4357422.html#f648)

Возвращает значение свойства `step`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-becf82d3feb64c"></a>

### `set_default_value_enabled(enabled: bool) → void`

[visual_shader_nodes.cpp, строка 5329](../source/modules/da1c5bf4357422.html#f649)

Записывает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3c040644649ea"></a>

### `is_default_value_enabled() → bool`

[visual_shader_nodes.cpp, строка 5337](../source/modules/da1c5bf4357422.html#f650)

Возвращает значение свойства `default_value_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1be604f7e61518"></a>

### `set_default_value(value: float) → void`

[visual_shader_nodes.cpp, строка 5341](../source/modules/da1c5bf4357422.html#f651)

Записывает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c79ee2e7b23445"></a>

### `get_default_value() → float`

[visual_shader_nodes.cpp, строка 5349](../source/modules/da1c5bf4357422.html#f652)

Возвращает значение свойства `default_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
