# VisualShaderNodeFloatOp

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeFloatOp.xml)

Скалярный оператор с плавающей точкой, который будет использоваться в графе визуального шейдера.

Применяет `operator` к двум входам с плавающей точкой: `a` и `b`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-670c8602490522"></a>

### `operator`

Тип `int` · Запись `set_operator` · Чтение `get_operator` · Перечисление `VisualShaderNodeFloatOp.Operator` · По умолчанию `0`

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

Вычисляет остаток двух чисел. Переводится в `mod(a, b)` на языке шейдеров Godot.

<a id="entry-6de4933271dc0c"></a>

### `OP_POW`

Значение `5` · Перечисление `Operator`

Возводит `a` в степень `b`. Переводится в `pow(a, b)` на языке шейдеров Godot.

<a id="entry-c5bfb4e769f01a"></a>

### `OP_MAX`

Значение `6` · Перечисление `Operator`

Возвращает большее из двух чисел. Переводится в `max(a, b)` на языке шейдеров Godot.

<a id="entry-144e30818c68d5"></a>

### `OP_MIN`

Значение `7` · Перечисление `Operator`

Возвращает меньшее из двух чисел. Переводится в `min(a, b)` на языке шейдеров Godot.

<a id="entry-76f97342e50c70"></a>

### `OP_ATAN2`

Значение `8` · Перечисление `Operator`

Возвращает арктангенс параметров. Переводится в `atan(a, b)` на языке шейдеров Godot.

<a id="entry-69916cdd641464"></a>

### `OP_STEP`

Значение `9` · Перечисление `Operator`

Генерирует ступенчатую функцию, сравнивая `b`(x) с `a`(edge). Возвращает 0.0, если `x` меньше, чем `edge`, и 1.0 в противном случае. Переводится в `step(a, b)` на языке шейдеров Godot.

<a id="entry-5c80e27f7011ec"></a>

### `OP_ENUM_SIZE`

Значение `10` · Перечисление `Operator`

Представляет размер перечисления `Operator`.

## Дополнительные методы в дампе Windows

<a id="entry-24578ffcd74f70"></a>

### `set_operator(op: enum::VisualShaderNodeFloatOp.Operator) → void`

[visual_shader_nodes.cpp, строка 1911](../source/modules/da1c5bf4357422.html#f275)

Записывает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8dccd4ccaddbc"></a>

### `get_operator() → enum::VisualShaderNodeFloatOp.Operator`

[visual_shader_nodes.cpp, строка 1920](../source/modules/da1c5bf4357422.html#f276)

Возвращает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
