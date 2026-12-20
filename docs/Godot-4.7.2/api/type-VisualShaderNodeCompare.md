# VisualShaderNodeCompare

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeCompare.xml)

Функция сравнения для общих типов в графе визуального шейдера.

Сравнивает `a` и `b` `type` по `function`. Возвращает логический скаляр. Преобразует в инструкцию `if` в коде шейдера.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-387f75b646c8fa"></a>

### `condition`

Тип `int` · Запись `set_condition` · Чтение `get_condition` · Перечисление `VisualShaderNodeCompare.Condition` · По умолчанию `0`

Дополнительное условие, которое применяется, если `type` установлен на `CTYPE_VECTOR_3D`.

<a id="entry-8f23bf01f7726f"></a>

### `function`

Тип `int` · Запись `set_function` · Чтение `get_function` · Перечисление `VisualShaderNodeCompare.Function` · По умолчанию `0`

Функция сравнения.

<a id="entry-0167bf8ad0e734"></a>

### `type`

Тип `int` · Запись `set_comparison_type` · Чтение `get_comparison_type` · Перечисление `VisualShaderNodeCompare.ComparisonType` · По умолчанию `0`

Тип, который будет использоваться при сравнении.

## Константы и перечисления

<a id="entry-da4a8b7790457b"></a>

### `CTYPE_SCALAR`

Значение `0` · Перечисление `ComparisonType`

Скаляр с плавающей запятой.

<a id="entry-80b8e4aa0176ee"></a>

### `CTYPE_SCALAR_INT`

Значение `1` · Перечисление `ComparisonType`

Целочисленный скаляр.

<a id="entry-61e68ace88f47f"></a>

### `CTYPE_SCALAR_UINT`

Значение `2` · Перечисление `ComparisonType`

Беззнаковый целочисленный скаляр.

<a id="entry-1ad8ab5de065d1"></a>

### `CTYPE_VECTOR_2D`

Значение `3` · Перечисление `ComparisonType`

Тип 2D-вектора.

<a id="entry-3037d5054869d5"></a>

### `CTYPE_VECTOR_3D`

Значение `4` · Перечисление `ComparisonType`

Тип 3D-вектора.

<a id="entry-2e02d66d95a5fa"></a>

### `CTYPE_VECTOR_4D`

Значение `5` · Перечисление `ComparisonType`

Тип 4D-вектора.

<a id="entry-dd2b68c6f6dc0d"></a>

### `CTYPE_BOOLEAN`

Значение `6` · Перечисление `ComparisonType`

Логический тип.

<a id="entry-084a733383980c"></a>

### `CTYPE_TRANSFORM`

Значение `7` · Перечисление `ComparisonType`

Тип преобразования (`mat4`).

<a id="entry-e78bb12d42f2a3"></a>

### `CTYPE_MAX`

Значение `8` · Перечисление `ComparisonType`

Представляет размер перечисления `ComparisonType`.

<a id="entry-aa1b0edd557b54"></a>

### `FUNC_EQUAL`

Значение `0` · Перечисление `Function`

Сравнение на равенство (`a == b`).

<a id="entry-57e50313287eb3"></a>

### `FUNC_NOT_EQUAL`

Значение `1` · Перечисление `Function`

Сравнение для неравенства (`a != b`).

<a id="entry-c3c566f91e884b"></a>

### `FUNC_GREATER_THAN`

Значение `2` · Перечисление `Function`

Сравнение на большее, чем (`a > b`). Не может использоваться, если `type` установлен на `CTYPE_BOOLEAN` или `CTYPE_TRANSFORM`.

<a id="entry-fd8ca7566cede0"></a>

### `FUNC_GREATER_THAN_EQUAL`

Значение `3` · Перечисление `Function`

Сравнение на большее или равное (`a >= b`). Не может использоваться, если `type` установлен на `CTYPE_BOOLEAN` или `CTYPE_TRANSFORM`.

<a id="entry-d23c419e6fc712"></a>

### `FUNC_LESS_THAN`

Значение `4` · Перечисление `Function`

Сравнение для меньше чем (`a < b`). Не может использоваться, если `type` установлен на `CTYPE_BOOLEAN` или `CTYPE_TRANSFORM`.

<a id="entry-03bb88188ac62b"></a>

### `FUNC_LESS_THAN_EQUAL`

Значение `5` · Перечисление `Function`

Сравнение на «меньше или равно» (`a <= b`). Не может использоваться, если `type` установлен на `CTYPE_BOOLEAN` или `CTYPE_TRANSFORM`.

<a id="entry-cf29b8b51b50bd"></a>

### `FUNC_MAX`

Значение `6` · Перечисление `Function`

Представляет размер перечисления `Function`.

<a id="entry-ebda7014a108e7"></a>

### `COND_ALL`

Значение `0` · Перечисление `Condition`

Результат будет `true`, если все компоненты вектора удовлетворяют условию сравнения.

<a id="entry-41b01db40e57ae"></a>

### `COND_ANY`

Значение `1` · Перечисление `Condition`

Результат будет `true`, если какой-либо компонент вектора удовлетворяет условию сравнения.

<a id="entry-45e07d74d1063a"></a>

### `COND_MAX`

Значение `2` · Перечисление `Condition`

Представляет размер перечисления `Condition`.

## Дополнительные методы в дампе Windows

<a id="entry-951d801736b71b"></a>

### `set_comparison_type(type: enum::VisualShaderNodeCompare.ComparisonType) → void`

[visual_shader_nodes.cpp, строка 7592](../source/modules/da1c5bf4357422.html#f936)

Записывает значение свойства `type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1c930457da241f"></a>

### `get_comparison_type() → enum::VisualShaderNodeCompare.ComparisonType`

[visual_shader_nodes.cpp, строка 7641](../source/modules/da1c5bf4357422.html#f937)

Возвращает значение свойства `type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d44142ee4fac20"></a>

### `set_function(func: enum::VisualShaderNodeCompare.Function) → void`

[visual_shader_nodes.cpp, строка 7645](../source/modules/da1c5bf4357422.html#f938)

Записывает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a28323b1f71e39"></a>

### `get_function() → enum::VisualShaderNodeCompare.Function`

[visual_shader_nodes.cpp, строка 7654](../source/modules/da1c5bf4357422.html#f939)

Возвращает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3b123c1ed30086"></a>

### `set_condition(condition: enum::VisualShaderNodeCompare.Condition) → void`

[visual_shader_nodes.cpp, строка 7658](../source/modules/da1c5bf4357422.html#f940)

Записывает значение свойства `condition`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d71ec2940cbbf3"></a>

### `get_condition() → enum::VisualShaderNodeCompare.Condition`

[visual_shader_nodes.cpp, строка 7667](../source/modules/da1c5bf4357422.html#f941)

Возвращает значение свойства `condition`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
