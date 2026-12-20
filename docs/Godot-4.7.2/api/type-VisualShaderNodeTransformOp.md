# VisualShaderNodeTransformOp

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeTransformOp.xml)

Оператор [Transform3D](type-Transform3D.md), который будет использоваться в графе визуального шейдера.

Применяет `operator` к двум входам преобразования (матрицы 4×4).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-670c8602490522"></a>

### `operator`

Тип `int` · Запись `set_operator` · Чтение `get_operator` · Перечисление `VisualShaderNodeTransformOp.Operator` · По умолчанию `0`

Тип операции, которая будет выполнена над преобразованиями.

## Константы и перечисления

<a id="entry-7059d960896189"></a>

### `OP_AxB`

Значение `0` · Перечисление `Operator`

Умножает преобразование `a` на преобразование `b`.

<a id="entry-0a65ef927d7bc0"></a>

### `OP_BxA`

Значение `1` · Перечисление `Operator`

Умножает преобразование `b` на преобразование `a`.

<a id="entry-4ec0edd4424373"></a>

### `OP_AxB_COMP`

Значение `2` · Перечисление `Operator`

Выполняет покомпонентное умножение преобразования `a` на преобразование `b`.

<a id="entry-7ce7b723033daa"></a>

### `OP_BxA_COMP`

Значение `3` · Перечисление `Operator`

Выполняет покомпонентное умножение преобразования `b` на преобразование `a`.

<a id="entry-7e1fd6f647d040"></a>

### `OP_ADD`

Значение `4` · Перечисление `Operator`

Добавляет два преобразования.

<a id="entry-108166200cc93a"></a>

### `OP_A_MINUS_B`

Значение `5` · Перечисление `Operator`

Вычитает преобразование `a` из преобразования `b`.

<a id="entry-5c256370b959bc"></a>

### `OP_B_MINUS_A`

Значение `6` · Перечисление `Operator`

Вычитает преобразование `b` из преобразования `a`.

<a id="entry-25f880c02bfca6"></a>

### `OP_A_DIV_B`

Значение `7` · Перечисление `Operator`

Делит преобразование `a` на преобразование `b`.

<a id="entry-16eadcf0e14452"></a>

### `OP_B_DIV_A`

Значение `8` · Перечисление `Operator`

Делит преобразование `b` на преобразование `a`.

<a id="entry-c5bfb4e769f01a"></a>

### `OP_MAX`

Значение `9` · Перечисление `Operator`

Представляет размер перечисления `Operator`.

## Дополнительные методы в дампе Windows

<a id="entry-6417afc0724f0f"></a>

### `set_operator(op: enum::VisualShaderNodeTransformOp.Operator) → void`

[visual_shader_nodes.cpp, строка 2601](../source/modules/da1c5bf4357422.html#f340)

Записывает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f396c02347ec0b"></a>

### `get_operator() → enum::VisualShaderNodeTransformOp.Operator`

[visual_shader_nodes.cpp, строка 2610](../source/modules/da1c5bf4357422.html#f341)

Возвращает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
