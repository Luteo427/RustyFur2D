# VisualShaderNodeSwitch

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeSwitch.xml)

Функция выбора для использования в графе визуального шейдера.

Возвращает связанное значение типа `op_type`, если предоставленное логическое значение равно `true` или `false`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-c748a2f1f7bbb4"></a>

### `op_type`

Тип `int` · Запись `set_op_type` · Чтение `get_op_type` · Перечисление `VisualShaderNodeSwitch.OpType` · По умолчанию `0`

Тип операндов и возвращаемого значения.

## Константы и перечисления

<a id="entry-36a33ef3d5bf85"></a>

### `OP_TYPE_FLOAT`

Значение `0` · Перечисление `OpType`

Скаляр с плавающей запятой.

<a id="entry-4bdb2f94cc3236"></a>

### `OP_TYPE_INT`

Значение `1` · Перечисление `OpType`

Целочисленный скаляр.

<a id="entry-96f7d096fdb210"></a>

### `OP_TYPE_UINT`

Значение `2` · Перечисление `OpType`

Беззнаковый целочисленный скаляр.

<a id="entry-e61bab30bbbc5d"></a>

### `OP_TYPE_VECTOR_2D`

Значение `3` · Перечисление `OpType`

Тип 2D-вектора.

<a id="entry-1d6084ab715596"></a>

### `OP_TYPE_VECTOR_3D`

Значение `4` · Перечисление `OpType`

Тип 3D-вектора.

<a id="entry-890a3a1469b264"></a>

### `OP_TYPE_VECTOR_4D`

Значение `5` · Перечисление `OpType`

Тип 4D-вектора.

<a id="entry-8089dc0cb1b3f1"></a>

### `OP_TYPE_BOOLEAN`

Значение `6` · Перечисление `OpType`

Логический тип.

<a id="entry-e678f085722791"></a>

### `OP_TYPE_TRANSFORM`

Значение `7` · Перечисление `OpType`

Тип преобразования.

<a id="entry-7e8c0544d027ed"></a>

### `OP_TYPE_MAX`

Значение `8` · Перечисление `OpType`

Представляет размер перечисления `OpType`.

## Дополнительные методы в дампе Windows

<a id="entry-f21cdc12ce4df0"></a>

### `set_op_type(type: enum::VisualShaderNodeSwitch.OpType) → void`

[visual_shader_nodes.cpp, строка 7153](../source/modules/da1c5bf4357422.html#f897)

Записывает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4a380bf27a7f92"></a>

### `get_op_type() → enum::VisualShaderNodeSwitch.OpType`

[visual_shader_nodes.cpp, строка 7195](../source/modules/da1c5bf4357422.html#f898)

Возвращает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
