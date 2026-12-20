# VisualShaderNodeDerivativeFunc

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeDerivativeFunc.xml)

Вычисляет производную в графе визуального шейдера.

Этот узел доступен только в визуальных шейдерах `Fragment` и `Light`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-8f23bf01f7726f"></a>

### `function`

Тип `int` · Запись `set_function` · Чтение `get_function` · Перечисление `VisualShaderNodeDerivativeFunc.Function` · По умолчанию `0`

Тип производной функции.

<a id="entry-c748a2f1f7bbb4"></a>

### `op_type`

Тип `int` · Запись `set_op_type` · Чтение `get_op_type` · Перечисление `VisualShaderNodeDerivativeFunc.OpType` · По умолчанию `0`

Тип операндов и возвращаемого значения.

<a id="entry-a556603f34179c"></a>

### `precision`

Тип `int` · Запись `set_precision` · Чтение `get_precision` · Перечисление `VisualShaderNodeDerivativeFunc.Precision` · По умолчанию `0`

Устанавливает уровень точности для использования производной функции. При использовании Compatibility renderer (Совместимость) эта настройка не имеет эффекта.

## Константы и перечисления

<a id="entry-cceadaa93ebff8"></a>

### `OP_TYPE_SCALAR`

Значение `0` · Перечисление `OpType`

Скаляр с плавающей запятой.

<a id="entry-e61bab30bbbc5d"></a>

### `OP_TYPE_VECTOR_2D`

Значение `1` · Перечисление `OpType`

Тип 2D-вектора.

<a id="entry-1d6084ab715596"></a>

### `OP_TYPE_VECTOR_3D`

Значение `2` · Перечисление `OpType`

Тип 3D-вектора.

<a id="entry-890a3a1469b264"></a>

### `OP_TYPE_VECTOR_4D`

Значение `3` · Перечисление `OpType`

Тип 4D-вектора.

<a id="entry-7e8c0544d027ed"></a>

### `OP_TYPE_MAX`

Значение `4` · Перечисление `OpType`

Представляет размер перечисления `OpType`.

<a id="entry-d5f5cd34a0afe1"></a>

### `FUNC_SUM`

Значение `0` · Перечисление `Function`

Сумма абсолютной производной по `x` и `y`.

<a id="entry-d503ec17df9ba7"></a>

### `FUNC_X`

Значение `1` · Перечисление `Function`

Производная в `x` с использованием локального дифференцирования.

<a id="entry-203b9cdd92010c"></a>

### `FUNC_Y`

Значение `2` · Перечисление `Function`

Производная в `y` с использованием локального дифференцирования.

<a id="entry-cf29b8b51b50bd"></a>

### `FUNC_MAX`

Значение `3` · Перечисление `Function`

Представляет размер перечисления `Function`.

<a id="entry-4571ec07924bcb"></a>

### `PRECISION_NONE`

Значение `0` · Перечисление `Precision`

Точность не указана, драйверу ГП разрешено использовать любой уровень точности, который он выберет. Это опция по умолчанию, эквивалентная использованию `dFdx()` или `dFdy()` в текстовых шейдерах.

<a id="entry-23de9d757a24dc"></a>

### `PRECISION_COARSE`

Значение `1` · Перечисление `Precision`

Производная будет вычислена с использованием соседей текущего фрагмента (которые могут не включать текущий фрагмент). Это, как правило, быстрее, чем использование `PRECISION_FINE`, но может не подходить, когда требуется большая точность. Это эквивалентно использованию `dFdxCoarse()` или `dFdyCoarse()` в текстовых шейдерах.

<a id="entry-a277dce667aca7"></a>

### `PRECISION_FINE`

Значение `2` · Перечисление `Precision`

Производная будет вычислена с использованием текущего фрагмента и его ближайших соседей. Это, как правило, медленнее, чем использование `PRECISION_COARSE`, но может быть необходимо, когда требуется большая точность. Это эквивалентно использованию `dFdxFine()` или `dFdyFine()` в текстовых шейдерах.

<a id="entry-4ed173a55b459c"></a>

### `PRECISION_MAX`

Значение `3` · Перечисление `Precision`

Представляет размер перечисления `Precision`.

## Дополнительные методы в дампе Windows

<a id="entry-838196785f747e"></a>

### `set_op_type(type: enum::VisualShaderNodeDerivativeFunc.OpType) → void`

[visual_shader_nodes.cpp, строка 3876](../source/modules/da1c5bf4357422.html#f496)

Записывает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-35415d04ba2d41"></a>

### `get_op_type() → enum::VisualShaderNodeDerivativeFunc.OpType`

[visual_shader_nodes.cpp, строка 3901](../source/modules/da1c5bf4357422.html#f497)

Возвращает значение свойства `op_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-84f3652556ecbf"></a>

### `set_function(func: enum::VisualShaderNodeDerivativeFunc.Function) → void`

[visual_shader_nodes.cpp, строка 3905](../source/modules/da1c5bf4357422.html#f498)

Записывает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8f2ff7f285dc10"></a>

### `get_function() → enum::VisualShaderNodeDerivativeFunc.Function`

[visual_shader_nodes.cpp, строка 3914](../source/modules/da1c5bf4357422.html#f499)

Возвращает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3b64df2cc48782"></a>

### `set_precision(precision: enum::VisualShaderNodeDerivativeFunc.Precision) → void`

[visual_shader_nodes.cpp, строка 3918](../source/modules/da1c5bf4357422.html#f500)

Записывает значение свойства `precision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2fa7550a967019"></a>

### `get_precision() → enum::VisualShaderNodeDerivativeFunc.Precision`

[visual_shader_nodes.cpp, строка 3927](../source/modules/da1c5bf4357422.html#f501)

Возвращает значение свойства `precision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
