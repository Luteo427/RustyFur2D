# VisualShaderNodeSmoothStep

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeSmoothStep.xml)

Вычисляет функцию SmoothStep в графе визуального шейдера.

Переводится в `smoothstep(edge0, edge1, x)` на языке шейдеров.
Возвращает `0.0`, если `x` меньше, чем `edge0`, и `1.0`, если `x` больше, чем `edge1`. В противном случае возвращаемое значение интерполируется между `0.0` и `1.0` с использованием полиномов Эрмита.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-c748a2f1f7bbb4"></a>

### `op_type`

Тип `int` · Запись `set_op_type` · Чтение `get_op_type` · Перечисление `VisualShaderNodeSmoothStep.OpType` · По умолчанию `0`

Тип операндов и возвращаемого значения.

## Константы и перечисления

<a id="entry-cceadaa93ebff8"></a>

### `OP_TYPE_SCALAR`

Значение `0` · Перечисление `OpType`

Скалярный тип с плавающей точкой.

<a id="entry-e61bab30bbbc5d"></a>

### `OP_TYPE_VECTOR_2D`

Значение `1` · Перечисление `OpType`

Тип 2D-вектора.

<a id="entry-24ddd1838eb896"></a>

### `OP_TYPE_VECTOR_2D_SCALAR`

Значение `2` · Перечисление `OpType`

Порт `x` использует тип 2D-вектора. Первые два порта используют скалярный тип с плавающей точкой.

<a id="entry-1d6084ab715596"></a>

### `OP_TYPE_VECTOR_3D`

Значение `3` · Перечисление `OpType`

Тип 3D-вектора.

<a id="entry-637c6d49b36be1"></a>

### `OP_TYPE_VECTOR_3D_SCALAR`

Значение `4` · Перечисление `OpType`

Порт `x` использует тип 3D-вектора. Первые два порта используют скалярный тип с плавающей точкой.

<a id="entry-890a3a1469b264"></a>

### `OP_TYPE_VECTOR_4D`

Значение `5` · Перечисление `OpType`

Тип 4D-вектора.

<a id="entry-c5b863ddaebcb0"></a>

### `OP_TYPE_VECTOR_4D_SCALAR`

Значение `6` · Перечисление `OpType`

Порты `a` и `b` используют векторный тип 4D. Порт `weight` использует скалярный тип.

<a id="entry-7e8c0544d027ed"></a>

### `OP_TYPE_MAX`

Значение `7` · Перечисление `OpType`

Представляет размер перечисления `OpType`.

## Дополнительные методы в дампе Windows

<a id="entry-f9c24b83860e53"></a>

### `set_op_type(op_type: enum::VisualShaderNodeSmoothStep.OpType) → void`

[visual_shader_nodes.cpp, строка 4462](../source/modules/da1c5bf4357422.html#f557)

Записывает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fdaab236647393"></a>

### `get_op_type() → enum::VisualShaderNodeSmoothStep.OpType`

[visual_shader_nodes.cpp, строка 4510](../source/modules/da1c5bf4357422.html#f558)

Возвращает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
