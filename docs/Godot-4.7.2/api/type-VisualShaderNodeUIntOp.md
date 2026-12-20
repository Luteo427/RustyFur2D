# VisualShaderNodeUIntOp

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeUIntOp.xml)

Беззнаковый целочисленный скалярный оператор, который будет использоваться в графе визуального шейдера.

Применяет `operator` к двум целочисленным входным значениям без знака: `a` и `b`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-670c8602490522"></a>

### `operator`

Тип `int` · Запись `set_operator` · Чтение `get_operator` · Перечисление `VisualShaderNodeUIntOp.Operator` · По умолчанию `0`

Оператор, применяемый к входным данным.

## Константы и перечисления

<a id="entry-7e1fd6f647d040"></a>

### `OP_ADD`

Значение `0` · Перечисление `Operator`

Суммирует два числа, используя `a + b`.

<a id="entry-1228971e568884"></a>

### `OP_SUB`

Значение `1` · Перечисление `Operator`

Вычитает два числа, используя `a - b`.

<a id="entry-22216b19cd61f6"></a>

### `OP_MUL`

Значение `2` · Перечисление `Operator`

Умножает два числа, используя `a * b`.

<a id="entry-240d68f34c778b"></a>

### `OP_DIV`

Значение `3` · Перечисление `Operator`

Делит два числа, используя `a/b`.

<a id="entry-c3452f2d6e2d6f"></a>

### `OP_MOD`

Значение `4` · Перечисление `Operator`

Вычисляет остаток двух чисел, используя `a % b`.

<a id="entry-c5bfb4e769f01a"></a>

### `OP_MAX`

Значение `5` · Перечисление `Operator`

Возвращает большее из двух чисел. Переводится в `max(a, b)` на языке шейдеров Godot.

<a id="entry-144e30818c68d5"></a>

### `OP_MIN`

Значение `6` · Перечисление `Operator`

Возвращает меньшее из двух чисел. Переводится в `max(a, b)` на языке шейдеров Godot.

<a id="entry-7402e46edfde95"></a>

### `OP_BITWISE_AND`

Значение `7` · Перечисление `Operator`

Возвращает результат побитовой операции `AND` над целым числом. Переводится в `a & b` на языке шейдеров Godot.

<a id="entry-65a727c92e015b"></a>

### `OP_BITWISE_OR`

Значение `8` · Перечисление `Operator`

Возвращает результат побитовой операции `OR` для двух целых чисел. Переводится в `a | b` на языке шейдеров Godot.

<a id="entry-2e92f3dd6c1e5e"></a>

### `OP_BITWISE_XOR`

Значение `9` · Перечисление `Operator`

Возвращает результат побитовой операции `XOR` для двух целых чисел. Переводится в `a ^ b` на языке шейдеров Godot.

<a id="entry-316a0fb37d0d93"></a>

### `OP_BITWISE_LEFT_SHIFT`

Значение `10` · Перечисление `Operator`

Возвращает результат побитовой операции сдвига влево целого числа. Переводится в `a << b` на языке шейдеров Godot.

<a id="entry-4f69269414ae31"></a>

### `OP_BITWISE_RIGHT_SHIFT`

Значение `11` · Перечисление `Operator`

Возвращает результат побитовой операции сдвига вправо целого числа. Переводится в `a >> b` на языке шейдеров Godot.

<a id="entry-5c80e27f7011ec"></a>

### `OP_ENUM_SIZE`

Значение `12` · Перечисление `Operator`

Представляет размер перечисления `Operator`.

## Дополнительные методы в дампе Windows

<a id="entry-a48afbfd868a3d"></a>

### `set_operator(op: enum::VisualShaderNodeUIntOp.Operator) → void`

[visual_shader_nodes.cpp, строка 2151](../source/modules/da1c5bf4357422.html#f301)

Записывает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3c9e817fdd584b"></a>

### `get_operator() → enum::VisualShaderNodeUIntOp.Operator`

[visual_shader_nodes.cpp, строка 2160](../source/modules/da1c5bf4357422.html#f302)

Возвращает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
