# VisualShaderNodeVectorOp

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeVectorBase](type-VisualShaderNodeVectorBase.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeVectorOp.xml)

Векторный оператор, который будет использоваться в графе визуального шейдера.

Визуальный шейдерный узел для использования векторных операторов. Работает с вектором `a` и вектором `b`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-670c8602490522"></a>

### `operator`

Тип `int` · Запись `set_operator` · Чтение `get_operator` · Перечисление `VisualShaderNodeVectorOp.Operator` · По умолчанию `0`

Оператор, который будет использоваться.

## Константы и перечисления

<a id="entry-7e1fd6f647d040"></a>

### `OP_ADD`

Значение `0` · Перечисление `Operator`

Складывает два вектора.

<a id="entry-1228971e568884"></a>

### `OP_SUB`

Значение `1` · Перечисление `Operator`

Вычитает из вектора вектор.

<a id="entry-22216b19cd61f6"></a>

### `OP_MUL`

Значение `2` · Перечисление `Operator`

Перемножает два вектора.

<a id="entry-240d68f34c778b"></a>

### `OP_DIV`

Значение `3` · Перечисление `Operator`

Делит вектор на вектор.

<a id="entry-c3452f2d6e2d6f"></a>

### `OP_MOD`

Значение `4` · Перечисление `Operator`

Возвращает остаток от двух векторов.

<a id="entry-6de4933271dc0c"></a>

### `OP_POW`

Значение `5` · Перечисление `Operator`

Возвращает значение первого параметра, возведенного в степень второго, для каждого компонента векторов.

<a id="entry-c5bfb4e769f01a"></a>

### `OP_MAX`

Значение `6` · Перечисление `Operator`

Возвращает наибольшее из двух значений, для каждого компонента векторов.

<a id="entry-144e30818c68d5"></a>

### `OP_MIN`

Значение `7` · Перечисление `Operator`

Возвращает наименьшее из двух значений, для каждого компонента векторов.

<a id="entry-62d66388d4d1e4"></a>

### `OP_CROSS`

Значение `8` · Перечисление `Operator`

Вычисляет векторное произведение двух векторов.

<a id="entry-76f97342e50c70"></a>

### `OP_ATAN2`

Значение `9` · Перечисление `Operator`

Возвращает арктангенс параметров.

<a id="entry-b7c78931696328"></a>

### `OP_REFLECT`

Значение `10` · Перечисление `Operator`

Возвращает вектор, указывающий направление отражения. `a` — вектор падения, а `b` — вектор нормали.

<a id="entry-69916cdd641464"></a>

### `OP_STEP`

Значение `11` · Перечисление `Operator`

Оператор шага вектора. Возвращает `0.0`, если `a` меньше, чем `b`, и `1.0` в противном случае.

<a id="entry-5c80e27f7011ec"></a>

### `OP_ENUM_SIZE`

Значение `12` · Перечисление `Operator`

Представляет размер перечисления `Operator`.

## Дополнительные методы в дампе Windows

<a id="entry-18e79b20e5c4bd"></a>

### `set_operator(op: enum::VisualShaderNodeVectorOp.Operator) → void`

[visual_shader_nodes.cpp, строка 2295](../source/modules/da1c5bf4357422.html#f313)

Записывает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a62d6a51865653"></a>

### `get_operator() → enum::VisualShaderNodeVectorOp.Operator`

[visual_shader_nodes.cpp, строка 2304](../source/modules/da1c5bf4357422.html#f314)

Возвращает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
