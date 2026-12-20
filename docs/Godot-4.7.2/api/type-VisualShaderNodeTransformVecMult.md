# VisualShaderNodeTransformVecMult

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeTransformVecMult.xml)

Умножает [Transform3D](type-Transform3D.md) и [Vector3](type-Vector3.md) в графе визуального шейдера.

Операция умножения преобразования (матрицы 4×4) и вектора с поддержкой различных операторов умножения.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-670c8602490522"></a>

### `operator`

Тип `int` · Запись `set_operator` · Чтение `get_operator` · Перечисление `VisualShaderNodeTransformVecMult.Operator` · По умолчанию `0`

Тип умножения, который необходимо выполнить.

## Константы и перечисления

<a id="entry-7059d960896189"></a>

### `OP_AxB`

Значение `0` · Перечисление `Operator`

Умножает преобразование `a` на вектор `b`.

<a id="entry-0a65ef927d7bc0"></a>

### `OP_BxA`

Значение `1` · Перечисление `Operator`

Умножает вектор `b` на преобразование `a`.

<a id="entry-e416cb9f7e8960"></a>

### `OP_3x3_AxB`

Значение `2` · Перечисление `Operator`

Умножает преобразование `a` на вектор `b`, пропуская последнюю строку и столбец преобразования.

<a id="entry-f3321b0324ac5d"></a>

### `OP_3x3_BxA`

Значение `3` · Перечисление `Operator`

Умножает вектор `b` на преобразование `a`, пропуская последнюю строку и столбец преобразования.

<a id="entry-c5bfb4e769f01a"></a>

### `OP_MAX`

Значение `4` · Перечисление `Operator`

Представляет размер перечисления `Operator`.

## Дополнительные методы в дампе Windows

<a id="entry-e9b59f5b2a2ae8"></a>

### `set_operator(op: enum::VisualShaderNodeTransformVecMult.Operator) → void`

[visual_shader_nodes.cpp, строка 2685](../source/modules/da1c5bf4357422.html#f353)

Записывает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c064f128423d1c"></a>

### `get_operator() → enum::VisualShaderNodeTransformVecMult.Operator`

[visual_shader_nodes.cpp, строка 2694](../source/modules/da1c5bf4357422.html#f354)

Возвращает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
