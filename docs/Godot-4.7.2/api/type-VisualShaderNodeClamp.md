# VisualShaderNodeClamp

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeClamp.xml)

Фиксирует значение в графе визуального шейдера.

Ограничивает значение, значениями между `min` и `max`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-c748a2f1f7bbb4"></a>

### `op_type`

Тип `int` · Запись `set_op_type` · Чтение `get_op_type` · Перечисление `VisualShaderNodeClamp.OpType` · По умолчанию `0`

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

<a id="entry-7e8c0544d027ed"></a>

### `OP_TYPE_MAX`

Значение `6` · Перечисление `OpType`

Представляет размер перечисления `OpType`.

## Дополнительные методы в дампе Windows

<a id="entry-cd66849f662dfe"></a>

### `set_op_type(op_type: enum::VisualShaderNodeClamp.OpType) → void`

[visual_shader_nodes.cpp, строка 4043](../source/modules/da1c5bf4357422.html#f513)

Записывает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-638a699a5ab455"></a>

### `get_op_type() → enum::VisualShaderNodeClamp.OpType`

[visual_shader_nodes.cpp, строка 4082](../source/modules/da1c5bf4357422.html#f514)

Возвращает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
