# VisualShaderNodeFloatFunc

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeFloatFunc.xml)

Скалярная функция с плавающей точкой, используемая в графе визуального шейдера.

Принять скаляр с плавающей точкой (`x`) на входной порт и преобразовать его в соответствии с `function`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-8f23bf01f7726f"></a>

### `function`

Тип `int` · Запись `set_function` · Чтение `get_function` · Перечисление `VisualShaderNodeFloatFunc.Function` · По умолчанию `13`

Функция, применяемая к скаляру.

## Константы и перечисления

<a id="entry-1f53ecebb9b579"></a>

### `FUNC_SIN`

Значение `0` · Перечисление `Function`

Возвращает синус параметра. Переводится в `sin(x)` на языке шейдеров Godot.

<a id="entry-ca419abaf40a4d"></a>

### `FUNC_COS`

Значение `1` · Перечисление `Function`

Возвращает косинус параметра. Переводится в `cos(x)` на языке шейдеров Godot.

<a id="entry-47425f1e1b9180"></a>

### `FUNC_TAN`

Значение `2` · Перечисление `Function`

Возвращает тангенс параметра. Переводится в `tan(x)` на языке шейдеров Godot.

<a id="entry-4f055a0841e5dc"></a>

### `FUNC_ASIN`

Значение `3` · Перечисление `Function`

Возвращает арксинус параметра. Переводится в `asin(x)` на языке шейдеров Godot.

<a id="entry-32d2379e47faef"></a>

### `FUNC_ACOS`

Значение `4` · Перечисление `Function`

Возвращает арккосинус параметра. Переводится в `acos(x)` на языке шейдеров Godot.

<a id="entry-5993d3d7cccd3c"></a>

### `FUNC_ATAN`

Значение `5` · Перечисление `Function`

Возвращает арктангенс параметра. Переводится в `atan(x)` на языке шейдеров Godot.

<a id="entry-2dad5559bf2258"></a>

### `FUNC_SINH`

Значение `6` · Перечисление `Function`

Возвращает гиперболический синус параметра. Переводится в `sinh(x)` на языке шейдеров Godot.

<a id="entry-1b98652a2474c5"></a>

### `FUNC_COSH`

Значение `7` · Перечисление `Function`

Возвращает гиперболический косинус параметра. Переводится в `cosh(x)` на языке шейдеров Godot.

<a id="entry-b2953332a8cd29"></a>

### `FUNC_TANH`

Значение `8` · Перечисление `Function`

Возвращает гиперболический тангенс параметра. Переводится в `tanh(x)` на языке шейдеров Godot.

<a id="entry-40c3d68e5c968e"></a>

### `FUNC_LOG`

Значение `9` · Перечисление `Function`

Возвращает натуральный логарифм параметра. Переводится в `log(x)` на языке шейдеров Godot.

<a id="entry-8c6357cb7e1b1f"></a>

### `FUNC_EXP`

Значение `10` · Перечисление `Function`

Возвращает натуральное возведение параметра в степень. Переводится в `exp(x)` на языке шейдеров Godot.

<a id="entry-f3ce3f2c620c8b"></a>

### `FUNC_SQRT`

Значение `11` · Перечисление `Function`

Возвращает квадратный корень параметра. Переводится в `sqrt(x)` на языке шейдеров Godot.

<a id="entry-392b270b15c963"></a>

### `FUNC_ABS`

Значение `12` · Перечисление `Function`

Возвращает абсолютное значение параметра. Переводится в `abs(x)` на языке шейдеров Godot.

<a id="entry-35afc33cecb55a"></a>

### `FUNC_SIGN`

Значение `13` · Перечисление `Function`

Извлекает знак параметра. Переводится в `sign(x)` на языке шейдеров Godot.

<a id="entry-e555e7a73bf4ab"></a>

### `FUNC_FLOOR`

Значение `14` · Перечисление `Function`

Находит ближайшее целое число, меньшее или равное параметру. Переводится в `floor(x)` на языке шейдеров Godot.

<a id="entry-850e0927abec0f"></a>

### `FUNC_ROUND`

Значение `15` · Перечисление `Function`

Находит ближайшее целое число к параметру. Переводится в `round(x)` на языке шейдеров Godot.

<a id="entry-10a2b31429212c"></a>

### `FUNC_CEIL`

Значение `16` · Перечисление `Function`

Находит ближайшее целое число, которое больше или равно параметру. Переводится в `ceil(x)` на языке шейдеров Godot.

<a id="entry-a471c25a805f7f"></a>

### `FUNC_FRACT`

Значение `17` · Перечисление `Function`

Вычисляет дробную часть аргумента. Переводится в `fract(x)` на языке шейдеров Godot.

<a id="entry-22fb220fcccfe8"></a>

### `FUNC_SATURATE`

Значение `18` · Перечисление `Function`

Фиксирует значение между `0.0` и `1.0` с помощью `min(max(x, 0.0), 1.0)`.

<a id="entry-5f396724a7c80f"></a>

### `FUNC_NEGATE`

Значение `19` · Перечисление `Function`

Отменяет `x` с помощью `-(x)`.

<a id="entry-92c1016ab4f066"></a>

### `FUNC_ACOSH`

Значение `20` · Перечисление `Function`

Возвращает арк-гиперболический косинус параметра. Переводится в `acosh(x)` на языке шейдеров Godot.

<a id="entry-60934e4567471b"></a>

### `FUNC_ASINH`

Значение `21` · Перечисление `Function`

Возвращает арк-гиперболический синус параметра. Переводится в `asinh(x)` на языке шейдеров Godot.

<a id="entry-1d9f9f8ae16d20"></a>

### `FUNC_ATANH`

Значение `22` · Перечисление `Function`

Возвращает арк-гиперболический тангенс параметра. Переводится в `atanh(x)` на языке шейдеров Godot.

<a id="entry-e479d1091ac393"></a>

### `FUNC_DEGREES`

Значение `23` · Перечисление `Function`

Преобразовать величину в радианах в градусы. Переводит в `degrees(x)` на языке шейдеров Godot.

<a id="entry-50006f5144926d"></a>

### `FUNC_EXP2`

Значение `24` · Перечисление `Function`

Возвращает 2, возведенное в степень параметра. Переводится в `exp2(x)` на языке шейдеров Godot.

<a id="entry-aa67e53ce8187f"></a>

### `FUNC_INVERSE_SQRT`

Значение `25` · Перечисление `Function`

Возвращает обратный квадратный корень параметра. Переводится в `inversesqrt(x)` на языке шейдеров Godot.

<a id="entry-7647cd41e2ee2a"></a>

### `FUNC_LOG2`

Значение `26` · Перечисление `Function`

Возвращает логарифм параметра по основанию 2. Переводится в `log2(x)` на языке шейдеров Godot.

<a id="entry-a35d07be649426"></a>

### `FUNC_RADIANS`

Значение `27` · Перечисление `Function`

Преобразовать величину в градусах в радианы. Переводит в `radians(x)` на языке шейдеров Godot.

<a id="entry-825982d3854097"></a>

### `FUNC_RECIPROCAL`

Значение `28` · Перечисление `Function`

Находит обратное значение деления 1 на `x` (т.е. `1 / x`).

<a id="entry-ccb3be551e541d"></a>

### `FUNC_ROUNDEVEN`

Значение `29` · Перечисление `Function`

Находит ближайшее четное целое число к параметру. Переводится в `roundEven(x)` на языке шейдеров Godot.

<a id="entry-45775e3d6c4a5c"></a>

### `FUNC_TRUNC`

Значение `30` · Перечисление `Function`

Возвращает значение, равное ближайшему целому числу к `x`, абсолютное значение которого не больше абсолютного значения `x`. Переводится в `trunc(x)` на языке шейдеров Godot.

<a id="entry-3067825bb0e438"></a>

### `FUNC_ONEMINUS`

Значение `31` · Перечисление `Function`

Вычитает скаляр `x` из 1 (т. е. `1 - x`).

<a id="entry-cf29b8b51b50bd"></a>

### `FUNC_MAX`

Значение `32` · Перечисление `Function`

Представляет размер перечисления `Function`.

## Дополнительные методы в дампе Windows

<a id="entry-5afbf5da60ac53"></a>

### `set_function(func: enum::VisualShaderNodeFloatFunc.Function) → void`

[visual_shader_nodes.cpp, строка 2790](../source/modules/da1c5bf4357422.html#f366)

Записывает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-df3e8ea5547e33"></a>

### `get_function() → enum::VisualShaderNodeFloatFunc.Function`

[visual_shader_nodes.cpp, строка 2799](../source/modules/da1c5bf4357422.html#f367)

Возвращает значение свойства `function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
